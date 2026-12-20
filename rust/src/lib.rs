// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The LTC generators, the M752R reader and the M752D distribution driver. The XTM shows them as the SCIENCE ▸ LTC rack.
//!
//! Why: the user asked for them (user, 2026-12-06: "LTC generators TC24 TC25 TC29 TC30 TC59 TC60 TC100 … take a
//! 1PPS from the NTP generator and create new mono transmitters … 3 generators per LTC frequency: UTC, Computer time
//! and OFFSET for the user to specify from a red list").
//!
//! Seven rates (Generators crate, `ltc::RATES`) × three references = 21 mono 48 kHz MXL flows
//! `wbs-ltc-<rate>-<utc|computer|offset>`. Each flow has its own AES67 transmitter (aes67: on demand, groups .161 …
//! .181). `wbs_generators::ltc` makes the SMPTE ST 12-1 words.
//!
//!   UTC       The system clock as NTP disciplines it (the "1PPS": frame 00, bit 0 of each second is on the UTC
//!             second). TAI − 37 s.
//!   COMPUTER  The local wall time of the computer: UTC + the offset of the local zone (daylight saving included),
//!             read each 1 s away from the audio path (localtime_r).
//!   OFFSET    UTC + an offset that the user picks from a red list (OFFSETS: the zone offsets of the world), for each
//!             rate.
//!
//! Each generator runs while it is active (user, 2026-12-06: "each LTC generator should start when active"): its
//! START key on the XTM. While active, its flow exists and its transmitter sends. When stopped, both go. ltc.json
//! keeps the active generators and the offsets, so that they come back after a restart.
//!
//! Files:
//! - lib.rs: the names, the shared state, the API and the start.
//! - writer.rs: the writing loop of the generators.
//! - clock.rs: the offset of the local zone and the NTP state.
//! - store.rs: the settings in ltc.json.
//! - reader.rs: M752R, the two LTC readers.
//! - nrc.rs: M752S, the NRC time signal as an MXL flow (wbs_generators::nrc).
//! - subcarrier.rs: SC ÷1000, the NTSC (National Television System Committee) colour subcarrier ÷ 1000 as a
//!   3579.545 Hz sine flow, for a module to multiply back up (user, 2026-12-19: "and this should be outputted so it
//!   can be multiplied").
//! - cdd.rs: M752D, the clock distribution driver: two LTC drives, sixteen return lines each, judged (CDD-5400).
//! - skotel.rs: the SKOTEL TCG-80 generator.
//! - plugin.rs: the plugin that connects the crate to the Tap host.
//!
//! GET  /api/ltc   {ntp: {synchronized, pps}, local_offset_s, offsets: [s], rates: [{key, model, fps, name, drop,
//!                  offset_s, gens: [{ref, flow_id, label, tc, locked, active}]}]}
//! POST /api/ltc   {"key": "29df", "offset_s": 19800}  (the OFFSET generator of that rate)
//!                 {"key": "29df", "ref": "utc", "active": true}  (start or stop one generator)
//!                 {"reader": {"source": "<flow id>", "channel": 0}}  (M752R, the reader: reader.rs)
//!                 {"subcarrier": {"on": true, "level_dbfs": -18}}  (SC ÷1000: subcarrier.rs)

mod cdd;
mod nrc;
mod clock;
mod plugin;
mod reader;
mod skotel;
mod store;
mod subcarrier;
mod writer;
pub use plugin::plug;

use clock::{local_offset, watch_clocks};
use store::{load, save};
use writer::write_loop;

use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};
use wbs_generators::ltc::{Ltc, Rate, DAY_S, RATES};
use wbs_mxl::{current_tai_ns, TAI_OFFSET_SEC};

/// The sample rate of each LTC flow, in Hz. Why: the flows, the encoder and skotel.rs use this rate.
pub const SAMPLE_RATE: u32 = 48_000;
/// SAMPLE_RATE as u64. Why: the sample counts are u64.
const SR: u64 = SAMPLE_RATE as u64;
/// The maximum samples that the writer writes at one time (100 ms). It writes up to now.
/// Why: a stall longer than this makes the writer go to now (writer.rs).
const MAX_BLOCK: u64 = SR / 10;
/// The length of the ring of each flow, in seconds. Why: a reader can read up to 2 s back.
const RING_S: usize = 2;

