// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the LTC generators for the Tap host: the route /api/ltc, the devices, the signal path and the
//! parameters.
//!
//! Why a separate file: the host contract is one job, apart from the generators (lib.rs). lib.rs re-exports `plug`,
//! and the Tap host calls it when it starts.

use wbs_plugin::reply::loads_obj;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The LTC plugin. Why: the host calls the `Plugin` trait on one object for each plugin.
struct LtcPlugin;

impl Plugin for LtcPlugin {
    wbs_plugin::endpoints!();
    /// Gives the plugin name "ltc". Why: the host logs and lists the plugin by this name.
    fn name(&self) -> &'static str {
        "ltc"
    }

    /// Gives the generators and the readers (lib.rs `devices`). Why: the devices list shows them.
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }

    /// Answers GET /api/ltc. Why: the face polls the state of the rack.
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/ltc" => Some(Ok(json_reply(&crate::status()))),
            _ => None,
        }
    }

    /// Answers POST /api/ltc. Why: the face and the parameters send their changes.
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/ltc" => Some(loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v))),
            _ => None,
        }
    }
}

/// Connects the LTC generators to the host: the plugin, the signal path and the parameters. The generators start 3 s
/// later.
///
/// Why: the Tap host calls this function when it starts. The 3 s wait lets the MXL engine come up first.
pub fn plug() {
    wbs_plugin::register(&LtcPlugin);
    wbs_plugin::path::provide(hop);
    wbs_plugin::shape::declare(&APP);
    wbs_plugin::shape::declare(&NRC);
    wbs_plugin::shape::declare(&CDD);
    wbs_plugin::params::declare(params());
    wbs_plugin::spawn_named("ltc-start", || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// Gives the signal path of the flow of an LTC generator (wbs_plugin::path): the clock that it reads and the code
/// that it writes. The generator is its origin ("generator: M752G LTC <rate> <ref>"), so the signal map (XTM #25)
/// has an edge back to an origin.
///
/// Why: the signal path view shows where a timecode flow comes from.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    if !flow.starts_with("wbs-ltc-") {
        return None;
    }
    if flow == crate::subcarrier::FLOW {
        return Some(crate::subcarrier::hop());
    }
    let st = crate::status();
    for r in st["rates"].as_array()? {
        for g in r["gens"].as_array()? {
            if g["flow_id"] != flow {
                continue;
            }
            let rf = g["ref"].as_str().unwrap_or("");
            let clock = match rf {
                "utc" => "the MXL clock (PTP / TAI), shown as UTC".to_string(),
                "computer" => "the MXL clock (PTP / TAI), at this computer's local time zone".to_string(),
                "tai" => "the MXL clock (PTP / TAI), TAI with no leap seconds".to_string(),
                _ => format!("the MXL clock (PTP / TAI), UTC offset {}", crate::offset_text(r["offset_s"].as_i64().unwrap_or(0))),
            };
            let name = r["name"].as_str().unwrap_or("");
            return Some(
                Hop::new().origin(format!("generator: M752G LTC {name} {rf}")).step(format!("M752G LTC generator: SMPTE 12M linear timecode at {name}, read off {clock}, mono 48 kHz")),
            );
        }
    }
    None
}

