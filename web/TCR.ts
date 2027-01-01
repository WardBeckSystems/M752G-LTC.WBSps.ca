/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M752R (TC-R, the TCR (Timecode Reader)), the timecode reader: any flow in, the LTC (Linear Timecode) and the bits
 * of each word out.
 *
 * Why: the user asked for it (user, 2026-12-06: "a time code reader and decoder … an audio receiver that has a list
 * of started LTC and a few audio inputs … listen to LTC and decode and decipher the bits that make it work").
 * Why a separate file: TC-R is one module, apart from the TCG (Timecode Generator) modules (index.ts). index.ts calls
 * `tcrHtml`, `paintTcr`, `runTcr` and `tcrExtra`.
 *
 *   RECEIVER   A red pick: the started LTC generators first, then each other flow.
 *   timecode   What it reads, on green dot matrix. Lamps: LOCK (a word in the last ¼ second), `DF` (drop frame), `CF`
 *              (colour frame), `PAR` (parity: an even number of zeros).
 *   RATE       The rate that the labels and the drop flag tell. USER: the eight user-bit groups (hexadecimal).
 *   RECEIVER 2 A second receiver, its timecode and LOCK lamp (user, 2026-12-10: "a second receiver and an offset
 *              calculated"), and OFFSET: B − A in frames above milliseconds (the compare of the Tap: reader.rs).
 *   TCRC       The TCRC (Timecode Reader Compare) in its own window: both timecodes, the difference between them as a
 *              number, their levels (/tcrc).
 *   POP OUT    The reader alone in its own window, one big dot-matrix screen that scales (/tcr, tcr-page.ts).
 *   AUDIO      What it hears (user, 2026-12-06: "an audio vu meter as well displaying the raw audio data pcm"): the
 *              level, an RMS (Root Mean Square) bar and a peak tick on −60 … 0 decibels relative to full scale, above
 *              a scope of the last 480 samples (10 milliseconds at 48 kilohertz: the biphase square wave). Only on its circuit board: hold TC-R (the model number) to open it (user, 2026-12-06: "this is not really needed … if the user touches the TCR and
 *              goes deep into the circuit weeds").
 *   BITS       The 80 bits of the last word, five rows of 16, bit 0 top left: lit = 1. The sync word (the last row)
 *              is amber.
 * The Tap decodes (SUB MODULE - LTC.WBSps.ca/rust reader.rs, wbs_generators::ltc::Decoder). This file draws what it tells.
 */

import { racks } from '../../src/audio/engine/racks';
import { heldOption } from '../../src/modules/flow-options';
import type { Extra } from '../../src/modules/board-parts';
import { setDotName } from '../../src/views/xtm/lib/dot-name';
import { ltc, tcText, tcSplitHtml, paintTcSplit, RATES, label, daySecondsOf, readerOf, compareText, type Rate } from './ltc';
import { escapeMarkup } from '../../src/core/escape-markup';


/**
 * Gives the RECEIVER pick of receiver `readerIndex`: the started LTC first, then the other flows.
 *
 * Why: the user picks what TC-R reads. It is exported, because the CPU (Central Processing Unit) card of the M4000 picks its two receivers from
 * the same list.
 */
export function pick(readerIndex = 0): string {
  const reader = readerOf(ltc.state, readerIndex), current = reader?.source ?? '';
  const started = new Set(ltc.state?.rates.flatMap((rate) => rate.gens.filter((generator) => generator.active).map((generator) => generator.flow_id)) ?? []);
  for (const unit of [ltc.state?.skotel, ltc.state?.skotel2]) if (unit?.active) started.add(unit.flow_id); // Each SKOTEL TCG-80, while its POWER is on.
  const flows = racks.flows;
  // The LTC of any other module (wbs-ltc-…, not one of these generators: UDT-A / UDT-B of the UP/DOWN TIMER …)
  // while its flow is there (user, 2026-12-12: "the UDT should output itself like the other tcg").
  const mine = new Set(ltc.state?.rates.flatMap((rate) => rate.gens.map((generator) => generator.flow_id)) ?? []);
  for (const unit of [ltc.state?.skotel, ltc.state?.skotel2]) if (unit) mine.add(unit.flow_id);
  for (const flow of flows) if (flow.id.startsWith('wbs-ltc-') && !mine.has(flow.id)) started.add(flow.id);
  const option = (id: string, label: string) => `<option value="${escapeMarkup(id)}"${id === current ? ' selected' : ''}>${escapeMarkup(label)}</option>`;
  const ltcs = flows.filter((flow) => started.has(flow.id)).map((flow) => option(flow.id, flow.label)).join('');
  const rest = flows.filter((flow) => !flow.id.startsWith('wbs-ltc-')).map((flow) => option(flow.id, `${flow.label} (${flow.channels})`)).join('');
  // a source that is not in the list stays picked: its name and GONE, never its id (src/modules/flow-options.ts, XTM (Ward-Beck XTM console) issue 444)
  const lost = heldOption('ltc-reader', current, reader?.label, 16, 1).option;
  // A Tap from before TC-R answers /api/ltc without a reader. It cannot receive (install the new Tap).
  const old = ltc.online && !reader;
  const off = !ltc.online ? ' disabled title="Start the Ward-Beck Audio Tap: it reads the timecode"' : old ? ' disabled title="This Ward-Beck Audio Tap has no M752R: install the new one (linux/install.sh)"' : '';
  return `<select class="ltc-rx" data-ltc-rx="${readerIndex}" aria-label="M752R receiver ${readerIndex + 1}"${off}>
    ${!ltc.online || old ? `<option value="">${!ltc.online ? 'no TAP' : 'UPDATE TAP'}</option>` : ''}${lost}${ltcs ? `<optgroup label="LTC (started)">${ltcs}</optgroup>` : ''}${rest ? `<optgroup label="AUDIO">${rest}</optgroup>` : ''}</select>`;
}

/** Gives one lamp with its legend. Why: TC-R has the lamps LOCK, `DF`, `CF`, `PAR` and LOCK 2. */
const lamp = (key: string, name: string, title: string) =>
  `<span class="tcr-lamp"><i class="ir-led ir-led-green" data-tcr-lamp="${key}" title="${title}"></i><b>${name}</b></span>`;

/**
 * Gives the path of bit `bitIndex` in the bit grid (five rows of 16 dots).
 *
 * Why: the grid is four paths (off, lit, the sync row off and lit). A word changes four attributes, not 80 dots
 * (user, 2026-12-06: "this is an illustration … display less").
 */
const dot = (bitIndex: number) => { const horizontal = 4 + (bitIndex % 16) * 7, vertical = 4 + Math.floor(bitIndex / 16) * 7; return `M${horizontal - 2.3} ${vertical}a2.3 2.3 0 1 0 4.6 0a2.3 2.3 0 1 0 -4.6 0`; };
/** Gives the empty bit grid. Why: `paintBits` fills its four paths. */
function bitsSvg(): string {
  return `<svg class="tcr-bits" viewBox="0 0 113 36" role="img" aria-label="the 80 bits of the word read">${['off', 'on', 'sync', 'sync on'].map((pathClass) => `<path class="${pathClass}" d=""/>`).join('')}</svg>`;
}
/** Draws the 80 bits of a word into the grid, when they changed. Why: BITS shows the last word read. */
function paintBits(svg: Element | null, bits: string): void {
  if (!svg || (svg as SVGElement).dataset.bits === bits) return;
  (svg as SVGElement).dataset.bits = bits;
  const paths = ['', '', '', ''];
  for (let bitIndex = 0; bitIndex < 80; bitIndex++) paths[(bitIndex >= 64 ? 2 : 0) + (bits[bitIndex] === '1' ? 1 : 0)] += dot(bitIndex);
  svg.querySelectorAll('path').forEach((path, pathIndex) => path.setAttribute('d', paths[pathIndex]!));
}

/**
 * The anchor of each receiver: the last word read, its rate and the time it came.
 *
 * Why: the timecode runs on here between the reads (user, 2026-12-06: "slow down… predict the loop"). The last word
 * read anchors the count. Each frame shows the label that it predicts. A read more than two frames from the
 * prediction sets a new anchor. The illustrations (the bits, the scope) change one time each second: ten words of
 * the same are good.
 */
const anchors: ({ rate: Rate; seconds: number; at: number } | null)[] = [null, null, null, null, null, null];
/** The raw audio on the circuit board of TC-R (hold the model number): what receiver 1 hears. */
export const tcrExtra = (): Extra => ({
  parts: () => ({ circuit: `<div class="tcr-mod tcr-weeds"><div class="ir-deep-graph"><b>AUDIO</b><em>THE LAST 480 SAMPLES</em></div>
      <svg class="tcr-scope" viewBox="0 0 480 100" preserveAspectRatio="none" role="img" aria-label="the raw PCM: the last 480 samples"><line x1="0" y1="50" x2="480" y2="50" class="axis"/><polyline data-tcr-scope points=""/></svg>
      <div class="tcr-level" title="level: RMS bar, peak tick (−60 … 0 dBFS)"><i class="tcr-rms" data-tcr-rms></i><i class="tcr-pk" data-tcr-pk></i></div>
      <div class="tcr-scale"><span>-60</span><span>-40</span><span>-20</span><span>-6</span><span>0</span></div></div>` }),
  paint: paintAudio,
});
/** When the scope was drawn. Why: it changes one time each second (a word is the same as the next). */
let scopeAt = 0;
/** Draws the raw audio: the level on −60 … 0 decibels relative to full scale, and the samples as a trace (full scale = the box). */
function paintAudio(root: Element): void {
  const reader = ltc.state?.reader;
  const percentOf = (decibels: number | undefined) => `${Math.max(0, Math.min(100, (((decibels ?? -120) + 60) / 60) * 100)).toFixed(1)}%`;
  root.querySelector<HTMLElement>('[data-tcr-rms]')?.style.setProperty('width', percentOf(reader?.rms_dbfs));
  root.querySelector<HTMLElement>('[data-tcr-pk]')?.style.setProperty('left', percentOf(reader?.peak_dbfs));
  const line = root.querySelector('[data-tcr-scope]'), now = performance.now();
  if (!line || (now - scopeAt < 1000 && line.getAttribute('points'))) return;
  scopeAt = now;
  line.setAttribute('points', (reader?.scope ?? []).map((sample, sampleIndex) => `${sampleIndex},${(50 - sample * 48).toFixed(1)}`).join(' '));
}
/** The time of the last draw of the bits and the scope. Why: they change only one time each second. */
let slowAt = 0;

/** Gives the HTML (HyperText Markup Language) of the TC-R module. Why: index.ts puts it last in the rack. */
export function tcrHtml(): string {
  return `<section class="wbs-mod ltc-mod tcr-mod" aria-label="M752R Timecode Reader" title="M752R: reads SMPTE LTC from any flow and shows the bits of each word">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M752R</span></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">RECEIVER</div>${pick()}</div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">TIMECODE</div>${tcSplitHtml('data-tcr-screen="0"')}
      <div class="tcr-lamps">${lamp('lock', 'LOCK', 'a word read in the last quarter second')}${lamp('drop', 'DF', 'drop frame (bit 10)')}${lamp('colour', 'CF', 'colour frame (bit 11)')}${lamp('parity', 'PAR', 'an even number of zeros: the phase correction bit right')}</div></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">RECEIVER 2</div>${pick(1)}${tcSplitHtml('data-tcr-screen="1"')}
      <div class="tcr-lamps">${lamp('lock2', 'LOCK', 'receiver 2: a word read in the last quarter second')}</div>
      <div class="ltc-legend">OFFSET  2 - 1</div><span class="dm-name" data-tcr="off" style="--dm-cols:8" title="receiver 2 less receiver 1, frames at receiver 1's rate"></span><span class="dm-name" data-tcr="offms" style="--dm-cols:9" title="the same in milliseconds"></span></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">RATE</div><span class="dm-name" data-tcr="rate" style="--dm-cols:8"></span>
      <div class="ltc-legend">USER BITS</div><span class="dm-name" data-tcr="user" style="--dm-cols:8"></span></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">BITS</div>${bitsSvg()}</div>
    <div class="wbs-mod-grp tcr-grp tcr-pops"><button type="button" class="wbs-key tcr-pop" data-tcr-pop title="M752R in its own window: a big dot-matrix screen that scales (the address /tcr)">POP OUT</button>
      <button type="button" class="wbs-key tcr-pop" data-tcr-pop="tcrc" title="TCRC, the compare, in its own window: both timecodes, the difference between them, their levels (the address /tcrc)">TCRC</button></div>
    <div class="wbs-mod-does">Timecode Reader</div>
  </section>`;
}

/**
 * Sets the anchor of receiver `readerIndex` from the last read. A read more than two frames from the prediction sets a new
 * anchor. Without lock, it shows the last label in red.
 *
 * Why: `runTcr` counts on from the anchor at each frame.
 */
function anchorOf(root: Element, readerIndex: number): void {
  const reader = readerOf(ltc.state, readerIndex), on = !!reader?.locked;
  const rate = RATES.find((candidate) => candidate.name === reader?.rate);
  if (on && rate && reader?.tc) {
    const seconds = daySecondsOf(rate, reader.tc), now = performance.now(), anchor = anchors[readerIndex];
    const guess = anchor && anchor.rate === rate ? anchor.seconds + (now - anchor.at) / 1000 : NaN;
    if (!(Math.abs(guess - seconds) < (2 * rate.den) / rate.num)) anchors[readerIndex] = { rate, seconds, at: now };
  } else {
    anchors[readerIndex] = null;
    paintTcSplit(root.querySelector(`[data-tcr-screen="${readerIndex}"]`), reader?.tc ? tcText(reader.tc, parseFloat(reader.rate ?? '') || 0, !!reader.drop) : '--:--:--:--', 'red');
  }
}

/** Draws what the Tap read: the anchors, the offset, RATE, USER, the lamps, the level, the scope and the bits.
 *
 * Why: index.ts calls it when a new reply of the Tap comes.
 */
export function paintTcr(root: Element): void {
  const reader = ltc.state?.reader;
  const on = !!reader?.locked;
  anchorOf(root, 0);
  anchorOf(root, 1);
  const compared = compareText(ltc.state?.compare), offsetInk = ltc.state?.compare?.locked ? 'green' : 'red';
  setDotName(root.querySelector('[data-tcr="off"]'), ltc.online && !ltc.state?.reader2 ? 'OLD TAP' : compared.f, 8, ltc.online && !ltc.state?.reader2 ? 'yellow' : offsetInk);
  setDotName(root.querySelector('[data-tcr="offms"]'), compared.ms || '-', 9, offsetInk);
  const old = ltc.online && !reader;
  setDotName(root.querySelector('[data-tcr="rate"]'), old ? 'OLD TAP' : reader?.rate ?? (reader?.source ? 'NO LTC' : '-'), 8, old ? 'yellow' : 'green');
  setDotName(root.querySelector('[data-tcr="user"]'), reader?.user ?? '--------', 8, 'green');
  const lit: Record<string, boolean> = { lock: on, lock2: !!ltc.state?.reader2?.locked, drop: on && !!reader?.drop, colour: on && !!reader?.colour, parity: on && !!reader?.parity_ok };
  root.querySelectorAll<HTMLElement>('[data-tcr-lamp]').forEach((lampElement) => lampElement.classList.toggle('lit', lit[lampElement.dataset.tcrLamp!]));
  const now = performance.now();
  if (on && now - slowAt < 1000 && root.querySelector('.tcr-bits')?.hasAttribute('data-bits')) return;
  slowAt = now;
  paintBits(root.querySelector('.tcr-bits'), on ? reader?.bits ?? '' : '');
}

/** Draws the predicted label of each receiver at each frame (only the half that changed). Why: the timecode runs live. */
export function runTcr(root: Element): void {
  anchors.forEach((anchor, readerIndex) => {
    if (!anchor) return;
    const seconds = anchor.seconds + (performance.now() - anchor.at) / 1000;
    paintTcSplit(root.querySelector(`[data-tcr-screen="${readerIndex}"]`), label(anchor.rate, ((seconds % 86400) + 86400) % 86400), 'green');
  });
}

/** Gives the single-input M752R of receiver `readerIndex` (2 … 5): one pick, its timecode, its rate and its bits. */
export function singleReaderHtml(readerIndex: number): string {
  const number = readerIndex - 1;
  return `<section class="wbs-mod ltc-mod tcr-mod" data-tcr-single="${readerIndex}" aria-label="M752R Timecode Reader ${number}" title="M752R: reads SMPTE LTC from any flow">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M752R</span></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">RECEIVER</div>${pick(readerIndex)}</div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">TIMECODE</div>${tcSplitHtml(`data-tcr-screen="${readerIndex}"`)}
      <div class="tcr-lamps">${lamp('lock', 'LOCK', 'a word read in the last quarter second')}${lamp('drop', 'DF', 'drop frame (bit 10)')}${lamp('colour', 'CF', 'colour frame (bit 11)')}${lamp('parity', 'PAR', 'an even number of zeros: the phase correction bit right')}</div></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">RATE</div><span class="dm-name" data-tcr="rate" style="--dm-cols:8"></span>
      <div class="ltc-legend">USER BITS</div><span class="dm-name" data-tcr="user" style="--dm-cols:8"></span></div>
    <div class="wbs-mod-grp tcr-grp"><div class="ltc-legend">BITS</div>${bitsSvg()}</div>
    <div class="wbs-mod-does">Timecode Reader ${number}</div>
  </section>`;
}

/** Draws what each single-input M752R read. Why: readers.ts calls it when a new reply of the Tap comes. */
export function paintSingleReaders(root: Element): void {
  root.querySelectorAll<HTMLElement>('[data-tcr-single]').forEach((module) => {
    const readerIndex = Number(module.dataset.tcrSingle);
    const reader = readerOf(ltc.state, readerIndex), on = !!reader?.locked;
    anchorOf(module, readerIndex);
    const old = ltc.online && !reader;
    setDotName(module.querySelector('[data-tcr="rate"]'), old ? 'OLD TAP' : reader?.rate ?? (reader?.source ? 'NO LTC' : '-'), 8, old ? 'yellow' : 'green');
    setDotName(module.querySelector('[data-tcr="user"]'), reader?.user ?? '--------', 8, 'green');
    const lit: Record<string, boolean> = { lock: on, drop: on && !!reader?.drop, colour: on && !!reader?.colour, parity: on && !!reader?.parity_ok };
    module.querySelectorAll<HTMLElement>('[data-tcr-lamp]').forEach((lampElement) => lampElement.classList.toggle('lit', lit[lampElement.dataset.tcrLamp!]));
    paintBits(module.querySelector('.tcr-bits'), on ? reader?.bits ?? '' : '');
  });
}
