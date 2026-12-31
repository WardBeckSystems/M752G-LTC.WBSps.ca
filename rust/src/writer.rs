// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The writer of the LTC (Linear Timecode) generators: one thread writes each active generator into its MXL (Media
//! eXchange Layer) flow.
//!
//! Why a separate file: the writing loop is one job, apart from the API (Application Programming Interface, lib.rs), the settings (store.rs) and the
//! clocks (clock.rs). lib.rs starts `write_loop` (in `start`).
//!
//! Each sample is a time. Sample `k` of the TAI (International Atomic Time) media clock (`k` / 48000 seconds after the TAI epoch) carries the timecode of
//! that instant in its reference. The writer puts it at its own ring position (wbs_mxl::write_planar_at). Nothing in
//! the loop blocks on input or output: the NTP (Network Time Protocol) state and the local offset come from clock.rs through atomics.

use serde_json::{json, Map};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use wbs_generators::ltc::{Ltc, RATES};
use wbs_mxl::{engine, MxlFlow};

use crate::{clocks, day_sample, flow_id, generator_of, label, now_sample, shift, GENERATORS, LAST_ERROR, MAXIMUM_BLOCK, RING_SECONDS, SAMPLE_RATE, SAMPLES_PER_SECOND};

/// One generator in the writing loop. Why: the loop keeps the encoder and the flow of each generator.
struct Generator {
    /// The index of the generator (lib.rs `generator_of`).
    generator: usize,
    /// The index of its rate in RATES.
    rate_index: usize,
    /// Its reference: utc, computer, offset or tai.
    reference: &'static str,
    ltc: Ltc,
    /// The flow while the generator is active (registered, its transmitter sends).
    flow: Option<Arc<MxlFlow>>,
}

/// Turns `generator` on or off.
///
/// - On: it makes and registers the flow, then turns on the transmitter.
/// - Off: it turns off the transmitter, then removes the flow.
///
/// Why: a generator runs only while its START key is on. The loop calls this only when a START key changed, not
/// for each block.
fn switch(generator: &mut Generator, on: bool) {
    let rate = RATES[generator.rate_index];
    let id = flow_id(&rate, generator.reference);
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
        let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), &id, &label(&rate, generator.reference), SAMPLE_RATE, 1, SAMPLES_PER_SECOND as usize * RING_SECONDS, 256, "generator"));
        flow.ensure_open();
        wbs_mxl::register_flow(flow.clone());
        generator.flow = Some(flow);
        transmitter(true);
        wbs_log::information("ltc", &format!("{} {} started ({id})", rate.model, generator.reference.to_uppercase()));
    } else if let Some(flow) = generator.flow.take() {
        transmitter(false);
        wbs_mxl::unregister_flow(&id);
        flow.close();
        wbs_log::information("ltc", &format!("{} {} stopped", rate.model, generator.reference.to_uppercase()));
    }
}

/// Runs the writer thread: it writes each active generator, sample by sample on the TAI clock, until the Tap stops.
///
/// Why: each sample of a flow carries the timecode of its own instant. A clock step starts again from now.
pub(crate) fn write_loop() {
    let mut generators: Vec<Generator> = (0..GENERATORS)
        .map(|generator| { let (rate_index, reference) = generator_of(generator); Generator { generator, rate_index, reference, ltc: Ltc::new(RATES[rate_index], SAMPLE_RATE), flow: None } })
        .collect();
    wbs_log::information("ltc", "LTC generators ready (48 kHz mono; each runs while its START is on)");
    let mut cursor = now_sample().saturating_sub(SAMPLES_PER_SECOND / 100);
    let mut block = vec![0.0f64; MAXIMUM_BLOCK as usize];
    loop {
        let now = now_sample();
        if now <= cursor || now - cursor > MAXIMUM_BLOCK * 4 {
            // The clock stepped (back, or far ahead): start again from now.
            if now.abs_diff(cursor) > MAXIMUM_BLOCK * 4 {
                *LAST_ERROR.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = format!("clock stepped {} ms", (now as i64 - cursor as i64) * 1000 / SAMPLES_PER_SECOND as i64);
                cursor = now.saturating_sub(SAMPLES_PER_SECOND / 100);
            }
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }
        let sample_count = (now - cursor).min(MAXIMUM_BLOCK) as usize;
        let shared = clocks();
        for generator in generators.iter_mut() {
            let on = shared.active[generator.generator].load(Ordering::Relaxed);
            if on != generator.flow.is_some() {
                switch(generator, on);
            }
            let Some(flow) = generator.flow.as_ref() else { continue };
            let out = &mut block[..sample_count];
            generator.ltc.fill(day_sample(cursor, shift(generator.rate_index, generator.reference)), out);
            wbs_mxl::write_planar_at(flow, cursor, &[out.to_vec()]);
        }
        cursor += sample_count as u64;
        std::thread::sleep(Duration::from_millis(5));
    }
}
