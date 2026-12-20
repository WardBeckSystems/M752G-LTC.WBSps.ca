// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M752S: the NRC time signal as an MXL flow (`wbs-ltc-nrc`, mono 48 kHz), its transmitter on demand.
//!
//! Why: the user asked for it (user, 2026-12-17: "in the timing module, I would like a NRC tone generator … at the top
//! of the hour or at the next top of the minute a tone would beep 20..10 then ten seconds of silence then a TONE on the
//! hour. This should be on by default for the hour", "this can be wasm", "then there can be an MXL flow of it").
//!
//! The signal is wbs_generators::nrc (the same code the browser runs as WebAssembly for its speakers). Each sample is
//! written at its own TAI sample, from the time of day of this computer (its zone), so the tone starts on the mark.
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
use wbs_mxl::TAI_OFFSET_SEC;

/// The flow id and its label. Why: the router, the pickers and the transmitter find it by them.
pub const FLOW: &str = "wbs-ltc-nrc";
const LABEL: &str = "NRC TIME SIGNAL";

/// ON and HOUR / MINUTE. Why: the face sets them, the writer reads them.
#[derive(Clone, Copy)]
struct St { on: bool, minute: bool }

/// Gives the state. The first call reads nrc.json (on, each hour, by default).
fn st() -> &'static Mutex<St> {
    static S: OnceLock<Mutex<St>> = OnceLock::new();
    S.get_or_init(|| {
        let v: Value = std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        Mutex::new(St { on: v["on"].as_bool().unwrap_or(true), minute: v["minute"].as_bool().unwrap_or(false) })
    })
}

/// Gives nrc.json beside the log.
fn path() -> std::path::PathBuf {
    wbs_log::log_path().with_file_name("nrc.json")
}

/// Gives TAI sample `k` as seconds of the local day of this computer. Why: the mark is the local top of the hour.
fn local_secs(k: u64) -> f64 {
    let utc = k as f64 / SAMPLES_PER_SECOND as f64 - TAI_OFFSET_SEC;
    (utc + clocks().local.load(Ordering::Relaxed) as f64).rem_euclid(86_400.0)
}

/// Starts the writer. Why: lib.rs `start` calls it.
pub fn start() {
    let _ = st();
    std::thread::Builder::new().name("ltc-nrc".into()).spawn(run).ok();
}

/// Writes the signal while ON, sample by sample on the TAI clock.
fn run() {
    let mut flow: Option<Arc<MxlFlow>> = None;
    let mut cursor = now_sample();
    let mut buf = vec![0f32; (SAMPLES_PER_SECOND / 10) as usize];
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let s = *lock(st());
        if s.on != flow.is_some() {
            let tx = |enabled: bool| {
                let mut b = Map::new();
                b.insert("flow_id".into(), json!(FLOW));
                b.insert("enabled".into(), json!(enabled));
                if let Err(e) = wbs_plugin::services::aes67().control(&b) {
                    wbs_log::warn("ltc", &format!("{FLOW}: transmitter {}: {e}", if enabled { "on" } else { "off" }));
                }
            };
            if s.on {
                let e = engine();
                let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), FLOW, LABEL, SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                f.ensure_open();
                wbs_mxl::register_flow(f.clone());
                flow = Some(f);
                tx(true);
                wbs_log::info("ltc", &format!("{LABEL} on ({FLOW})"));
            } else if let Some(f) = flow.take() {
                tx(false);
                wbs_mxl::unregister_flow(FLOW);
                f.close();
                wbs_log::info("ltc", &format!("{LABEL} off"));
            }
            cursor = now_sample();
        }
        let now = now_sample();
        let Some(f) = flow.as_ref() else { cursor = now; continue };
        if now <= cursor { continue; }
        if now - cursor > SAMPLES_PER_SECOND { cursor = now - SAMPLES_PER_SECOND / 100; }
        let n = ((now - cursor) as usize).min(buf.len());
        fill(local_secs(cursor), SAMPLE_RATE, s.minute, &mut buf[..n]);
        wbs_mxl::write_planar_at(f, cursor, &[buf[..n].iter().map(|v| f64::from(*v)).collect()]);
        cursor += n as u64;
    }
}

/// GET /api/ltc "nrc": ON, HOUR / MINUTE, where the signal is and the seconds to the mark.
pub fn status() -> Value {
    let s = *lock(st());
    let t = local_secs(now_sample());
    let p = match part(t, s.minute) { Part::Idle => "idle", Part::Pip => "pip", Part::Gap => "gap", Part::Silence => "silence", Part::Dash => "dash" };
    json!({"flow_id": FLOW, "label": LABEL, "on": s.on, "minute": s.minute, "part": p, "to_mark_s": (to_mark(t, s.minute) * 10.0).round() / 10.0})
}

/// POST /api/ltc {"nrc": {on, minute}}.
pub fn post(m: &Map<String, Value>) -> Result<(), String> {
    let mut s = lock(st());
    if let Some(v) = m.get("on") { s.on = v.as_bool().ok_or("nrc.on: true | false")?; }
    if let Some(v) = m.get("minute") { s.minute = v.as_bool().ok_or("nrc.minute: true (each minute) | false (each hour)")?; }
    let _ = std::fs::write(path(), json!({"on": s.on, "minute": s.minute}).to_string());
    Ok(())
}

/// Gives the generator as a device (GET /api/plugins).
pub fn device() -> wbs_plugin::Device {
    let s = *lock(st());
    wbs_plugin::Device {
        id: "ltc-nrc".into(),
        label: format!("M752S {LABEL}"),
        kind: "time-signal".into(),
        on: s.on,
        writes: s.on.then(|| FLOW.to_string()).into_iter().collect(),
        endpoints: vec!["/api/ltc#nrc".into()],
        extra: json!({"minute": s.minute}),
        ..Default::default()
    }
}
