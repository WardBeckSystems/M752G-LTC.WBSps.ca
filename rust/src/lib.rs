// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The LTC (Linear Timecode) generators, the M752R reader and the M752D distribution driver. The XTM (Ward-Beck XTM
//! console) shows them as the SCIENCE ▸ LTC rack.
//!
//! Why: the user asked for them (user, 2026-12-06: "LTC generators TC24 TC25 TC29 TC30 TC59 TC60 TC100 … take a
//! 1PPS from the NTP generator and create new mono transmitters … 3 generators per LTC frequency: UTC, Computer time
//! and OFFSET for the user to specify from a red list").
//!
//! (In that quotation: NTP (Network Time Protocol), UTC (Coordinated Universal Time), 1PPS (one Pulse Per Second).)
//!
//! Seven rates (Generators crate, `ltc::RATES`) × three references = 21 mono 48 kilohertz MXL (Media eXchange Layer) flows
//! `wbs-ltc-<rate>-<utc|computer|offset>`. Each flow has its own AES67 (Audio Engineering Society standard 67) transmitter (aes67: on demand, groups .161 …
//! .181). `wbs_generators::ltc` makes the SMPTE (Society of Motion Picture and Television Engineers) ST 12-1 words.
//!
//!   UTC       The system clock as NTP disciplines it (the "1PPS": frame 00, bit 0 of each second is on the UTC
//!             second). TAI (International Atomic Time) − 37 seconds.
//!   COMPUTER  The local wall time of the computer: UTC + the offset of the local zone (daylight saving included),
//!             read each second away from the audio path (localtime_r).
//!   OFFSET    UTC + an offset that the user picks from a red list (OFFSETS: the zone offsets of the world), for each
//!             rate.
//!
//! Each generator runs while it is active (user, 2026-12-06: "each LTC generator should start when active"): its
//! START key on the XTM. While active, its flow exists and its transmitter sends. When stopped, both go. ltc.json
//! keeps the active generators and the offsets, so that they come back after a restart.
//!
//! Files:
//! - lib.rs: the names, the shared state, the API (Application Programming Interface) and the start.
//! - writer.rs: the writing loop of the generators.
//! - clock.rs: the offset of the local zone and the NTP state.
//! - store.rs: the settings in ltc.json.
//! - reader.rs: M752R, the two LTC readers.
//! - nrc.rs: M752S, the NRC (National Research Council Canada time service) time signal as an MXL flow (wbs_generators::nrc).
//! - nrc_voice.rs: M752A, the person who says the time, as a flow of its own (wbs-ltc-nrc-voice).
//! - subcarrier.rs: SC ÷1000, the NTSC (National Television System Committee) colour subcarrier ÷ 1000 as a
//!   3579.545 hertz sine flow, for a module to multiply back up (user, 2026-12-19: "and this should be outputted so it
//!   can be multiplied").
//! - cdd.rs: M752D, the CDD (Clock Distribution Driver): two LTC drives, sixteen return lines each, judged (CDD-5400).
//! - skotel.rs: the SKOTEL TCG-80 generator.
//! - plugin.rs: the plugin that connects the crate to the Tap host.
//!
//! GET  /api/ltc   `{ntp: {synchronized, pps}, local_offset_s, offsets: [s], rates: [{key, model, fps, name, drop,`
//!                  `offset_s, gens: [{ref, flow_id, label, tc, locked, active}]}]}`
//! POST /api/ltc   `{"key": "29df", "offset_s": 19800}`  (the OFFSET generator of that rate)
//!                 `{"key": "29df", "ref": "utc", "active": true}`  (start or stop one generator)
//!                 `{"reader": {"source": "<flow id>", "channel": 0}}`  (M752R, the reader: reader.rs)
//!                 `{"subcarrier": {"on": true, "level_dbfs": -18}}`  (SC ÷1000: subcarrier.rs)

mod cdd;
mod nrc;
mod nrc_voice;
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
use wbs_generators::ltc::{Ltc, Rate, DAY_SECONDS, RATES};
use wbs_mxl::{current_tai_nanoseconds, TAI_OFFSET_SECONDS};

