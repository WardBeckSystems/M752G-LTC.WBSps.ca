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

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

- M752G Timecode Generator, TAI
- M752G Timecode Generator, 24 fps
- M752G Timecode Generator, 25 fps
- M752G Timecode Generator, 29.97 DF fps
- M752G Timecode Generator, 30 fps
- M752G Timecode Generator, 59.94 DF fps
- M752G Timecode Generator, 60 fps
- M752G Timecode Generator, 100 fps
- M752G Timecode Generator, SKOTEL
- M752R Timecode Reader
- M752D Clock Distribution Driver
- M752S NRC Time Signal
- M752A NRC Announcer

### M752G Timecode Generator, TAI

#### What it is for

This M752G sends TAI (International Atomic Time) as timecode. It also makes the SC ÷1000 tone, a sine that is made from the NTSC colour subcarrier. Use it as the reference that has no leap seconds.

#### How it works

The Audio Tap makes LTC (Linear Timecode) from TAI at 100 frames per second. TAI is ahead of UTC (Coordinated Universal Time) by the leap seconds that the LEAP screen shows. This generator always runs. The SC ÷1000 tone is separate from the timecode: it is a sine of 3579.545 Hz, a thousandth of the colour subcarrier, in its own mono flow. The list beside its key sets its level.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **TAI screen** | Shows the hours, minutes, seconds and frames of TAI. |
| 2 | **RUN** | Is always on. The TAI timecode cannot be stopped here. |
| 3 | **LEAP** | Shows how many seconds TAI is ahead of UTC. |
| 4 | **SC ÷1000 level list** | Sets the level of the tone from −40 to 0 dBFS. It starts at −18 dBFS. |
| 5 | **SC ÷1000** | Switches the tone on and off. It is on at the start. |

#### How to send the SC ÷1000 tone to another device

1. Look that the lamp of SC ÷1000 is lit.
2. Pick the level in the SC ÷1000 list.
3. Go to the module or device that must take the tone.
4. Pick the flow wbs-ltc-subcarrier.

**Result:** The other device gets a sine of 3579.545 Hz at your level.

#### How to compare TAI with UTC

1. Read the TAI screen.
2. Take away the seconds of the LEAP screen.
3. Compare the result with a UTC clock.

**Result:** The two times are the same.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The TAI screen does not agree with the clock on the wall. | TAI has no time zone and no leap seconds. | Use a UTC or COMPUTER TIME generator for the time of day. |
| RUN does nothing. | The TAI generator is always on. | Leave it on. |
| The keys are dim and the screens say NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

### M752G Timecode Generator, 24 fps

#### What it is for

This M752G makes timecode at 24 frames per second, the rate of film. Use it for a camera, a recorder or an editor that works at 24.

#### How it works

The Audio Tap makes LTC (Linear Timecode) from the time of day, with frames 00 to 23 in each second. There is one generator for each reference. UTC is Coordinated Universal Time, COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list. RUN writes the code to a mono flow at 48 kHz and to an AES67 network transmitter. LISTEN makes the code in this page, so it needs no Audio Tap.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to send 24-frame timecode to a recorder

1. Look that the NTP lamp is lit.
2. Push RUN in the UTC row.
3. Go to the module or device that feeds the recorder.
4. Pick the flow wbs-ltc-24-utc.
5. Read the timecode on the recorder.

**Result:** The recorder shows UTC with frames 00 to 23.

#### How to hear the code on the speaker

1. Turn the speaker down.
2. Push LISTEN in a row and read the warning.
3. Push LISTEN again within 6 s.
4. Push LISTEN one more time to stop.

**Result:** You hear the timecode, a harsh buzz, at −20 dBFS.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The RUN keys are dim. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| The recorder shows frames above 23. | It is patched to another rate. | Pick a flow with 24 in its name. |

### M752G Timecode Generator, 25 fps

#### What it is for

