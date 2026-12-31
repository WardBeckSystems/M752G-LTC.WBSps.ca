// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The SKOTEL TCG-80 as a real generator: its counter, set on the thumbwheels of the XTM, written as LTC (Linear Timecode) into a
//! mono 48 kilohertz MXL (Media eXchange Layer) flow `wbs-ltc-skotel` while its POWER is on. Thus M752R can read it.
//!
//! Why: the user asked for it (user, 2026-12-09: "the SKOTEL TCG80 should be in the LTC list here for the receiver to
//! test it"). Why a separate file: the TCG-80 is one job, apart from the 22 generators (lib.rs, writer.rs). lib.rs
//! calls `start`, `status`, `device` and `post`. The XTM (Ward-Beck XTM console) shows its thumbwheels.
//!
//!   mode    line (30 frames per second) | drop (29.97 drop frame) | color (29.97 drop frame, colour frame)
//!   run     Counts on from `from_s` (seconds after midnight, as the face showed it at the POST). When held, the one
//!           frame repeats.
//!   power   Off: no flow.
//!   show    The TIME / DATE / ST309 switch (user, 2026-12-10: "alternate time / date / ST309 instead of time").
//!           time: the user bits are empty. date or st309: the date of today and the time zone in the user bits, as
//!           SMPTE (Society of Motion Picture and Television Engineers) ST 309 (year, month, day; binary group flag 2
//!           set). The date is the date of this computer at `zone_min` (minutes east of UTC (Coordinated Universal
//!           Time)).
//!
//! Two of them (user, 2026-12-18: the photo of two TCG-80 N in one stack, "a second generator"): unit 1 keeps its flow
//! `wbs-ltc-skotel`, unit 2 writes `wbs-ltc-skotel-2`. Each has its own state, thread and flow.
//!
//! POST /api/ltc `{"skotel": {"power": true, "run": true, "mode": "line", "from_s": 3600.0, "show": "date", "zone_min": -300}}`
//!      (unit 2: "skotel2")
//! GET  /api/ltc → "skotel" / "skotel2": `{flow_id, label, active, run, mode, show, user, tc}`

use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wbs_generators::ltc::{Ltc, Rate, UserBits, DAY_SECONDS, RATES};
use wbs_mxl::{engine, MxlFlow};

use crate::{SAMPLE_RATE, SAMPLES_PER_SECOND};

/// The number of TCG-80s. Why: two in the rack, as in the user's photo.
pub const UNITS: usize = 2;
/// The flow id of each TCG-80. Why: M752R lists them, and the devices show them. Unit 1 keeps the id it always had.
pub const FLOWS: [&str; UNITS] = ["wbs-ltc-skotel", "wbs-ltc-skotel-2"];
/// The label of each TCG-80 flow. Why: the router and M752R show it.
pub const LABELS: [&str; UNITS] = ["M752G SKOTEL", "M752G SKOTEL 2"];
/// The device id of each TCG-80. Why: GET /api/plugins lists them.
const IDS: [&str; UNITS] = ["ltc-skotel", "ltc-skotel-2"];

/// The state of the TCG-80. Why: the API (Application Programming Interface) writes it and the writer thread reads a copy.
#[derive(Clone)]
struct UnitState { power: bool, run: bool, mode: String, show: String, zone_minutes: i32, /** The counter, in samples of the day, at TAI (International Atomic Time) sample `at`. */ from: u64, at: u64 }

/// Gives the state of TCG-80 `unit` (off, LINE, TIME at the start). Why: one state for the API and the thread.
fn unit_state(unit: usize) -> &'static Mutex<UnitState> {
    static STATES: std::sync::OnceLock<[Mutex<UnitState>; UNITS]> = std::sync::OnceLock::new();
    &STATES.get_or_init(|| std::array::from_fn(|_| Mutex::new(UnitState { power: false, run: false, mode: "line".into(), show: "time".into(), zone_minutes: 0, from: 0, at: 0 })))[unit.min(UNITS - 1)]
}

/// Gives the index in RATES of a mode: LINE = 30, DROP and COLOR = 29.97 drop frame. Why: the encoder needs the rate.
fn rate_index_of(mode: &str) -> usize {
    let key = if mode == "line" { "30" } else { "29df" };
    RATES.iter().position(|rate| rate.key == key).unwrap_or(0)
}

/// Gives the user bits that the switch puts in the code: none at TIME, the ST 309 date and zone at DATE / ST309.
/// Why: the user asked for the date in the user bits (2026-12-10).
fn user_bits(state: &UnitState) -> UserBits {
    if state.show == "time" { return UserBits::NONE; }
    let utc = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|since_epoch| since_epoch.as_secs() as i64).unwrap_or(0);
    let (year, month, day) = civil((utc + state.zone_minutes as i64 * 60).div_euclid(86_400));
    UserBits::st309(year, month, day, state.zone_minutes)
}