/// The three references of a rate. Why: the generators, the API and the parameters count in this order.
pub const REFS: [&str; 3] = ["utc", "computer", "offset"];

/// The zone offsets of the OFFSET red list, in minutes (UTC-12:00 … UTC+14:00, with the half and three-quarter
/// hours). Why: `post` accepts only an offset from this list, and the face shows the list.
pub const OFFSETS_MIN: [i64; 38] = [
    -720, -660, -600, -570, -540, -480, -420, -360, -300, -240, -210, -180, -120, -60, 0, 60, 120, 180, 210, 240, 270,
    300, 330, 345, 360, 390, 420, 480, 525, 540, 570, 600, 630, 660, 720, 765, 780, 840,
];

/// Gives the flow id of a generator: "wbs-ltc-<rate key>-<ref>". Why: the router, the reader and the devices find a
/// generator by this id.
pub fn flow_id(r: &Rate, rf: &str) -> String {
    format!("wbs-ltc-{}-{rf}", r.key)
}

/// Gives an offset in seconds as text: "+05:30", "-03:30", "±00:00". Why: the list, the log and the signal path show it.
pub fn offset_text(s: i64) -> String {
    if s == 0 {
        return "±00:00".into();
    }
    let m = s.abs() / 60;
    format!("{}{:02}:{:02}", if s < 0 { '-' } else { '+' }, m / 60, m % 60)
}

/// Gives the label of a flow: "LTC 29.97 DF UTC", "LTC 25 COMPUTER", "LTC 30 OFFSET". Why: the router and the meters
/// show this label.
pub fn label(r: &Rate, rf: &str) -> String {
    format!("LTC {} {}", r.name(), rf.to_uppercase())
}

/// Gives the index of the AES67 group of a generator: .161 … .181, rate by rate, UTC / COMPUTER / OFFSET; TC100 TAI
/// .182. Why: each transmitter keeps the same multicast group after a restart.
pub fn tx_slot(flow_id: &str) -> Option<usize> {
    (0..GENS).find(|&k| { let (i, rf) = gen_of(k); flow_id == self::flow_id(&RATES[i], rf) })
}

/// The index of the TAI generator: TC100 on TAI, with no leap seconds (the MXL clock itself).
///
/// Why: the user asked for it (user, 2026-12-06: "TAI should have an AES67 generator … LTC"). It comes after the 21
/// generators, so that their transmitters keep their groups (it is .182). It always runs, as TC100 UTC does (user,
/// 2026-12-06: "the TAI should be RUNNING all the time").
pub const TAI_GEN: usize = RATES.len() * 3;
/// The index of the rate of the TAI generator in RATES (TC100). Why: only this rate has a fourth reference, "tai".
pub const TAI_RATE: usize = 6;

/// Gives the rate (an index into RATES) and the reference of generator `k`. Why: each loop over the generators uses
/// it.
pub fn gen_of(k: usize) -> (usize, &'static str) {
    if k == TAI_GEN { (TAI_RATE, "tai") } else { (k / 3, REFS[k % 3]) }
}

/// The clocks and the picks that the API, the side thread and the writing loop share.
///
/// Why: the writing loop reads them without a lock (atomics), so that it never waits.
struct Clocks {
    ntp: AtomicBool,
    pps: AtomicBool,
    /// The zone offset of the computer, in seconds east of UTC.
    local: AtomicI64,
    /// The offset of the OFFSET generator of each rate, in seconds.
    offset: [AtomicI64; RATES.len()],
    /// The generators that run (rate by rate, UTC / COMPUTER / OFFSET, then TAI).
    active: [AtomicBool; GENS],
}

/// The number of generators: 7 rates × 3 references + TAI. Why: the state, the loops and the devices count to it.
const GENS: usize = RATES.len() * 3 + 1;

