// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M752D: the clock distribution driver (LEITCH (Leitch Technology) theme: CDD-5400), an LTC (Linear Timecode)
//! return-patch receiver for monitoring many lines of LTC, read from MXL (Media eXchange Layer) flows.
//!
//! Why: the user asked for it (user, 2026-12-17: "add a leitch CDD5400 that is an LTC clock distribution amplifier
//! that checks the line to make sure it's getting the signal over sdp", "it should detect faults", "like feedback and
//! return patches", "it's a LTC return patch receiver that is only for monitoring lots of LTC", "so a signal is
//! generated, from it", "then it is sent to a device and sent back to a receiver and it is looked at", "since it's an
//! MXL slow").
//!
//! - Two DRIVES. Each writes its own LTC (30 frames per second, UTC (Coordinated Universal Time)) into its MXL flow
//!   `wbs-ltc-cdd-<n>`. The flow's AES67 (Audio Engineering Society standard 67) transmitter (on demand) announces its
//!   SDP (Session Description Protocol), so a device anywhere on the network can take it. Its user bits carry
//!   the drive's signature, "CDD5400" and the drive number (hexadecimal CDD5400n), so a return tells which drive it came from.
//! - Sixteen RETURN lines a drive. Each is a receiver: the flow (and channel) that the device sends back. Each line's
//!   LTC is decoded and judged:
//!   - `ok`: our drive's code, on time (the delay under LATE_SECONDS)
//!   - `no-signal`: no flow, or silence
//!   - `no-ltc`: sound, but no LTC words
//!   - `feedback`: the line is patched straight back to a drive of this module: no device in the loop
//!   - `double`: the same return on two lines
//!   - `cross`: the other drive's code (a return patched to the wrong line)
//!   - `foreign`: LTC that no drive of this module made (a return patch from somewhere else)
//!   - `late`: our code, but more than LATE_SECONDS behind the drive
//!   - `frozen`: our code, but its time stands still (a device that holds)
//! - MXL is slow: a line goes to a fault only after the fault held HOLD_FAULT, and back to ok after HOLD_OK. Each
//!   reader reads behind the write head 50 times a second, as M752R does.
//! - ALARM: any patched line of a drive not ok. ALARM OFF (each drive's key) silences it until the drive is all ok
//!   again.
//!
//! ```text
//! GET  /api/ltc → "cdd": {drives: [{n, flow_id, label, on, tc, user, alarm, alarm_off, faults,
//!                  lines: [{n, source, channel, label, state, delay_ms, tc, user, rms_dbfs}]}]}
//! POST /api/ltc   {"cdd": {"drive": 1, "on": true}}  {"cdd": {"drive": 1, "alarm_off": true}}
//!                 {"cdd": {"drive": 1, "line": 3, "source": "<flow id>" | "", "channel": 0}}
//! ```

use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use wbs_generators::ltc::{Decoder, Ltc, UserBits, RATES};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, Reader};

use crate::{day_sample, now_sample, SAMPLE_RATE, SAMPLES_PER_SECOND};

/// The drives, and the return lines of each. Why: the CDD-5400 has DRIVE 1 and DRIVE 2, sixteen FAILURE lamps each.
pub const DRIVES: usize = 2;
pub const LINES: usize = 16;
/// A fault shows after it held this long; ok shows after this long. Why: MXL is slow (user, 2026-12-17).
const HOLD_FAULT: Duration = Duration::from_secs(3);
const HOLD_OK: Duration = Duration::from_secs(1);
/// The most a return may be behind its drive and still be ok, in seconds. Why: a device and two MXL hops in between.
const LATE_SECONDS: f64 = 0.5;
/// Below this RMS (Root Mean Square) a line is silent. Why: the LTC level is −6 decibels relative to full scale; −60 is
/// nothing on the line.
const SILENT_DBFS: f32 = -60.0;
/// The rate of the drives: 30 frames per second (non-drop), as a house clock line. Why: one rate makes every return comparable.
const RATE_KEY: &str = "30";

/// Gives the flow id of `drive` (from 0): wbs-ltc-cdd-1, wbs-ltc-cdd-2. Why: the transmitter, the device and the
/// feedback check find the drive by it.
pub fn drive_flow(drive: usize) -> String {
    format!("wbs-ltc-cdd-{}", drive + 1)
}

