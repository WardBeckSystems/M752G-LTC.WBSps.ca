/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M752G of the MXL (Media eXchange Layer) clock (`GEN TAI`, the generator on TAI (International Atomic Time)): the
 * clock of the machine, the clock that indexes each MXL flow. It is the first module in the LTC (Linear Timecode) rack.
 *
 * Why: the user asked for it (user, 2026-12-06: "as much machine time as possible", "MXL should go towards this",
 * "everything recorded should be using this time code. the rest are just there for convenience"). Why a separate file:
 * the module is one job, apart from the generators of the rates (index.ts). index.ts calls `mxlHtml` and `paintMxl`.
 *
 *   TAI       Always runs (user, 2026-12-06: "the TAI should be RUNNING all the time"). The time of day on TAI (no leap
 *             seconds) at 100 frames per second: what the heads of the flows count. Its RUN sends it as LTC on its own
 *             AES67 (Audio Engineering Society standard 67) transmitter (user: "TAI should have an AES67 generator …
 *             LTC"; the TC100 TAI of the Tap).
 *   LEAP      TAI − UTC (Coordinated Universal Time) (37 seconds). TC UTC 100, which each recording carries, is TAI
 *             minus this.
 *   SC ÷1000  The NTSC (National Television System Committee) colour subcarrier (3.579545 megahertz) ÷ 1000: a 3579.545 hertz
 *             sine as the MXL flow wbs-ltc-subcarrier, for a module to multiply by 1000 (the McCurdy CLK-1 master clock
 *             takes the subcarrier as its reference; user, 2026-12-19: "should be added to the LTC, but /1000 giving
 *             3.579545 Kilohertz", "and this should be outputted so it can be multiplied"). Its key (a square lamp key
 *             as RUN) is ON; under it the LEVEL, a red pick as the OFFSET (−18 decibels relative to full scale by default).
 *
 * No SAMPLE counter (user, 2026-12-08: "this counter is too much. not needed").
 * The time comes from the clock of this computer (the Tap runs on the same machine, with NTP (Network Time Protocol)). The module draws it
 * at each frame while the rack shows.
 */

import { setDotName } from '../../src/views/xtm/lib/dot-name';
import { RATES, label, ltc, tcSplitHtml, paintTcSplit } from './ltc';

/** TAI − UTC, in seconds. Why: the TAI screen and the LEAP screen show it. */
const TAI_LEAP_SECONDS = 37;
/** The 100 frames per second rate. Why: the TAI screen counts at 100 frames per second. */
const R100 = RATES.find((rate) => rate.key === '100')!;

/** Gives the HTML (HyperText Markup Language) of the MXL clock module. Why: index.ts puts it first in the rack. */
export function mxlHtml(): string {
  return `<section class="wbs-mod ltc-mod mxl-clk" aria-label="M752G MXL clock" title="M752G: the clock every flow is indexed by (TAI); everything recorded carries TC UTC 100 from it">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M752G</span></div>
    <div class="wbs-mod-grp ltc-gen"><div class="ltc-legend">TAI</div>${tcSplitHtml('data-mxl="tai"')}
      <span class="ltc-run-row"><button type="button" class="ir-led ir-led-green ir-led-sq ltc-start${ltc.online ? ' lit' : ''}" data-ltc-start="100:tai" aria-label="TC100 TAI RUN" aria-pressed="${ltc.online}"${ltc.online ? ' disabled title="TAI always runs: LTC on its own AES67 transmitter (.182)"' : ' disabled title="Start the Ward-Beck Audio Tap: it makes the timecode"'}></button><b>RUN</b></span></div>
    <div class="wbs-mod-grp ltc-gen"><div class="ltc-legend">LEAP</div><span class="dm-name" data-mxl="leap" style="--dm-cols:5"></span></div>
    ${subcarrierHtml()}
    <div class="wbs-mod-does">SMPTE LTC / GEN TAI</div>
  </section>`;
}

/** The levels offered before the Tap answers, in decibels relative to full scale (subcarrier.rs LEVELS_DBFS). */
const LEVELS_DBFS = [-40, -30, -24, -20, -18, -12, -6, 0];

/** Gives the HTML of SC ÷1000: its key (ON) and its LEVEL pick. Why: it is a reference made by the clock, so it sits on the clock module. */
function subcarrierHtml(): string {
  const state = ltc.state?.subcarrier, on = !!state?.on, ready = ltc.online && !!state;
  const level = state?.level_dbfs ?? -18;
  const levels = state?.levels ?? LEVELS_DBFS;
  const options = (levels.includes(level) ? levels : [...levels, level].sort((low, high) => low - high))
    .map((choice) => `<option value="${choice}"${choice === level ? ' selected' : ''}>${choice} DBFS</option>`).join('');
  const keyTitle = ready
    ? `SC ÷1000: the NTSC colour subcarrier 3.579545 MHz ÷ 1000 = ${(state!.frequency_hz).toFixed(3)} Hz sine, the MXL flow ${state!.flow_id} and its transmitter (lit while they run). Multiply by 1000 for the subcarrier.`
    : 'Start the Ward-Beck Audio Tap: it makes the SC ÷1000 tone';
  return `<div class="wbs-mod-grp ltc-gen" title="SC ÷1000: NTSC colour subcarrier ÷ 1000, 3579.545 Hz, mono 48 kHz">
      <select class="ltc-offset" data-ltc-subcarrier-level data-dm-cols="9" aria-label="SC ÷1000 LEVEL"${ready ? '' : ' disabled'}>${options}</select>
      <span class="ltc-run-row"><button type="button" class="ir-led ir-led-green ir-led-sq ltc-start${on ? ' lit' : ''}" data-ltc-subcarrier aria-label="SC ÷1000" aria-pressed="${on}" title="${keyTitle}"${ready ? '' : ' disabled'}></button><b>SC ÷1000</b></span>
    </div>`;
}

/** True after the LEAP screen was drawn. Why: LEAP does not change, so it is drawn one time. */
let leapShown = false;
/** Draws the TAI timecode at each frame, and LEAP one time. Why: index.ts calls it at each frame while the rack shows. */
export function paintMxl(root: HTMLElement): void {
  const tai = Date.now() / 1000 + TAI_LEAP_SECONDS;
  paintTcSplit(root.querySelector('[data-mxl="tai"]'), label(R100, ((tai % 86400) + 86400) % 86400), 'green');
  const leap = root.querySelector('[data-mxl="leap"]');
  if (leap && !(leapShown && leap.childElementCount)) { leapShown = true; setDotName(leap, `${TAI_LEAP_SECONDS} S`, 5, 'green'); }
}
