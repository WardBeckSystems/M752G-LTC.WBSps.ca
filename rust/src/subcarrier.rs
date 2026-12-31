// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! SC ÷1000: the NTSC (National Television System Committee) colour subcarrier divided by 1000, a continuous sine at
//! 3579.545454… hertz, as the mono 48 kilohertz MXL (Media eXchange Layer) flow `wbs-ltc-subcarrier`, its transmitter on demand.
//!
//! Why: the McCurdy CLK-1 master clock takes the NTSC colour subcarrier (3.579545 megahertz) as its reference input. The user
//! asked for it here (user, 2026-12-19: "should be added to the LTC, but /1000 giving 3.579545 Kilohertz", "and this
//! should be outputted so it can be multiplied"): another module takes this flow and multiplies it by 1000 to get the
//! subcarrier back.
//!
//! The subcarrier is exactly 315/88 megahertz, so the tone is exactly 315000/88 hertz. At 48 kilohertz that is 105/1408 of a cycle a
//! sample. The phase of each sample is worked out in whole numbers from its TAI (International Atomic Time) sample
//! number (`phase_cycles`): it never drifts, it is continuous from one buffer to the next, and it is the same after a
//! restart (the tone is locked to the MXL clock, as the timecode is).
//!
//! ON (the default) and the LEVEL (−18 dBFS (decibels relative to full scale) by default) are kept in
//! subcarrier.json.
//!
//! ```text
//! GET  /api/ltc → "subcarrier": {flow_id, label, on, level_dbfs, frequency_hz, levels: [dBFS]}
//! POST /api/ltc   {"subcarrier": {"on": true, "level_dbfs": -18}}
//! ```

use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::lock;

use crate::{now_sample, SAMPLE_RATE, SAMPLES_PER_SECOND};

/// The flow id and its label. Why: the router, the pickers and the transmitter find it by them.
pub const FLOW: &str = "wbs-ltc-subcarrier";
const LABEL: &str = "SC ÷1000";

/// The NTSC colour subcarrier is 315/88 megahertz; divided by 1000 it is 315000/88 hertz. Why: kept as a fraction, the phase is
/// worked out exactly (`phase_cycles`), with no rounding that could add up over hours.
const FREQUENCY_NUMERATOR_HERTZ: u128 = 315_000;
const FREQUENCY_DENOMINATOR: u128 = 88;
/// The frequency of the tone in hertz, as a decimal (3579.545454…). Why: the status and the signal path show it.
pub const FREQUENCY_HERTZ: f64 = FREQUENCY_NUMERATOR_HERTZ as f64 / FREQUENCY_DENOMINATOR as f64;

/// The level by default, in dBFS. Why: the house line-up level (−18 dBFS), as the task asked.
pub const DEFAULT_LEVEL_DBFS: f64 = -18.0;
/// The levels the face offers, in dBFS. Why: the LEVEL pick on the face is a list, as the OFFSET pick is.
pub const LEVELS_DBFS: [f64; 8] = [-40.0, -30.0, -24.0, -20.0, -18.0, -12.0, -6.0, 0.0];
/// The lowest and highest level that `post` accepts, in dBFS. Why: the parameter registry and the API (Application Programming Interface) take any level
/// in this range, not only the list.
pub const LEVEL_RANGE_DBFS: (f64, f64) = (-80.0, 0.0);

/// ON and the LEVEL. Why: the face sets them, the writer reads them.
#[derive(Clone, Copy)]
struct State {
    on: bool,
    level_dbfs: f64,
}

/// Gives the state. The first call reads subcarrier.json (on, −18 dBFS, by default).
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        let saved: Value = std::fs::read_to_string(save_path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null);
        Mutex::new(State {
            on: saved["on"].as_bool().unwrap_or(true),
            level_dbfs: saved["level_dbfs"].as_f64().filter(|level| in_range(*level)).unwrap_or(DEFAULT_LEVEL_DBFS),
        })
    })
}