/// Gives the user bits of `drive`: C D D 5 4 0 0 n (group 1 first). Why: a return tells its drive by them.
fn signature(drive: usize) -> UserBits {
    UserBits { groups: [0xC, 0xD, 0xD, 5, 4, 0, 0, (drive + 1) as u8], binary_group_flags: [false; 3] }
}

/// The verdict of one return line. Why: the face lights a lamp by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Off,
    Ok,
    NoSignal,
    NoLtc,
    Feedback,
    Double,
    Cross,
    Foreign,
    Late,
    Frozen,
}

impl Verdict {
    /// The word of the API (Application Programming Interface). Why: the face and the logs read it.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Off => "off",
            Verdict::Ok => "ok",
            Verdict::NoSignal => "no-signal",
            Verdict::NoLtc => "no-ltc",
            Verdict::Feedback => "feedback",
            Verdict::Double => "double",
            Verdict::Cross => "cross",
            Verdict::Foreign => "foreign",
            Verdict::Late => "late",
            Verdict::Frozen => "frozen",
        }
    }
}

/// What one decoded word tells, against `drive`, `delay_seconds` behind it: the verdict of the code alone.
///
/// Why: the judge of a line, apart from the threads, so that the tests can try every case.
pub fn judge_word(drive: usize, user: &str, delay_seconds: f64, frozen: bool) -> Verdict {
    let own = signature(drive).hexadecimal();
    if user == own {
        if frozen { Verdict::Frozen } else if !(-LATE_SECONDS..=LATE_SECONDS).contains(&delay_seconds) { Verdict::Late } else { Verdict::Ok }
    } else if (0..DRIVES).any(|other| other != drive && user == signature(other).hexadecimal()) {
        Verdict::Cross
    } else {
        Verdict::Foreign
    }
}

/// One return line. Why: the reader thread writes it, the API reads it.
#[derive(Clone, Default)]
struct Line {
    source: String,
    channel: usize,
    /// Increases at each new patch: the thread opens the flow again.
    revision: u64,
    label: String,
    /// The verdict now (what the reading says) and since when; the verdict shown (held: MXL is slow).
    seen: Option<(Verdict, Instant)>,
    shown: Option<Verdict>,
    delay_seconds: Option<f64>,
    tc: Option<String>,
    user: Option<String>,
    rms: f32,
    /// When the last word came, its label as seconds of the day, and when that label last moved.
    last_word: Option<Instant>,
    last_label: Option<f64>,
    moved: Option<Instant>,
}

/// One drive with its lines. Why: one lock for a drive.
#[derive(Clone)]
struct Drive {
    on: bool,
    alarm_off: bool,
    lines: Vec<Line>,
}

/// Gives the drives. The first call reads cdd.json. Why: one state for the API and the threads.
fn drives() -> &'static [Mutex<Drive>; DRIVES] {
    static DRIVE_STATES: OnceLock<[Mutex<Drive>; DRIVES]> = OnceLock::new();
    DRIVE_STATES.get_or_init(|| {
        let saved: Value = std::fs::read_to_string(path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null);
        std::array::from_fn(|drive_index| {
            let saved_drive = &saved["drives"][drive_index];
            Mutex::new(Drive {
                on: saved_drive["on"].as_bool().unwrap_or(drive_index == 0),
                alarm_off: false,
                lines: (0..LINES)
                    .map(|line_index| Line {
                        source: saved_drive["lines"][line_index]["source"].as_str().unwrap_or("").to_string(),
                        channel: saved_drive["lines"][line_index]["channel"].as_u64().unwrap_or(0) as usize,
                        ..Line::default()
                    })
                    .collect(),
            })
        })
    })
}

/// Gives the settings file: cdd.json beside the log. Why: the patches come back after a restart.
fn path() -> std::path::PathBuf {
    wbs_log::log_path().with_file_name("cdd.json")
}

/// Keeps the drives' keys and the patches in cdd.json. Why: `post` calls it after each change.
fn save() {
    let saved_drives: Vec<Value> = drives()
        .iter()
        .map(|drive_lock| {
            let drive = lock(drive_lock);
            json!({"on": drive.on, "lines": drive.lines.iter().map(|line| json!({"source": line.source, "channel": line.channel})).collect::<Vec<_>>()})
        })
        .collect();
    let _ = std::fs::write(path(), json!({"drives": saved_drives}).to_string());
}