/// Gives the shared clocks. The first call reads ltc.json. Why: one state for the whole crate.
fn clocks() -> &'static Clocks {
    static C: OnceLock<Clocks> = OnceLock::new();
    C.get_or_init(|| {
        let saved = load();
        Clocks {
            ntp: AtomicBool::new(false),
            pps: AtomicBool::new(false),
            local: AtomicI64::new(local_offset()),
            offset: std::array::from_fn(|i| AtomicI64::new(saved.0.get(RATES[i].key).copied().unwrap_or(0))),
            active: std::array::from_fn(|k| AtomicBool::new(k == ALWAYS || k == TAI_GEN || { let (i, rf) = gen_of(k); saved.1.contains(&flow_id(&RATES[i], rf)) })),
        }
    })
}

/// Gives the shift of a reference from UTC, in seconds. Why: each reference is UTC plus a shift.
fn shift(i: usize, rf: &str) -> i64 {
    let c = clocks();
    match rf {
        "computer" => c.local.load(Ordering::Relaxed),
        "offset" => c.offset[i].load(Ordering::Relaxed),
        "tai" => TAI_OFFSET_SEC as i64,
        _ => 0,
    }
}

/// Gives sample `k` of the TAI media clock as a sample of the day, in a reference `shift` seconds from UTC.
///
/// Why: the encoder makes the timecode from the sample of the day.
fn day_sample(k: u64, shift: i64) -> u64 {
    let day = (DAY_S * SR) as i128;
    let utc = k as i128 - (TAI_OFFSET_SEC as i128) * SR as i128;
    (utc + shift as i128 * SR as i128).rem_euclid(day) as u64
}

/// Gives the TAI media clock now, in samples. Why: the writer, the status and skotel.rs all count from it.
fn now_sample() -> u64 {
    (current_tai_ns() as u128 * SR as u128 / 1_000_000_000) as u64
}

/// True after `start`. Why: the devices and the status show if the generators run.
static STARTED: AtomicBool = AtomicBool::new(false);
/// The last error of the writer (a clock step). Why: the status shows it.
static LAST_ERR: Mutex<String> = Mutex::new(String::new());

/// Starts the side thread of the clocks, the writer, the TCG-80 and the readers (one time).
///
/// Why: plugin.rs calls it 3 s after the plug, when the MXL engine is up.
pub fn start() {
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let _ = clocks();
    std::thread::Builder::new().name("ltc-clocks".into()).spawn(watch_clocks).ok();
    std::thread::Builder::new().name("ltc".into()).spawn(write_loop).ok();
    skotel::start();
    reader::start();
    cdd::start();
    nrc::start();
    subcarrier::start();
}

/// Gives the devices of the LTC rack (GET /api/plugins): each generator (seven rates × UTC / COMPUTER / OFFSET, then
/// TC100 TAI), the SKOTEL TCG-80, then the two M752R readers.
///
/// Why: the devices list shows each generator and reader. The call is fast: atomics, and the state of the readers
/// under their locks.
pub fn devices() -> Vec<wbs_plugin::Device> {
    let c = clocks();
    let running = STARTED.load(Ordering::Acquire);
    let mut v: Vec<wbs_plugin::Device> = (0..GENS)
        .map(|k| {
            let (i, rf) = gen_of(k);
            let r = &RATES[i];
            let flow = flow_id(r, rf);
            wbs_plugin::Device {
                id: flow.trim_start_matches("wbs-").to_string(),
                label: label(r, rf),
                kind: "timecode-generator".into(),
                on: running && c.active[k].load(Ordering::Relaxed),
                writes: vec![flow],
                endpoints: vec!["/api/ltc".into()],
                extra: json!({"rate": r.key, "ref": rf, "shift_s": if rf == "offset" { c.offset[i].load(Ordering::Relaxed) } else { 0 }}),
                ..Default::default()
            }
        })
        .collect();
    v.extend((0..skotel::N).map(skotel::device));
    v.extend((0..reader::N).map(reader::device));
    v.extend(cdd::devices());
    v.push(nrc::device());
    v.push(subcarrier::device());
    v
}