/// Gives subcarrier.json beside the log. Why: ON and the LEVEL come back after a restart.
fn save_path() -> std::path::PathBuf {
    wbs_log::log_path().with_file_name("subcarrier.json")
}

/// Tells if a level is in LEVEL_RANGE_DBFS. Why: a bad saved file or a bad POST must not make the tone clip.
fn in_range(level_dbfs: f64) -> bool {
    level_dbfs.is_finite() && level_dbfs >= LEVEL_RANGE_DBFS.0 && level_dbfs <= LEVEL_RANGE_DBFS.1
}

/// Gives the phase of TAI sample `sample_number`, in cycles (0 ≤ phase < 1), at `sample_rate` hertz.
///
/// Why: the phase comes from the sample number itself, in whole numbers (sample_number × 315000 modulo 88 × sample_rate),
/// not from adding a step each sample. So it never drifts, and the next buffer goes on exactly where the last one
/// stopped. u128: sample numbers of the TAI clock times 315000 are past the range of u64.
pub fn phase_cycles(sample_number: u64, sample_rate: u32) -> f64 {
    let cycle_length = FREQUENCY_DENOMINATOR * u128::from(sample_rate);
    let remainder = (u128::from(sample_number) * FREQUENCY_NUMERATOR_HERTZ) % cycle_length;
    remainder as f64 / cycle_length as f64
}

/// Writes the tone into `output`, its first sample being TAI sample `first_sample`, at `amplitude` (1.0 = full scale).
/// Why: the writer and the tests make the tone the same way.
pub fn fill(first_sample: u64, sample_rate: u32, amplitude: f64, output: &mut [f32]) {
    for (offset, sample) in output.iter_mut().enumerate() {
        let phase = phase_cycles(first_sample + offset as u64, sample_rate);
        *sample = (amplitude * (std::f64::consts::TAU * phase).sin()) as f32;
    }
}

/// Gives the amplitude of a level in dBFS (−18 dBFS → 0.126). Why: the face and the API speak in dBFS, the tone in
/// amplitude.
fn amplitude_of(level_dbfs: f64) -> f64 {
    10f64.powf(level_dbfs / 20.0)
}

/// Starts the writer. Why: lib.rs `start` calls it.
pub fn start() {
    let _ = state();
    std::thread::Builder::new().name("ltc-subcarrier".into()).spawn(run).ok();
}

/// Writes the tone while ON, sample by sample on the TAI clock. Why: as nrc.rs does, so the tone is on the same clock
/// as every other flow.
fn run() {
    let mut flow: Option<Arc<MxlFlow>> = None;
    let mut cursor = now_sample();
    let mut block = vec![0f32; (SAMPLES_PER_SECOND / 10) as usize];
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let current = *lock(state());
        if current.on != flow.is_some() {
            let transmitter = |enabled: bool| {
                let mut body = Map::new();
                body.insert("flow_id".into(), json!(FLOW));
                body.insert("enabled".into(), json!(enabled));
                if let Err(error) = wbs_plugin::services::aes67().control(&body) {
                    wbs_log::warn("ltc", &format!("{FLOW}: transmitter {}: {error}", if enabled { "on" } else { "off" }));
                }
            };
            if current.on {
                let media_engine = engine();
                let made = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), FLOW, LABEL, SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                made.ensure_open();
                wbs_mxl::register_flow(made.clone());
                flow = Some(made);
                transmitter(true);
                wbs_log::information("ltc", &format!("{LABEL} on ({FLOW}, {FREQUENCY_HERTZ:.6} Hz)"));
            } else if let Some(made) = flow.take() {
                transmitter(false);
                wbs_mxl::unregister_flow(FLOW);
                made.close();
                wbs_log::information("ltc", &format!("{LABEL} off"));
            }
            cursor = now_sample();
        }
        let now = now_sample();
        let Some(made) = flow.as_ref() else { cursor = now; continue };
        if now <= cursor {
            continue;
        }
        // After a stall of more than a second, go to now: the phase stays right, as it comes from the sample number.
        if now - cursor > SAMPLES_PER_SECOND {
            cursor = now - SAMPLES_PER_SECOND / 100;
        }
        let count = ((now - cursor) as usize).min(block.len());
        fill(cursor, SAMPLE_RATE, amplitude_of(current.level_dbfs), &mut block[..count]);
        wbs_mxl::write_planar_at(made, cursor, &[block[..count].iter().map(|sample| f64::from(*sample)).collect()]);
        cursor += count as u64;
    }
}

