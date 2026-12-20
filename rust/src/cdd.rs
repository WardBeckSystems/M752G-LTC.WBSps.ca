// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M752D: the clock distribution driver (LEITCH theme: CDD-5400), an LTC return-patch receiver for monitoring many
//! lines of LTC.
//!
//! Why: the user asked for it (user, 2026-12-17: "add a leitch CDD5400 that is an LTC clock distribution amplifier
//! that checks the line to make sure it's getting the signal over sdp", "it should detect faults", "like feedback and
//! return patches", "it's a LTC return patch receiver that is only for monitoring lots of LTC", "so a signal is
//! generated, from it", "then it is sent to a device and sent back to a receiver and it is looked at", "since it's an
//! MXL slow").
//!
//! - Two DRIVES. Each writes its own LTC (30 fps, UTC) into its MXL flow `wbs-ltc-cdd-<n>`. The flow's AES67
//!   transmitter (on demand) announces its SDP, so a device anywhere on the network can take it. Its user bits carry
//!   the drive's signature, "CDD5400" and the drive number (hex CDD5400n), so a return tells which drive it came from.
//! - Sixteen RETURN lines a drive. Each is a receiver: the flow (and channel) that the device sends back. Each line's
//!   LTC is decoded and judged:
//!   - `ok`: our drive's code, on time (the delay under LATE_S)
//!   - `no-signal`: no flow, or silence
//!   - `no-ltc`: sound, but no LTC words
//!   - `feedback`: the line is patched straight back to a drive of this module: no device in the loop
//!   - `double`: the same return on two lines
//!   - `cross`: the other drive's code (a return patched to the wrong line)
//!   - `foreign`: LTC that no drive of this module made (a return patch from somewhere else)
//!   - `late`: our code, but more than LATE_S behind the drive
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
const LATE_S: f64 = 0.5;
/// Below this RMS a line is silent. Why: the LTC level is −6 dBFS; −60 dBFS is nothing on the line.
const SILENT_DBFS: f32 = -60.0;
/// The rate of the drives: 30 fps (non-drop), as a house clock line. Why: one rate makes every return comparable.
const RATE_KEY: &str = "30";

/// Gives the flow id of drive `d` (from 0): wbs-ltc-cdd-1, wbs-ltc-cdd-2. Why: the transmitter, the device and the
/// feedback check find the drive by it.
pub fn drive_flow(d: usize) -> String {
    format!("wbs-ltc-cdd-{}", d + 1)
}

