# M752G and M752R: the timecode generators and the timecode reader

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M752G Timecode Generators (TAI, 24 to 100 fps)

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

### M752G SKOTEL Timecode Generator, SKOTEL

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

### M752R Timecode Reader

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

### M752D Clock Distribution Driver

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

### M752S NRC Time Signal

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

### M752A NRC Announcer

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

### M752G SC Subcarrier ÷1000 reference tone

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

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M752G Timecode Generator, TAI** | THE MXL CLOCK AS TIMECODE, 100 FPS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 24 fps** | SMPTE TIMECODE AT 24 FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 25 fps** | SMPTE TIMECODE AT 25 FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 29.97 DF fps** | SMPTE TIMECODE AT 29.97 DF FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 30 fps** | SMPTE TIMECODE AT 30 FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 59.94 DF fps** | SMPTE TIMECODE AT 59.94 DF FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 60 fps** | SMPTE TIMECODE AT 60 FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, 100 fps** | SMPTE TIMECODE AT 100 FPS, THREE CLOCKS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752G Timecode Generator, SKOTEL** | TIMECODE FROM A START TIME YOU SET | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752R Timecode Reader** | READS AND COMPARES TWO TIMECODES | [#tcreaders](https://xtm.wbsps.ca/#tcreaders) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752D Clock Distribution Driver** | SENDS LTC OUT, WATCHES SIXTEEN RETURNS | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
| **M752S NRC Time Signal** | PIPS, TEN SECONDS OF SILENCE, THE TONE ON THE MARK | [#ltc](https://xtm.wbsps.ca/#ltc) | new; from [M752](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M752-Strobe-Generator) | [wbs-ltc](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M752G** makes SMPTE timecode (LTC), a clock that travels as sound. The **M752R** reads it and compares two of them.
Use them to give recorders, editors and cameras the same time.

- The XTM shows them as the **LTC** bucket, in the **SYNCHRONIZATION** drop-up of the footer.
- The **M752R** modules are in **ANALYZERS ▸ TIMECODE READERS**: one with two receivers, and four with one receiver.
- The LTC bucket also has the **M752D** clock distribution driver and the **M752S** NRC (National Research Council Canada) time signal.
- The Ward-Beck Audio Tap runs them (`/api/ltc`, crate `wbs-ltc`).
- The user asked for them (user, 2026-12-06: "LTC generators TC24 TC25 TC29 TC30 TC59 TC60 TC100 … take a 1PPS from
  the NTP generator and create new mono transmitters … 3 generators per LTC frequency: UTC, Computer time and OFFSET
  for the user to specify from a red list").

Seven rates (TC24 TC25 TC29 TC30 TC59 TC60 TC100) × three references (UTC, computer time, a user OFFSET) give 21 mono
48 kHz MXL flows `wbs-ltc-<rate>-<utc|computer|offset>`. Each flow has its own AES67 transmitter. TC100 TAI is the
22nd flow. The house timecode comes from the MXL clock.

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M752G Timecode Generator, TAI" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-24-fps.png" alt="The front of the M752G Timecode Generator, 24 fps" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-25-fps.png" alt="The front of the M752G Timecode Generator, 25 fps" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-29-97-df.png" alt="The front of the M752G Timecode Generator, 29.97 DF fps" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-30-fps.png" alt="The front of the M752G Timecode Generator, 30 fps" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-59-94-df.png" alt="The front of the M752G Timecode Generator, 59.94 DF fps" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-60-fps.png" alt="The front of the M752G Timecode Generator, 60 fps" height="420">
<img src="docs/front-m752g-smpte-ltc-gen-100-fps.png" alt="The front of the M752G Timecode Generator, 100 fps" height="420">
<img src="docs/front-m752g-time-code-generator.png" alt="The front of the M752G Timecode Generator, SKOTEL" height="420">
<img src="docs/front-m752r.png" alt="The front of the M752R Timecode Reader" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LTC in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M752G for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#ltc](https://xtm.wbsps.ca/#ltc) and [#tcreaders](https://xtm.wbsps.ca/#tcreaders). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

**M752G Timecode Generator, TAI**

1. WATCH RUN. It is always on.
2. WATCH LEAP: how far atomic time leads.
3. WATCH TAI count.

**M752G Timecode Generator, 24 fps, M752G Timecode Generator, 25 fps, M752G Timecode Generator, 29.97 DF fps, M752G Timecode Generator, 30 fps, M752G Timecode Generator, 59.94 DF fps and M752G Timecode Generator, 60 fps**

1. PUSH RUN at UTC, COMPUTER TIME or OFFSET.
2. PICK the zone on the OFFSET screen.
3. TURN speakers down: timecode is a loud buzz.
4. PUSH LISTEN once: a warning shows.
5. PUSH LISTEN again to hear the code.
6. WATCH the big frame digits count.

**M752G Timecode Generator, 100 fps**

1. WATCH RUN at UTC. It is always on.
2. PUSH RUN at COMPUTER TIME or OFFSET.
3. PICK the zone on the OFFSET screen.
4. TURN speakers down: timecode is a loud buzz.
5. PUSH LISTEN once: a warning shows.
6. PUSH LISTEN again to hear the code.
7. WATCH the big frame digits count.

**M752G Timecode Generator, SKOTEL**

1. PUSH POWER if the digits are dark.
2. TURN the wheels to the start time.
3. TURN the red knob to LINE.
4. PUSH SET TIME to load the wheels.
5. SET the toggle to RUN.
6. WATCH the FRAME digits count.

**M752R Timecode Reader**

1. PICK the timecode at RECEIVER.
2. WATCH LOCK light. RATE shows the rate.
3. PICK another timecode at RECEIVER 2.
4. WATCH OFFSET 2 - 1: the difference.
5. PUSH POP OUT for a big screen.
6. WATCH TIMECODE count in green.

**M752D Clock Distribution Driver**

1. PUSH DRIVE: its timecode goes out.
2. PUSH a FAILURE lamp to pick a line.
3. PICK what comes back at RETURN.
4. PUSH ALARM OFF to quiet the alarm.
5. WATCH the lamp: green ok, red a fault.

**M752S NRC Time Signal**

1. PUSH HOUR or MINUTE: where the mark is.
2. PUSH ON: its flow goes out.
3. SOUND CARD lit: this computer plays the person and the tones, mixed.
4. WATCH TO THE MARK count down.
<!-- /made:use -->

## Controls

| Control | What it does |
|---|---|
| RUN | Starts or stops one generator: its flow and its transmitter. The lamp is lit while they run. TC100 UTC and TC100 TAI always run. Without the Tap, RUN is dim. |
| OFFSET | The red pick of the OFFSET generator: UTC plus a zone offset from the list. |
| UTC lamp | Lit while NTP is synchronized. |
| LISTEN | Makes the LTC of the generator in the browser (`web/ltc-speaker.ts`, no Tap necessary) and plays it on the speakers of this computer at −20 dBFS. LTC is a loud, harsh buzz: the first push shows a warning on the generator (yellow, blinking LOUD! / AGAIN). A second push within 6 s plays. A push while it plays stops it. |
| RECEIVER, RECEIVER 2 (M752R) | The flow that each receiver reads: the started LTC first, then the other flows. The default is TC100 UTC. |

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M752G | out | `wbs-ltc-<n>-tai` | – | 100 Hz |
| M752G | out | `wbs-ltc-<n>-utc` | – | 24 Hz |
| M752G | out | `wbs-ltc-<n>-utc` | – | 25 Hz |
| M752G | out | `wbs-ltc-29df-utc` | – | 29df Hz |
| M752G | out | `wbs-ltc-<n>-utc` | – | 30 Hz |
| M752G | out | `wbs-ltc-59df-utc` | – | 59df Hz |
| M752G | out | `wbs-ltc-<n>-utc` | – | 60 Hz |
| M752G | out | `wbs-ltc-<n>-utc` | – | 100 Hz |
| M752G | out | `wbs-ltc-skotel` | – | – |
| M752R | in | `wbs-ltc-<n>-utc` | – | – |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `ltc/24/utc/active` is `GetLtc24UtcActive` and `SetLtc24UtcActive`; by OSC, the address `/ltc/24/utc/active`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/ltc`**

```json
{
  "running": true,
  "ntp": { "synchronized": false, "pps": false },
  "local_offset_s": 0,
  "offsets": [{ "s": -43200, "label": "-12:00" }, "… 37 more"],
  "error": "clock stepped 22502 ms",
  "rates": [
    { "key": "24", "model": "TC24", "fps": 24, "name": "24", "drop": false, "…": "2 more keys" },
    "… 6 more"
  ],
  "reader": {
    "source": "wbs-ltc-100-utc",
    "channel": 0,
    "label": "LTC 100 UTC",
    "channels": 1,
    "locked": true,
    "tc": "15:21:15:78",
    "rate": "100",
    "drop": false,
    "…": "11 more keys"
  },
  "reader2": {
    "source": "wbs-ltc-100-utc",
    "channel": 0,
    "label": "LTC 100 UTC",
    "channels": 1,
    "locked": true,
    "tc": "15:21:15:78",
    "rate": "100",
    "drop": false,
    "…": "11 more keys"
  },
  "compare": {
    "locked": true,
    "a": true,
    "b": true,
    "offset_s": -0.002753,
    "offset_frames": -0.28,
    "fps": 100
  },
  "skotel": {
    "flow_id": "wbs-ltc-skotel",
    "label": "M752G SKOTEL",
    "active": false,
    "run": false,
    "mode": "line",
    "show": "time",
    "user": "00000000",
    "tc": "00:00:00:00"
  }
}
```

**`POST /api/ltc`**. The answer is the new state, as `GET` gives it.

```jsonc
{"key":"24","ref":"utc","active":false}
{"key":"24","ref":"computer","active":false}
```
<!-- /made:api -->

```
GET  /api/ltc   {running, ntp: {synchronized, pps}, local_offset_s, offsets: [{s, label}], error, rates: [{key, model,
                 fps, name, drop, offset_s, gens: [{ref, flow_id, label, tc, shift_s, locked, active}]}], reader,
                 reader2, compare, skotel}
POST /api/ltc   {"key": "29df", "offset_s": 19800}               the OFFSET of that rate
POST /api/ltc   {"key": "29df", "ref": "utc", "active": true}    start or stop one generator
POST /api/ltc   {"reader": {"source": "<flow id>", "channel": 0}} M752R receiver 1 ("reader2": receiver 2)
POST /api/ltc   {"reader3": {"source": "<flow id>", "channel": 0}}  also "reader4" … "reader6"
POST /api/ltc   {"skotel": {"power", "run", "mode", "from_s", "show", "zone_min"}}  the SKOTEL ("skotel2": the second one)
POST /api/ltc   {"cdd": {"drive": 1, "on": true}}                M752D: a drive (1 or 2) on or off
POST /api/ltc   {"cdd": {"drive": 1, "alarm_off": true}}         M752D: silence the alarm of a drive
POST /api/ltc   {"cdd": {"drive": 1, "line": 3, "source": "<flow id>", "channel": 0}}  a return line (1 … 16)
POST /api/ltc   {"nrc": {"on": true, "minute": false}}           M752S: ON; a mark each minute or each hour
POST /api/ltc   {"subcarrier": {"on": true, "level_dbfs": -18}}  SC ÷1000: a 3579.545 Hz sine
```

`GET /api/ltc` also gives `reader3` … `reader6`, `skotel2`, `cdd`, `nrc` and `subcarrier`.

The Tap keeps the settings beside its log, in `ltc.json`, `cdd.json`, `nrc.json`, `subcarrier.json`,
`ltc-reader.json` and `ltc-reader-2.json` … `ltc-reader-6.json`. The parameters
`ltc/<rate key>/<ref>/active` give RUN to IS-07, IS-12, the API card and LOGIC. `ltc/subcarrier/on` and
`ltc/subcarrier/level` do the same for SC ÷1000.

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `ltc/<n>/utc/active`, n = 24, 25, 30, 60, 100 | LTC 24 UTC · START | bool | true, false | – | – | get, set |
| `ltc/<n>/computer/active`, n = 24, 25, 30, 60, 100 | LTC 24 COMPUTER · START | bool | true, false | – | – | get, set |
| `ltc/<n>/offset/active`, n = 24, 25, 30, 60, 100 | LTC 24 OFFSET · START | bool | true, false | – | – | get, set |
| `ltc/29df/utc/active` | LTC 29.97 DF UTC · START | bool | true, false | – | – | get, set |
| `ltc/29df/computer/active` | LTC 29.97 DF COMPUTER · START | bool | true, false | – | – | get, set |
| `ltc/29df/offset/active` | LTC 29.97 DF OFFSET · START | bool | true, false | – | – | get, set |
| `ltc/59df/utc/active` | LTC 59.94 DF UTC · START | bool | true, false | – | – | get, set |
| `ltc/59df/computer/active` | LTC 59.94 DF COMPUTER · START | bool | true, false | – | – | get, set |
| `ltc/59df/offset/active` | LTC 59.94 DF OFFSET · START | bool | true, false | – | – | get, set |
| `ltc/<n>/tai/active`, n = 100 | LTC 100 TAI · START | bool | true, false | – | – | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-ltc`](https://github.com/WardBeckSystems/M752G-LTC.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `fn plug()` | Connects the LTC generators to the host: the plugin, the signal path and the parameters. |
| `const SAMPLE_RATE: u32 = 48_000` | The sample rate of each LTC flow, in hertz. |
| `const REFERENCES: [&str; 3] = ["utc", "computer", "offset"]` | The three references of a rate. |
| `const OFFSETS_MINUTES: [i64; 38]` | The zone offsets of the OFFSET red list, in minutes (UTC-12:00 … UTC+14:00, with the half and three-quarter hours). |
| `fn flow_id(rate: &Rate, reference: &str) -> String` | Gives the flow id of a generator: "wbs-ltc-&lt;rate key>-&lt;ref>". |
| `fn offset_text(seconds: i64) -> String` | Gives an offset in seconds as text: "+05:30", "-03:30", "±00:00". |
| `fn label(rate: &Rate, reference: &str) -> String` | Gives the label of a flow: "LTC 29.97 DF UTC", "LTC 25 COMPUTER", "LTC 30 OFFSET". |
| `fn transmitter_slot(flow_id: &str) -> Option<usize>` | Gives the index of the AES67 group of a generator: .161 … .181, rate by rate, UTC / COMPUTER / OFFSET; TC100 TAI .182. |
| `const TAI_GENERATOR: usize = RATES.len() * 3` | The index of the TAI generator: TC100 on TAI, with no leap seconds (the MXL clock itself). |
| `const TAI_RATE: usize = 6` | The index of the rate of the TAI generator in RATES (TC100). |
| `fn generator_of(generator: usize) -> (usize, &'static str)` | Gives the rate (an index into RATES) and the reference of generator `k`. |
| `fn start()` | Starts the side thread of the clocks, the writer, the TCG-80 and the readers (one time). |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the devices of the LTC bucket (GET /api/plugins): each generator (seven rates × UTC / COMPUTER / OFFSET, then TC100 TAI), the SKOTEL TCG-80, then the two … |
| `fn status() -> Value` | GET /api/ltc: the clocks, the offsets, each rate with its generators, the readers, the comparison and the TCG-80. |
| `const ALWAYS: usize = 6 * 3` | The index of TC100 UTC (100 fps, UTC). |
| `const ALWAYS_FLOW: &str = "wbs-ltc-100-utc"` | The flow id of TC100 UTC. |
| `fn post(request: &Map<String, Value>) -> Result<Value, String>` | POST /api/ltc: changes the TCG-80, a reader, a START or an OFFSET, and gives the new status. - {"skotel": {...}} or {"skotel2": {...}}: a TCG-80 (skotel.rs). - … |

### Face

<details>
<summary>43 exports</summary>

| Export | File | What it is |
|---|---|---|
| `cddHtml(driveIndex)` | [web/CDD.ts](web/CDD.ts) | Gives the HTML of DRIVE `driveIndex` (from 0). |
| `cddRackHtml()` | [web/CDD.ts](web/CDD.ts) | Gives the two drives, bucket 2 of the LTC bucket. |
| `paintCdd(root)` | [web/CDD.ts](web/CDD.ts) | Draws the screens of both drives: the drive's time, the picked line's verdict and delay, the alarm. |
| `wireCdd(element, redraw)` | [web/CDD.ts](web/CDD.ts) | Wires the keys, the lamps and the RETURN picks. |
| `cddShape(state)` | [web/CDD.ts](web/CDD.ts) | Gives the shape of the M752D for the poll: what changes the HTML (not the times). |
| `routeClockReturns(flowIds)` | [web/CDD.ts](web/CDD.ts) | Routes the output of each clock that is patched to a return line of the M752D: each flow in `flowIds` takes the first free line of drive 1, then drive 2 … |
| `mxlHtml()` | [web/MXL.ts](web/MXL.ts) | Gives the HTML (HyperText Markup Language) of the MXL clock module. |
| `paintMxl(root)` | [web/MXL.ts](web/MXL.ts) | Draws the TAI timecode at each frame, and LEAP one time. |
| `nrcHtml()` | [web/NRC.ts](web/NRC.ts) | Gives the HTML (HyperText Markup Language) of the M752S. |
| `paintNrc(root)` | [web/NRC.ts](web/NRC.ts) | Draws the countdown and the lamp, each frame while the bucket shows. |
| `wireNrc(element, redraw)` | [web/NRC.ts](web/NRC.ts) | Wires the keys, and starts the speakers on the first click on the page. |
| `nrcShape(state)` | [web/NRC.ts](web/NRC.ts) | The shape of the M752S for the poll: what changes the HTML. |
| `const UNITS` | [web/SKOTEL.ts](web/SKOTEL.ts) | The number of units. |
| `skotelHtml()` | [web/SKOTEL.ts](web/SKOTEL.ts) | Gives the HTML (HyperText Markup Language) of every TCG-80, side by side. |
| `paintSkotel(root)` | [web/SKOTEL.ts](web/SKOTEL.ts) | Draws the banks and the `VL` lamp at each frame while the bucket shows. |
| `wireSkotel(root, redraw)` | [web/SKOTEL.ts](web/SKOTEL.ts) | Connects the controls of the TCG-80 one time on the bucket. |
| `pick(readerIndex)` | [web/TCR.ts](web/TCR.ts) | Gives the RECEIVER pick of receiver `readerIndex`: the started LTC first, then the other flows. |
| `const tcrExtra` | [web/TCR.ts](web/TCR.ts) | The raw audio on the circuit board of TC-R (hold the model number): what receiver 1 hears. |
| `tcrHtml()` | [web/TCR.ts](web/TCR.ts) | Gives the HTML of the TC-R module. |
| `paintTcr(root)` | [web/TCR.ts](web/TCR.ts) | Draws what the Tap read: the anchors, the offset, RATE, USER, the lamps, the level, the scope and the bits. |
| `runTcr(root)` | [web/TCR.ts](web/TCR.ts) | Draws the predicted label of each receiver at each frame (only the half that changed). |
| `singleReaderHtml(readerIndex)` | [web/TCR.ts](web/TCR.ts) | Gives the single-input M752R of receiver `readerIndex` (2 … 5): one pick, its timecode, its rate and its bits. |
| `paintSingleReaders(root)` | [web/TCR.ts](web/TCR.ts) | Draws what each single-input M752R read. |
| `class LtcView` | [web/index.ts](web/index.ts) | The view of the LTC bucket: the MXL clock, the seven rates and the SKOTEL. |
| `const speaker` | [web/ltc-speaker.ts](web/ltc-speaker.ts) | The one speaker of the page. |
| `const readerOf` | [web/ltc.ts](web/ltc.ts) | Gives one reader of a state. |
| `compareText(comparison)` | [web/ltc.ts](web/ltc.ts) | Gives an offset as text: frames to two places, and milliseconds. |
| `const REFERENCES` | [web/ltc.ts](web/ltc.ts) | The three references of each rate, in the order of the modules. |
| `const ltc` | [web/ltc.ts](web/ltc.ts) | The one client of the LTC bucket. |
| `class ReadersView` | [web/readers.ts](web/readers.ts) | The view of the timecode readers. |
| `const tcSplitHtml` | [web/tc-split.ts](web/tc-split.ts) | Gives the markup of a split screen, with `attr` on its outer span. |
| `paintTcSplit(element, text, ink)` | [web/tc-split.ts](web/tc-split.ts) | Writes `text` into a split screen: `HH:MM:SS:` on the left, the two frame digits on the right. |
| `const TCR_PAGE` | [web/tcr-page.ts](web/tcr-page.ts) | True on the address …/tcr or ?tcr. |
| `mountTcrPage()` | [web/tcr-page.ts](web/tcr-page.ts) | Replaces the console with the big reader. |
| `popOutTcr(compare)` | [web/tcr-page.ts](web/tcr-page.ts) | Opens the pop-out in its own window: M752R, or TCRC (the compare). |
| `const TCRC_PAGE` | [web/tcr-page.ts](web/tcr-page.ts) | True on the address …/tcrc or ?tcrc. |
| `mountTcrcPage()` | [web/tcr-page.ts](web/tcr-page.ts) | Replaces the console with the TCRC page. |
| `const RATES` | [web/timecode.ts](web/timecode.ts) | The seven rates as the Tap has them: key, model, frames each second as a ratio, drop frame. |
| `const separatorOf` | [web/timecode.ts](web/timecode.ts) | Gives the mark before the frames: ';' for drop frame, '.' at 100 frames per second, else ':'. |
| `const tcText` | [web/timecode.ts](web/timecode.ts) | Gives `HH:MM:SS:FF` of a reader with the correct mark before the frames. |
| `label(rate, daySeconds)` | [web/timecode.ts](web/timecode.ts) | Gives the label of the instant `daySeconds` seconds after midnight (the ltc::label of the Tap). |
| `daySecondsOf(rate, tc)` | [web/timecode.ts](web/timecode.ts) | Gives the seconds after midnight of a label (for drop frame, without the skipped labels). |
| `offsetText(seconds)` | [web/timecode.ts](web/timecode.ts) | Gives an offset as text: "+05:30", "-03:30", "±00:00" (the offset_text of the Tap). |

</details>

`data-*` handles (the code looks for them): `data-bits`, `data-cdd-alarm`, `data-cdd-alarm-off`, `data-cdd-drive`, `data-cdd-line`, `data-cdd-ms`, `data-cdd-rx`, `data-cdd-say`, `data-cdd-tc`, `data-ff`, `data-ltc-big`, `data-ltc-div`, `data-ltc-listen`, `data-ltc-lock`, `data-ltc-offset`, `data-ltc-rx`, `data-ltc-start`, `data-ltc-subcarrier`, `data-ltc-subcarrier-level`, `data-ltc-warn`, `data-mxl`, `data-nrc-count`, `data-nrc-lamp`, `data-nrc-mark`, `data-nrc-mute`, `data-nrc-on`, `data-pre`, `data-s`, `data-shown`, `data-sk`, `data-sk-bank`, `data-sk-lamp`, `data-sk-unit`, `data-sk-wheel`, `data-tcr`, `data-tcr-lamp`, `data-tcr-pk`, `data-tcr-pop`, `data-tcr-rms`, `data-tcr-scope`, `data-tcr-screen`, `data-tcr-single`, `data-tcrc-pk`, `data-tcrc-rms`, `data-tcrc-src`, `data-tcrc-tc`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-cdd`, `data-dm-cols`, `data-homage`, `data-ltc`, `data-mode`, `data-rack-break`, `data-rack-units`, `data-show`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-ltc` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/LTC.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-ltc = { path = "../../LTC.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
    assert_eq!((last.tc.h, last.tc.m, last.tc.s), (10, 0, 0));
}
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-ltc
cargo run -p wbs-ltc --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-ltc` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a plugin**: the bundle `wbs-ltc-gen` (VST3, CLAP) of [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/ltc).
- **As a face**: the XTM mounts this repo as `LTC.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(ltcStageElement, () => import('../LTC.WBSps.ca/web'), (loaded, element) => new loaded.LtcView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **The timecode itself** (the 80-bit word, the encoder, the decoder) is not in this repository. It is `ltc` in
  [Ward-Beck-Generators](https://github.com/WardBeckSystems/M452S-Generators.WBSps.ca), crate `wbs-generators`: `Ltc::fill`
  makes the samples and `Decoder::push` reads them. It needs no Tap and no MXL.
- **The generators and the readers** are here, crate `wbs-ltc`. `plug()` connects them to a Tap host.
- **An example** that makes a second of timecode and reads it back: [rust/examples/use_it.rs](rust/examples/use_it.rs). In
  the Audio Tap, run `cargo run -p wbs-ltc --example use_it`.
- **Any program** can start a generator or read the timecode over the API above.
- **The big screen** is a page of its own: open `/tcr` or `/tcrc` on any computer that can reach the Tap.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs LTC.WBSps.ca
```
<!-- /made:test -->

## The modules

All generators have one model number, M752G. The foot of each one tells its rate. The numbers come from the M752 strobe
generator, the catalogue family. Before 2026-12-17 the faces were TCGMXL, TCG24 … TCG100, TCG-80 and TC-R.

| Module | At its foot | What it does |
|---|---|---|
| **M752G** | GEN TAI | The MXL clock: TAI at 100 fps (always runs, sent as LTC on its own AES67 transmitter, .182) and LEAP (TAI − UTC, 37 s). |
| **M752G** × 7 | GEN 24 FPS … GEN 100 FPS (GEN 29.97 DF and GEN 59.94 DF: drop frame) | One rate each. Three generators: UTC (green), COMPUTER TIME (blue), OFFSET (yellow). Each has LISTEN and RUN. The big screen shows the two frame digits of the running generator. |
| **M752G**, the SKOTEL | TIME CODE GENERATOR | Starts from a time that you set. Four banks of red digits, thumbwheels, SET TIME, RUN / HOLD, MODE, TIME / DATE / ST309, POWER. While on, it writes `wbs-ltc-skotel`. |
| **M752D** | CLOCK DISTRIBUTION DRIVER | Two drives send LTC (30 fps, UTC). Sixteen return lines for each drive show a fault of the path. |
| **M752S** | NRC TIME SIGNAL | Pips, ten seconds of silence, then a tone on the hour or the minute (`wbs-ltc-nrc`). |
| **M752R** × 4 | TIMECODE READER | One receiver each (`reader3` … `reader6`). |
| **M752R** | TIMECODE READER | Two receivers, their timecodes and lamps, OFFSET 2 − 1, RATE, USER BITS, BITS, the AUDIO scope (hold the model number), POP OUT (`/tcr`) and TCRC (`/tcrc`). |

## Files

| File | Job |
|---|---|
| `rust/src/lib.rs` | The names of the generators, the shared state, `GET`/`POST /api/ltc`, the devices list and the start |
| `rust/src/writer.rs` | The writing loop: each active generator into its MXL flow, on the TAI clock |
| `rust/src/clock.rs` | The offset of the local zone and the NTP state, read on a side thread |
| `rust/src/store.rs` | The settings in `ltc.json` |
| `rust/src/reader.rs` | M752R: the two LTC readers and their compare |
| `rust/src/cdd.rs` | M752D: the two drives and their return lines (`cdd.json`) |
| `rust/src/nrc.rs` | M752S: the NRC time signal (`nrc.json`) |
| `rust/src/subcarrier.rs` | SC ÷1000 (`subcarrier.json`) |
| `rust/src/skotel.rs` | The SKOTEL generator (`wbs-ltc-skotel`) |
| `rust/src/plugin.rs` | The plugin for the Tap host: the route, the signal path and the parameters |
| `rust/examples/use_it.rs` | Makes timecode and reads it back, in about 10 lines |
| `module.json` | The card of each module: its number, its engine and its guide |
| `rust/build.rs` | Writes the endpoint catalogue of the plugin |
| `web/index.ts` | The face: `LtcView`, the M752G of each rate and their clicks |
| `web/ltc.ts` | The client of the Tap: the poll of `GET /api/ltc` and the `POST`s |
| `web/timecode.ts` | The timecode arithmetic: the rates, the label of an instant and the way back |
| `web/tc-split.ts` | The split timecode screen (HH:MM:SS: and FF) |
| `web/MXL.ts` | The M752G of the MXL clock |
| `web/SKOTEL.ts` | The SKOTEL, an M752G |
| `web/TCR.ts` | The M752R modules |
| `web/readers.ts` | `ReadersView`: the TIMECODE READERS view |
| `web/CDD.ts` | The M752D |
| `web/NRC.ts` | The M752S |
| `web/tcr-page.ts` | The pop-out pages `/tcr` and `/tcrc` |
| `web/ltc-speaker.ts` | LISTEN: the LTC encoder in an AudioWorklet, on the speakers of this computer |
| `web/ltc.css`, `web/skotel.css` | The styles of the faces |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |

The face is mounted in [XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca) as `LTC.WBSps.ca/`. The
plugin is mounted in the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) as
`modules/LTC.WBSps.ca/` and builds in its workspace. The face imports only the XTM shell (`src/`).

## MIDI 2.0

The files [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json) give the MIDI (Musical Instrument Digital Interface) 2.0 profile. The status is draft. The manufacturer identifier 7D is for development only. A tool writes these files. Do not edit them.

On Linux, the MIDI module of the Audio Tap makes the MIDI 2.0 devices. `GET /api/midi2` lists them. LTC is in the bucket TIMING. The parameters are those in [Parameters](#parameters), and
`ltc/subcarrier/on` and `ltc/subcarrier/level`. This is not tested with a MIDI 2.0 controller.

## Install and deploy

The face is part of the XTM. The plugin `rust/` is part of the Audio Tap.

1. [Install the Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start). The release contains the plugin.
2. Open the XTM.

To use a change of the source, do these steps:

1. Put the commit of this repository in the `modules/LTC.WBSps.ca` submodule of the Audio Tap.
2. In the Audio Tap, run `linux/run.sh` to build and start it. Run `linux/install.sh` to install it as a service.
3. Put the same commit in the `LTC.WBSps.ca` submodule of the XTM. Then build the XTM:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm ci
npm run dev      # a development page on this computer
npm run build    # the site, in dist/
```

To publish the site, the maintainer runs `./deploy.sh` in the XTM. It needs the server credentials.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git. On Linux, first install `libasound2-dev libudev-dev pkg-config`.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer.