This M752G makes timecode at 25 frames per second, the rate of video in countries with 50 Hz power. Use it for European television and for radio systems that expect EBU timecode.

#### How it works

The Audio Tap makes LTC (Linear Timecode) from the time of day. Each frame lasts 40 ms, and the frames count from 00 to 24. No frame is dropped, so the code always agrees with the clock. UTC is Coordinated Universal Time, COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list. Each row that runs has its own mono flow at 48 kHz and its own AES67 transmitter.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to give a studio its local time as timecode

1. Push RUN in the COMPUTER TIME row.
2. Go to the device that needs the code.
3. Pick the flow wbs-ltc-25-computer.
4. Compare its display with the clock of this computer.

**Result:** The device shows local time at 25 frames per second.

#### How to send the time of a station in another zone

1. Open the OFFSET list and pick the offset of the station.
2. Push RUN in the OFFSET row.
3. Pick the flow wbs-ltc-25-offset at the receiver.

**Result:** The receiver shows the time of day of the other station.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The RUN keys are dim. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| OFFSET shows the same time as UTC. | The list is at UTC±00:00. | Pick another offset in the list. |

### M752G Timecode Generator, 29.97 DF fps

#### What it is for

This M752G makes drop-frame timecode at 29.97 frames per second. Use it for NTSC video, when the timecode must stay with the time of day.

#### How it works

A second of NTSC video has a little less than 30 frames, so a plain count of 30 falls behind the clock. DF (drop frame) corrects this. The count leaves out frame numbers 00 and 01 at the start of each minute, but not in each tenth minute. Only numbers are left out, not pictures. The Audio Tap makes this LTC (Linear Timecode) for each reference. UTC is Coordinated Universal Time, COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to feed an NTSC recorder

1. Push RUN in the UTC row or in the COMPUTER TIME row.
2. Pick the flow of that row at the recorder, such as wbs-ltc-29df-utc.
3. Look at the frames when a new minute starts.

**Result:** The count goes from frame 29 to frame 02 at most minutes, and the recorder keeps the time of day.

#### How to make sure that a reader sees drop frame

1. Push RUN in the UTC row.
2. Pick the same flow at RECEIVER of the M752R reader.
3. Look at the DF lamp of the reader.

**Result:** The DF lamp is lit.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The RUN keys are dim. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| Frame numbers 00 and 01 are missing at the start of a minute. | This is how drop frame works. | Use the 30 fps generator if you need all the numbers. |

### M752G Timecode Generator, 30 fps

#### What it is for

This M752G makes timecode at 30 frames per second with no dropped numbers. Use it for clocks, automation and audio machines that expect a full 30-frame count.

#### How it works

The Audio Tap makes LTC (Linear Timecode) with 30 frames in each true second, numbered 00 to 29. The count has no gaps and always agrees with the clock. It is not the rate of NTSC video, which is 29.97. UTC is Coordinated Universal Time, COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list. RUN sends the row as a mono flow at 48 kHz and on its AES67 transmitter.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to drive a studio clock from this generator

1. Push RUN in the UTC row.
2. Go to the CLOCKS view and push the bottom screw of a clock.
3. Pick the 30 fps UTC generator in the menu.

**Result:** The clock shows UTC from the timecode.

#### How to send local time to an automation system

1. Push RUN in the COMPUTER TIME row.
2. Pick the flow wbs-ltc-30-computer at the output that feeds the system.
3. Read the time on the system.

**Result:** The system runs on the local time of this computer.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The RUN keys are dim. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| A video machine drifts away from the code. | The machine runs at 29.97, and this code is at 30. | Use the 29.97 DF generator. |

### M752G Timecode Generator, 59.94 DF fps

#### What it is for

This M752G makes drop-frame timecode for video at 59.94 frames per second. Use it for 720p and 1080p pictures at that rate that must keep the time of day.

#### How it works