/// Gives the START keys of the LTC generators as parameters: ltc/<rate key>/<ref>/active, for each rate × reference
/// (and TAI on its rate).
///
/// Why: the registry (wbs_plugin::params) gives the keys to IS-07, IS-12, the API card and LOGIC. The OFFSET takes
/// whole seconds from a list, so it stays only on /api/ltc.
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    const M: &str = "ltc";
    const A: &str = "/api/ltc";
    let mut v = Vec::new();
    for (i, r) in wbs_generators::ltc::RATES.iter().enumerate() {
        let refs: Vec<&str> = crate::REFERENCES.iter().copied().chain((i == crate::TAI_RATE).then_some("tai")).collect();
        for (j, rf) in refs.into_iter().enumerate() {
            let key = r.key;
            v.push(Param::boolean(M, format!("ltc/{}/{rf}/active", key.to_lowercase()), format!("{} · START", crate::label(r, rf)))
                .read(A, format!("/rates/{i}/gens/{j}/active")).write(A, format!(r#"{{"key": "{key}", "ref": "{rf}", "active": $v}}"#)));
        }
    }
    // SC ÷1000 (subcarrier.rs): ON and its LEVEL, as the other outputs are reached (IS-07, IS-12, the API card, LOGIC).
    let (lowest, highest) = crate::subcarrier::LEVEL_RANGE_DBFS;
    v.push(Param::boolean(M, "ltc/subcarrier/on", "LTC SC ÷1000 · ON").read(A, "/subcarrier/on").write(A, r#"{"subcarrier": {"on": $v}}"#));
    v.push(Param::number(M, "ltc/subcarrier/level", "LTC SC ÷1000 · LEVEL", lowest, highest, "dB", 0.5).read(A, "/subcarrier/level_dbfs").write(A, r#"{"subcarrier": {"level_dbfs": $v}}"#));
    v
}

/// Tests of the parameters.
#[cfg(test)]
mod tests {
    /// The path of an OFFSET generator follows its offset: a new pick from the red list shows in it, and the old one
    /// leaves it. (No ltc.json is written: the offset is set on the clocks as `post` sets it, without `save`.)
    #[test]
    fn the_path_follows_its_source() {
        use std::sync::atomic::Ordering;
        let i = wbs_generators::ltc::RATES.iter().position(|r| r.key == "25").unwrap();
        let flow = crate::flow_id(&wbs_generators::ltc::RATES[i], "offset");
        let words = || super::hop(&flow).unwrap().steps.join(" | ");
        let was = crate::clocks().offset[i].load(Ordering::Relaxed);
        crate::clocks().offset[i].store(19_800, Ordering::Relaxed);
        let india = words();
        assert!(india.contains("UTC offset +05:30"), "{india}");
        crate::clocks().offset[i].store(-12_600, Ordering::Relaxed);
        let newfoundland = words();
        assert!(newfoundland.contains("UTC offset -03:30") && !newfoundland.contains("+05:30"), "{newfoundland}");
        crate::clocks().offset[i].store(0, Ordering::Relaxed);
        assert!(words().contains("UTC offset ±00:00"), "{}", words());
        crate::clocks().offset[i].store(was, Ordering::Relaxed);
        // the UTC generator of the rate does not follow the offset
        assert!(!super::hop(&crate::flow_id(&wbs_generators::ltc::RATES[i], "utc")).unwrap().steps[0].contains("offset"));
    }

    /// The path of SC ÷1000 (the NTSC (National Television System Committee) colour subcarrier ÷ 1000) says how it is
    /// made, and follows its LEVEL. (The level is put back after: subcarrier.json is written as `post` writes it.)
    #[test]
    fn the_subcarrier_path_follows_its_level() {
        use serde_json::json;
        let words = || super::hop(crate::subcarrier::FLOW).unwrap().steps.join(" | ");
        let was = crate::status()["subcarrier"].clone();
        let level = |level: f64| {
            let mut change = serde_json::Map::new();
            change.insert("level_dbfs".into(), json!(level));
            crate::subcarrier::post(&change).unwrap();
        };
        level(-24.0);
        let quieter = words();
        assert!(quieter.contains("Generated: NTSC colour subcarrier 3.579545 MHz ÷ 1000 = 3.579545 kHz sine"), "{quieter}");
        assert!(quieter.contains("-24 dBFS"), "{quieter}");
        level(-18.0);
        assert!(words().contains("-18 dBFS") && !words().contains("-24 dBFS"), "{}", words());
        level(was["level_dbfs"].as_f64().unwrap());
        assert_eq!(crate::status()["subcarrier"]["on"], was["on"]);
    }

    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let st = crate::status();
        for p in super::params() {
            let (_, ptr) = p.get.as_ref().unwrap();
            assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
            p.body(&serde_json::json!(0)).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

/// The timecode generators, as they declare themselves (plugin/src/shape.rs): the M752G's `wbs-ltc-<rate>-<ref>`
/// and SKOTEL flows; the M752S NRC time signal and the M752D drives have their own (the longest prefix wins).
///
/// Why: each application that makes MXL flows declares its name, model and domain (the SDP contract).
static APP: wbs_plugin::shape::App = wbs_plugin::shape::App {
    name: "LTC",
    model: "M752G",
    domain: wbs_plugin::shape::Domain::Timing,
    flows: &["wbs-ltc-"],
};
/// The M752S NRC time signal.
static NRC: wbs_plugin::shape::App = wbs_plugin::shape::App {
    name: "NRC",
    model: "M752S",
    domain: wbs_plugin::shape::Domain::Timing,
    flows: &[crate::nrc::FLOW],
};
/// The M752D clock distribution driver's drives.
static CDD: wbs_plugin::shape::App = wbs_plugin::shape::App {
    name: "CDD",
    model: "M752D",
    domain: wbs_plugin::shape::Domain::Timing,
    flows: &["wbs-ltc-cdd-"],
};

#[cfg(test)]
mod shape_tests {
    /// Its flows are known by its application.
    #[test]
    fn it_declares_itself() {
        for a in [&super::APP, &super::NRC, &super::CDD] {
            wbs_plugin::shape::declare(a);
        }
        let of = |f: &str| wbs_plugin::shape::app_of(f).map(|a| (a.name, a.model, a.domain));
        let t = wbs_plugin::shape::Domain::Timing;
        assert_eq!(of(crate::ALWAYS_FLOW), Some(("LTC", "M752G", t)));
        assert_eq!(of(crate::skotel::FLOWS[1]), Some(("LTC", "M752G", t)));
        assert_eq!(of(crate::nrc::FLOW), Some(("NRC", "M752S", t)));
        assert_eq!(of(crate::subcarrier::FLOW), Some(("LTC", "M752G", t)));
        assert_eq!(of(&crate::cdd::drive_flow(0)), Some(("CDD", "M752D", t)));
    }
}
