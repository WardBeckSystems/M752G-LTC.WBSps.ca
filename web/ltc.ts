/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The client of the LTC generators in the Tap (Ward-Beck Audio Tap LTC.WBSps.ca/rust, /api/ltc): seven rates × UTC /
 * COMPUTER / OFFSET. Each generator is a mono 48 kHz flow wbs-ltc-<rate>-<ref> with its own AES67 transmitter
 * (.161 … .181).
 *
 * Why: the face needs the state of the Tap (the shifts of the references, NTP, the OFFSET picks, the word of M752R).
 * The face polls the Tap ten times each second while the rack shows. The screens calculate the running timecode from
 * the clock of this computer, with the rules of the Tap (timecode.ts). Thus they run at frame rate without a request
 * to the Tap for each frame.
 * Why a separate file: the client is one job, apart from the drawing (index.ts, MXL.ts, TCR.ts, SKOTEL.ts). It
 * re-exports the arithmetic (timecode.ts) and the split screen (tc-split.ts), so that the other files import from
 * './ltc' only.
 */

import { cddShape } from './CDD';
import { nrcShape } from './NRC';
import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';

export { RATES, sepOf, tcText, label, daySecOf, offsetText, type Rate } from './timecode';
export { tcSplitHtml, paintTcSplit } from './tc-split';

/** The address of the Tap. Why: the poll and the POSTs go to the same Tap. */
const DAEMON = tapBase();

/** A reference of a generator. 'tai' is TC100 on TAI only (the generator of the MXL module). Why: the API names it so. */
export type Ref = 'utc' | 'computer' | 'offset' | 'tai';
/** One generator in GET /api/ltc. Why: the face shows its state and its RUN key. */
export interface LtcGen { ref: Ref; flow_id: string; label: string; tc: string; shift_s: number; locked: boolean; active: boolean }
/** One rate in GET /api/ltc, with its generators. Why: each M752G shows one rate. */
export interface LtcRate { key: string; model: string; fps: number; name: string; drop: boolean; offset_s: number; gens: LtcGen[] }
/** One M752R reader in GET /api/ltc (reader.rs in the Tap). Why: M752R and its pop-out page show it. */
export interface LtcReader {
  source: string; channel: number; label: string; channels: number; locked: boolean;
  tc: string | null; rate: string | null; drop: boolean | null; colour: boolean | null; user: string | null;
  flags: boolean[] | null; parity_ok: boolean | null; bits: string | null; fps_heard: number; peak_dbfs: number;
  /** The RMS of the last 480 samples, and the samples (the raw PCM). */
  rms_dbfs?: number; scope?: number[]; words: number; error: string;
}
/** The comparison of the two readers in GET /api/ltc (reader.rs compare). Why: M752R shows the OFFSET 2 - 1. */
export interface LtcCompare { locked: boolean; a: boolean; b: boolean; offset_s?: number; offset_frames?: number; fps?: number }
/** Gives reader 0 or reader 1 of a state. Why: the two readers have different keys in the reply. */
export const readerOf = (s: LtcState | null | undefined, i: number): LtcReader | undefined => (i ? s?.reader2 : s?.reader);
/**
 * Gives an offset as text: frames to two places, and milliseconds. Without lock, it tells which reader is missing.
 *
 * Why: M752R and the TCRC page show the offset in the same way.
 */
export function compareText(c: LtcCompare | undefined): { f: string; ms: string } {
  if (!c?.locked || c.offset_s === undefined || c.offset_frames === undefined) return { f: c && (c.a || c.b) ? (c.a ? 'NO B' : 'NO A') : '--', ms: '' };
  const sign = (v: number) => (v > 0 ? '+' : v < 0 ? '-' : ' ');
  const f = Math.abs(c.offset_frames);
  return { f: `${sign(c.offset_frames)}${f >= 100 ? f.toFixed(0) : f.toFixed(2)} F`, ms: `${sign(c.offset_s)}${Math.abs(c.offset_s * 1000).toFixed(1)} MS` };
}
/** The reply of GET /api/ltc. Why: the whole face reads it. */
export interface LtcState {
  running: boolean;
  reader?: LtcReader;
  /** The second receiver of M752R (user, 2026-12-10: "a second receiver and an offset calculated"). */
  reader2?: LtcReader;
  /** reader2 − reader at the same instant, from the end of each word in its own samples (reader.rs compare). */
  compare?: LtcCompare;
  ntp: { synchronized: boolean; pps: boolean };
  local_offset_s: number;
  offsets: { s: number; label: string }[];
  error: string;
  rates: LtcRate[];
  /** The generator of the SKOTEL TCG-80 (rust/src/skotel.rs). */
  skotel?: { flow_id: string; label: string; active: boolean; run: boolean; mode: string; show?: string; user?: string; tc: string };
  /** The second SKOTEL TCG-80 (user, 2026-12-18). */
  skotel2?: { flow_id: string; label: string; active: boolean; run: boolean; mode: string; show?: string; user?: string; tc: string };
  /** SC ÷1000: the NTSC (National Television System Committee) colour subcarrier ÷ 1000, a 3579.545 Hz sine flow (rust/src/subcarrier.rs). */
  subcarrier?: SubcarrierState;
}
/** SC ÷1000 in GET /api/ltc. Why: its key and its LEVEL pick on the M752G MXL clock module show it. */
export interface SubcarrierState { flow_id: string; label: string; on: boolean; level_dbfs: number; frequency_hz: number; levels: number[] }
/** The shape of SC ÷1000 for the poll: what changes the HTML. */
const subcarrierShape = (state: LtcState | null) => JSON.stringify(state?.subcarrier ? [state.subcarrier.on, state.subcarrier.level_dbfs] : null);