The code drops frame numbers at the start of most minutes, so that it stays with the clock. LTC (Linear Timecode) has room for frame numbers below 40 only. Thus the code carries the number of a frame pair, and the frame screen shows the full count to 59. UTC is Coordinated Universal Time, COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list. The Audio Tap sends each row that runs as a mono flow and on an AES67 transmitter.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to feed a 59.94 production

1. Look that the NTP lamp is lit.
2. Push RUN in the UTC row.
3. Pick the flow wbs-ltc-59df-utc at the machine.
4. Compare the seconds of the machine with a UTC clock.

**Result:** The machine shows UTC at 59.94 drop frame.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The RUN keys are dim. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| A reader counts only to frame 29. | The reader does not know frame pairs and shows the pair number. | Set the reader to 59.94, or use the 29.97 DF generator. |

### M752G Timecode Generator, 60 fps

#### What it is for

This M752G makes timecode at 60 frames per second without dropped numbers. Use it for screens, games and video systems that run at a true 60.

#### How it works

Each second has 60 frames, from 00 to 59, and the count agrees with the clock. The LTC (Linear Timecode) word itself carries the number of the frame pair, because it has no room for 59. The Audio Tap makes the code for three references. UTC is Coordinated Universal Time, COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list. At this rate the code sounds higher than at 30, because it has twice as many words in a second.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to give a 60-frame system the local time

1. Push RUN in the COMPUTER TIME row.
2. Pick the flow wbs-ltc-60-computer at the system.
3. Look at the frame screen while the seconds change.

**Result:** The system shows local time, and the frame screen counts from 00 to 59.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The RUN keys are dim. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| The code and an NTSC picture drift apart. | The picture runs at 59.94, not at 60. | Use the 59.94 DF generator. |

### M752G Timecode Generator, 100 fps

#### What it is for

This M752G makes timecode with 100 frames per second. Its UTC row is the house timecode of the Audio Tap. Use it when you want to read the time in hundredths of a second.

#### How it works

One frame lasts 10 ms, so the frame number is the hundredth of the second. UTC (Coordinated Universal Time) always runs, because the timecode readers use it as their first source. COMPUTER TIME is the local time of this computer, and OFFSET is UTC plus the zone in the list. The LTC (Linear Timecode) word carries the frames in groups of four. Few devices outside this system read such a fast code.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Frame screen** | Shows the frame number of the first generator that runs, in the order UTC, COMPUTER TIME, OFFSET. The colour tells which: green, blue or yellow. |
| 2 | **NTP lamp** | Is lit while this computer follows a time server over NTP (Network Time Protocol). |
| 3 | **LISTEN** | Each of the three rows has one. The first push warns you, and a second push within 6 s plays the code at −20 dBFS on this computer. Push again to stop. |
| 4 | **RUN** | Starts and stops the timecode of that row as a flow. Its lamp is lit while the generator runs. RUN of UTC is always on here and cannot be pushed. |
| 5 | **OFFSET list** | Selects the zone offset from UTC for the OFFSET row. |

#### How to check the house timecode

1. Look that the NTP lamp is lit.
2. Look that the lamp of RUN is lit in the UTC row.
3. Go to the M752R reader and pick wbs-ltc-100-utc at RECEIVER.
4. Look at its LOCK lamp.

**Result:** LOCK is lit, and the reader shows UTC.

#### How to add the local time at 100 frames

1. Push RUN in the COMPUTER TIME row.
2. Pick the flow wbs-ltc-100-computer at the reader.

**Result:** The reader shows local time in hundredths of a second.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| RUN of the UTC row cannot be pushed. | The house timecode always runs. | Leave it on. |
| LISTEN shows a warning and no sound comes. | The first push only warns you. | Turn the speaker down, then push LISTEN again within 6 s. |
| A device outside does not read the code. | It does not know the rate of 100. | Use a generator from 24 to 60 fps for that device. |

### M752G Timecode Generator, SKOTEL

#### What it is for

The SKOTEL is a timecode generator that you set by hand with thumbwheels. Use it when the code must start at a time that you choose, for example 01:00:00:00 for a tape or a program.

