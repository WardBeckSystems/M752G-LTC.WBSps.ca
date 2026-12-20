/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The LTC rack (SCIENCE ▸ LTC): ten modules. Each generator is an M752G (the MXL clock, one for each of the seven rates,
 * and the SKOTEL). The reader is the M752R. The foot of each M752G tells its rate.
 *
 * Why: the user asked for it (user, 2026-12-06: "LTC generators TC24 TC25 TC29 TC30 TC59 TC60 TC100 … take a 1PPS
 * from the NTP generator and create new mono transmitters … 3 generators per LTC frequency: UTC, Computer time and
 * OFFSET for the user to specify from a red list"). This file draws the TCG modules and sends the clicks. ltc.ts holds
 * the state; MXL.ts, SKOTEL.ts and TCR.ts draw the other modules.
 *
 *   TC24 … TC100   One rate each (24, 25, 29.97 DF, 30, 59.94 DF, 60, 100 fps). Three generators, each with its own
 *                  mono transmitter:
 *                  - UTC: the clock that NTP disciplines, frame 00 on the second. Its lamp is lit while NTP is
 *                    synchronized.
 *                  - COMPUTER TIME: the local time of the computer.
 *                  - OFFSET: UTC plus the zone offset picked on its red screen.
 *                  Each shows its running timecode in its own colour of dot matrix (user, 2026-12-06: "three different
 *                  colours time codes"): UTC green, COMPUTER TIME blue, OFFSET yellow (the pick of the user). The
 *                  legends are white silkscreen. Each generator has a RUN key, a square lamp key as the CH ON of the
 *                  M490 (user: "each LTC generator should start when active", "more like the WBS CH ON", "call it
 *                  RUN"). It is lit while its flow is written and its transmitter sends. Only a generator that runs
 *                  shows its timecode (the screens of the others are dark).
 *
 *   M752R          The reader: any flow in, the timecode and the bits of each word out (TCR.ts).
 *
 *   M752S          Rack 2, after the M752D: the NRC time signal, its flow and this browser's speakers (NRC.ts).
 *
 *   M752D          Rack 2: the clock distribution driver, DRIVE 1 and DRIVE 2 (LEITCH theme: CDD-5400; CDD.ts).
 *
 *   SKOTEL         After 25 fps, the 4th and 5th modules: under the desk clock of LEITCH CLOCKS above (user, 2026-12-19:
 *                  "the Skotel should be below the desk clock"; was between 60 and 100 fps), the SKOTEL TCG-80: four banks
 *                  of red digits, thumbwheels to set the start, SET TIME, RUN / HOLD (SKOTEL.ts). Two side by side.
 *
 * The Tap makes the timecode (LTC.WBSps.ca/rust, wbs_generators::ltc). The screen of a running generator counts from
 * the clock of this computer, with the rules of the Tap. Without the Tap, the RUN keys are dim.
 */

import { patchRack } from '../../src/modules/rack-patch';
import { shownFrames, drawWhenShown } from '../../src/modules/visible-loop';
import { setDotName, dotNameSvg, type DotColour } from '../../src/views/xtm/lib/dot-name';
import { ltc, label, offsetText, RATES, REFS, type Rate, type Ref } from './ltc';
import { racks } from '../../src/audio/engine/racks';
import { tcrHtml, paintTcr, runTcr, tcrExtra } from './TCR';
import { boardSource } from '../../src/modules/board-parts';
import { popOutTcr } from './tcr-page';
import { mxlHtml, paintMxl } from './MXL';
import { skotelHtml, paintSkotel, wireSkotel } from './SKOTEL';
import { speaker } from './ltc-speaker';
import { cddRackHtml, paintCdd, wireCdd } from './CDD';
import { nrcHtml, paintNrc, wireNrc } from './NRC';

/**
 * LISTEN: the generator whose warning shows now ('<key>:<ref>', or '').
 *
 * Why: the user asked for a local listen with a warning (user, 2026-12-12: "these need the pre listen and generate
 * locally and the warning on each"). This browser makes the LTC of the generator (ltc-speaker.ts, no Tap necessary)
 * and plays it on the speakers of this computer. The first push shows the warning on the generator (yellow,
 * blinking: LOUD / AGAIN). A second push within 6 s plays. A push while it plays stops it. One generator at a time
 * (the LISTEN of another generator takes over).
 */
let armed = '';
/** The time of the first push. Why: the second push must come within ARM_MS. */
let armedAt = 0;
/** The time for the second push of LISTEN, in ms. Why: an old warning must not let a later push play. */
const ARM_MS = 6000;
/** Gives the number of a generator for the speaker (after the TCG and pulse ids of the M4000). Why: the speaker knows which one plays. */
const spkId = (key: string, ref: Ref) => 200 + RATES.findIndex((r) => r.key === key) * 3 + REFS.indexOf(ref);

/** The legend of each reference. Why: the legends, tooltips and labels use it. */
const NAMES: Record<Ref, string> = { utc: 'UTC', computer: 'COMPUTER TIME', offset: 'OFFSET', tai: 'TAI' };
/** The colour of each reference (user, 2026-12-06: "three different colours time codes"). Why: the frame screen shows it. */
const INK: Record<Ref, DotColour> = { utc: 'green', computer: 'blue', offset: 'yellow', tai: 'green' };
/** The model number on each generator. Why: one model for all rates (user, 2026-12-17); the foot tells the rate. */
const MODEL = 'M752G';
/** Gives the model and the rate ("M752G 25"). Why: the tooltips and the screen reader must tell the seven apart. */
const tag = (r: Rate) => `${MODEL} ${r.name}`;
/** Escapes text for HTML. Why: labels and offsets go into innerHTML. */
const esc = (v: unknown) => String(v ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]!));

/** Gives the OFFSET pick: the list of zone offsets from the Tap (before it answers, only the current one). Why: the OFFSET generator needs it. */
function offsetPick(r: Rate): string {
  const st = ltc.state, cur = st?.rates.find((x) => x.key === r.key)?.offset_s ?? 0;
  const list = st?.offsets ?? [{ s: cur, label: offsetText(cur) }];
  const opts = list.map((o) => `<option value="${o.s}"${o.s === cur ? ' selected' : ''}>UTC${esc(o.label)}</option>`).join('');
  return `<select class="ltc-offset" data-ltc-offset="${r.key}" data-dm-cols="9" aria-label="${tag(r)} OFFSET: UTC plus"${ltc.online ? '' : ' disabled'}>${opts}</select>`;
}

/** Gives the HTML of one generator: legend, lamp, OFFSET pick, LISTEN and RUN. Why: each TCG module has three. */
function genHtml(r: Rate, ref: Ref): string {
  const flow = `wbs-ltc-${r.key}-${ref}`;
  const lamp = ref === 'utc' ? `<i class="ir-led ir-led-green ltc-lock" data-ltc-lock="${r.key}" title="NTP synchronized: the UTC second is the 1PPS"></i>` : '';
  return `<div class="wbs-mod-grp ltc-gen" title="${esc(`${tag(r)} ${NAMES[ref]}: transmits ${flow} (mono, 48 kHz)`)}">
      <div class="ltc-legend">${NAMES[ref]}${lamp}</div>
      ${ref === 'offset' ? offsetPick(r) : ''}
      <span class="ltc-run-row ltc-listen-row"><button type="button" class="ltc-listen${speaker.playing === spkId(r.key, ref) ? ' lit' : ''}${armed === `${r.key}:${ref}` ? ' armed' : ''}" data-ltc-listen="${r.key}:${ref}" aria-pressed="${speaker.playing === spkId(r.key, ref)}" aria-label="${tag(r)} ${NAMES[ref]} LISTEN" title="${esc(speaker.playing === spkId(r.key, ref) ? `LISTEN: ${tag(r)} ${NAMES[ref]} is playing on this computer's speakers; press to stop` : `LISTEN: ${tag(r)} ${NAMES[ref]} made in this browser and played on this computer's speakers. LTC is a loud, harsh buzz: turn the speakers down first; press twice`)}"><i></i></button><b>LISTEN</b><span class="dm-name ltc-warn" data-ltc-warn="${r.key}:${ref}" style="--dm-cols:7"></span></span>
      <span class="ltc-run-row"><button type="button" class="ir-led ir-led-green ir-led-sq ltc-start${ltc.active(r.key, ref) || always(r.key, ref) ? ' lit' : ''}" data-ltc-start="${r.key}:${ref}" aria-label="${tag(r)} ${NAMES[ref]} RUN" aria-pressed="${ltc.active(r.key, ref) || always(r.key, ref)}"${!ltc.online ? ' disabled title="Start the Ward-Beck Audio Tap: it makes the timecode"' : always(r.key, ref) ? ' disabled title="TC100 UTC always runs: the house timecode, M752R reads it"' : ' title="RUN: the timecode and its transmitter (lit while they run)"'}></button><b>RUN</b></span>
    </div>`;
}

/** Tells if a generator always runs: TC100 UTC and TC100 TAI (user, 2026-12-06: "TC100UTC must always be on … it cannot be shut off"). Why: its RUN key is disabled. */
const always = (key: string, ref: Ref) => key === '100' && (ref === 'utc' || ref === 'tai');

/** Gives the HTML of one TCG module (one rate). Why: the rack has one module for each rate. */
function moduleHtml(r: Rate): string {
  return `<section class="wbs-mod ltc-mod" data-ltc="${r.key}" aria-label="${MODEL} LTC Generator ${r.name} fps" title="${MODEL}: SMPTE ST 12-1 linear timecode, ${r.name} fps">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${MODEL}</span></div>
    <!-- the frames ONLY, big: the last two digits of the running generator's timecode (user, 2026-12-06: "all displays
         on all tcg at the top shall be the last two digits ONLY"; earlier "just show the trailing number change"):
         UTC first, then COMPUTER TIME, then OFFSET, in its colour; the three under it RUN keys -->
    <div class="ltc-big" data-ltc-big="${r.key}"><span class="dm-name ltc-div" data-ltc-div="FF" title="FF"></span></div>
    ${REFS.map((ref) => genHtml(r, ref)).join('')}
    <div class="wbs-mod-does">SMPTE LTC / GEN ${r.name}${r.drop ? '' : ' FPS'}</div>
  </section>`;
}

/**
 * Shows frame `ff` on a frame screen, in `ink`.
 *
 * Why: the screens are drawn one time (user, 2026-12-06: "maybe pre render these as it loads"): each label 00 … the
 * last of the rate, and the dark one, when the rack is made (and again for a new colour). A new frame then only shows
 * another label.
 */
function showFrame(el: Element, r: Rate, ff: string, ink: DotColour): void {
  const h = el as HTMLElement;
  if (h.dataset.pre !== ink) {
    h.dataset.pre = ink;
    h.classList.add('dm-name', 'ltc-pre');
    h.style.setProperty('--dm-cols', '2');
    const n = Math.ceil(r.num / r.den);
    h.innerHTML = ['', ...Array.from({ length: n }, (_, i) => String(i).padStart(2, '0'))].map((t) => dotNameSvg(t, 2, ink).replace('<svg', `<svg data-ff="${t}"`)).join('');
    delete h.dataset.ff;
  }
  if (h.dataset.ff === ff) return;
  h.querySelector(`svg[data-ff="${h.dataset.ff ?? ''}"]`)?.classList.remove('on');
  h.querySelector(`svg[data-ff="${ff}"]`)?.classList.add('on');
  h.dataset.ff = ff;
  h.title = ff;
}

/**
 * The view of the LTC rack: the MXL clock, the seven rates, the SKOTEL and the M752R reader.
 *
 * Why: the XTM makes one LtcView for the SCIENCE ▸ LTC rack (src/app.ts).
 */
export class LtcView {
  constructor(private el: HTMLElement) {}

  /** Starts the poll and the listeners, and draws the rack. Why: the XTM calls it one time after it makes the view. */
  build(): this {
    ltc.onChange(() => this.render());
    ltc.watch(this.el);
    speaker.onChange(() => this.render());
    racks.onChange(drawWhenShown(this.el, () => this.render())); // The flows that TC-R offers.
    racks.watch(this.el);
    this.render();
    this.el.addEventListener('change', (e) => {
      const s = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-offset]');
      if (s) void ltc.setOffset(s.dataset.ltcOffset!, +s.value);
      const rx = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-rx]');
      if (rx) void ltc.setReader(rx.value, +(rx.dataset.ltcRx || 0));
      const level = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-subcarrier-level]');
      if (level) void ltc.setSubcarrier({ level_dbfs: +level.value });
    });
    wireSkotel(this.el, () => this.render());
    wireCdd(this.el, () => this.render());
    wireNrc(this.el, () => this.render());
    // Hold the model number of TC-R: its circuit board has the raw audio.
    boardSource({ root: this.el, of: (mod) => (mod.classList.contains('tcr-mod') ? { open: async () => tcrExtra() } : null) });
    this.el.addEventListener('click', (e) => {
      const pop = (e.target as HTMLElement).closest<HTMLButtonElement>('button[data-tcr-pop]');
      if (pop) { popOutTcr(pop.dataset.tcrPop === 'tcrc'); return; }
      const subcarrierKey = (e.target as HTMLElement).closest<HTMLButtonElement>('button[data-ltc-subcarrier]');
      if (subcarrierKey) { if (!subcarrierKey.disabled) void ltc.setSubcarrier({ on: !ltc.state?.subcarrier?.on }); return; }
      const ls = (e.target as HTMLElement).closest<HTMLButtonElement>('button[data-ltc-listen]');
      if (ls) { this.listen(ls.dataset.ltcListen!); return; }
      const b = (e.target as HTMLElement).closest<HTMLButtonElement>('button[data-ltc-start]');
      if (!b || b.disabled) return;
      const [key, ref] = b.dataset.ltcStart!.split(':') as [string, Ref];
      void ltc.setActive(key, ref, !ltc.active(key, ref));
    });
    // Lazy: the screens run only while the rack shows. A screen is drawn again only when its label changed.
    shownFrames(this.el, () => this.paint());
    return this;
  }

  /** LISTEN: the first push shows the warning, the second plays. On the generator that plays, it stops. Why: LTC is loud. */
  private listen(id: string): void {
    const [key, ref] = id.split(':') as [string, Ref];
    const n = spkId(key, ref), r = RATES.find((x) => x.key === key)!;
    if (speaker.playing === n) { speaker.stop(); armed = ''; return; }
    if (armed === id && performance.now() - armedAt < ARM_MS) {
      armed = '';
      void speaker.play(n, r, ltc.shift(key, ref));
      return;
    }
    armed = id; armedAt = performance.now();
    this.render();
    setTimeout(() => { if (armed === id && performance.now() - armedAt >= ARM_MS - 100) { armed = ''; this.render(); } }, ARM_MS);
  }

  /** Draws the rack again (only the modules that changed). Why: each change of state calls it. */
  private render(): void {
    this.stamp = -1;
    // Only the modules that changed are drawn again (src/modules/rack-patch.ts).
    patchRack(this.el, `<div class="wbs-bay ltc-bay">${mxlHtml()}${RATES.map((r) => (r.key === '29df' ? skotelHtml() : '') + moduleHtml(r)).join('')}${tcrHtml()}${cddRackHtml()}${nrcHtml()}</div>`);
    // Draw the frames of each TCG now, dark, so that no screen waits for its first frame.
    for (const r of RATES) this.el.querySelectorAll(`[data-ltc-big="${r.key}"] [data-ltc-div]`).forEach((el) => showFrame(el, r, '', 'green'));
    this.paint();
  }

  /** The stamp of the last reply that TC-R drew. Why: TC-R is drawn again only for a new reply. */
  private stamp = -1;
  /** Draws the screens at each frame while the rack shows. Why: the timecodes run live. */
  private paint(): void {
    if (ltc.stamp !== this.stamp) { this.stamp = ltc.stamp; paintTcr(this.el); }
    runTcr(this.el);
    paintMxl(this.el);
    paintSkotel(this.el);
    paintCdd(this.el);
    paintNrc(this.el);
    // The warning on the armed generator: big yellow, blinking (as the dot alarm), LOUD then AGAIN.
    const blink = Math.floor(performance.now() / 400) % 2 === 0;
    this.el.querySelectorAll<HTMLElement>('[data-ltc-warn]').forEach((w) => {
      const t = w.dataset.ltcWarn === armed ? (blink ? 'LOUD!' : 'AGAIN') : '';
      if (w.dataset.shown === t) return;
      w.dataset.shown = t;
      w.classList.toggle('on', !!t);
      setDotName(w, t, 7, 'yellow');
    });
    const now = Date.now() / 1000;
    const ntp = !!ltc.state?.ntp.synchronized;
    for (const r of RATES) {
      // Only a generator that runs shows its timecode (user, 2026-12-06: "only the started ones should count").
      const ref = REFS.find((x) => ltc.active(r.key, x) || (always(r.key, x) && ltc.online));
      const divs = this.el.querySelectorAll(`[data-ltc-big="${r.key}"] [data-ltc-div]`);
      const ff = ref ? label(r, (((now + ltc.shift(r.key, ref)) % 86400) + 86400) % 86400).slice(-2) : '';
      divs.forEach((el) => showFrame(el, r, ff, ref ? INK[ref] : 'green'));
      this.el.querySelector(`[data-ltc-lock="${r.key}"]`)?.classList.toggle('lit', ltc.online && ntp);
    }
  }
}