/// GET /api/ltc: the clocks, the offsets, each rate with its generators, the readers, the comparison and the TCG-80.
///
/// Why: the face draws the rack from this reply, and the parameters read their values from it.
pub fn status() -> Value {
    let c = clocks();
    let now = now_sample();
    let ntp = c.ntp.load(Ordering::Relaxed);
    let rates: Vec<Value> = RATES
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let gen = Ltc::new(*r, SAMPLE_RATE);
            let refs: Vec<&str> = REFS.iter().copied().chain((i == TAI_RATE).then_some("tai")).collect();
            let gens: Vec<Value> = refs
                .into_iter()
                .map(|rf| {
                    let s = shift(i, rf);
                    json!({
                        "ref": rf,
                        "flow_id": flow_id(r, rf),
                        "label": label(r, rf),
                        "tc": gen.label_at(day_sample(now, s)).to_string(),
                        "shift_s": s,
                        "locked": ntp,
                        "active": c.active[if rf == "tai" { TAI_GEN } else { i * 3 + REFS.iter().position(|x| *x == rf).unwrap() }].load(Ordering::Relaxed),
                    })
                })
                .collect();
            json!({
                "key": r.key, "model": r.model, "fps": r.fps(), "name": r.name(), "drop": r.drop,
                "offset_s": c.offset[i].load(Ordering::Relaxed),
                "gens": gens,
            })
        })
        .collect();
    json!({
        "running": STARTED.load(Ordering::Acquire),
        "ntp": {"synchronized": ntp, "pps": c.pps.load(Ordering::Relaxed)},
        "local_offset_s": c.local.load(Ordering::Relaxed),
        "offsets": OFFSETS_MIN.iter().map(|m| json!({"s": m * 60, "label": offset_text(m * 60)})).collect::<Vec<_>>(),
        "error": LAST_ERR.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        "rates": rates,
        "reader": reader::status(0),
        "reader2": reader::status(1),
        "compare": reader::compare(),
        "skotel": skotel::status(0),
        "skotel2": skotel::status(1),
        "cdd": cdd::status(),
        "nrc": nrc::status(),
        "subcarrier": subcarrier::status(),
    })
}

/// The index of TC100 UTC (100 fps, UTC). It always runs, and nobody can stop it.
///
/// Why: the user asked for it (user, 2026-12-06: "TC100UTC must always be on … it cannot be shut off"). M752R reads it
/// when no other source is picked.
pub const ALWAYS: usize = 6 * 3;
/// The flow id of TC100 UTC. Why: the readers use it as the default source.
pub const ALWAYS_FLOW: &str = "wbs-ltc-100-utc";

/// POST /api/ltc: changes the TCG-80, a reader, a START or an OFFSET, and gives the new status.
///
/// - {"skotel": {...}} or {"skotel2": {...}}: a TCG-80 (skotel.rs).
/// - {"reader": {...}} or {"reader2": {...}}: a M752R reader (reader.rs).
/// - {"key", "ref", "active"}: starts or stops one generator. TC100 UTC and TC100 TAI cannot stop.
/// - {"key", "offset_s"}: the OFFSET of that rate, from OFFSETS_MIN.
///
/// Why: the face and the parameters (plugin.rs) send each change here.
pub fn post(d: &Map<String, Value>) -> Result<Value, String> {
    if let Some(k) = d.get("nrc") {
        nrc::post(k.as_object().ok_or("nrc: {on, minute}")?)?;
        return Ok(status());
    }
    if let Some(change) = d.get("subcarrier") {
        subcarrier::post(change.as_object().ok_or("subcarrier: {on, level_dbfs}")?)?;
        return Ok(status());
    }
    if let Some(k) = d.get("cdd") {
        cdd::post(k.as_object().ok_or("cdd: {drive, on | alarm_off | line, source, channel}")?)?;
        return Ok(status());
    }
    let mut tcg = false;
    for (u, k) in ["skotel", "skotel2"].iter().enumerate() {
        if let Some(v) = d.get(*k) {
            skotel::post(u, v.as_object().ok_or(format!("{k}: {{power, run, mode, from_s, show, zone_min}}"))?)?;
            tcg = true;
        }
    }
    if tcg && !d.contains_key("key") && !d.contains_key("reader") && !d.contains_key("reader2") {
        return Ok(status());
    }
    for (i, k) in ["reader", "reader2"].iter().enumerate() {
        if let Some(r) = d.get(*k) {
            reader::post(i, r.as_object().ok_or(format!("{k}: {{source, channel}}"))?)?;
        }
    }
    if (d.contains_key("reader") || d.contains_key("reader2")) && !d.contains_key("key") {
        return Ok(status());
    }
    let key = d.get("key").and_then(Value::as_str).ok_or("key: one of 24, 25, 29df, 30, 59df, 60, 100")?;
    let i = RATES.iter().position(|r| r.key == key).ok_or_else(|| format!("no LTC rate {key}"))?;
    if let Some(on) = d.get("active") {
        let on = on.as_bool().ok_or("active: true | false")?;
        let rf = d.get("ref").and_then(Value::as_str).ok_or("ref: utc | computer | offset")?;
        let k = if rf == "tai" && i == TAI_RATE {
            TAI_GEN
        } else {
            i * 3 + REFS.iter().position(|x| *x == rf).ok_or_else(|| format!("ref: {rf} is not utc | computer | offset (tai: key 100 only)"))?
        };
        if (k == ALWAYS || k == TAI_GEN) && !on {
            return Err(format!("{} is always on: it cannot be stopped", if k == ALWAYS { "TC100 UTC" } else { "TC100 TAI" }));
        }
        clocks().active[k].store(on, Ordering::Relaxed);
        save();
    }
    if let Some(s) = d.get("offset_s") {
        let s = s.as_i64().ok_or("offset_s: whole seconds")?;
        if !OFFSETS_MIN.contains(&(s / 60)) || s % 60 != 0 {
            return Err(format!("offset_s: one of the list ({})", offset_text(s)));
        }
        clocks().offset[i].store(s, Ordering::Relaxed);
        save();
        wbs_log::info("ltc", &format!("{} OFFSET = UTC {}", RATES[i].model, offset_text(s)));
    }
    Ok(status())
}