#### How it works

The other M752G modules follow the time of day. The SKOTEL starts from its thumbwheels and counts on from there. SET TIME puts the wheels into the counter, and RUN lets it count. The MODE knob sets the rate. The switch below can put the date and the zone into the user bits of the LTC (Linear Timecode) word. The Audio Tap sends the code as a flow. The bucket has two units, and each one has its own flow and settings.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **skotel badge** | Changes the colours of the face: the colours of the theme, or Skotel cream. |
| 2 | **HOUR, MINUTE, SECOND and FRAME** | Show the time that the generator counts. |
| 3 | **Thumbwheels** | Set the eight digits of the start time. Push the top half to go up or the bottom half to go down. You can also scroll or drag. |
| 4 | **SET TIME** | Starts the count from the thumbwheels. |
| 5 | **RUN / HOLD** | RUN lets the time count, and HOLD stops it. It starts at HOLD. |
| 6 | **TIME / DATE / ST309** | TIME sends the time only. DATE and ST309 also write the date and the zone in the user bits. It starts at TIME. |
| 7 | **MODE** | Selects LINE (30 frames per second), DROP FRAME (29.97) or COLOR TIME (29.97 with the colour frame lamp). It starts at LINE. |
| 8 | **VL** | Is lit while the generator runs. |
| 9 | **CL** | Is lit in COLOR TIME. |
| 10 | **POWER** | Switches the unit on and off. It is on at the start. |

#### How to start timecode at one hour

1. Set RUN / HOLD to HOLD.
2. Set the thumbwheels to 01 00 00 00.
3. Turn MODE to the rate that you need.
4. Push SET TIME.
5. Set RUN / HOLD to RUN when the program starts.

**Result:** VL is lit, and the count goes on from 01:00:00:00.

#### How to take the code into a recorder

1. Set RUN / HOLD to RUN.
2. Go to the module or device that feeds the recorder.
3. Pick the flow wbs-ltc-skotel, or wbs-ltc-skotel-2 for the second unit.

**Result:** The recorder shows the time of the SKOTEL.

#### How to send the date in the user bits

1. Set the three-way switch to DATE or to ST309.
2. Pick the flow at RECEIVER of the M752R reader.
3. Look at USER BITS.

**Result:** USER BITS of the reader change from zeros to the date and the zone.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The time stands still. | The switch is at HOLD. | Set RUN / HOLD to RUN. |
| The thumbwheels change, but the time does not. | The wheels wait for SET TIME. | Push SET TIME. |
| The face is dark. | POWER is off. | Push POWER. |
| The wheels show 25 hours, but the time starts at 23. | The generator limits hours to 23 and frames to the rate. | Set a time that exists. |

#### Good to know

- This browser keeps the settings of each unit.

### M752R Timecode Reader

#### What it is for

The M752R reads timecode from a flow or an audio input and shows all that is in it. Use it to see if a code is good, and to measure how far two codes are apart.

#### How it works

You pick a source for each receiver, and the Audio Tap decodes its LTC (Linear Timecode). A green screen means that the receiver is locked. A red one means that no code comes. The lamps and screens show the parts of the word: its rate, its flags, its user bits and its 80 bits. The large module has two receivers and shows the difference between them. The smaller modules have one receiver only. RECEIVER starts at the house timecode wbs-ltc-100-utc.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | Selects the source: a timecode generator that runs, or an audio flow or input. |
| 2 | **TIMECODE** | Shows the time that the receiver reads. It is green when locked and red when not. |
| 3 | **LOCK** | Is lit while the receiver got a word in the last quarter of a second. |
| 4 | **DF** | Is lit when the code is drop frame. |
| 5 | **CF** | Is lit when the colour frame flag is set. |
| 6 | **PAR** | Is lit when the parity of the word is correct. |
| 7 | **RECEIVER 2** | Selects the second source. Its screen and its LOCK lamp stand below it. |
| 8 | **LOCK of receiver 2** | Is lit while the second receiver gets code. |
| 9 | **OFFSET 2 - 1** | Shows how far receiver 2 is from receiver 1, in frames and in ms. NO A or NO B means that this receiver has no code. |
| 10 | **RATE** | Shows the frame rate of the code, or NO LTC. |
| 11 | **USER BITS** | Shows the eight characters of user data in the code. |
| 12 | **BITS** | Shows the 80 bits of the last word. The last row is the sync word, in amber. |
| 13 | **POP OUT** | Opens a large timecode screen in its own window. |
| 14 | **TCRC** | Opens a window that compares both codes and shows their levels. |