/// The sample rate of each LTC flow, in hertz. Why: the flows, the encoder and skotel.rs use this rate.
pub const SAMPLE_RATE: u32 = 48_000;
/// SAMPLE_RATE as `u64`. Why: the sample counts are `u64`.
const SAMPLES_PER_SECOND: u64 = SAMPLE_RATE as u64;
/// The maximum samples that the writer writes at one time (100 milliseconds). It writes up to now.
/// Why: a stall longer than this makes the writer go to now (writer.rs).
const MAXIMUM_BLOCK: u64 = SAMPLES_PER_SECOND / 10;
/// The length of the ring of each flow, in seconds. Why: a reader can read up to 2 seconds back.
const RING_SECONDS: usize = 2;

/// The three references of a rate. Why: the generators, the API and the parameters count in this order.
pub const REFERENCES: [&str; 3] = ["utc", "computer", "offset"];

/// The zone offsets of the OFFSET red list, in minutes (UTC-12:00 … UTC+14:00, with the half and three-quarter
/// hours). Why: `post` accepts only an offset from this list, and the face shows the list.
pub const OFFSETS_MINUTES: [i64; 38] = [
    -720, -660, -600, -570, -540, -480, -420, -360, -300, -240, -210, -180, -120, -60, 0, 60, 120, 180, 210, 240, 270,
    300, 330, 345, 360, 390, 420, 480, 525, 540, 570, 600, 630, 660, 720, 765, 780, 840,
];

/// Gives the flow id of a generator: "wbs-ltc-<rate key>-<ref>". Why: the router, the reader and the devices find a
/// generator by this id.
pub fn flow_id(rate: &Rate, reference: &str) -> String {
    format!("wbs-ltc-{}-{reference}", rate.key)
}

/// Gives an offset in seconds as text: "+05:30", "-03:30", "±00:00". Why: the list, the log and the signal path show it.
pub fn offset_text(seconds: i64) -> String {
    if seconds == 0 {
        return "±00:00".into();
    }
    let minutes = seconds.abs() / 60;
    format!("{}{:02}:{:02}", if seconds < 0 { '-' } else { '+' }, minutes / 60, minutes % 60)
}

/// Gives the label of a flow: "LTC 29.97 DF UTC", "LTC 25 COMPUTER", "LTC 30 OFFSET". Why: the router and the meters
/// show this label.
pub fn label(rate: &Rate, reference: &str) -> String {
    format!("LTC {} {}", rate.name(), reference.to_uppercase())
}

/// Gives the index of the AES67 group of a generator: .161 … .181, rate by rate, UTC / COMPUTER / OFFSET; TC100 TAI
/// .182. Why: each transmitter keeps the same multicast group after a restart.
pub fn transmitter_slot(flow_id: &str) -> Option<usize> {
    (0..GENERATORS).find(|&generator| { let (rate_index, reference) = generator_of(generator); flow_id == self::flow_id(&RATES[rate_index], reference) })
}

/// The index of the TAI generator: TC100 on TAI, with no leap seconds (the MXL clock itself).
///
/// Why: the user asked for it (user, 2026-12-06: "TAI should have an AES67 generator … LTC"). It comes after the 21
/// generators, so that their transmitters keep their groups (it is .182). It always runs, as TC100 UTC does (user,
/// 2026-12-06: "the TAI should be RUNNING all the time").
pub const TAI_GENERATOR: usize = RATES.len() * 3;
/// The index of the rate of the TAI generator in RATES (TC100). Why: only this rate has a fourth reference, "tai".
pub const TAI_RATE: usize = 6;

/// Gives the rate (an index into RATES) and the reference of generator `k`. Why: each loop over the generators uses
/// it.
pub fn generator_of(generator: usize) -> (usize, &'static str) {
    if generator == TAI_GENERATOR { (TAI_RATE, "tai") } else { (generator / 3, REFERENCES[generator % 3]) }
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
    active: [AtomicBool; GENERATORS],
}

/// The number of generators: 7 rates × 3 references + TAI. Why: the state, the loops and the devices count to it.
const GENERATORS: usize = RATES.len() * 3 + 1;

