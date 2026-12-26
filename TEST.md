# Test: LTC

The M752G timecode generators (seven rates, each with UTC, COMPUTER TIME and OFFSET), the M752R readers, the M752D
clock distribution driver and the M752S NRC (National Research Council Canada) time signal.

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repository is a submodule):

```sh
node tools/module-test.mjs LTC.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | Each link in the Markdown and HTML of this repository resolves to a file that git tracks; each `#anchor` is a heading |
| `cargo test -p wbs-ltc` | The day samples, the AES67 slots and the offset text. The devices list (each generator, the SKOTEL, two readers). The TAI generator is last; TC100 UTC always runs. Each parameter reads a value and its body parses. The SKOTEL counter (run and hold) and the dates. |
| The XTM, headless, on SYNCHRONIZATION → LTC | Min. 10 modules: the M752G of the MXL clock, of seven rates and the SKOTEL. No part out of a module, no script error. |
| The XTM, headless, on ANALYZERS → TIMECODE READERS | Min. 5 modules: five M752R, four of them with one receiver. |
| `GET /api/ltc` (only when the Tap answers on :8467) | 200 JSON with the keys `running`, `rates`, `reader`, `offsets` |

Exit 0: each part passed or was skipped. A failure gives the reason below the summary table. The screenshot is in the
scratch folder.

## Test by hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open SYNCHRONIZATION → LTC. On the M752G with GEN 25 FPS at its foot, push RUN at UTC. Make sure that the key comes on and the green timecode counts, with
   frame 00 on the second. The lamp is lit while NTP is synchronized.
2. Push RUN on COMPUTER TIME (blue) and OFFSET (yellow). Pick a zone on the red screen of OFFSET. Make sure that the
   hours change.
3. Open ANALYZERS → TIMECODE READERS. On the first M752R, pick the running generator as RECEIVER. Make sure that LOCK comes on, the timecode is the same and RATE
   shows 25. BITS shows the word, with the sync word in amber.
4. Hold the model number M752R: the AUDIO scope of the biphase signal shows. Hold again: it goes. Push POP OUT: the reader shows alone in
   its own window.
5. Open SYNCHRONIZATION → LTC again. On the SKOTEL, set the start with the thumbwheels. Push SET TIME, then RUN / HOLD.
6. Turn the speakers down. Push LISTEN on a generator: the warning blinks. Push again within 6 s: the LTC plays. Push
   again: it stops.
7. On the M752D, set DRIVE 1 on. Pick a return line and set its RETURN to `wbs-ltc-cdd-1`. Make sure that after 3 s
   its lamp is red and that the screen shows FEEDBACK.
8. On the M752S, make sure that the screen counts down to the mark.

Last test by hand: none recorded in the git log.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks each Markdown link on each push, each pull request
and each week (two at a time; a 429 counts as a pass). To check the outside links too, add `--external` to the
command above.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git. On Linux, first install `libasound2-dev libudev-dev pkg-config`.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```