#### How to check a timecode feed

1. Pick the feed at RECEIVER.
2. Look at LOCK and PAR.
3. Read RATE and compare it with the rate that you expect.
4. Compare TIMECODE with a clock that is right.

**Result:** LOCK and PAR are lit, and the rate and the time are right.

#### How to measure the difference between two codes

1. Pick the reference at RECEIVER.
2. Pick the other code at RECEIVER 2.
3. Look that both LOCK lamps are lit.
4. Read OFFSET 2 - 1.

**Result:** The screens show the difference in frames and in ms.

#### How to put a large timecode screen on a monitor

1. Pick the source at RECEIVER.
2. Push POP OUT.
3. Move the new window to the monitor and make it full size.

**Result:** The monitor shows the timecode in large digits.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| RATE shows NO LTC and the screen is red. | The source carries no timecode, or its generator is off. | Pick another source, or push RUN on the generator. |
| OFFSET 2 - 1 shows NO A or NO B. | One receiver has no code. | Pick a source with code at that receiver. |
| RATE shows OLD TAP. | The Audio Tap is too old for this reader. | Install the present version of the Ward-Beck Audio Tap. |
| The keys are dim and the screens say NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- The modules with one receiver have no RECEIVER 2, OFFSET 2 - 1, POP OUT or TCRC.
- Hold the model number for 0.6 s to see the level and the wave of the source in CIRCUIT.

### M752D Clock Distribution Driver

#### What it is for

The M752D sends timecode to clocks and checks that it comes back right on as many as 16 lines. Use it to find which line of a clock system has a fault.

#### How it works

DRIVE sends LTC (Linear Timecode) of UTC at 30 frames per second with a signature in its user bits. Each clock line sends the code back. You patch these returns to the 16 lines, and the module compares each one with its own code. The signature tells if the return is the code of this driver, of the other driver or of a stranger. A fault shows after 3 s, and a line that is good again shows after 1 s. Studio clocks that take this drive fill free lines by themselves. There are two drivers, DRIVE 1 and DRIVE 2, and DRIVE 1 is on at the start.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **DRIVE** | Sends the timecode of this driver. Its lamp is lit while it sends. |
| 2 | **ALARM OFF** | Silences the alarm until all lines are good again. |
| 3 | **PWR** | Is lit while the Audio Tap answers. |
| 4 | **Time screen** | Shows the timecode that the driver sends. |
| 5 | **FAILURE 1 to 16** | Show the state of each line: dark is no patch, green is good, red is a fault. A push picks the line for the screens below. |
| 6 | **RETURN list** | Selects the source that comes back on the picked line. |
| 7 | **Verdict screen** | Says what the picked line has: OK, NO PATCH, NO SIGNL, NO LTC, FEEDBACK, DOUBLE, CROSS, FOREIGN, LATE or FROZEN. |
| 8 | **Delay screen** | Shows how late the return comes, in ms. |
| 9 | **Alarm screen** | Shows the alarm when a line has a fault. |

#### How to supervise a clock line

1. Push DRIVE until its lamp is lit.
2. Push the FAILURE key of a free line.
3. Pick the return of the clock in the RETURN list.
4. Wait 3 s and read the verdict screen.

**Result:** The key is green, and the verdict screen shows OK.

#### How to find a fault