/// Starts the drive writer and the return readers. Why: lib.rs `start` calls it.
pub fn start() {
    let _ = drives();
    std::thread::Builder::new().name("ltc-cdd".into()).spawn(write_loop).ok();
    std::thread::Builder::new().name("ltc-cdd-rx".into()).spawn(read_loop).ok();
}

/// Writes each drive that is on, sample by sample on the TAI (International Atomic Time) clock, with its signature in the user bits.
///
/// Why: "a signal is generated, from it" (user, 2026-12-17). Its transmitter (on demand) announces its SDP.
fn write_loop() {
    let rate_index = RATES.iter().position(|rate| rate.key == RATE_KEY).unwrap_or(3);
    let mut encoders: Vec<Ltc> = (0..DRIVES).map(|drive_index| { let mut encoder = Ltc::new(RATES[rate_index], SAMPLE_RATE); encoder.set_user(signature(drive_index)); encoder }).collect();
    let mut flows: Vec<Option<Arc<MxlFlow>>> = vec![None, None];
    let mut cursor = now_sample();
    let mut block = vec![0.0f64; (SAMPLES_PER_SECOND / 10) as usize];
    loop {
        std::thread::sleep(Duration::from_millis(5));
        for drive_index in 0..DRIVES {
            let on = lock(&drives()[drive_index]).on;
            if on == flows[drive_index].is_some() { continue; }
            let id = drive_flow(drive_index);
            let transmitter = |enabled: bool| {
                let mut body = Map::new();
                body.insert("flow_id".into(), json!(id));
                body.insert("enabled".into(), json!(enabled));
                if let Err(control_error) = wbs_plugin::services::aes67().control(&body) {
                    wbs_log::warn("ltc", &format!("{id}: transmitter {}: {control_error}", if enabled { "on" } else { "off" }));
                }
            };
            if on {
                let media_engine = engine();
                let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), &id, &format!("LTC DRIVE {}", drive_index + 1), SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                flow.ensure_open();
                wbs_mxl::register_flow(flow.clone());
                flows[drive_index] = Some(flow);
                transmitter(true);
                wbs_log::information("ltc", &format!("M752D DRIVE {} on ({id})", drive_index + 1));
            } else if let Some(flow) = flows[drive_index].take() {
                transmitter(false);
                wbs_mxl::unregister_flow(&id);
                flow.close();
                wbs_log::information("ltc", &format!("M752D DRIVE {} off", drive_index + 1));
            }
        }
        let now = now_sample();
        if now <= cursor { continue; }
        if now - cursor > SAMPLES_PER_SECOND { cursor = now - SAMPLES_PER_SECOND / 100; }
        let sample_count = ((now - cursor) as usize).min(block.len());
        for (encoder, flow) in encoders.iter_mut().zip(&flows) {
            let Some(flow) = flow else { continue };
            let out = &mut block[..sample_count];
            encoder.fill(day_sample(cursor, 0), out);
            wbs_mxl::write_planar_at(flow, cursor, &[out.to_vec()]);
        }
        cursor += sample_count as u64;
    }
}

/// Gives a label of the day "HH:MM:SS:FF" (at `nominal_rate` frames a second) as seconds after midnight.
fn seconds_of(hours: u32, minutes: u32, seconds: u32, frames: u32, nominal_rate: f64) -> f64 {
    f64::from(hours * 3600 + minutes * 60 + seconds) + f64::from(frames) / nominal_rate
}

/// Gives a `difference` (the drive's time less the return's) folded into ±12 hours. Why: a delay across midnight.
fn fold(difference: f64) -> f64 {
    if difference > 43_200.0 { difference - 86_400.0 } else if difference < -43_200.0 { difference + 86_400.0 } else { difference }
}

/// One open return: its reader, decoder, cursor and channel. Why: the reader thread keeps them between polls.
struct Open { revision: u64, reader: Option<Reader>, decoder: Decoder, cursor: usize, channel: usize, fed: u64, sample_rate: f64 }