/// GET /api/ltc "subcarrier": ON, the LEVEL, the frequency and the list of levels.
pub fn status() -> Value {
    let current = *lock(state());
    json!({
        "flow_id": FLOW, "label": LABEL, "on": current.on, "level_dbfs": current.level_dbfs,
        "frequency_hz": FREQUENCY_HERTZ, "levels": LEVELS_DBFS,
    })
}

/// POST /api/ltc {"subcarrier": {on, level_dbfs}}.
pub fn post(change: &Map<String, Value>) -> Result<(), String> {
    let mut current = lock(state());
    if let Some(value) = change.get("on") {
        current.on = value.as_bool().ok_or("subcarrier.on: true | false")?;
    }
    if let Some(value) = change.get("level_dbfs") {
        let level = value.as_f64().filter(|level| in_range(*level)).ok_or(format!("subcarrier.level_dbfs: {} … {} dBFS", LEVEL_RANGE_DBFS.0, LEVEL_RANGE_DBFS.1))?;
        current.level_dbfs = level;
    }
    let _ = std::fs::write(save_path(), json!({"on": current.on, "level_dbfs": current.level_dbfs}).to_string());
    Ok(())
}

/// Gives the signal path of the flow (wbs_plugin::path): made here, from nothing but the MXL clock.
/// Why: the SDP (Session Description Protocol) contract (host/tests/sdp_paths.rs) — each flow says how it is made.
pub fn hop() -> wbs_plugin::path::Hop {
    let current = *lock(state());
    let level = current.level_dbfs;
    let hop = wbs_plugin::path::Hop::new()
        .origin("generator: M752G SC ÷1000")
        .step(format!("Generated: NTSC colour subcarrier 3.579545 MHz ÷ 1000 = 3.579545 kHz sine ({FREQUENCY_HERTZ:.6} Hz, phase locked to the MXL clock (PTP / TAI)), mono 48 kHz, at {level} dBFS"));
    if current.on { hop } else { hop.idle() }
}

/// Gives the generator as a device (GET /api/plugins).
pub fn device() -> wbs_plugin::Device {
    let current = *lock(state());
    wbs_plugin::Device {
        id: "ltc-subcarrier".into(),
        label: format!("M752G {LABEL}"),
        kind: "reference-tone".into(),
        on: current.on,
        writes: current.on.then(|| FLOW.to_string()).into_iter().collect(),
        endpoints: vec!["/api/ltc#subcarrier".into()],
        extra: json!({"level_dbfs": current.level_dbfs, "frequency_hz": FREQUENCY_HERTZ}),
        ..Default::default()
    }
}

/// Tests of the tone: its frequency and its phase from buffer to buffer.
#[cfg(test)]
mod tests {
    use super::*;

    /// Gives the times (in seconds) of the rising zero crossings of `samples`, each found between two samples by a
    /// straight line. Why: counting whole crossings only gives the frequency to 0.1 hertz in 10 seconds; the times between them
    /// give it to far better than 0.001 hertz.
    fn rising_crossings(samples: &[f32], sample_rate: u32) -> Vec<f64> {
        let mut times = Vec::new();
        for index in 1..samples.len() {
            let (before, after) = (f64::from(samples[index - 1]), f64::from(samples[index]));
            if before < 0.0 && after >= 0.0 {
                let fraction = before / (before - after);
                times.push((index as f64 - 1.0 + fraction) / f64::from(sample_rate));
            }
        }
        times
    }

