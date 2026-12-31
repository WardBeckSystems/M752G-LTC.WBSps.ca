// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M752R: the two LTC (Linear Timecode) readers.
//!
//! Why: the user asked for a reader (user, 2026-12-06: "a time code reader and decoder … an audio receiver that has
//! a list of started LTC and a few audio inputs … it can listen to LTC and decode and decipher the bits that make it
//! work"), and then for a second one (user, 2026-12-10: "i would like a second receiver and an offset calculated").
//! Why a separate file: the reader is one job, apart from the generators (lib.rs, writer.rs). lib.rs calls `start`,
//! `status`, `device`, `post` and `compare`.
//!
//! - Each reader is one MXL (Media eXchange Layer) receiver (any flow, the picked channel). It reads behind the write head 50 times each
//!   second. wbs_generators::ltc::Decoder decodes it.
//! - The status gives the label of the last word, its rate (the highest frame label heard + the drop-frame flag),
//!   the colour frame, the user bits, the binary group flags, the parity, the 80 bits, and the rate of the bit cells.
//! - A reader is locked while a word came in the last 250 milliseconds.
//! - "reader" … "reader6" each have their own thread and their own file (ltc-reader.json, ltc-reader-2.json …). The
//!   first two are the M752R with the compare; the other four are the single-input M752R modules.
//! - "compare" is the timecode of the second reader minus the first, at the same instant. Each word is placed where
//!   it ended in its own samples (the sample count of the decoder, not the time of the poll). Thus the offset is
//!   correct to about one sample, not to one poll.
//!
//! GET  /api/ltc → "reader": {source, channel, label, channels, locked, tc, rate, drop, colour, user, flags,
//!                  parity_ok, bits, fps_heard, peak_dbfs, rms_dbfs, scope: [the last 480 samples], words, error}
//! POST /api/ltc   {"reader": {"source": "<flow id>" | "", "channel": n}}  ("reader2" is the same)
//!      "compare": {locked, offset_s, offset_frames, fps}: B − A, frames at the rate of A (of B while A is not read)

use serde_json::{json, Map, Value};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use wbs_generators::ltc::{rate_of, Decoder, Tc, Word};
use wbs_rackio::{lock, Reader};

/// The samples of raw PCM (Pulse-Code Modulation) in the status: 10 milliseconds at 48 kilohertz (20 … 80 bit cells). Why: the AUDIO scope of M752R shows them.
const SCOPE: usize = 480;

/// The state of one reader. Why: the thread writes it, and the API (Application Programming Interface) reads it.
#[derive(Clone, Default)]
struct State {
    source: String,
    channel: usize,
    /// Increases at each change of source or channel. Then the thread opens the flow again.
    revision: u64,
    label: String,
    channels: usize,
    last: Option<Word>,
    /// (when, frame label) of the words of the last 1.5 seconds, for the rate.
    recent: Vec<(std::time::Instant, u32)>,
    fps_heard: f64,
    peak: f32,
    /// The last SCOPE samples of the channel (the raw PCM), and their RMS (Root Mean Square).
    scope: Vec<f32>,
    rms: f32,
    words: u64,
    error: String,
    /// The last word as a time: (when its last sample was written, its label as seconds after midnight, labels each second).
    at: Option<(std::time::Instant, f64, f64)>,
}

/// The number of M752R receivers. Why: the user asked for a second receiver (2026-12-10).
pub const READERS: usize = 6;

/// Gives the name of `reader_index` on the wire: "reader", "reader2" … "reader6". Why: GET and POST /api/ltc use it.
pub fn key_name(reader_index: usize) -> String {
    if reader_index == 0 { "reader".to_string() } else { format!("reader{}", reader_index + 1) }
}

/// Gives the state of `reader_index`. The first call reads the saved sources. Why: one state for each reader.
fn state(reader_index: usize) -> &'static Mutex<State> {
    static STATES: OnceLock<[Mutex<State>; READERS]> = OnceLock::new();
    &STATES.get_or_init(|| {
        std::array::from_fn(|reader_index| {
            let (source, channel) = load(reader_index);
            Mutex::new(State { source, channel, ..State::default() })
        })
    })[reader_index.min(READERS - 1)]
}

/// Gives the settings file of `reader_index`: ltc-reader.json, ltc-reader-2.json. Why: each reader keeps its source.
fn path(reader_index: usize) -> std::path::PathBuf {
    wbs_log::log_path().with_file_name(if reader_index == 0 { "ltc-reader.json".to_string() } else { format!("ltc-reader-{}.json", reader_index + 1) })
}

