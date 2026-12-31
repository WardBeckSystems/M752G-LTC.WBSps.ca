// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M752S: the NRC (National Research Council Canada time service) time signal as an MXL (Media eXchange Layer) flow
//! (`wbs-ltc-nrc`, mono 48 kilohertz), its transmitter on demand.
//!
//! Why: the user asked for it (user, 2026-12-17: "in the timing module, I would like a NRC tone generator … at the top
//! of the hour or at the next top of the minute a tone would beep 20..10 then ten seconds of silence then a TONE on the
//! hour. This should be on by default for the hour", "this can be wasm", "then there can be an MXL flow of it").
//!
//! The signal is wbs_generators::nrc (the same code the browser runs as WebAssembly for its speakers). Each sample is
//! written at its own TAI (International Atomic Time) sample, from the time of day of this computer (its zone), so the tone starts on the mark.
//! ON (the default) and HOUR / MINUTE are kept in nrc.json.
//!
//! ```text
//! GET  /api/ltc → "nrc": {flow_id, label, on, minute, part, to_mark_s}
//! POST /api/ltc   {"nrc": {"on": true, "minute": false}}
//! ```

use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use wbs_generators::nrc::{fill, part, to_mark, Part};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::lock;

use crate::{clocks, now_sample, SAMPLE_RATE, SAMPLES_PER_SECOND};
use wbs_mxl::TAI_OFFSET_SECONDS;

/// The flow id and its label. Why: the router, the pickers and the transmitter find it by them.
pub const FLOW: &str = "wbs-ltc-nrc";
const LABEL: &str = "NRC TIME SIGNAL";

/// ON and HOUR / MINUTE. Why: the face sets them, the writer reads them.
#[derive(Clone, Copy)]
struct Settings { on: bool, minute: bool }

/// Gives the state. The first call reads nrc.json (on, each hour, by default).
fn settings() -> &'static Mutex<Settings> {
    static SETTINGS: OnceLock<Mutex<Settings>> = OnceLock::new();
    SETTINGS.get_or_init(|| {
        let saved: Value = std::fs::read_to_string(path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null);
        Mutex::new(Settings { on: saved["on"].as_bool().unwrap_or(true), minute: saved["minute"].as_bool().unwrap_or(false) })
    })
}

/// Gives nrc.json beside the log.
fn path() -> std::path::PathBuf {
    wbs_log::log_path().with_file_name("nrc.json")
}

/// Gives TAI sample `k` as seconds of the local day of this computer. Why: the mark is the local top of the hour.
pub(crate) fn local_seconds(tai_sample: u64) -> f64 {
    let utc = tai_sample as f64 / SAMPLES_PER_SECOND as f64 - TAI_OFFSET_SECONDS;
    (utc + clocks().local.load(Ordering::Relaxed) as f64).rem_euclid(86_400.0)
}

/// Gives ON and HOUR / MINUTE. Why: the person (nrc_voice.rs) follows the tones.
pub(crate) fn on_and_minute() -> (bool, bool) {
    let settings_now = *lock(settings());
    (settings_now.on, settings_now.minute)
}

/// Turns the transmitter of a flow on or off.
pub(crate) fn transmitter(flow_identifier: &str, enabled: bool) {
    let mut body = Map::new();
    body.insert("flow_id".into(), json!(flow_identifier));
    body.insert("enabled".into(), json!(enabled));
    if let Err(control_error) = wbs_plugin::services::aes67().control(&body) {
        wbs_log::warn("ltc", &format!("{flow_identifier}: transmitter {}: {control_error}", if enabled { "on" } else { "off" }));
    }
}

/// Starts the writer. Why: lib.rs `start` calls it.
pub fn start() {
    let _ = settings();
    std::thread::Builder::new().name("ltc-nrc".into()).spawn(run).ok();
}

/// Writes the signal while ON, sample by sample on the TAI clock.
fn run() {
    let mut flow: Option<Arc<MxlFlow>> = None;
    let mut cursor = now_sample();
    let mut block = vec![0f32; (SAMPLES_PER_SECOND / 10) as usize];
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let settings_now = *lock(settings());
        if settings_now.on != flow.is_some() {
            if settings_now.on {
                let media_engine = engine();
                let made = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), FLOW, LABEL, SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                made.ensure_open();
                wbs_mxl::register_flow(made.clone());
                flow = Some(made);
                transmitter(FLOW, true);
                wbs_log::information("ltc", &format!("{LABEL} on ({FLOW})"));
            } else if let Some(closing) = flow.take() {
                transmitter(FLOW, false);
                wbs_mxl::unregister_flow(FLOW);
                closing.close();
                wbs_log::information("ltc", &format!("{LABEL} off"));
            }
            cursor = now_sample();
        }
        let now = now_sample();
        let Some(flow_handle) = flow.as_ref() else { cursor = now; continue };
        if now <= cursor { continue; }
        if now - cursor > SAMPLES_PER_SECOND { cursor = now - SAMPLES_PER_SECOND / 100; }
        let sample_count = ((now - cursor) as usize).min(block.len());
        fill(local_seconds(cursor), SAMPLE_RATE, settings_now.minute, &mut block[..sample_count]);
        wbs_mxl::write_planar_at(flow_handle, cursor, &[block[..sample_count].iter().map(|sample| f64::from(*sample)).collect()]);
        cursor += sample_count as u64;
    }
}

/// GET /api/ltc "nrc": ON, HOUR / MINUTE, where the signal is and the seconds to the mark.
pub fn status() -> Value {
    let settings_now = *lock(settings());
    let seconds_of_day = local_seconds(now_sample());
    let part_word = match part(seconds_of_day, settings_now.minute) { Part::Idle => "idle", Part::Pip => "pip", Part::Gap => "gap", Part::Silence => "silence", Part::Dash => "dash" };
    json!({"flow_id": FLOW, "label": LABEL, "on": settings_now.on, "minute": settings_now.minute, "part": part_word, "to_mark_s": (to_mark(seconds_of_day, settings_now.minute) * 10.0).round() / 10.0})
}

/// POST /api/ltc {"nrc": {on, minute}}.
pub fn post(change: &Map<String, Value>) -> Result<(), String> {
    let mut settings_lock = lock(settings());
    if let Some(value) = change.get("on") { settings_lock.on = value.as_bool().ok_or("nrc.on: true | false")?; }
    if let Some(value) = change.get("minute") { settings_lock.minute = value.as_bool().ok_or("nrc.minute: true (each minute) | false (each hour)")?; }
    let _ = std::fs::write(path(), json!({"on": settings_lock.on, "minute": settings_lock.minute}).to_string());
    Ok(())
}

/// Gives the generator as a device (GET /api/plugins).
pub fn device() -> wbs_plugin::Device {
    let settings_now = *lock(settings());
    wbs_plugin::Device {
        id: "ltc-nrc".into(),
        label: format!("M752S {LABEL}"),
        kind: "time-signal".into(),
        on: settings_now.on,
        writes: settings_now.on.then(|| FLOW.to_string()).into_iter().collect(),
        endpoints: vec!["/api/ltc#nrc".into()],
        extra: json!({"minute": settings_now.minute}),
        ..Default::default()
    }
}