/// Gives the shared clocks. The first call reads ltc.json. Why: one state for the whole crate.
fn clocks() -> &'static Clocks {
    static CLOCKS: OnceLock<Clocks> = OnceLock::new();
    CLOCKS.get_or_init(|| {
        let saved = load();
        Clocks {
            ntp: AtomicBool::new(false),
            pps: AtomicBool::new(false),
            local: AtomicI64::new(local_offset()),
            offset: std::array::from_fn(|rate_index| AtomicI64::new(saved.0.get(RATES[rate_index].key).copied().unwrap_or(0))),
            active: std::array::from_fn(|generator| AtomicBool::new(generator == ALWAYS || generator == TAI_GENERATOR || { let (rate_index, reference) = generator_of(generator); saved.1.contains(&flow_id(&RATES[rate_index], reference)) })),
        }
    })
}

/// Gives the shift of a reference from UTC, in seconds. Why: each reference is UTC plus a shift.
fn shift(rate_index: usize, reference: &str) -> i64 {
    let shared = clocks();
    match reference {
        "computer" => shared.local.load(Ordering::Relaxed),
        "offset" => shared.offset[rate_index].load(Ordering::Relaxed),
        "tai" => TAI_OFFSET_SECONDS as i64,
        _ => 0,
    }
}

/// Gives sample `k` of the TAI media clock as a sample of the day, in a reference `shift` seconds from UTC.
///
/// Why: the encoder makes the timecode from the sample of the day.
fn day_sample(tai_sample: u64, shift: i64) -> u64 {
    let day = (DAY_SECONDS * SAMPLES_PER_SECOND) as i128;
    let utc = tai_sample as i128 - (TAI_OFFSET_SECONDS as i128) * SAMPLES_PER_SECOND as i128;
    (utc + shift as i128 * SAMPLES_PER_SECOND as i128).rem_euclid(day) as u64
}

/// Gives the TAI media clock now, in samples. Why: the writer, the status and skotel.rs all count from it.
fn now_sample() -> u64 {
    (current_tai_nanoseconds() as u128 * SAMPLES_PER_SECOND as u128 / 1_000_000_000) as u64
}

/// True after `start`. Why: the devices and the status show if the generators run.
static STARTED: AtomicBool = AtomicBool::new(false);
/// The last error of the writer (a clock step). Why: the status shows it.
static LAST_ERROR: Mutex<String> = Mutex::new(String::new());

/// Starts the side thread of the clocks, the writer, the TCG-80 and the readers (one time).
///
/// Why: plugin.rs calls it 3 seconds after the plug, when the MXL engine is up.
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
    nrc_voice::start();
    subcarrier::start();
}

/// Gives the devices of the LTC rack (GET /api/plugins): each generator (seven rates × UTC / COMPUTER / OFFSET, then
/// TC100 TAI), the SKOTEL TCG-80, then the two M752R readers.
///
/// Why: the devices list shows each generator and reader. The call is fast: atomics, and the state of the readers
/// under their locks.
pub fn devices() -> Vec<wbs_plugin::Device> {
    let shared = clocks();
    let running = STARTED.load(Ordering::Acquire);
    let mut device_list: Vec<wbs_plugin::Device> = (0..GENERATORS)
        .map(|generator| {
            let (rate_index, reference) = generator_of(generator);
            let rate = &RATES[rate_index];
            let flow = flow_id(rate, reference);
            wbs_plugin::Device {
                id: flow.trim_start_matches("wbs-").to_string(),
                label: label(rate, reference),
                kind: "timecode-generator".into(),
                on: running && shared.active[generator].load(Ordering::Relaxed),
                writes: vec![flow],
                endpoints: vec!["/api/ltc".into()],
                extra: json!({"rate": rate.key, "ref": reference, "shift_s": if reference == "offset" { shared.offset[rate_index].load(Ordering::Relaxed) } else { 0 }}),
                ..Default::default()
            }
        })
        .collect();
    device_list.extend((0..skotel::UNITS).map(skotel::device));
    device_list.extend((0..reader::READERS).map(reader::device));
    device_list.extend(cdd::devices());
    device_list.push(nrc::device());
    device_list.push(subcarrier::device());
    device_list
}