/// Reads the source and the channel of `reader_index`. The default is TC100 UTC (Coordinated Universal Time), channel
/// 0. Why: the pick comes back after a restart.
fn load(reader_index: usize) -> (String, usize) {
    let saved: Value = std::fs::read_to_string(path(reader_index)).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null);
    (saved.get("source").and_then(Value::as_str).filter(|text_value| !text_value.is_empty()).unwrap_or(crate::ALWAYS_FLOW).to_string(), saved.get("channel").and_then(Value::as_u64).unwrap_or(0) as usize)
}

/// Starts one thread for each reader. Why: lib.rs `start` calls it.
pub fn start() {
    for reader_index in 0..READERS {
        let _ = state(reader_index);
        std::thread::Builder::new().name(format!("ltc-reader-{}", reader_index + 1)).spawn(move || run(reader_index)).ok();
    }
}

/// Runs `reader_index`: each 20 milliseconds it reads the new samples of its channel and decodes them.
///
/// Why: the reader must follow the flow live. A change of source or channel (`revision`) opens the flow again.
fn run(reader_index: usize) {
    let mut seen_revision = u64::MAX;
    let mut reader: Option<Reader> = None;
    let mut decoder = Decoder::new(48_000);
    let mut cursor = 0usize;
    let mut channel = 0usize;
    // The samples given to the decoder after its start. The `at` of a word counts in these samples.
    let mut fed = 0u64;
    let mut sample_rate = 48_000f64;
    loop {
        std::thread::sleep(Duration::from_millis(20));
        // As needed (user, 2026-12-17: "reduce the LTC readers to as needed", "less ltc reading"): while nothing needs
        // the Tap (no page, no hold) the reader does not decode; it closes its flow and starts again at the head.
        if !wbs_common::demand::awake() {
            if reader.take().is_some() {
                seen_revision = u64::MAX;
            }
            std::thread::sleep(Duration::from_millis(480));
            continue;
        }
        {
            let mut state = lock(state(reader_index));
            if state.revision != seen_revision || (reader.is_none() && !state.source.is_empty()) {
                seen_revision = state.revision;
                reader = None;
                (state.last, state.words, state.fps_heard, state.peak, state.label, state.channels) = (None, 0, 0.0, 0.0, String::new(), 0);
                (state.rms, state.scope) = (0.0, Vec::new());
                state.recent.clear();
                state.error.clear();
                state.at = None;
                fed = 0;
                if !state.source.is_empty() {
                    match Reader::open(&state.source) {
                        Some(opened) => {
                            state.label = opened.label();
                            state.channels = opened.channels();
                            channel = state.channel.min(opened.channels().saturating_sub(1));
                            decoder = Decoder::new(opened.rate());
                            sample_rate = opened.rate() as f64;
                            cursor = opened.head().unwrap_or(0);
                            reader = Some(opened);
                        }
                        None => state.error = format!("{} not found", state.source),
                    }
                }
            }
        }
        let Some(open_reader) = reader.as_ref() else { continue };
        let Some(head) = open_reader.head() else { continue };
        let ring_length = open_reader.ring_length();
        let sample_count = (head + ring_length - cursor) % ring_length;
        if sample_count == 0 {
            continue;
        }
        let sample_count = sample_count.min(ring_length / 2);
        let block = open_reader.read(cursor, sample_count);
        cursor = (cursor + sample_count) % ring_length;
        let Some(samples) = block.get(channel) else { continue };
        let words = decoder.push(samples);
        fed += samples.len() as u64;
        let tail = &samples[samples.len().saturating_sub(SCOPE)..];
        let rms = (tail.iter().map(|sample| sample * sample).sum::<f32>() / tail.len().max(1) as f32).sqrt();
        let now = std::time::Instant::now();
        let mut state = lock(state(reader_index));
        state.peak = decoder.peak();
        state.rms = rms;
        state.scope.extend_from_slice(tail);
        let over = state.scope.len().saturating_sub(SCOPE);
        state.scope.drain(..over);
        state.fps_heard = decoder.fps();
        state.words += words.len() as u64;
        for word in &words {
            state.recent.push((now, word.tc.frames));
        }
        state.recent.retain(|(heard_at, _)| now.duration_since(*heard_at) < Duration::from_millis(1500));
        if let Some(newest) = words.into_iter().last() {
            // The last sample of the word was written (fed − at) samples before the newest sample, which was read now.
            let ago = Duration::from_secs_f64(fed.saturating_sub(newest.at) as f64 / sample_rate);
            let highest_frame = state.recent.iter().map(|(_, frame)| *frame).max().unwrap_or(0);
            let (label_seconds, frames_per_second) = label_time(newest.tc, highest_frame, newest.drop);
            // The reader reads the word at its end. Its label is for its start, one frame earlier.
            state.at = Some((now.checked_sub(ago).unwrap_or(now), label_seconds + 1.0 / frames_per_second, frames_per_second));
            state.last = Some(newest);
        } else if state.recent.is_empty() {
            state.last = None; // Nothing for 1.5 seconds: not locked.
            state.at = None;
        }
    }
}

