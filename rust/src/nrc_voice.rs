// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M752A: the person of the NRC (National Research Council Canada time service) time signal as its own MXL (Media
//! eXchange Layer) flow, `wbs-ltc-nrc-voice`, beside the tones of `wbs-ltc-nrc`.
//!
//! Why: the user asked for it (user, 2026-12-25: "the NRC should have two outputs one for person and one for the
//! tones", "in mxl", "but two mxl flows").
//!
//! At SPEAK_SECOND of the minute before each mark it says "At the tone, the time will be exactly …", so that the words
//! end before the pips. It is on while the tones are on, and has the same HOUR / MINUTE. The voice is libespeak-ng (a
//! library that speech-dispatcher brings): it is loaded at run time, so that the Tap builds and runs without it, and
//! says why the flow is silent.

use serde_json::{json, Value};
use std::ffi::{c_char, c_int, c_short, c_uint, c_void, CStr};
use std::sync::Mutex;
use std::time::Duration;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::lock;

use crate::{nrc, now_sample, SAMPLE_RATE, SAMPLES_PER_SECOND};

/// The flow id and its label.
pub const FLOW: &str = "wbs-ltc-nrc-voice";
const LABEL: &str = "NRC ANNOUNCER";
/// When the person speaks, seconds into the minute before the mark: the pips start at 40.
const SPEAK_SECOND: f64 = 32.0;
/// The loudest sample of the voice, linear (−12 dBFS), as the tones.
const LEVEL: f32 = 0.25;

/// Why the flow is silent, or empty.
static ERROR: Mutex<String> = Mutex::new(String::new());

/// Gives the sentence for a mark, `mark_seconds` into the local day. The same words as web/nrc-words.ts.
fn announcement(mark_seconds: u64) -> String {
    let day = mark_seconds % 86_400;
    let (hours, minutes) = (day / 3600, day / 60 % 60);
    let time = match (hours, minutes) {
        (0, 0) => "midnight".to_string(),
        (_, 0) => format!("{hours} hundred hours"),
        (_, 1) => format!("{hours} hours and 1 minute"),
        _ => format!("{hours} hours and {minutes} minutes"),
    };
    format!("At the tone, the time will be exactly {time}.")
}

/// The samples that libespeak-ng gives, while it speaks.
static SPOKEN: Mutex<Vec<i16>> = Mutex::new(Vec::new());

/// Takes the samples of libespeak-ng. It gives 0: go on.
unsafe extern "C" fn collect(samples: *mut c_short, count: c_int, _events: *mut c_void) -> c_int {
    if !samples.is_null() && count > 0 {
        // SAFETY: libespeak-ng gives `count` samples at `samples`.
        lock(&SPOKEN).extend_from_slice(unsafe { std::slice::from_raw_parts(samples, count as usize) });
    }
    0
}

type Initialize = unsafe extern "C" fn(c_int, c_int, *const c_char, c_int) -> c_int;
type SetCallback = unsafe extern "C" fn(unsafe extern "C" fn(*mut c_short, c_int, *mut c_void) -> c_int);
type SetVoice = unsafe extern "C" fn(*const c_char) -> c_int;
type Synthesize = unsafe extern "C" fn(*const c_void, usize, c_uint, c_int, c_uint, c_uint, *mut c_uint, *mut c_void) -> c_int;

/// The voice: libespeak-ng, opened one time. Only the announcer's thread calls it (the library is not thread safe).
struct Voice { synthesize: Synthesize, rate: u32 }

impl Voice {
    /// Windows has no dlopen and no libespeak-ng here: the flow is silent and says why.
    #[cfg(not(unix))]
    fn open() -> Result<Voice, String> {
        Err("no voice on this system: the person speaks on Linux".into())
    }

    #[cfg(unix)]
    fn open() -> Result<Voice, String> {
        const MISSING: &str = "no voice: install libespeak-ng1 and espeak-ng-data";
        // SAFETY: the names are nul-terminated, and each pointer is checked before it is used as the function that
        // libespeak-ng's speak_lib.h declares under that name. The library stays open for the life of the process.
        unsafe {
            let library = libc::dlopen(c"libespeak-ng.so.1".as_ptr(), libc::RTLD_NOW);
            if library.is_null() {
                return Err(MISSING.into());
            }
            let find = |name: &CStr| Some(libc::dlsym(library, name.as_ptr())).filter(|found| !found.is_null()).ok_or(MISSING);
            let initialize: Initialize = std::mem::transmute(find(c"espeak_Initialize")?);
            let set_callback: SetCallback = std::mem::transmute(find(c"espeak_SetSynthCallback")?);
            let set_voice: SetVoice = std::mem::transmute(find(c"espeak_SetVoiceByName")?);
            let synthesize: Synthesize = std::mem::transmute(find(c"espeak_Synth")?);
            // 2: AUDIO_OUTPUT_SYNCHRONOUS, the samples come to the callback and nothing plays.
            let rate = initialize(2, 0, std::ptr::null(), 0);
            if rate <= 0 {
                return Err(MISSING.into());
            }
            set_callback(collect);
            set_voice(c"en".as_ptr());
            Ok(Voice { synthesize, rate: rate as u32 })
        }
    }

