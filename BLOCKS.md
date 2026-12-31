# Block diagrams: LTC.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M752G Timecode Generators (TAI, 24 to 100 fps)

Read from: [rust/src/lib.rs](rust/src/lib.rs), [rust/src/writer.rs](rust/src/writer.rs), [rust/src/clock.rs](rust/src/clock.rs), [rust/src/plugin.rs](rust/src/plugin.rs), [module.json](module.json), [M452S-Generators rust/src/ltc.rs (git dependency)](https://github.com/WardBeckSystems/M452S-Generators.WBSps.ca/blob/main/rust/src/ltc.rs)

```mermaid
flowchart LR
    M752G__clock(["MXL CLOCK"])
    M752G__reference["TIME REFERENCE"]
    M752G__start{{"START"}}
    M752G__word["80 BIT WORD"]
    M752G__biphase(["BIPHASE ENCODE"])
    M752G__flows(["LTC FLOWS"])
    M752G__clock --> M752G__reference
    M752G__reference --> M752G__word
    M752G__word --> M752G__biphase
    M752G__biphase --> M752G__flows
    M752G__start -.-> M752G__word
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| MXL CLOCK | generator | TAI (International Atomic Time) in samples at 48 kHz; NTP (Network Time Protocol) status every 10 s, local offset every second | – |
| TIME REFERENCE | processor | UTC, the computer's local zone, or a chosen UTC offset; TAI without leap seconds at 100 fps only | – |
| START | switch | one switch for each of 22 generators; the 100 fps UTC and TAI ones are always on | `ltc/29df/computer/active` `ltc/29df/offset/active` `ltc/29df/utc/active` `ltc/59df/computer/active` `ltc/59df/offset/active` `ltc/59df/utc/active` `ltc/N/computer/active` `ltc/N/offset/active` `ltc/N/tai/active` `ltc/N/utc/active` |
| 80 BIT WORD | processor | SMPTE 12M: 24, 25, 29.97 DF, 30, 59.94 DF, 60 or 100 fps; above 30 the frame pairs or groups share a label | – |
| BIPHASE ENCODE | generator | biphase mark at half full scale, each sample the mean of 8 sub-samples | – |
| LTC FLOWS | output | mono wbs-ltc-<rate>-<reference>; its AES67 transmitter is switched with it | – |

## M752G SKOTEL Timecode Generator, SKOTEL

Read from: [rust/src/skotel.rs](rust/src/skotel.rs), [M452S-Generators rust/src/ltc.rs (git dependency)](https://github.com/WardBeckSystems/M452S-Generators.WBSps.ca/blob/main/rust/src/ltc.rs)

```mermaid
flowchart LR
    M752G_SKOTEL__controls[["SKOTEL KEYS"]]
    M752G_SKOTEL__counter(["TIME COUNTER"])
    M752G_SKOTEL__user["USER BITS"]
    M752G_SKOTEL__encode(["LTC ENCODE"])
    M752G_SKOTEL__flow(["SKOTEL FLOW"])
    M752G_SKOTEL__controls -.-> M752G_SKOTEL__counter
    M752G_SKOTEL__counter --> M752G_SKOTEL__encode
    M752G_SKOTEL__encode --> M752G_SKOTEL__flow
    M752G_SKOTEL__controls -.-> M752G_SKOTEL__user
    M752G_SKOTEL__user --> M752G_SKOTEL__encode
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| SKOTEL KEYS | control | power, run, mode, start time, user bits and zone; two units | – |
| TIME COUNTER | generator | counts from the set start time on the TAI clock; stopped, it repeats the held frame | – |
| USER BITS | processor | none for time; the date of the zone (SMPTE 309M) for date or st309 | – |
| LTC ENCODE | generator | LINE mode 30 fps; DROP and COLOR modes 29.97 drop frame | – |
| SKOTEL FLOW | output | mono wbs-ltc-skotel and wbs-ltc-skotel-2 | – |

## M752R Timecode Reader

Read from: [rust/src/reader.rs](rust/src/reader.rs), [M452S-Generators rust/src/ltc.rs (git dependency)](https://github.com/WardBeckSystems/M452S-Generators.WBSps.ca/blob/main/rust/src/ltc.rs)

```mermaid
flowchart LR
    M752R__input(["SOURCE CHANNEL"])
    M752R__decode>"LTC DECODER"]
    M752R__levels>"PEAK RMS SCOPE"]
    M752R__lock>"LOCK"]
    M752R__compare>"COMPARE A B"]
    M752R__api(["READING"])
    M752R__input --> M752R__decode
    M752R__decode --> M752R__lock
    M752R__lock --> M752R__api
    M752R__input --> M752R__levels
    M752R__levels --> M752R__api
    M752R__lock --> M752R__compare
    M752R__compare --> M752R__api
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| SOURCE CHANNEL | input | one channel of the picked flow (default TC100 UTC), read every 20 ms; six readers | – |
| LTC DECODER | detector | biphase mark and the sync word give time, user bits, flags and parity; the frame rate heard | – |
| PEAK RMS SCOPE | meter | peak, RMS (root mean square) and 480 samples of the wave | – |
| LOCK | detector | locked while a word is under 250 ms old | – |
| COMPARE A B | detector | readers 1 and 2: the difference in seconds and frames, averaged over 1 s | – |
| READING | output | in /api/ltc | – |

## M752D Clock Distribution Driver

Read from: [rust/src/cdd.rs](rust/src/cdd.rs), [M452S-Generators rust/src/ltc.rs (git dependency)](https://github.com/WardBeckSystems/M452S-Generators.WBSps.ca/blob/main/rust/src/ltc.rs)

```mermaid
flowchart LR
    M752D__clock(["MXL CLOCK"])
    M752D__encode(["SIGNED LTC"])
    M752D__drive(["DRIVE FLOW"])
    M752D__returns(["16 RETURNS"])
    M752D__decode>"LTC DECODERS"]
    M752D__judge>"LINE VERDICT"]
    M752D__hold["ALARM HOLD"]
    M752D__alarm(["LINE ALARM"])
    M752D__clock --> M752D__encode
    M752D__encode --> M752D__drive
    M752D__returns --> M752D__decode
    M752D__decode --> M752D__judge
    M752D__judge --> M752D__hold
    M752D__hold --> M752D__alarm
    M752D__clock -.-> M752D__judge
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| MXL CLOCK | generator | UTC time of day from the TAI (International Atomic Time) clock | – |
| SIGNED LTC | generator | 30 fps with the drive number in the user bits; two drives | – |
| DRIVE FLOW | output | mono wbs-ltc-cdd-1 and -2, with their AES67 transmitters | – |
| 16 RETURNS | input | one channel of a flow for each line, sixteen lines a drive, read every 20 ms | – |
| LTC DECODERS | detector | a decoder for each return, and its RMS (root mean square) level | – |
| LINE VERDICT | detector | ok, no signal (under -60 dBFS), no LTC, feedback, double, cross, foreign, late (over 500 ms) or frozen (over 1 s) | – |
| ALARM HOLD | processor | a fault shows after 3 s, an ok after 1 s | – |
| LINE ALARM | output | the state of each line and the alarm, in /api/ltc | – |