/// Gives the time of a label, in seconds after midnight, and the frames each second, from the highest frame heard and
/// the drop-frame flag. A drop-frame label is counted back to its real frame at 29.97 / 59.94.
///
/// Why: the compare subtracts two labels. Drop-frame labels jump at most minutes, so their digits are not a time.
fn label_time(timecode: Tc, highest_frame: u32, drop: bool) -> (f64, f64) {
    let whole_seconds = u64::from(timecode.hours * 3600 + timecode.minutes * 60 + timecode.seconds);
    if !drop {
        let nominal_rate = f64::from(highest_frame + 1).max(24.0);
        return (whole_seconds as f64 + f64::from(timecode.frames) / nominal_rate, nominal_rate);
    }
    let nominal_rate: u64 = if highest_frame >= 30 { 60 } else { 30 };
    let total_minutes = u64::from(timecode.hours * 60 + timecode.minutes);
    let dropped = nominal_rate / 15 * (total_minutes - total_minutes / 10);
    let frames_per_second = nominal_rate as f64 * 1000.0 / 1001.0;
    ((whole_seconds * nominal_rate + u64::from(timecode.frames)).saturating_sub(dropped) as f64 / frames_per_second, frames_per_second)
}

/// Gives the state of `reader_index` for GET /api/ltc ("reader", "reader2"). Why: the M752R face shows it.
pub fn status(reader_index: usize) -> Value {
    // The reader thread waits for this lock: it is held for the copy only.
    let state = lock(state(reader_index)).clone();
    let fresh = state.recent.last().is_some_and(|(heard_at, _)| heard_at.elapsed() < Duration::from_millis(250));
    let highest_frame = state.recent.iter().map(|(_, frame)| *frame).max().unwrap_or(0);
    let last_word = state.last.as_ref();
    json!({
        "source": state.source,
        "channel": state.channel,
        "label": state.label,
        "channels": state.channels,
        "locked": fresh,
        "tc": last_word.map(|word| word.tc.to_string()),
        "rate": last_word.map(|word| rate_of(highest_frame, word.drop)),
        "drop": last_word.map(|word| word.drop),
        "colour": last_word.map(|word| word.colour),
        "user": last_word.map(|word| word.user.clone()),
        "flags": last_word.map(|word| word.flags.to_vec()),
        "parity_ok": last_word.map(|word| word.parity_ok),
        "bits": last_word.map(|word| word.bits.iter().map(|bit| if *bit { '1' } else { '0' }).collect::<String>()),
        "fps_heard": (state.fps_heard * 100.0).round() / 100.0,
        "peak_dbfs": if state.peak > 0.0 { ((20.0 * state.peak.log10()) * 10.0).round() / 10.0 } else { -120.0 },
        "rms_dbfs": if state.rms > 0.0 { ((20.0 * state.rms.log10()) * 10.0).round() / 10.0 } else { -120.0 },
        "scope": state.scope.iter().map(|sample| (sample * 1000.0).round() / 1000.0).collect::<Vec<f32>>(),
        "words": state.words,
        "error": state.error,
    })
}

/// Gives M752R `reader_index` (from 0) as a device (GET /api/plugins). It is on while it decodes words.
///
/// Why: the devices list shows each reader and its source.
pub fn device(reader_index: usize) -> wbs_plugin::Device {
    // The reader thread waits for this lock: it is held for the copy only.
    let state = lock(state(reader_index)).clone();
    let locked = state.recent.last().is_some_and(|(heard_at, _)| heard_at.elapsed() < Duration::from_millis(250));
    wbs_plugin::Device {
        id: format!("tc-r{}", reader_index + 1),
        label: format!("M752R {}", reader_index + 1),
        kind: "timecode-reader".into(),
        on: locked,
        reads: (!state.source.is_empty()).then(|| state.source.clone()).into_iter().collect(),
        endpoints: vec![format!("/api/ltc#{}", key_name(reader_index))],
        extra: json!({"channel": state.channel, "tc": state.last.as_ref().map(|word| word.tc.to_string()), "words": state.words}),
        ..Default::default()
    }
}