    /// Says a sentence: mono samples at SAMPLE_RATE, at LEVEL.
    fn say(&self, sentence: &str) -> Vec<f32> {
        lock(&SPOKEN).clear();
        let text = format!("{sentence}\0");
        // SAFETY: `text` is nul-terminated UTF-8 (8-bit Unicode) of that size; 1 is espeakCHARS_UTF8 and POS_CHARACTER.
        unsafe {
            (self.synthesize)(text.as_ptr().cast(), text.len(), 0, 1, 0, 1, std::ptr::null_mut(), std::ptr::null_mut());
        }
        let spoken = std::mem::take(&mut *lock(&SPOKEN));
        resample(&spoken, self.rate)
    }
}

/// Changes the rate of the voice to SAMPLE_RATE (linear) and sets its loudest sample to LEVEL.
fn resample(spoken: &[i16], rate: u32) -> Vec<f32> {
    let loudest = spoken.iter().map(|sample| sample.unsigned_abs()).max().unwrap_or(0);
    if loudest == 0 {
        return Vec::new();
    }
    let gain = LEVEL / f32::from(loudest);
    let count = spoken.len() as u64 * u64::from(SAMPLE_RATE) / u64::from(rate);
    (0..count)
        .map(|position| {
            let at = position as f64 * f64::from(rate) / f64::from(SAMPLE_RATE);
            let first = at as usize;
            let second = (first + 1).min(spoken.len() - 1);
            let part = (at - first as f64) as f32;
            (f32::from(spoken[first]) * (1.0 - part) + f32::from(spoken[second]) * part) * gain
        })
        .collect()
}

/// Starts the writer. Why: lib.rs `start` calls it.
pub fn start() {
    std::thread::Builder::new().name("ltc-nrc-voice".into()).spawn(run).ok();
}

/// Writes the person while the tones are on, sample by sample on the TAI (International Atomic Time) clock.
fn run() {
    let mut flow = None;
    let mut voice: Option<Result<Voice, String>> = None;
    // The words that wait or play: the TAI sample of their start, and their samples.
    let mut words: (u64, Vec<f32>) = (0, Vec::new());
    let mut said_mark = 0;
    let mut cursor = now_sample();
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let (on, every_minute) = nrc::on_and_minute();
        if on != flow.is_some() {
            if on {
                let media_engine = engine();
                let made = std::sync::Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), FLOW, LABEL, SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                made.ensure_open();
                wbs_mxl::register_flow(made.clone());
                flow = Some(made);
                nrc::transmitter(FLOW, true);
                wbs_log::information("ltc", &format!("{LABEL} on ({FLOW})"));
            } else if let Some(closing) = flow.take() {
                nrc::transmitter(FLOW, false);
                wbs_mxl::unregister_flow(FLOW);
                closing.close();
                wbs_log::information("ltc", &format!("{LABEL} off"));
            }
            cursor = now_sample();
        }
        let now = now_sample();
        let Some(flow_handle) = flow.as_ref() else { cursor = now; continue };
        // One second before the person speaks, the words are made: making them takes a moment.
        let period = if every_minute { 60.0 } else { 3600.0 };
        let seconds = nrc::local_seconds(now);
        let into = seconds.rem_euclid(period) - (period - 60.0);
        let mark = ((seconds / period).floor() + 1.0) * period;
        if (SPEAK_SECOND - 1.0..SPEAK_SECOND).contains(&into) && said_mark != mark as u64 {
            said_mark = mark as u64;
            match voice.get_or_insert_with(Voice::open) {
                Ok(voice) => {
                    let samples = voice.say(&announcement(mark as u64));
                    words = (now + ((SPEAK_SECOND - into) * SAMPLES_PER_SECOND as f64) as u64, samples);
                }
                Err(why) => *lock(&ERROR) = why.clone(),
            }
        }
        if now <= cursor { continue; }
        if now - cursor > SAMPLES_PER_SECOND { cursor = now - SAMPLES_PER_SECOND / 100; }
        let sample_count = (now - cursor).min(SAMPLES_PER_SECOND / 10);
        let block: Vec<f64> = (cursor..cursor + sample_count)
            .map(|sample| sample.checked_sub(words.0).and_then(|position| words.1.get(position as usize)).map_or(0.0, |value| f64::from(*value)))
            .collect();
        wbs_mxl::write_planar_at(flow_handle, cursor, &[block]);
        cursor += sample_count;
    }
}

/// GET /api/ltc "nrc": "voice": the flow, and why it is silent.
pub fn status() -> Value {
    json!({"flow_id": FLOW, "label": LABEL, "error": lock(&ERROR).clone()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_a_mark() {
        assert_eq!(announcement(13 * 3600), "At the tone, the time will be exactly 13 hundred hours.");
        assert_eq!(announcement(86_400), "At the tone, the time will be exactly midnight.");
        assert_eq!(announcement(9 * 3600 + 60), "At the tone, the time will be exactly 9 hours and 1 minute.");
    }

    /// With libespeak-ng here, the sentence is heard, at the level, and it ends before the pips.
    #[test]
    fn the_person_speaks_before_the_pips() {
        let Ok(voice) = Voice::open() else { return };
        let samples = voice.say(&announcement(23 * 3600 + 59 * 60));
        let seconds = samples.len() as f64 / f64::from(SAMPLE_RATE);
        assert!(seconds > 2.0 && seconds < 40.0 - SPEAK_SECOND, "{seconds}");
        assert!(samples.iter().fold(0f32, |loudest, sample| loudest.max(sample.abs())) <= LEVEL + 0.001);
    }
}