/// Reads every patched return 50 times a second, decodes it and judges it.
///
/// Why: "sent back to a receiver and it is looked at" (user, 2026-12-17).
fn read_loop() {
    let mut open: Vec<Open> = (0..DRIVES * LINES).map(|_| Open { revision: u64::MAX, reader: None, decoder: Decoder::new(48_000), cursor: 0, channel: 0, fed: 0, sample_rate: 48_000.0 }).collect();
    let nominal_rate = RATES.iter().find(|rate| rate.key == RATE_KEY).map_or(30.0, |rate| rate.nominal() as f64);
    loop {
        std::thread::sleep(Duration::from_millis(20));
        // The patches of every line now, for DOUBLE.
        let patches: Vec<(String, usize)> = drives().iter().flat_map(|drive_lock| lock(drive_lock).lines.iter().map(|line| (line.source.clone(), line.channel)).collect::<Vec<_>>()).collect();
        for drive_index in 0..DRIVES {
            for line_index in 0..LINES {
                let open_return = &mut open[drive_index * LINES + line_index];
                let (source, revision) = { let drive = lock(&drives()[drive_index]); (drive.lines[line_index].source.clone(), drive.lines[line_index].revision) };
                if open_return.revision != revision {
                    open_return.revision = revision;
                    open_return.reader = None;
                    open_return.fed = 0;
                    let mut drive = lock(&drives()[drive_index]);
                    let line = &mut drive.lines[line_index];
                    (line.seen, line.shown, line.delay_seconds, line.tc, line.user, line.rms, line.last_word, line.last_label, line.moved, line.label) = (None, None, None, None, None, 0.0, None, None, None, String::new());
                }
                let now = Instant::now();
                // What the line is, before any reading.
                let fixed = if source.is_empty() {
                    Some(Verdict::Off)
                } else if (0..DRIVES).any(|other_drive| drive_flow(other_drive) == source) {
                    Some(Verdict::Feedback)
                } else if patches.iter().filter(|patch| patch.0 == source && patch.1 == lock(&drives()[drive_index]).lines[line_index].channel).count() > 1 {
                    Some(Verdict::Double)
                } else {
                    None
                };
                let mut verdict = fixed;
                let mut word = None;
                if fixed.is_none() {
                    if open_return.reader.is_none() {
                        if let Some(reader) = Reader::open(&source) {
                            let channel = lock(&drives()[drive_index]).lines[line_index].channel;
                            open_return.channel = channel.min(reader.channels().saturating_sub(1));
                            open_return.decoder = Decoder::new(reader.rate());
                            open_return.sample_rate = reader.rate() as f64;
                            open_return.cursor = reader.head().unwrap_or(0);
                            lock(&drives()[drive_index]).lines[line_index].label = reader.label();
                            open_return.reader = Some(reader);
                        }
                    }
                    match open_return.reader.as_ref() {
                        None => verdict = Some(Verdict::NoSignal),
                        Some(reader) => {
                            if let Some(head) = reader.head() {
                                let ring_length = reader.ring_length();
                                let sample_count = ((head + ring_length - open_return.cursor) % ring_length).min(ring_length / 2);
                                if sample_count > 0 {
                                    let block = reader.read(open_return.cursor, sample_count);
                                    open_return.cursor = (open_return.cursor + sample_count) % ring_length;
                                    if let Some(samples) = block.get(open_return.channel) {
                                        let words = open_return.decoder.push(samples);
                                        open_return.fed += samples.len() as u64;
                                        let rms = (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len().max(1) as f32).sqrt();
                                        lock(&drives()[drive_index]).lines[line_index].rms = rms;
                                        if let Some(decoded) = words.into_iter().last() {
                                            // The word ended (fed − at) samples before now: the drive was then at that instant's label.
                                            let ago = open_return.fed.saturating_sub(decoded.at) as f64 / open_return.sample_rate;
                                            let tai_sample = now_sample().saturating_sub((ago * SAMPLES_PER_SECOND as f64) as u64);
                                            let drive_seconds = day_sample(tai_sample, 0) as f64 / SAMPLES_PER_SECOND as f64 - 1.0 / nominal_rate;
                                            let got = seconds_of(decoded.tc.hours, decoded.tc.minutes, decoded.tc.seconds, decoded.tc.frames, nominal_rate);
                                            word = Some((decoded.user.clone(), fold(drive_seconds - got), decoded.tc.to_string(), got));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let mut drive = lock(&drives()[drive_index]);
                let line = &mut drive.lines[line_index];
                if let Some((user, delay, tc, got)) = word {
                    if line.last_label.is_none_or(|previous| (previous - got).abs() > 1e-6) { line.moved = Some(now); }
                    (line.last_word, line.last_label, line.delay_seconds, line.tc, line.user) = (Some(now), Some(got), Some(delay), Some(tc), Some(user));
                }
                if verdict.is_none() {
                    let silent = line.rms <= 0.0 || 20.0 * line.rms.log10() < SILENT_DBFS;
                    let fresh = line.last_word.is_some_and(|word_time| now.duration_since(word_time) < Duration::from_millis(500));
                    verdict = Some(if fresh {
                        let frozen = line.moved.is_some_and(|moved_time| now.duration_since(moved_time) > Duration::from_secs(1));
                        judge_word(drive_index, line.user.as_deref().unwrap_or(""), line.delay_seconds.unwrap_or(0.0), frozen)
                    } else if silent {
                        Verdict::NoSignal
                    } else {
                        Verdict::NoLtc
                    });
                }
                let current = verdict.unwrap_or(Verdict::Off);
                if line.seen.is_none_or(|(seen_verdict, _)| seen_verdict != current) { line.seen = Some((current, now)); }
                let held = line.seen.map_or(Duration::ZERO, |(_, since)| now.duration_since(since));
                // Off, feedback and double are patches, not readings: they show at once.
                let hold = match current { Verdict::Off | Verdict::Feedback | Verdict::Double => Duration::ZERO, Verdict::Ok => HOLD_OK, _ => HOLD_FAULT };
                if held >= hold && line.shown != Some(current) {
                    if line.shown.is_some() && current != Verdict::Off {
                        wbs_log::information("ltc", &format!("M752D DRIVE {} LINE {}: {} ({})", drive_index + 1, line_index + 1, current.word(), line.source));
                    }
                    line.shown = Some(current);
                }
                // ALARM OFF holds until the drive is all ok again.
                if drive.lines.iter().all(|line_state| matches!(line_state.shown, None | Some(Verdict::Off) | Some(Verdict::Ok))) { drive.alarm_off = false; }
            }
        }
    }
}

/// The faults of a drive now: the lines shown not ok (and patched).
fn faults(drive: &Drive) -> usize {
    drive.lines.iter().filter(|line| !matches!(line.shown, None | Some(Verdict::Off) | Some(Verdict::Ok))).count()
}

/// GET /api/ltc "cdd". Why: the face draws the drives and the FAILURE lamps from it.
pub fn status() -> Value {
    let rate_index = RATES.iter().position(|rate| rate.key == RATE_KEY).unwrap_or(3);
    let encoder = Ltc::new(RATES[rate_index], SAMPLE_RATE);
    let tc = encoder.label_at(day_sample(now_sample(), 0)).to_string();
    let drive_list: Vec<Value> = drives()
        .iter()
        .enumerate()
        .map(|(drive_index, drive_lock)| {
            // The thread of the drive waits for this lock: it is held for the copy only.
            let drive = lock(drive_lock).clone();
            let fault_count = faults(&drive);
            json!({
                "n": drive_index + 1, "flow_id": drive_flow(drive_index), "label": format!("LTC DRIVE {}", drive_index + 1), "on": drive.on,
                "tc": drive.on.then(|| tc.clone()), "user": signature(drive_index).hexadecimal(),
                "faults": fault_count, "alarm": fault_count > 0 && !drive.alarm_off, "alarm_off": drive.alarm_off,
                "lines": drive.lines.iter().enumerate().map(|(line_index, line)| json!({
                    "n": line_index + 1, "source": line.source, "channel": line.channel, "label": line.label,
                    "state": line.shown.unwrap_or(if line.source.is_empty() { Verdict::Off } else { Verdict::NoSignal }).word(),
                    "delay_ms": line.delay_seconds.map(|seconds| (seconds * 1000.0).round()),
                    "tc": line.tc, "user": line.user,
                    "rms_dbfs": if line.rms > 0.0 { ((20.0 * line.rms.log10()) * 10.0).round() / 10.0 } else { -120.0 },
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({"drives": drive_list, "hold_fault_s": HOLD_FAULT.as_secs(), "late_ms": LATE_SECONDS * 1000.0})
}

/// POST /api/ltc {"cdd": {...}}: a drive on or off, its ALARM OFF, or the patch of one of its lines.
pub fn post(change: &Map<String, Value>) -> Result<(), String> {
    let drive_index = change.get("drive").and_then(Value::as_u64).filter(|drive_number| (1..=DRIVES as u64).contains(drive_number)).ok_or("cdd.drive: 1 or 2")? as usize - 1;
    let mut drive = lock(&drives()[drive_index]);
    if let Some(value) = change.get("on") { drive.on = value.as_bool().ok_or("cdd.on: true | false")?; }
    if let Some(value) = change.get("alarm_off") { drive.alarm_off = value.as_bool().ok_or("cdd.alarm_off: true | false")?; }
    if let Some(line_value) = change.get("line") {
        let line_index = line_value.as_u64().filter(|line_number| (1..=LINES as u64).contains(line_number)).ok_or("cdd.line: 1 … 16")? as usize - 1;
        let line = &mut drive.lines[line_index];
        if let Some(source) = change.get("source") { line.source = source.as_str().ok_or("cdd.source: a flow id, or \"\"")?.to_string(); }
        if let Some(channel) = change.get("channel") { line.channel = channel.as_u64().ok_or("cdd.channel: 0 …")? as usize; }
        line.revision += 1;
    }
    drop(drive);
    save();
    Ok(())
}

/// Gives each drive as a device (GET /api/plugins): it writes its flow and reads its returns.
pub fn devices() -> Vec<wbs_plugin::Device> {
    drives()
        .iter()
        .enumerate()
        .map(|(drive_index, drive_lock)| {
            // The thread of the drive waits for this lock: it is held for the copy only.
            let drive = lock(drive_lock).clone();
            wbs_plugin::Device {
                id: format!("cdd-{}", drive_index + 1),
                label: format!("M752D DRIVE {}", drive_index + 1),
                kind: "timecode-distribution".into(),
                on: drive.on,
                writes: drive.on.then(|| drive_flow(drive_index)).into_iter().collect(),
                reads: drive.lines.iter().filter(|line| !line.source.is_empty()).map(|line| line.source.clone()).collect(),
                endpoints: vec!["/api/ltc#cdd".into()],
                extra: json!({"faults": faults(&drive), "alarm_off": drive.alarm_off}),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_return_tells_its_drive_and_its_delay() {
        let (one, two) = (signature(0).hexadecimal(), signature(1).hexadecimal());
        assert_eq!((one.as_str(), two.as_str()), ("CDD54001", "CDD54002"));
        assert_eq!(judge_word(0, &one, 0.08, false), Verdict::Ok);
        assert_eq!(judge_word(0, &one, 0.9, false), Verdict::Late);
        assert_eq!(judge_word(0, &one, 0.08, true), Verdict::Frozen);
        assert_eq!(judge_word(0, &two, 0.08, false), Verdict::Cross);
        assert_eq!(judge_word(1, &two, 0.0, false), Verdict::Ok);
        assert_eq!(judge_word(0, "00000000", 0.0, false), Verdict::Foreign);
        assert_eq!(fold(86_399.5 - 0.5), 86_399.0 - 86_400.0);
        assert_eq!(drive_flow(1), "wbs-ltc-cdd-2");
    }

    #[test]
    fn the_signature_survives_the_decoder() {
        // A drive's words through the decoder give back its signature and its labels.
        let rate = RATES[RATES.iter().position(|candidate| candidate.key == RATE_KEY).unwrap()];
        let mut encoder = Ltc::new(rate, SAMPLE_RATE);
        encoder.set_user(signature(1));
        let mut out = vec![0.0f64; SAMPLE_RATE as usize];
        encoder.fill(3600 * SAMPLES_PER_SECOND, &mut out);
        let mut decoder = Decoder::new(SAMPLE_RATE);
        let words = decoder.push(&out.iter().map(|sample| *sample as f32).collect::<Vec<_>>());
        assert!(words.len() > 20, "{} words", words.len());
        assert!(words.iter().all(|word| word.user == "CDD54002"));
        assert_eq!(words[5].tc.hours, 1);
    }
}