/// Tests of the day samples, the AES67 slots and the offset text.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_samples_and_slots() {
        // TAI 37 s after a UTC midnight is sample 0 of the UTC day. +05:30 is 19800 s later.
        let k = (DAY_S * 20_000 + 37) * SR;
        assert_eq!(day_sample(k, 0), 0);
        assert_eq!(day_sample(k, 19_800), 19_800 * SR);
        assert_eq!(day_sample(k, -3_600), (DAY_S - 3_600) * SR);
        assert_eq!(tx_slot("wbs-ltc-24-utc"), Some(0));
        assert_eq!(tx_slot("wbs-ltc-100-offset"), Some(20));
        assert_eq!(offset_text(-12_600), "-03:30");
        assert_eq!(offset_text(20_700), "+05:45");
    }
}

/// Tests of the devices list.
#[cfg(test)]
mod devices {
    #[test]
    fn every_generator_the_skotel_and_two_readers() {
        let d = super::devices();
        let mut want: Vec<String> = Vec::new();
        for r in super::RATES.iter() {
            want.extend(super::REFS.iter().map(|rf| format!("ltc-{}-{rf}", r.key)));
        }
        want.push(format!("ltc-{}-tai", super::RATES[super::TAI_RATE].key));
        want.extend(["ltc-skotel".to_string(), "ltc-skotel-2".into(), "tc-r1".into(), "tc-r2".into(), "cdd-1".into(), "cdd-2".into(), "ltc-nrc".into(), "ltc-subcarrier".into()]);
        assert_eq!(d.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), want);
        assert_eq!(d[0].kind, "timecode-generator");
        assert_eq!(d[d.len() - 5].kind, "timecode-reader");
        assert_eq!(d[d.len() - 3].kind, "timecode-distribution");
        assert_eq!(d[d.len() - 2].kind, "time-signal");
        assert_eq!(d.last().unwrap().kind, "reference-tone");
        assert_eq!(d[super::ALWAYS].writes, [super::ALWAYS_FLOW]);
    }
}

/// Tests of the TAI generator and TC100 UTC.
#[cfg(test)]
mod always {
    #[test]
    fn tai_is_last() {
        assert_eq!(super::gen_of(super::TAI_GEN), (6, "tai"));
        assert_eq!(super::tx_slot("wbs-ltc-100-tai"), Some(21));
        assert_eq!(super::tx_slot("wbs-ltc-24-utc"), Some(0));
    }

    #[test]
    fn always_is_tc100_utc() {
        assert_eq!(super::flow_id(&super::RATES[super::ALWAYS / 3], super::REFS[super::ALWAYS % 3]), super::ALWAYS_FLOW);
    }
}