1. Look for a red FAILURE key and push it.
2. Read the verdict screen.
3. Push ALARM OFF while you work.
4. Repair the cable or the source of that line.
5. Wait until the key is green.

**Result:** All patched lines are green, and the alarm is ready again.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The verdict is NO SIGNL. | The return is below −60 dBFS. | Check the cable and the level of the return. |
| The verdict is NO LTC. | The return has sound, but no timecode. | Pick the correct source in the RETURN list. |
| The verdict is CROSS or FOREIGN. | The line carries the code of the other driver or of another generator. | Patch the line to the drive that it belongs to. |
| The verdict is LATE. | The code comes back more than 0.5 s late. | Look for a device with a long delay in the line. |

### M752S NRC Time Signal

#### What it is for

The M752S makes a time signal like the one of the NRC (National Research Council Canada). Use it to give a studio or a program an exact mark on the hour or on the minute.

#### How it works

The signal has ten short pips of 785 Hz at seconds 40 to 49, then 10 s of silence. A tone of 880 Hz for 1 s starts exactly on the mark. The module makes the signal from the clock of this computer. It does not receive it from the NRC. The Audio Tap sends it as the flow wbs-ltc-nrc, and this page can play it on the sound card too.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **TO THE MARK** | Counts down the minutes and seconds to the next mark. |
| 2 | **Signal lamp** | Is lit with each pip and with the tone. |
| 3 | **ON** | Switches the flow on and off. It is on at the start and needs the Audio Tap. |
| 4 | **HOUR** | Puts the mark on each hour. This is the start position. |
| 5 | **MINUTE** | Puts the mark on each minute. |
| 6 | **SOUND CARD** | Plays the signal on this computer. It is on at the start. |

#### How to put the hourly signal on air

1. Look that this computer follows a time server.
2. Push HOUR.
3. Push ON until its lamp is lit.
4. Pick the flow wbs-ltc-nrc at a channel of the console.
5. Open the channel before second 40 of the last minute.

**Result:** The pips come, then silence, and the tone starts on the hour.

#### How to hear the signal now

1. Push MINUTE.
2. Push SOUND CARD until its lamp is lit.
3. Wait until TO THE MARK shows 00:20.

**Result:** You hear the ten pips, and the long tone at 00:00.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| No sound comes from the sound card. | A browser plays no sound before the first click on the page. | Click the page one time and look that SOUND CARD is lit. |
| The mark is early or late. | The clock of this computer is wrong. | Set this computer to follow a time server. |
| ON does nothing. | The Audio Tap does not run. | Start the Ward-Beck Audio Tap. |

### M752A NRC Announcer

#### What it is for

The M752A says a sentence before the time signal of the M752S. Use it to tell the listener what the next tone means.

#### How it works

You write the words, and the voice of the browser speaks them on the sound card of this computer. The voice starts at second 32 of the minute before the mark, just before the pips. The announcer follows HOUR and MINUTE of the M752S. When SOUND CARD of the M752S is off, the announcer is silent too. The voice is not in the flow wbs-ltc-nrc, so a receiver on the network does not hear it.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **ANNOUNCEMENT** | Holds the words that the voice says. |
| 2 | **VOICE** | Lets the voice speak before each mark. It is on at the start. |
| 3 | **SAY** | Speaks the words now, as a test. |

#### How to write your own announcement

1. Click the ANNOUNCEMENT box and write the words.
2. Push SAY and listen.
3. Make the words shorter if they last more than 8 s.
4. Push VOICE until its lamp is lit.

**Result:** The voice says your words before the pips of the next mark.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The voice does not speak. | SOUND CARD of the M752S is off, or VOICE is off. | Push both keys until their lamps are lit. |
| The voice covers the first pips. | The words are too long. | Write a shorter sentence. |
| A receiver of the flow hears the pips but no voice. | The voice plays on the sound card only. | Take the sound from the output of this computer. |
<!-- /made:manual -->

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