/** The three references of each rate, in the order of the modules. Why: the face draws one generator for each. */
export const REFS: Ref[] = ['utc', 'computer', 'offset'];

/**
 * The poll of the Tap and its last reply, and the POSTs of the face.
 *
 * Why: the face needs one shared state. Many draws read it, but only one poll runs.
 */
class Ltc {
  state: LtcState | null = null;
  online = false;
  /** Counts the replies of the Tap. The screens of the reader are drawn again only when it changes. */
  stamp = 0;
  private listeners = new Set<() => void>();
  private timer = new ShownTimer(100, () => void this.poll());
  private busy = false;

  /** Calls `cb` when the shape of the state changes. Why: the rack is drawn again only then. */
  onChange(cb: () => void): void { this.listeners.add(cb); }
  /** Tells each listener of a change. Why: one place for each change of state. */
  private emit(): void { this.listeners.forEach((cb) => cb()); }
  /** Polls while `el` shows. Why: a hidden rack must not load the Tap ("lazy off screen"). */
  watch(el: Element): void { this.timer.watch(el); }

  /**
   * Gets GET /api/ltc one time. It tells the listeners only when the shape changes (offsets, RUN, NTP, readers).
   *
   * Why: the timer calls it each 100 ms. A Tap that does not answer sets `online` to false.
   */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const d = (await (await fetch(`${DAEMON}/api/ltc`, { cache: 'no-store' })).json()) as LtcState;
      const shape = JSON.stringify([d.offsets?.length, d.rates?.map((r) => [r.offset_s, r.gens.map((g) => g.active)]), d.ntp, this.online, d.reader?.source, d.reader?.label, d.reader2?.source, d.reader2?.label, cddShape(d), nrcShape(d), subcarrierShape(d)]);
      this.stamp++;
      const was = this.state ? JSON.stringify([this.state.offsets?.length, this.state.rates?.map((r) => [r.offset_s, r.gens.map((g) => g.active)]), this.state.ntp, true, this.state.reader?.source, this.state.reader?.label, this.state.reader2?.source, this.state.reader2?.label, cddShape(this.state), nrcShape(this.state), subcarrierShape(this.state)]) : '';
      this.state = d;
      this.online = true;
      if (shape !== was) this.emit();
    } catch {
      if (this.online || !this.state) { this.online = false; this.state = null; this.emit(); }
    } finally {
      this.busy = false;
    }
  }

  /**
   * Gives the shift of a reference from UTC, in seconds, as the Tap has it.
   *
   * Why: the screens calculate the label from it. Before the Tap answers, COMPUTER is the zone of this browser.
   */
  shift(rateKey: string, ref: Ref): number {
    const g = this.state?.rates.find((r) => r.key === rateKey)?.gens.find((x) => x.ref === ref);
    if (g) return g.shift_s;
    return ref === 'computer' ? -new Date().getTimezoneOffset() * 60 : 0;
  }

  /** Tells if this generator runs (its RUN is on). Why: the RUN key and the screens show it. */
  active(rateKey: string, ref: Ref): boolean {
    return !!this.state?.rates.find((r) => r.key === rateKey)?.gens.find((x) => x.ref === ref)?.active;
  }

  /**
   * Starts or stops one generator: its flow and its transmitter.
   *
   * Why: the RUN key calls it. The key changes at once; the reply of the Tap then gives the true state.
   */
  async setActive(rateKey: string, ref: Ref, on: boolean): Promise<void> {
    const g = this.state?.rates.find((r) => r.key === rateKey)?.gens.find((x) => x.ref === ref);
    if (g) g.active = on;
    this.emit();
    try {
      const d = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ key: rateKey, ref, active: on }) })).json();
      if (d?.rates) this.state = d;
    } catch { /* The next poll gives the state. */ }
    this.emit();
  }

  /** Sets the source of M752R receiver `i`: a flow id ('' = nothing). Why: the RECEIVER pick calls it. */
  async setReader(source: string, i = 0): Promise<void> {
    const r = readerOf(this.state, i);
    if (r) r.source = source;
    try {
      const d = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ [i ? 'reader2' : 'reader']: { source, channel: 0 } }) })).json();
      if (d?.rates) this.state = d;
    } catch { /* The next poll gives the state. */ }
    this.emit();
  }

  /**
   * Sets SC ÷1000: ON and / or its LEVEL in dBFS (decibels relative to full scale).
   *
   * Why: its key and its LEVEL pick call it (user, 2026-12-19: "and this should be outputted so it can be multiplied").
   * The key changes at once; the reply of the Tap then gives the true state.
   */
  async setSubcarrier(change: { on?: boolean; level_dbfs?: number }): Promise<void> {
    if (this.state?.subcarrier) Object.assign(this.state.subcarrier, change);
    this.emit();
    try {
      const reply = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ subcarrier: change }) })).json();
      if (reply?.rates) this.state = reply;
    } catch { /* The next poll gives the state. */ }
    this.emit();
  }

  /** Sets the OFFSET of a rate, in seconds. Why: the OFFSET pick calls it. The screens change at once. */
  async setOffset(rateKey: string, s: number): Promise<void> {
    const r = this.state?.rates.find((x) => x.key === rateKey);
    if (r) { r.offset_s = s; r.gens.forEach((g) => { if (g.ref === 'offset') g.shift_s = s; }); }
    try {
      const d = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ key: rateKey, offset_s: s }) })).json();
      if (d?.rates) this.state = d;
    } catch { /* The next poll gives the state. */ }
    this.emit();
  }
}

/** The one client of the LTC rack. Why: each file of the face shares it. */
export const ltc = new Ltc();