/// Changes days after 1970-01-01 into (year, month, day), proleptic Gregorian (civil_from_days of Howard Hinnant).
/// Why: the ST 309 user bits need the date, and the crate has no date library.
fn civil(days: i64) -> (u32, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
    ((year_of_era + era * 400 + (month <= 2) as i64) as u32, month as u32, day as u32)
}

/// Gives the sample of the day of the counter at TAI sample `tai_sample`. When it runs: from + (`tai_sample` − at). When held: the held
/// frame again and again. Why: the writer and the status both need it.
fn day_at(state: &UnitState, tai_sample: u64, rate: Rate) -> u64 {
    let day = DAY_SECONDS * SAMPLES_PER_SECOND;
    let elapsed = tai_sample.saturating_sub(state.at);
    if state.run {
        return (state.from + elapsed) % day;
    }
    // The held frame starts at its first whole sample: at 29.97 a frame is 1601.6 samples, so frames do not start at
    // multiples of a whole number of samples.
    let samples_of_frames = SAMPLES_PER_SECOND * rate.denominator;
    let frame = state.from * rate.numerator / samples_of_frames;
    (frame * samples_of_frames).div_ceil(rate.numerator) + elapsed % frame_length_of(rate)
}

/// Gives the whole samples of one frame at `rate`. Why: the held frame and the chunks of the writer repeat on it.
fn frame_length_of(rate: Rate) -> u64 {
    (SAMPLES_PER_SECOND * rate.denominator / rate.numerator).max(1)
}

/// Gives the sample of the day of `seconds` after midnight: the first whole sample at or after it (less a small part for
/// floating point). Why: the face sends the start of a frame; the sample before it is in the frame before.
fn sample_of(seconds: f64) -> u64 {
    (seconds.rem_euclid(DAY_SECONDS as f64) * SAMPLES_PER_SECOND as f64 - 1e-3).ceil().max(0.0) as u64 % (DAY_SECONDS * SAMPLES_PER_SECOND)
}

/// Changes POWER, RUN, the mode, the switch, the zone or the start time of the TCG-80.
///
/// Why: POST /api/ltc {"skotel": …} comes here (lib.rs `post`).
pub fn post(unit: usize, request: &Map<String, Value>) -> Result<(), String> {
    let mut state = unit_state(unit).lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(value) = request.get("power") { state.power = value.as_bool().ok_or("power: true | false")?; }
    if let Some(value) = request.get("run") { state.run = value.as_bool().ok_or("run: true | false")?; }
    if let Some(value) = request.get("mode") {
        let word = value.as_str().ok_or("mode: line | drop | color")?;
        if !["line", "drop", "color"].contains(&word) { return Err(format!("mode: {word} is not line | drop | color")); }
        state.mode = word.into();
    }
    if let Some(value) = request.get("show") {
        let word = value.as_str().ok_or("show: time | date | st309")?;
        if !["time", "date", "st309"].contains(&word) { return Err(format!("show: {word} is not time | date | st309")); }
        state.show = word.into();
    }
    if let Some(value) = request.get("zone_min") {
        let zone_minutes = value.as_i64().ok_or("zone_min: minutes east of UTC")?;
        if !(-14 * 60..=14 * 60).contains(&zone_minutes) { return Err(format!("zone_min: {zone_minutes} is past ±14 h")); }
        state.zone_minutes = zone_minutes as i32;
    }
    if let Some(value) = request.get("from_s") {
        let seconds = value.as_f64().ok_or("from_s: seconds after midnight")?;
        state.from = sample_of(seconds);
        state.at = crate::now_sample();
    }
    Ok(())
}

/// Gives the state of the TCG-80 for GET /api/ltc ("skotel"). Why: the TCG-80 face shows it.
pub fn status(unit: usize) -> Value {
    let state = unit_state(unit).lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
    let rate = RATES[rate_index_of(&state.mode)];
    let tc = Ltc::new(rate, SAMPLE_RATE).label_at(day_at(&state, crate::now_sample(), rate)).to_string();
    json!({"flow_id": FLOWS[unit], "label": LABELS[unit], "active": state.power, "run": state.run, "mode": state.mode, "show": state.show, "user": user_bits(&state).hexadecimal(), "tc": tc})
}

/// Gives the TCG-80 as a device (GET /api/plugins). Why: the devices list shows it.
pub fn device(unit: usize) -> wbs_plugin::Device {
    let state = unit_state(unit).lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
    wbs_plugin::Device {
        id: IDS[unit].into(),
        label: LABELS[unit].into(),
        kind: "timecode-generator".into(),
        on: state.power,
        writes: vec![FLOWS[unit].into()],
        endpoints: vec![if unit == 0 { "/api/ltc#skotel".into() } else { format!("/api/ltc#skotel{}", unit + 1) }],
        extra: json!({"run": state.run, "mode": state.mode, "show": state.show}),
        ..Default::default()
    }
}

