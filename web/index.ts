/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The LTC (Linear Timecode) rack (SCIENCE ▸ LTC): ten modules. Each generator is an M752G (the MXL (Media eXchange
 * Layer) clock, one for each of the seven rates,
 * and the SKOTEL). The reader is the M752R. The foot of each M752G tells its rate. The words below: NTP (Network Time
 * Protocol), UTC (Coordinated Universal Time), TCG (Timecode Generator), WBS (Ward-Beck Systems), NRC (National
 * Research Council Canada time service).
 *
 * Why: the user asked for it (user, 2026-12-06: "LTC generators TC24 TC25 TC29 TC30 TC59 TC60 TC100 … take a 1PPS
 * from the NTP generator and create new mono transmitters … 3 generators per LTC frequency: UTC, Computer time and
 * OFFSET for the user to specify from a red list"). This file draws the TCG modules and sends the clicks. ltc.ts holds
 * the state; MXL.ts, SKOTEL.ts and TCR.ts draw the other modules.
 *
 *   TC24 … TC100   One rate each (24, 25, 29.97 drop frame, 30, 59.94 drop frame, 60, 100 frames per second). Three generators, each with its own
 *                  mono transmitter:
 *                  - UTC: the clock that NTP disciplines, frame 00 on the second. Its lamp is lit while NTP is
 *                    synchronized.
 *                  - COMPUTER TIME: the local time of the computer.
 *                  - OFFSET: UTC plus the zone offset picked on its red screen.
 *                  Each shows its running timecode in its own colour of dot matrix (user, 2026-12-06: "three different
 *                  colours time codes"): UTC green, COMPUTER TIME blue, OFFSET yellow (the pick of the user). The
 *                  legends are white silkscreen. Each generator has a RUN key, a square lamp key as the `CH ON` (channel on) of the
 *                  M490 (user: "each LTC generator should start when active", "more like the WBS CH ON", "call it
 *                  RUN"). It is lit while its flow is written and its transmitter sends. Only a generator that runs
 *                  shows its timecode (the screens of the others are dark).
 *
 *   M752R          The reader: any flow in, the timecode and the bits of each word out (TCR.ts).
 *
 *   M752S          Rack 2, after the M752D: the NRC time signal, its flow and this browser's speakers (NRC.ts).
 *
 *   M752D          Rack 2: the CDD (Clock Distribution Driver), DRIVE 1 and DRIVE 2 (LEITCH (Leitch Technology) theme:
 *                  CDD-5400; CDD.ts).
 *
 *   SKOTEL         After 25 frames per second, the 4th and 5th modules: under the desk clock of LEITCH CLOCKS above (user, 2026-12-19:
 *                  "the Skotel should be below the desk clock"; was between 60 and 100 frames per second), the SKOTEL TCG-80: four banks
 *                  of red digits, thumbwheels to set the start, SET TIME, RUN / HOLD (SKOTEL.ts). Two side by side.
 *
 * The Tap makes the timecode (LTC.WBSps.ca/rust, wbs_generators::ltc). The screen of a running generator counts from
 * the clock of this computer, with the rules of the Tap. Without the Tap, the RUN keys are dim.
 */

import { patchRack } from '../../src/modules/rack-patch';
import { shownFrames, drawWhenShown } from '../../src/modules/visible-loop';
import { setDotName, dotNameSvg, type DotColour } from '../../src/views/xtm/lib/dot-name';
import { ltc, label, offsetText, RATES, REFERENCES, type Rate, type Reference } from './ltc';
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
 * LISTEN: the generator whose warning shows now ('<key>:<reference>', or '').
 *
 * Why: the user asked for a local listen with a warning (user, 2026-12-12: "these need the pre listen and generate
 * locally and the warning on each"). This browser makes the LTC of the generator (ltc-speaker.ts, no Tap necessary)
 * and plays it on the speakers of this computer. The first push shows the warning on the generator (yellow,
 * blinking: LOUD / AGAIN). A second push within 6 seconds plays. A push while it plays stops it. One generator at a time
 * (the LISTEN of another generator takes over).
 */
let armed = '';
/** The time of the first push. Why: the second push must come within ARM_MILLISECONDS. */
let armedAt = 0;
/** The time for the second push of LISTEN, in milliseconds. Why: an old warning must not let a later push play. */
const ARM_MILLISECONDS = 6000;
/** Gives the number of a generator for the speaker (after the TCG and pulse ids of the M4000). Why: the speaker knows which one plays. */
const speakerId = (key: string, reference: Reference) => 200 + RATES.findIndex((rate) => rate.key === key) * 3 + REFERENCES.indexOf(reference);

/** The legend of each reference. Why: the legends, tooltips and labels use it. */
const NAMES: Record<Reference, string> = { utc: 'UTC', computer: 'COMPUTER TIME', offset: 'OFFSET', tai: 'TAI' };
/** The colour of each reference (user, 2026-12-06: "three different colours time codes"). Why: the frame screen shows it. */
const INK: Record<Reference, DotColour> = { utc: 'green', computer: 'blue', offset: 'yellow', tai: 'green' };
/** The model number on each generator. Why: one model for all rates (user, 2026-12-17); the foot tells the rate. */
const MODEL = 'M752G';
/** Gives the model and the rate ("M752G 25"). Why: the tooltips and the screen reader must tell the seven apart. */
const tag = (rate: Rate) => `${MODEL} ${rate.name}`;
/** Escapes text for HTML (HyperText Markup Language). Why: labels and offsets go into innerHTML. */
const escapeHtml = (value: unknown) => String(value ?? '').replace(/[&<>"]/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[character]!));

/** Gives the OFFSET pick: the list of zone offsets from the Tap (before it answers, only the current one). Why: the OFFSET generator needs it. */
function offsetPick(rate: Rate): string {
  const state = ltc.state, current = state?.rates.find((candidate) => candidate.key === rate.key)?.offset_s ?? 0;
  const list = state?.offsets ?? [{ s: current, label: offsetText(current) }];
  const options = list.map((offset) => `<option value="${offset.s}"${offset.s === current ? ' selected' : ''}>UTC${escapeHtml(offset.label)}</option>`).join('');
  return `<select class="ltc-offset" data-ltc-offset="${rate.key}" data-dm-cols="9" aria-label="${tag(rate)} OFFSET: UTC plus"${ltc.online ? '' : ' disabled'}>${options}</select>`;
}

/** Gives the HTML of one generator: legend, lamp, OFFSET pick, LISTEN and RUN. Why: each TCG module has three. */
function generatorHtml(rate: Rate, reference: Reference): string {
  const flow = `wbs-ltc-${rate.key}-${reference}`;
  const lamp = reference === 'utc' ? `<i class="ir-led ir-led-green ltc-lock" data-ltc-lock="${rate.key}" title="NTP synchronized: the UTC second is the 1PPS"></i>` : '';
  return `<div class="wbs-mod-grp ltc-gen" title="${escapeHtml(`${tag(rate)} ${NAMES[reference]}: transmits ${flow} (mono, 48 kHz)`)}">
      <div class="ltc-legend">${NAMES[reference]}${lamp}</div>
      ${reference === 'offset' ? offsetPick(rate) : ''}
      <span class="ltc-run-row ltc-listen-row"><button type="button" class="ltc-listen${speaker.playing === speakerId(rate.key, reference) ? ' lit' : ''}${armed === `${rate.key}:${reference}` ? ' armed' : ''}" data-ltc-listen="${rate.key}:${reference}" aria-pressed="${speaker.playing === speakerId(rate.key, reference)}" aria-label="${tag(rate)} ${NAMES[reference]} LISTEN" title="${escapeHtml(speaker.playing === speakerId(rate.key, reference) ? `LISTEN: ${tag(rate)} ${NAMES[reference]} is playing on this computer's speakers; press to stop` : `LISTEN: ${tag(rate)} ${NAMES[reference]} made in this browser and played on this computer's speakers. LTC is a loud, harsh buzz: turn the speakers down first; press twice`)}"><i></i></button><b>LISTEN</b><span class="dm-name ltc-warn" data-ltc-warn="${rate.key}:${reference}" style="--dm-cols:7"></span></span>
      <span class="ltc-run-row"><button type="button" class="ir-led ir-led-green ir-led-sq ltc-start${ltc.active(rate.key, reference) || always(rate.key, reference) ? ' lit' : ''}" data-ltc-start="${rate.key}:${reference}" aria-label="${tag(rate)} ${NAMES[reference]} RUN" aria-pressed="${ltc.active(rate.key, reference) || always(rate.key, reference)}"${!ltc.online ? ' disabled title="Start the Ward-Beck Audio Tap: it makes the timecode"' : always(rate.key, reference) ? ' disabled title="TC100 UTC always runs: the house timecode, M752R reads it"' : ' title="RUN: the timecode and its transmitter (lit while they run)"'}></button><b>RUN</b></span>
    </div>`;
}

/** Tells if a generator always runs: TC100 UTC and TC100 TAI (International Atomic Time) (user, 2026-12-06: "TC100UTC must always be on … it cannot be shut off"). Why: its RUN key is disabled. */
const always = (key: string, reference: Reference) => key === '100' && (reference === 'utc' || reference === 'tai');

/** Gives the HTML of one TCG module (one rate). Why: the rack has one module for each rate. */
function moduleHtml(rate: Rate): string {
  return `<section class="wbs-mod ltc-mod" data-ltc="${rate.key}" aria-label="${MODEL} LTC Generator ${rate.name} fps" title="${MODEL}: SMPTE ST 12-1 linear timecode, ${rate.name} fps">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${MODEL}</span></div>
    <!-- the frames ONLY, big: the last two digits of the running generator's timecode (user, 2026-12-06: "all displays
         on all tcg at the top shall be the last two digits ONLY"; earlier "just show the trailing number change"):
         UTC first, then COMPUTER TIME, then OFFSET, in its colour; the three under it RUN keys -->
    <div class="ltc-big" data-ltc-big="${rate.key}"><span class="dm-name ltc-div" data-ltc-div="FF" title="FF"></span></div>
    ${REFERENCES.map((reference) => generatorHtml(rate, reference)).join('')}
    <div class="wbs-mod-does">SMPTE LTC / GEN ${rate.name}${rate.drop ? '' : ' FPS'}</div>
  </section>`;
}

/**
 * Shows frame `frames` on a frame screen, in `ink`.
 *
 * Why: the screens are drawn one time (user, 2026-12-06: "maybe pre render these as it loads"): each label 00 … the
 * last of the rate, and the dark one, when the rack is made (and again for a new colour). A new frame then only shows
 * another label.
 */
function showFrame(element: Element, rate: Rate, frames: string, ink: DotColour): void {
  const screen = element as HTMLElement;
  if (screen.dataset.pre !== ink) {
    screen.dataset.pre = ink;
    screen.classList.add('dm-name', 'ltc-pre');
    screen.style.setProperty('--dm-cols', '2');
    const frameCount = Math.ceil(rate.num / rate.den);
    screen.innerHTML = ['', ...Array.from({ length: frameCount }, (_, frameIndex) => String(frameIndex).padStart(2, '0'))].map((text) => dotNameSvg(text, 2, ink).replace('<svg', `<svg data-ff="${text}"`)).join('');
    delete screen.dataset.ff;
  }
  if (screen.dataset.ff === frames) return;
  screen.querySelector(`svg[data-ff="${screen.dataset.ff ?? ''}"]`)?.classList.remove('on');
  screen.querySelector(`svg[data-ff="${frames}"]`)?.classList.add('on');
  screen.dataset.ff = frames;
  screen.title = frames;
}

/**
 * The view of the LTC rack: the MXL clock, the seven rates, the SKOTEL and the M752R reader.
 *
 * Why: the XTM (Ward-Beck XTM console) makes one LtcView for the SCIENCE ▸ LTC rack (src/app.ts).
 */
export class LtcView {
  constructor(private rackElement: HTMLElement) {}

  /** Starts the poll and the listeners, and draws the rack. Why: the XTM calls it one time after it makes the view. */
  build(): this {
    ltc.onChange(() => this.render());
    ltc.watch(this.rackElement);
    speaker.onChange(() => this.render());
    racks.onChange(drawWhenShown(this.rackElement, () => this.render())); // The flows that TC-R offers.
    racks.watch(this.rackElement);
    this.render();
    this.rackElement.addEventListener('change', (changeEvent) => {
      const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-offset]');
      if (select) void ltc.setOffset(select.dataset.ltcOffset!, +select.value);
      const receiverSelect = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-rx]');
      if (receiverSelect) void ltc.setReader(receiverSelect.value, +(receiverSelect.dataset.ltcRx || 0));
      const level = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-ltc-subcarrier-level]');
      if (level) void ltc.setSubcarrier({ level_dbfs: +level.value });
    });
    wireSkotel(this.rackElement, () => this.render());
    wireCdd(this.rackElement, () => this.render());
    wireNrc(this.rackElement, () => this.render());
    // Hold the model number of TC-R: its circuit board has the raw audio.
    boardSource({ root: this.rackElement, of: (moduleElement) => (moduleElement.classList.contains('tcr-mod') ? { open: async () => tcrExtra() } : null) });
    this.rackElement.addEventListener('click', (clickEvent) => {
      const pop = (clickEvent.target as HTMLElement).closest<HTMLButtonElement>('button[data-tcr-pop]');
      if (pop) { popOutTcr(pop.dataset.tcrPop === 'tcrc'); return; }
      const subcarrierKey = (clickEvent.target as HTMLElement).closest<HTMLButtonElement>('button[data-ltc-subcarrier]');
      if (subcarrierKey) { if (!subcarrierKey.disabled) void ltc.setSubcarrier({ on: !ltc.state?.subcarrier?.on }); return; }
      const listenKey = (clickEvent.target as HTMLElement).closest<HTMLButtonElement>('button[data-ltc-listen]');
      if (listenKey) { this.listen(listenKey.dataset.ltcListen!); return; }
      const runKey = (clickEvent.target as HTMLElement).closest<HTMLButtonElement>('button[data-ltc-start]');
      if (!runKey || runKey.disabled) return;
      const [key, reference] = runKey.dataset.ltcStart!.split(':') as [string, Reference];
      void ltc.setActive(key, reference, !ltc.active(key, reference));
    });
    // Lazy: the screens run only while the rack shows. A screen is drawn again only when its label changed.
    shownFrames(this.rackElement, () => this.paint());
    return this;
  }

  /** LISTEN: the first push shows the warning, the second plays. On the generator that plays, it stops. Why: LTC is loud. */
  private listen(id: string): void {
    const [key, reference] = id.split(':') as [string, Reference];
    const generatorNumber = speakerId(key, reference), rate = RATES.find((candidate) => candidate.key === key)!;
    if (speaker.playing === generatorNumber) { speaker.stop(); armed = ''; return; }
    if (armed === id && performance.now() - armedAt < ARM_MILLISECONDS) {
      armed = '';
      void speaker.play(generatorNumber, rate, ltc.shift(key, reference));
      return;
    }
    armed = id; armedAt = performance.now();
    this.render();
    setTimeout(() => { if (armed === id && performance.now() - armedAt >= ARM_MILLISECONDS - 100) { armed = ''; this.render(); } }, ARM_MILLISECONDS);
  }

  /** Draws the rack again (only the modules that changed). Why: each change of state calls it. */
  private render(): void {
    this.stamp = -1;
    // Only the modules that changed are drawn again (src/modules/rack-patch.ts).
    patchRack(this.rackElement, `<div class="wbs-bay ltc-bay">${mxlHtml()}${RATES.map((rate) => (rate.key === '29df' ? skotelHtml() : '') + moduleHtml(rate)).join('')}${tcrHtml()}${cddRackHtml()}${nrcHtml()}</div>`);
    // Draw the frames of each TCG now, dark, so that no screen waits for its first frame.
    for (const rate of RATES) this.rackElement.querySelectorAll(`[data-ltc-big="${rate.key}"] [data-ltc-div]`).forEach((element) => showFrame(element, rate, '', 'green'));
    this.paint();
  }

  /** The stamp of the last reply that TC-R drew. Why: TC-R is drawn again only for a new reply. */
  private stamp = -1;
  /** Draws the screens at each frame while the rack shows. Why: the timecodes run live. */
  private paint(): void {
    if (ltc.stamp !== this.stamp) { this.stamp = ltc.stamp; paintTcr(this.rackElement); }
    runTcr(this.rackElement);
    paintMxl(this.rackElement);
    paintSkotel(this.rackElement);
    paintCdd(this.rackElement);
    paintNrc(this.rackElement);
    // The warning on the armed generator: big yellow, blinking (as the dot alarm), LOUD then AGAIN.
    const blink = Math.floor(performance.now() / 400) % 2 === 0;
    this.rackElement.querySelectorAll<HTMLElement>('[data-ltc-warn]').forEach((warning) => {
      const text = warning.dataset.ltcWarn === armed ? (blink ? 'LOUD!' : 'AGAIN') : '';
      if (warning.dataset.shown === text) return;
      warning.dataset.shown = text;
      warning.classList.toggle('on', !!text);
      setDotName(warning, text, 7, 'yellow');
    });
    const now = Date.now() / 1000;
    const ntp = !!ltc.state?.ntp.synchronized;
    for (const rate of RATES) {
      // Only a generator that runs shows its timecode (user, 2026-12-06: "only the started ones should count").
      const reference = REFERENCES.find((candidate) => ltc.active(rate.key, candidate) || (always(rate.key, candidate) && ltc.online));
      const divs = this.rackElement.querySelectorAll(`[data-ltc-big="${rate.key}"] [data-ltc-div]`);
      const frames = reference ? label(rate, (((now + ltc.shift(rate.key, reference)) % 86400) + 86400) % 86400).slice(-2) : '';
      divs.forEach((element) => showFrame(element, rate, frames, reference ? INK[reference] : 'green'));
      this.rackElement.querySelector(`[data-ltc-lock="${rate.key}"]`)?.classList.toggle('lit', ltc.online && ntp);
    }
  }
}