/// Gives the user bits of drive `d`: C D D 5 4 0 0 n (group 1 first). Why: a return tells its drive by them.
fn signature(d: usize) -> UserBits {
    UserBits { groups: [0xC, 0xD, 0xD, 5, 4, 0, 0, (d + 1) as u8], bgf: [false; 3] }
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
    /// The word of the API. Why: the face and the logs read it.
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

/// What one decoded word tells, against drive `d`, `delay_s` behind it: the verdict of the code alone.
///
/// Why: the judge of a line, apart from the threads, so that the tests can try every case.
pub fn judge_word(d: usize, user: &str, delay_s: f64, frozen: bool) -> Verdict {
    let own = signature(d).hex();
    if user == own {
        if frozen { Verdict::Frozen } else if !(-LATE_S..=LATE_S).contains(&delay_s) { Verdict::Late } else { Verdict::Ok }
    } else if (0..DRIVES).any(|o| o != d && user == signature(o).hex()) {
        Verdict::Cross
    } else {
        Verdict::Foreign
    }
}

/// One return line. Why: the reader thread writes it, the API reads it.
#[derive(Default)]
struct Line {
    source: String,
    channel: usize,
    /// Increases at each new patch: the thread opens the flow again.
    rev: u64,
    label: String,
    /// The verdict now (what the reading says) and since when; the verdict shown (held: MXL is slow).
    seen: Option<(Verdict, Instant)>,
    shown: Option<Verdict>,
    delay_s: Option<f64>,
    tc: Option<String>,
    user: Option<String>,
    rms: f32,
    /// When the last word came, its label as seconds of the day, and when that label last moved.
    last_word: Option<Instant>,
    last_label: Option<f64>,
    moved: Option<Instant>,
}

/// One drive with its lines. Why: one lock for a drive.
struct Drive {
    on: bool,
    alarm_off: bool,
    lines: Vec<Line>,
}

/// Gives the drives. The first call reads cdd.json. Why: one state for the API and the threads.
fn drives() -> &'static [Mutex<Drive>; DRIVES] {
    static S: OnceLock<[Mutex<Drive>; DRIVES]> = OnceLock::new();
    S.get_or_init(|| {
        let v: Value = std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        std::array::from_fn(|d| {
            let s = &v["drives"][d];
            Mutex::new(Drive {
                on: s["on"].as_bool().unwrap_or(d == 0),
                alarm_off: false,
                lines: (0..LINES)
                    .map(|l| Line {
                        source: s["lines"][l]["source"].as_str().unwrap_or("").to_string(),
                        channel: s["lines"][l]["channel"].as_u64().unwrap_or(0) as usize,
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
    let v: Vec<Value> = drives()
        .iter()
        .map(|m| {
            let g = lock(m);
            json!({"on": g.on, "lines": g.lines.iter().map(|l| json!({"source": l.source, "channel": l.channel})).collect::<Vec<_>>()})
        })
        .collect();
    let _ = std::fs::write(path(), json!({"drives": v}).to_string());
}

/// Starts the drive writer and the return readers. Why: lib.rs `start` calls it.
pub fn start() {
    let _ = drives();
    std::thread::Builder::new().name("ltc-cdd".into()).spawn(write_loop).ok();
    std::thread::Builder::new().name("ltc-cdd-rx".into()).spawn(read_loop).ok();
}

/// Writes each drive that is on, sample by sample on the TAI clock, with its signature in the user bits.
///
/// Why: "a signal is generated, from it" (user, 2026-12-17). Its transmitter (on demand) announces its SDP.
fn write_loop() {
    let ri = RATES.iter().position(|r| r.key == RATE_KEY).unwrap_or(3);
    let mut gens: Vec<Ltc> = (0..DRIVES).map(|d| { let mut g = Ltc::new(RATES[ri], SAMPLE_RATE); g.set_user(signature(d)); g }).collect();
    let mut flows: Vec<Option<Arc<MxlFlow>>> = vec![None, None];
    let mut cursor = now_sample();
    let mut buf = vec![0.0f64; (SAMPLES_PER_SECOND / 10) as usize];
    loop {
        std::thread::sleep(Duration::from_millis(5));
        for d in 0..DRIVES {
            let on = lock(&drives()[d]).on;
            if on == flows[d].is_some() { continue; }
            let id = drive_flow(d);
            let tx = |enabled: bool| {
                let mut b = Map::new();
                b.insert("flow_id".into(), json!(id));
                b.insert("enabled".into(), json!(enabled));
                if let Err(e) = wbs_plugin::services::aes67().control(&b) {
                    wbs_log::warn("ltc", &format!("{id}: transmitter {}: {e}", if enabled { "on" } else { "off" }));
                }
            };
            if on {
                let e = engine();
                let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), &id, &format!("LTC DRIVE {}", d + 1), SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * 2, 256, "generator"));
                f.ensure_open();
                wbs_mxl::register_flow(f.clone());
                flows[d] = Some(f);
                tx(true);
                wbs_log::info("ltc", &format!("M752D DRIVE {} on ({id})", d + 1));
            } else if let Some(f) = flows[d].take() {
                tx(false);
                wbs_mxl::unregister_flow(&id);
                f.close();
                wbs_log::info("ltc", &format!("M752D DRIVE {} off", d + 1));
            }
        }
        let now = now_sample();
        if now <= cursor { continue; }
        if now - cursor > SAMPLES_PER_SECOND { cursor = now - SAMPLES_PER_SECOND / 100; }
        let n = ((now - cursor) as usize).min(buf.len());
        for (g, f) in gens.iter_mut().zip(&flows) {
            let Some(f) = f else { continue };
            let out = &mut buf[..n];
            g.fill(day_sample(cursor, 0), out);
            wbs_mxl::write_planar_at(f, cursor, &[out.to_vec()]);
        }
        cursor += n as u64;
    }
}

/// Gives a label of the day "HH:MM:SS:FF" (at `nom` frames a second) as seconds after midnight.
fn secs_of(h: u32, m: u32, s: u32, f: u32, nom: f64) -> f64 {
    f64::from(h * 3600 + m * 60 + s) + f64::from(f) / nom
}

/// Gives `a − b` folded into ±12 h. Why: a delay across midnight.
fn fold(d: f64) -> f64 {
    if d > 43_200.0 { d - 86_400.0 } else if d < -43_200.0 { d + 86_400.0 } else { d }
}

/// One open return: its reader, decoder, cursor and channel. Why: the reader thread keeps them between polls.
struct Open { rev: u64, r: Option<Reader>, dec: Decoder, cursor: usize, ch: usize, fed: u64, sr: f64 }

/// Reads every patched return 50 times a second, decodes it and judges it.
///
/// Why: "sent back to a receiver and it is looked at" (user, 2026-12-17).
fn read_loop() {
    let mut open: Vec<Open> = (0..DRIVES * LINES).map(|_| Open { rev: u64::MAX, r: None, dec: Decoder::new(48_000), cursor: 0, ch: 0, fed: 0, sr: 48_000.0 }).collect();
    let nom = RATES.iter().find(|r| r.key == RATE_KEY).map_or(30.0, |r| r.nominal() as f64);
    loop {
        std::thread::sleep(Duration::from_millis(20));
        // The patches of every line now, for DOUBLE.
        let patches: Vec<(String, usize)> = drives().iter().flat_map(|m| lock(m).lines.iter().map(|l| (l.source.clone(), l.channel)).collect::<Vec<_>>()).collect();
        for d in 0..DRIVES {
            for l in 0..LINES {
                let o = &mut open[d * LINES + l];
                let (source, rev) = { let g = lock(&drives()[d]); (g.lines[l].source.clone(), g.lines[l].rev) };
                if o.rev != rev {
                    o.rev = rev;
                    o.r = None;
                    o.fed = 0;
                    let mut g = lock(&drives()[d]);
                    let ln = &mut g.lines[l];
                    (ln.seen, ln.shown, ln.delay_s, ln.tc, ln.user, ln.rms, ln.last_word, ln.last_label, ln.moved, ln.label) = (None, None, None, None, None, 0.0, None, None, None, String::new());
                }
                let now = Instant::now();
                // What the line is, before any reading.
                let fixed = if source.is_empty() {
                    Some(Verdict::Off)
                } else if (0..DRIVES).any(|x| drive_flow(x) == source) {
                    Some(Verdict::Feedback)
                } else if patches.iter().filter(|p| p.0 == source && p.1 == lock(&drives()[d]).lines[l].channel).count() > 1 {
                    Some(Verdict::Double)
                } else {
                    None
                };
                let mut verdict = fixed;
                let mut word = None;
                if fixed.is_none() {
                    if o.r.is_none() {
                        if let Some(x) = Reader::open(&source) {
                            let ch = lock(&drives()[d]).lines[l].channel;
                            o.ch = ch.min(x.channels().saturating_sub(1));
                            o.dec = Decoder::new(x.rate());
                            o.sr = x.rate() as f64;
                            o.cursor = x.head().unwrap_or(0);
                            lock(&drives()[d]).lines[l].label = x.label();
                            o.r = Some(x);
                        }
                    }
                    match o.r.as_ref() {
                        None => verdict = Some(Verdict::NoSignal),
                        Some(x) => {
                            if let Some(head) = x.head() {
                                let len = x.len();
                                let n = ((head + len - o.cursor) % len).min(len / 2);
                                if n > 0 {
                                    let block = x.read(o.cursor, n);
                                    o.cursor = (o.cursor + n) % len;
                                    if let Some(s) = block.get(o.ch) {
                                        let words = o.dec.push(s);
                                        o.fed += s.len() as u64;
                                        let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len().max(1) as f32).sqrt();
                                        lock(&drives()[d]).lines[l].rms = rms;
                                        if let Some(w) = words.into_iter().last() {
                                            // The word ended (fed − at) samples before now: the drive was then at that instant's label.
                                            let ago = o.fed.saturating_sub(w.at) as f64 / o.sr;
                                            let k = now_sample().saturating_sub((ago * SAMPLES_PER_SECOND as f64) as u64);
                                            let drive_s = day_sample(k, 0) as f64 / SAMPLES_PER_SECOND as f64 - 1.0 / nom;
                                            let got = secs_of(w.tc.h, w.tc.m, w.tc.s, w.tc.f, nom);
                                            word = Some((w.user.clone(), fold(drive_s - got), w.tc.to_string(), got));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let mut g = lock(&drives()[d]);
                let ln = &mut g.lines[l];
                if let Some((user, delay, tc, got)) = word {
                    if ln.last_label.is_none_or(|p| (p - got).abs() > 1e-6) { ln.moved = Some(now); }
                    (ln.last_word, ln.last_label, ln.delay_s, ln.tc, ln.user) = (Some(now), Some(got), Some(delay), Some(tc), Some(user));
                }
                if verdict.is_none() {
                    let silent = ln.rms <= 0.0 || 20.0 * ln.rms.log10() < SILENT_DBFS;
                    let fresh = ln.last_word.is_some_and(|t| now.duration_since(t) < Duration::from_millis(500));
                    verdict = Some(if fresh {
                        let frozen = ln.moved.is_some_and(|t| now.duration_since(t) > Duration::from_secs(1));
                        judge_word(d, ln.user.as_deref().unwrap_or(""), ln.delay_s.unwrap_or(0.0), frozen)
                    } else if silent {
                        Verdict::NoSignal
                    } else {
                        Verdict::NoLtc
                    });
                }
                let v = verdict.unwrap_or(Verdict::Off);
                if ln.seen.is_none_or(|(s, _)| s != v) { ln.seen = Some((v, now)); }
                let held = ln.seen.map_or(Duration::ZERO, |(_, t)| now.duration_since(t));
                // Off, feedback and double are patches, not readings: they show at once.
                let hold = match v { Verdict::Off | Verdict::Feedback | Verdict::Double => Duration::ZERO, Verdict::Ok => HOLD_OK, _ => HOLD_FAULT };
                if held >= hold && ln.shown != Some(v) {
                    if ln.shown.is_some() && v != Verdict::Off {
                        wbs_log::info("ltc", &format!("M752D DRIVE {} LINE {}: {} ({})", d + 1, l + 1, v.word(), ln.source));
                    }
                    ln.shown = Some(v);
                }
                // ALARM OFF holds until the drive is all ok again.
                if g.lines.iter().all(|x| matches!(x.shown, None | Some(Verdict::Off) | Some(Verdict::Ok))) { g.alarm_off = false; }
            }
        }
    }
}

/// The faults of a drive now: the lines shown not ok (and patched).
fn faults(g: &Drive) -> usize {
    g.lines.iter().filter(|x| !matches!(x.shown, None | Some(Verdict::Off) | Some(Verdict::Ok))).count()
}

/// GET /api/ltc "cdd". Why: the face draws the drives and the FAILURE lamps from it.
pub fn status() -> Value {
    let ri = RATES.iter().position(|r| r.key == RATE_KEY).unwrap_or(3);
    let gen = Ltc::new(RATES[ri], SAMPLE_RATE);
    let tc = gen.label_at(day_sample(now_sample(), 0)).to_string();
    let v: Vec<Value> = drives()
        .iter()
        .enumerate()
        .map(|(d, m)| {
            let g = lock(m);
            let n = faults(&g);
            json!({
                "n": d + 1, "flow_id": drive_flow(d), "label": format!("LTC DRIVE {}", d + 1), "on": g.on,
                "tc": g.on.then(|| tc.clone()), "user": signature(d).hex(),
                "faults": n, "alarm": n > 0 && !g.alarm_off, "alarm_off": g.alarm_off,
                "lines": g.lines.iter().enumerate().map(|(l, x)| json!({
                    "n": l + 1, "source": x.source, "channel": x.channel, "label": x.label,
                    "state": x.shown.unwrap_or(if x.source.is_empty() { Verdict::Off } else { Verdict::NoSignal }).word(),
                    "delay_ms": x.delay_s.map(|s| (s * 1000.0).round()),
                    "tc": x.tc, "user": x.user,
                    "rms_dbfs": if x.rms > 0.0 { ((20.0 * x.rms.log10()) * 10.0).round() / 10.0 } else { -120.0 },
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({"drives": v, "hold_fault_s": HOLD_FAULT.as_secs(), "late_ms": LATE_S * 1000.0})
}

/// POST /api/ltc {"cdd": {...}}: a drive on or off, its ALARM OFF, or the patch of one of its lines.
pub fn post(m: &Map<String, Value>) -> Result<(), String> {
    let d = m.get("drive").and_then(Value::as_u64).filter(|d| (1..=DRIVES as u64).contains(d)).ok_or("cdd.drive: 1 or 2")? as usize - 1;
    let mut g = lock(&drives()[d]);
    if let Some(v) = m.get("on") { g.on = v.as_bool().ok_or("cdd.on: true | false")?; }
    if let Some(v) = m.get("alarm_off") { g.alarm_off = v.as_bool().ok_or("cdd.alarm_off: true | false")?; }
    if let Some(l) = m.get("line") {
        let l = l.as_u64().filter(|l| (1..=LINES as u64).contains(l)).ok_or("cdd.line: 1 … 16")? as usize - 1;
        let ln = &mut g.lines[l];
        if let Some(s) = m.get("source") { ln.source = s.as_str().ok_or("cdd.source: a flow id, or \"\"")?.to_string(); }
        if let Some(c) = m.get("channel") { ln.channel = c.as_u64().ok_or("cdd.channel: 0 …")? as usize; }
        ln.rev += 1;
    }
    drop(g);
    save();
    Ok(())
}

/// Gives each drive as a device (GET /api/plugins): it writes its flow and reads its returns.
pub fn devices() -> Vec<wbs_plugin::Device> {
    drives()
        .iter()
        .enumerate()
        .map(|(d, m)| {
            let g = lock(m);
            wbs_plugin::Device {
                id: format!("cdd-{}", d + 1),
                label: format!("M752D DRIVE {}", d + 1),
                kind: "timecode-distribution".into(),
                on: g.on,
                writes: g.on.then(|| drive_flow(d)).into_iter().collect(),
                reads: g.lines.iter().filter(|l| !l.source.is_empty()).map(|l| l.source.clone()).collect(),
                endpoints: vec!["/api/ltc#cdd".into()],
                extra: json!({"faults": faults(&g), "alarm_off": g.alarm_off}),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_return_tells_its_drive_and_its_delay() {
        let (one, two) = (signature(0).hex(), signature(1).hex());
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
        let r = RATES[RATES.iter().position(|r| r.key == RATE_KEY).unwrap()];
        let mut g = Ltc::new(r, SAMPLE_RATE);
        g.set_user(signature(1));
        let mut out = vec![0.0f64; SAMPLE_RATE as usize];
        g.fill(3600 * SAMPLES_PER_SECOND, &mut out);
        let mut dec = Decoder::new(SAMPLE_RATE);
        let words = dec.push(&out.iter().map(|v| *v as f32).collect::<Vec<_>>());
        assert!(words.len() > 20, "{} words", words.len());
        assert!(words.iter().all(|w| w.user == "CDD54002"));
        assert_eq!(words[5].tc.h, 1);
    }
}