## M752S NRC Time Signal

Read from: [rust/src/nrc.rs](rust/src/nrc.rs), [M452S-Generators rust/src/nrc.rs (git dependency)](https://github.com/WardBeckSystems/M452S-Generators.WBSps.ca/blob/main/rust/src/nrc.rs)

```mermaid
flowchart LR
    M752S__clock(["LOCAL TIME"])
    M752S__schedule[["PIP SCHEDULE"]]
    M752S__tone(["TONE GENERATOR"])
    M752S__flow(["NRC FLOW"])
    M752S__clock --> M752S__tone
    M752S__tone --> M752S__flow
    M752S__schedule -.-> M752S__tone
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| LOCAL TIME | generator | local seconds of the day from the TAI (International Atomic Time) clock | – |
| PIP SCHEDULE | control | each hour, or each minute: pips at seconds 40 to 49, silence, then the dash on the mark | – |
| TONE GENERATOR | generator | 785 Hz pips of 0.3 s and an 880 Hz dash of 1 s, level 0.25, 3 ms ramps | – |
| NRC FLOW | output | mono wbs-ltc-nrc, with its AES67 transmitter | – |

## M752A NRC Announcer

Read from: [rust/src/nrc_voice.rs](rust/src/nrc_voice.rs), [web/nrc-announcer.ts](web/nrc-announcer.ts)

```mermaid
flowchart LR
    M752A__mark[["NEXT MARK"]]
    M752A__sentence["SENTENCE"]
    M752A__speech(["ESPEAK VOICE"])
    M752A__resample["RESAMPLE 48K"]
    M752A__player["SPEAK AT 32"]
    M752A__flow(["VOICE FLOW"])
    M752A__page(["PAGE VOICE"])
    M752A__mark -.-> M752A__sentence
    M752A__sentence --> M752A__speech
    M752A__speech --> M752A__resample
    M752A__resample --> M752A__player
    M752A__player --> M752A__flow
    M752A__sentence --> M752A__page
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| NEXT MARK | control | the M752S mark, each hour or minute | – |
| SENTENCE | processor | At the tone, the time will be exactly hours and minutes | – |
| ESPEAK VOICE | generator | libespeak-ng in the Tap, on Linux; made 1 s before it is said | – |
| RESAMPLE 48K | processor | linear interpolation to 48 kHz, peak set to 0.25 | – |
| SPEAK AT 32 | delay | starts at second 32 of the last minute | – |
| VOICE FLOW | output | mono wbs-ltc-nrc-voice, with its AES67 transmitter | – |
| PAGE VOICE | output | the page says the same sentence with the browser's speechSynthesis (en-CA), not in a flow | – |

## M752G SC Subcarrier ÷1000 reference tone

Read from: [rust/src/subcarrier.rs](rust/src/subcarrier.rs)

```mermaid
flowchart LR
    M752G_SC__clock(["MXL CLOCK"])
    M752G_SC__on{{"ON"}}
    M752G_SC__oscillator(["SINE 3579.545 HZ"])
    M752G_SC__level[/"LEVEL"\]
    M752G_SC__flow(["SUBCARRIER FLOW"])
    M752G_SC__clock --> M752G_SC__oscillator
    M752G_SC__oscillator --> M752G_SC__level
    M752G_SC__level --> M752G_SC__flow
    M752G_SC__on -.-> M752G_SC__oscillator
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| MXL CLOCK | generator | phase taken from the sample number since the TAI (International Atomic Time) epoch | – |
| ON | switch | makes or closes the flow | `ltc/subcarrier/on` |
| SINE 3579.545 HZ | generator | 315000 / 88 Hz, the NTSC colour subcarrier divided by 1000 | – |
| LEVEL | gain | -80 to 0 dBFS, default -18 | `ltc/subcarrier/level` |
| SUBCARRIER FLOW | output | mono wbs-ltc-subcarrier, with its AES67 transmitter | – |
