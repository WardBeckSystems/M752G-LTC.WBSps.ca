// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Makes one second of the 25 frames per second timecode that the M752G sends, and reads it back as the M752R does.
use wbs_generators::ltc::{Decoder, Ltc, RATES};

fn main() {
    let rate = RATES.iter().find(|candidate| candidate.key == "25").unwrap();
    let mut pcm = vec![0.0f64; wbs_ltc::SAMPLE_RATE as usize]; // one second, mono, 48 kilohertz
    Ltc::new(*rate, wbs_ltc::SAMPLE_RATE).fill(10 * 3600 * 48_000, &mut pcm); // from 10:00:00:00
    let pcm: Vec<f32> = pcm.iter().map(|sample| *sample as f32).collect();
    let words = Decoder::new(wbs_ltc::SAMPLE_RATE).push(&pcm);
    let last = words.last().expect("no timecode read");
    println!("{}: {} words read, the last is {}", wbs_ltc::flow_id(rate, "utc"), words.len(), last.tc);
    assert_eq!((last.tc.hours, last.tc.minutes, last.tc.seconds), (10, 0, 0));
}