/// GET /api/ltc: the clocks, the offsets, each rate with its generators, the readers, the comparison and the TCG-80.
///
/// Why: the face draws the rack from this reply, and the parameters read their values from it.
pub fn status() -> Value {
    let shared = clocks();
    let now = now_sample();
    let ntp = shared.ntp.load(Ordering::Relaxed);
    let rates: Vec<Value> = RATES
        .iter()
        .enumerate()
        .map(|(rate_index, rate)| {
            let encoder = Ltc::new(*rate, SAMPLE_RATE);
            let references: Vec<&str> = REFERENCES.iter().copied().chain((rate_index == TAI_RATE).then_some("tai")).collect();
            let generators: Vec<Value> = references
                .into_iter()
                .map(|reference| {
                    let shift_seconds = shift(rate_index, reference);
                    json!({
                        "ref": reference,
                        "flow_id": flow_id(rate, reference),
                        "label": label(rate, reference),
                        "tc": encoder.label_at(day_sample(now, shift_seconds)).to_string(),
                        "shift_s": shift_seconds,
                        "locked": ntp,
                        "active": shared.active[if reference == "tai" { TAI_GENERATOR } else { rate_index * 3 + REFERENCES.iter().position(|candidate| *candidate == reference).unwrap() }].load(Ordering::Relaxed),
                    })
                })
                .collect();
            json!({
                "key": rate.key, "model": rate.model, "fps": rate.fps(), "name": rate.name(), "drop": rate.drop,
                "offset_s": shared.offset[rate_index].load(Ordering::Relaxed),
                "gens": generators,
            })
        })
        .collect();
    json!({
        "running": STARTED.load(Ordering::Acquire),
        "ntp": {"synchronized": ntp, "pps": shared.pps.load(Ordering::Relaxed)},
        "local_offset_s": shared.local.load(Ordering::Relaxed),
        "offsets": OFFSETS_MINUTES.iter().map(|minutes| json!({"s": minutes * 60, "label": offset_text(minutes * 60)})).collect::<Vec<_>>(),
        "error": LAST_ERROR.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone(),
        "rates": rates,
        "reader": reader::status(0),
        "reader2": reader::status(1),
        "compare": reader::compare(),
        "skotel": skotel::status(0),
        "skotel2": skotel::status(1),
        "cdd": cdd::status(),
        "nrc": nrc::status(),
        "nrc_voice": nrc_voice::status(),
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
pub fn post(request: &Map<String, Value>) -> Result<Value, String> {
    if let Some(change) = request.get("nrc") {
        nrc::post(change.as_object().ok_or("nrc: {on, minute}")?)?;
        return Ok(status());
    }
    if let Some(change) = request.get("subcarrier") {
        subcarrier::post(change.as_object().ok_or("subcarrier: {on, level_dbfs}")?)?;
        return Ok(status());
    }
    if let Some(change) = request.get("cdd") {
        cdd::post(change.as_object().ok_or("cdd: {drive, on | alarm_off | line, source, channel}")?)?;
        return Ok(status());
    }
    let mut tcg = false;
    for (unit, key_name) in ["skotel", "skotel2"].iter().enumerate() {
        if let Some(change) = request.get(&key_name[..]) {
            skotel::post(unit, change.as_object().ok_or(format!("{key_name}: {{power, run, mode, from_s, show, zone_min}}"))?)?;
            tcg = true;
        }
    }
    let names_a_reader = (0..reader::READERS).any(|reader_index| request.contains_key(&reader::key_name(reader_index)));
    if tcg && !request.contains_key("key") && !names_a_reader {
        return Ok(status());
    }
    for (reader_index, key_name) in (0..reader::READERS).map(reader::key_name).enumerate() {
        if let Some(change) = request.get(&key_name[..]) {
            reader::post(reader_index, change.as_object().ok_or(format!("{key_name}: {{source, channel}}"))?)?;
        }
    }
    if names_a_reader && !request.contains_key("key") {
        return Ok(status());
    }
    let key = request.get("key").and_then(Value::as_str).ok_or("key: one of 24, 25, 29df, 30, 59df, 60, 100")?;
    let rate_index = RATES.iter().position(|rate| rate.key == key).ok_or_else(|| format!("no LTC rate {key}"))?;
    if let Some(on) = request.get("active") {
        let on = on.as_bool().ok_or("active: true | false")?;
        let reference = request.get("ref").and_then(Value::as_str).ok_or("ref: utc | computer | offset")?;
        let generator = if reference == "tai" && rate_index == TAI_RATE {
            TAI_GENERATOR
        } else {
            rate_index * 3 + REFERENCES.iter().position(|candidate| *candidate == reference).ok_or_else(|| format!("ref: {reference} is not utc | computer | offset (tai: key 100 only)"))?
        };
        if (generator == ALWAYS || generator == TAI_GENERATOR) && !on {
            return Err(format!("{} is always on: it cannot be stopped", if generator == ALWAYS { "TC100 UTC" } else { "TC100 TAI" }));
        }
        clocks().active[generator].store(on, Ordering::Relaxed);
        save();
    }
    if let Some(seconds) = request.get("offset_s") {
        let seconds = seconds.as_i64().ok_or("offset_s: whole seconds")?;
        if !OFFSETS_MINUTES.contains(&(seconds / 60)) || seconds % 60 != 0 {
            return Err(format!("offset_s: one of the list ({})", offset_text(seconds)));
        }
        clocks().offset[rate_index].store(seconds, Ordering::Relaxed);
        save();
        wbs_log::information("ltc", &format!("{} OFFSET = UTC {}", RATES[rate_index].model, offset_text(seconds)));
    }
    Ok(status())
}

/// Tests of the day samples, the AES67 slots and the offset text.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_samples_and_slots() {
        // TAI 37 seconds after a UTC midnight is sample 0 of the UTC day. +05:30 is 19800 seconds later.
        let tai_sample = (DAY_SECONDS * 20_000 + 37) * SAMPLES_PER_SECOND;
        assert_eq!(day_sample(tai_sample, 0), 0);
        assert_eq!(day_sample(tai_sample, 19_800), 19_800 * SAMPLES_PER_SECOND);
        assert_eq!(day_sample(tai_sample, -3_600), (DAY_SECONDS - 3_600) * SAMPLES_PER_SECOND);
        assert_eq!(transmitter_slot("wbs-ltc-24-utc"), Some(0));
        assert_eq!(transmitter_slot("wbs-ltc-100-offset"), Some(20));
        assert_eq!(offset_text(-12_600), "-03:30");
        assert_eq!(offset_text(20_700), "+05:45");
    }
}

/// Tests of the devices list.
#[cfg(test)]
mod devices {
    #[test]
    fn every_generator_the_skotel_and_the_readers() {
        let device_list = super::devices();
        let mut want: Vec<String> = Vec::new();
        for rate in super::RATES.iter() {
            want.extend(super::REFERENCES.iter().map(|reference| format!("ltc-{}-{reference}", rate.key)));
        }
        want.push(format!("ltc-{}-tai", super::RATES[super::TAI_RATE].key));
        want.extend(["ltc-skotel".to_string(), "ltc-skotel-2".into(), "tc-r1".into(), "tc-r2".into(), "tc-r3".into(), "tc-r4".into(), "tc-r5".into(), "tc-r6".into(), "cdd-1".into(), "cdd-2".into(), "ltc-nrc".into(), "ltc-subcarrier".into()]);
        assert_eq!(device_list.iter().map(|device| device.id.clone()).collect::<Vec<_>>(), want);
        assert_eq!(device_list[0].kind, "timecode-generator");
        assert_eq!(device_list[device_list.len() - 5].kind, "timecode-reader");
        assert_eq!(device_list[device_list.len() - 3].kind, "timecode-distribution");
        assert_eq!(device_list[device_list.len() - 2].kind, "time-signal");
        assert_eq!(device_list.last().unwrap().kind, "reference-tone");
        assert_eq!(device_list[super::ALWAYS].writes, [super::ALWAYS_FLOW]);
    }
}

/// Tests of the TAI generator and TC100 UTC.
#[cfg(test)]
mod always {
    #[test]
    fn tai_is_last() {
        assert_eq!(super::generator_of(super::TAI_GENERATOR), (6, "tai"));
        assert_eq!(super::transmitter_slot("wbs-ltc-100-tai"), Some(21));
        assert_eq!(super::transmitter_slot("wbs-ltc-24-utc"), Some(0));
    }

    #[test]
    fn always_is_tc100_utc() {
        assert_eq!(super::flow_id(&super::RATES[super::ALWAYS / 3], super::REFERENCES[super::ALWAYS % 3]), super::ALWAYS_FLOW);
    }
}