    /// Makes 10 seconds of the tone at 48 kilohertz in buffers of uneven sizes, from a large TAI sample number (as the clock gives
    /// today), as the writer does.
    fn ten_seconds_in_buffers(first_sample: u64) -> Vec<f32> {
        let total = SAMPLE_RATE as usize * 10;
        let mut samples = vec![0f32; total];
        let sizes = [1usize, 37, 240, 480, 4800, 7, 1023];
        let (mut written, mut turn) = (0usize, 0usize);
        while written < total {
            let size = sizes[turn % sizes.len()].min(total - written);
            fill(first_sample + written as u64, SAMPLE_RATE, amplitude_of(DEFAULT_LEVEL_DBFS), &mut samples[written..written + size]);
            written += size;
            turn += 1;
        }
        samples
    }

    /// The tone is 3579.545 hertz within 0.001 hertz over 10 seconds at 48 kilohertz (user, 2026-12-19: "/1000 giving 3.579545 Kilohertz").
    #[test]
    fn the_tone_is_the_subcarrier_divided_by_one_thousand() {
        assert!((FREQUENCY_HERTZ - 3_579_545.454_545 / 1000.0).abs() < 1e-6, "{FREQUENCY_HERTZ}");
        // About 2026-12-19 on the TAI clock, in samples: the phase arithmetic must hold at today's numbers.
        let first_sample = 1_798_000_000u64 * SAMPLES_PER_SECOND;
        let samples = ten_seconds_in_buffers(first_sample);
        let crossings = rising_crossings(&samples, SAMPLE_RATE);
        let span = crossings.last().unwrap() - crossings.first().unwrap();
        let measured = (crossings.len() - 1) as f64 / span;
        assert!((measured - 3579.545).abs() < 0.001, "measured {measured} Hz");
        assert!((measured - FREQUENCY_HERTZ).abs() < 0.0001, "measured {measured} Hz, wanted {FREQUENCY_HERTZ} Hz");
        // 35795 or 35796 whole cycles in 10 seconds.
        assert!((35_794..=35_796).contains(&crossings.len()), "{} crossings", crossings.len());
    }

    /// The phase is continuous across buffers: buffers of any size give the very same samples as one long buffer, and no
    /// step between two samples is bigger than the sine's steepest step.
    #[test]
    fn the_phase_is_continuous_across_buffers() {
        let first_sample = 1_798_000_000u64 * SAMPLES_PER_SECOND + 12_345;
        let in_buffers = ten_seconds_in_buffers(first_sample);
        let mut in_one = vec![0f32; in_buffers.len()];
        fill(first_sample, SAMPLE_RATE, amplitude_of(DEFAULT_LEVEL_DBFS), &mut in_one);
        assert_eq!(in_buffers, in_one);
        let amplitude = amplitude_of(DEFAULT_LEVEL_DBFS);
        let steepest = amplitude * std::f64::consts::TAU * FREQUENCY_HERTZ / f64::from(SAMPLE_RATE) * 1.0001;
        for pair in in_buffers.windows(2) {
            assert!(f64::from((pair[1] - pair[0]).abs()) <= steepest, "a jump of {} (steepest {steepest})", pair[1] - pair[0]);
        }
        // One cycle each 1408 / 105 samples: after 1408 samples the phase is back where it was, exactly.
        assert_eq!(phase_cycles(first_sample, SAMPLE_RATE), phase_cycles(first_sample + 1408, SAMPLE_RATE));
        // The level: −18 dBFS peaks at 0.1259.
        let peak = in_buffers.iter().fold(0f32, |most, sample| most.max(sample.abs()));
        assert!((f64::from(peak) - amplitude).abs() < 1e-3, "peak {peak}");
    }

    /// The level and ON from the API, and a level out of range refused.
    #[test]
    fn the_level_and_on_from_the_api() {
        let mut change = Map::new();
        change.insert("level_dbfs".into(), json!(5.0));
        assert!(post(&change).is_err());
        change.insert("level_dbfs".into(), json!("loud"));
        assert!(post(&change).is_err());
    }
}