/// Sets the source and the channel of `reader_index`, and keeps them in its file.
///
/// Why: POST /api/ltc {"reader": …} comes here (lib.rs `post`).
pub fn post(reader_index: usize, change: &Map<String, Value>) -> Result<(), String> {
    let mut state = lock(state(reader_index));
    if let Some(source_value) = change.get("source") {
        let source = source_value.as_str().ok_or("reader.source: a flow id, or \"\" (TC100 UTC)")?;
        // No pick: TC100 UTC (user, 2026-12-06: "it should always be TCR tied to TC100 UTC").
        state.source = if source.is_empty() { crate::ALWAYS_FLOW } else { source }.to_string();
    }
    if let Some(channel_value) = change.get("channel") {
        state.channel = channel_value.as_u64().ok_or("reader.channel: 0 …")? as usize;
    }
    state.revision += 1;
    let _ = std::fs::write(path(reader_index), json!({"source": state.source, "channel": state.channel}).to_string());
    Ok(())
}

/// Gives B − A at the same instant. Each label moves on to now from the end of its word.
///
/// Why: the user asked for an offset between the two receivers (2026-12-10). The result is in seconds, and in
/// frames at the rate of A (of B while only B is read). The wrap of the day folds to ±12 hours.
pub fn compare() -> Value {
    let now = std::time::Instant::now();
    let fresh = |reader_index: usize| {
        let state = lock(state(reader_index));
        let live = state.recent.last().is_some_and(|(heard_at, _)| heard_at.elapsed() < Duration::from_millis(250));
        state.at.filter(|_| live).map(|(word_time, label_seconds, nominal_rate)| (label_seconds + now.saturating_duration_since(word_time).as_secs_f64(), nominal_rate))
    };
    let (first, second) = (fresh(0), fresh(1));
    let Some(((first_seconds, first_rate), (second_seconds, second_rate))) = first.zip(second) else {
        return json!({"locked": false, "a": first.is_some(), "b": second.is_some()});
    };
    let mut difference = second_seconds - first_seconds;
    if difference > 43_200.0 {
        difference -= 86_400.0;
    } else if difference < -43_200.0 {
        difference += 86_400.0;
    }
    let fps = if first_rate > 0.0 { first_rate } else { second_rate };
    // The mean of the answers of the last second. Each thread reads its ring on its own 20 millisecond beat, with a
    // jitter of some milliseconds. A jump of more than one frame starts the mean again.
    static MEAN: OnceLock<Mutex<Vec<(std::time::Instant, f64)>>> = OnceLock::new();
    let mut recent_answers = lock(MEAN.get_or_init(Default::default));
    recent_answers.retain(|(answered_at, _)| now.saturating_duration_since(*answered_at) < Duration::from_secs(1));
    if recent_answers.last().is_some_and(|(_, answer)| (answer - difference).abs() > 1.0 / fps) {
        recent_answers.clear();
    }
    recent_answers.push((now, difference));
    let difference = recent_answers.iter().map(|(_, answer)| answer).sum::<f64>() / recent_answers.len() as f64;
    json!({
        "locked": true, "a": true, "b": true,
        "offset_s": (difference * 1e6).round() / 1e6,
        "offset_frames": (difference * fps * 100.0).round() / 100.0,
        "fps": fps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame apart stays one frame apart, also across a minute whose drop-frame labels are left out.
    #[test]
    fn drop_frame_labels_compare_as_frames() {
        for (earlier, later) in [((0, 0, 59, 29), (0, 1, 0, 2)), ((0, 9, 59, 29), (0, 10, 0, 0)), ((1, 0, 0, 0), (1, 0, 0, 1))] {
            let time = |(hours, minutes, seconds, frames): (u32, u32, u32, u32)| label_time(Tc { hours, minutes, seconds, frames }, 29, true);
            let (difference, frames_per_second) = (time(later).0 - time(earlier).0, time(later).1);
            assert!((difference * frames_per_second - 1.0).abs() < 1e-6, "{earlier:?} {later:?}: {} frames", difference * frames_per_second);
        }
        assert_eq!(label_time(Tc { hours: 0, minutes: 0, seconds: 1, frames: 5 }, 24, false), (1.2, 25.0));
    }
}