/// Starts the writer thread of each TCG-80. Why: lib.rs `start` calls it.
pub fn start() {
    for unit in 0..UNITS { std::thread::Builder::new().name(IDS[unit].into()).spawn(move || run(unit)).ok(); }
}

/// Runs the writer of the TCG-80: while POWER is on, it writes the counter as LTC into the flow.
///
/// Why: M752R must read the TCG-80 as a real generator.
fn run(unit: usize) {
    let (flow_id, label) = (FLOWS[unit], LABELS[unit]);
    let mut flow: Option<Arc<MxlFlow>> = None;
    let mut encoders: Vec<Ltc> = RATES.iter().map(|rate| Ltc::new(*rate, SAMPLE_RATE)).collect();
    let mut cursor = crate::now_sample();
    let mut block = vec![0.0f64; (SAMPLES_PER_SECOND / 10) as usize];
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let state = unit_state(unit).lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
        if state.power != flow.is_some() {
            if state.power {
                let media_engine = engine();
                let made = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), flow_id, label, SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                made.ensure_open();
                wbs_mxl::register_flow(made.clone());
                flow = Some(made);
                wbs_log::information("ltc", &format!("{label} on ({flow_id})"));
            } else if let Some(closing) = flow.take() {
                wbs_mxl::unregister_flow(flow_id);
                closing.close();
                wbs_log::information("ltc", &format!("{label} off"));
            }
            cursor = crate::now_sample();
        }
        let now = crate::now_sample();
        let Some(flow_handle) = flow.as_ref() else { cursor = now; continue };
        if now <= cursor { continue; }
        if now - cursor > SAMPLES_PER_SECOND { cursor = now - SAMPLES_PER_SECOND / 100; }
        let rate_index = rate_index_of(&state.mode);
        let rate = RATES[rate_index];
        let frame_length = frame_length_of(rate);
        encoders[rate_index].set_user(user_bits(&state));
        let mut sample = cursor;
        while sample < now {
            let sample_count = ((now - sample).min(SAMPLES_PER_SECOND / 10)) as usize;
            // Held: at most one frame at a time, so that each chunk starts again on the held frame.
            let sample_count = if state.run { sample_count } else { sample_count.min((frame_length - (sample.saturating_sub(state.at)) % frame_length) as usize).max(1) };
            let out = &mut block[..sample_count];
            encoders[rate_index].fill(day_at(&state, sample, rate), out);
            wbs_mxl::write_planar_at(flow_handle, sample, &[out.to_vec()]);
            sample += sample_count as u64;
        }
        cursor = now;
    }
}

/// Tests of the counter and the dates.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_and_holds() {
        let running = UnitState { power: true, run: true, mode: "line".into(), show: "time".into(), zone_minutes: 0, from: 3600 * SAMPLES_PER_SECOND, at: 1000 };
        assert_eq!(day_at(&running, 1000 + SAMPLES_PER_SECOND, RATES[3]), 3601 * SAMPLES_PER_SECOND, "a second on");
        let held = UnitState { run: false, ..running };
        assert_eq!(day_at(&held, 1000 + SAMPLES_PER_SECOND, RATES[3]), 3600 * SAMPLES_PER_SECOND, "held: the same frame (a whole number of frames later)");
        assert_eq!(day_at(&held, 1000 + SAMPLES_PER_SECOND + 5, RATES[3]), 3600 * SAMPLES_PER_SECOND + 5);
    }
    /// At 29.97 the face holds a frame at its start in seconds: the flow repeats that one frame, and names it.
    #[test]
    fn holds_one_frame_at_drop_frame() {
        let rate = RATES[rate_index_of("drop")];
        for frame in [1u64, 1_800, 99_999, 100_000, 107_892, 2_589_407] {
            let from = sample_of(frame as f64 * 1001.0 / 30000.0);
            let held = UnitState { power: true, run: false, mode: "drop".into(), show: "time".into(), zone_minutes: 0, from, at: 0 };
            let want = wbs_generators::ltc::label(&rate, frame);
            let generator = Ltc::new(rate, SAMPLE_RATE);
            for sample in 0..3 * SAMPLES_PER_SECOND / 10 {
                assert_eq!(generator.label_at(day_at(&held, sample, rate)), want, "frame {frame}, sample {sample}");
            }
        }
    }
    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_432), (2025, 12, 10));
        assert_eq!(civil(20_797), (2026, 12, 10));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
