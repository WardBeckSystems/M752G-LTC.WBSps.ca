/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The client of the LTC (Linear Timecode) generators in the Tap (Ward-Beck Audio Tap SUB MODULE - LTC.WBSps.ca/rust, /api/ltc):
 * seven rates × UTC (Coordinated Universal Time) / COMPUTER / OFFSET. Each generator is a mono 48 kilohertz flow
 * wbs-ltc-<rate>-<reference> with its own AES67 (Audio Engineering Society standard 67) transmitter (.161 … .181).
 *
 * Why: the face needs the state of the Tap (the shifts of the references, NTP (Network Time Protocol), the OFFSET picks, the word of M752R).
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

export { RATES, separatorOf, tcText, label, daySecondsOf, offsetText, type Rate } from './timecode';
export { tcSplitHtml, paintTcSplit } from './tc-split';

/** The address of the Tap. Why: the poll and the POSTs go to the same Tap. */
const DAEMON = tapBase();

/**
 * A reference of a generator. 'tai' is TC100 on TAI (International Atomic Time) only (the generator of the MXL (Media
 * eXchange Layer) module). Why: the API (Application Programming Interface) names it so.
 */
export type Reference = 'utc' | 'computer' | 'offset' | 'tai';
/** One generator in GET /api/ltc. Why: the face shows its state and its RUN key. */
export interface LtcGenerator { ref: Reference; flow_id: string; label: string; tc: string; shift_s: number; locked: boolean; active: boolean }
/** One rate in GET /api/ltc, with its generators. Why: each M752G shows one rate. */
export interface LtcRate { key: string; model: string; fps: number; name: string; drop: boolean; offset_s: number; gens: LtcGenerator[] }
/** One M752R reader in GET /api/ltc (reader.rs in the Tap). Why: M752R and its pop-out page show it. */
export interface LtcReader {
  source: string; channel: number; label: string; channels: number; locked: boolean;
  tc: string | null; rate: string | null; drop: boolean | null; colour: boolean | null; user: string | null;
  flags: boolean[] | null; parity_ok: boolean | null; bits: string | null; fps_heard: number; peak_dbfs: number;
  /** The RMS (Root Mean Square) of the last 480 samples, and the samples (the raw PCM (Pulse-Code Modulation)). */
  rms_dbfs?: number; scope?: number[]; words: number; error: string;
}
/** The comparison of the two readers in GET /api/ltc (reader.rs compare). Why: M752R shows the OFFSET 2 - 1. */
export interface LtcCompare { locked: boolean; a: boolean; b: boolean; offset_s?: number; offset_frames?: number; fps?: number }
/** Gives the source and label of each single-input reader. Why: the rack is drawn again when a pick changes. */
const singleShape = (state: LtcState) => [2, 3, 4, 5].map((readerIndex) => [readerOf(state, readerIndex)?.source, readerOf(state, readerIndex)?.label]);
/** Gives one reader of a state. Why: the two readers have different keys in the reply. */
export const readerOf = (state: LtcState | null | undefined, readerIndex: number): LtcReader | undefined => (readerIndex ? state?.[`reader${readerIndex + 1}` as 'reader2'] : state?.reader);
/**
 * Gives an offset as text: frames to two places, and milliseconds. Without lock, it tells which reader is missing.
 *
 * Why: M752R and the TCRC page show the offset in the same way.
 */
export function compareText(comparison: LtcCompare | undefined): { f: string; ms: string } {
  if (!comparison?.locked || comparison.offset_s === undefined || comparison.offset_frames === undefined) return { f: comparison && (comparison.a || comparison.b) ? (comparison.a ? 'NO B' : 'NO A') : '--', ms: '' };
  const sign = (value: number) => (value > 0 ? '+' : value < 0 ? '-' : ' ');
  const frames = Math.abs(comparison.offset_frames);
  return { f: `${sign(comparison.offset_frames)}${frames >= 100 ? frames.toFixed(0) : frames.toFixed(2)} F`, ms: `${sign(comparison.offset_s)}${Math.abs(comparison.offset_s * 1000).toFixed(1)} MS` };
}
/** The reply of GET /api/ltc. Why: the whole face reads it. */
export interface LtcState {
  running: boolean;
  reader?: LtcReader;
  /** The second receiver of M752R (user, 2026-12-10: "a second receiver and an offset calculated"). */
  reader2?: LtcReader;
  /** The receivers of the four single-input M752R modules. */
  reader3?: LtcReader;
  reader4?: LtcReader;
  reader5?: LtcReader;
  reader6?: LtcReader;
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
  /** SC ÷1000: the NTSC (National Television System Committee) colour subcarrier ÷ 1000, a 3579.545 hertz sine flow (rust/src/subcarrier.rs). */
  subcarrier?: SubcarrierState;
}
/** SC ÷1000 in GET /api/ltc. Why: its key and its LEVEL pick on the M752G MXL clock module show it. */
export interface SubcarrierState { flow_id: string; label: string; on: boolean; level_dbfs: number; frequency_hz: number; levels: number[] }
/** The shape of SC ÷1000 for the poll: what changes the HTML (HyperText Markup Language). */
const subcarrierShape = (state: LtcState | null) => JSON.stringify(state?.subcarrier ? [state.subcarrier.on, state.subcarrier.level_dbfs] : null);

/** The three references of each rate, in the order of the modules. Why: the face draws one generator for each. */
export const REFERENCES: Reference[] = ['utc', 'computer', 'offset'];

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

  /** Calls `listener` when the shape of the state changes. Why: the rack is drawn again only then. */
  onChange(listener: () => void): void { this.listeners.add(listener); }
  /** Tells each listener of a change. Why: one place for each change of state. */
  private emit(): void { this.listeners.forEach((listener) => listener()); }
  /** Polls while `element` shows. Why: a hidden rack must not load the Tap ("lazy off screen"). */
  watch(element: Element): void { this.timer.watch(element); }

  /**
   * Gets GET /api/ltc one time. It tells the listeners only when the shape changes (offsets, RUN, NTP, readers).
   *
   * Why: the timer calls it each 100 milliseconds. A Tap that does not answer sets `online` to false.
   */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const reply = (await (await fetch(`${DAEMON}/api/ltc`, { cache: 'no-store' })).json()) as LtcState;
      const shape = JSON.stringify([reply.offsets?.length, reply.rates?.map((rate) => [rate.offset_s, rate.gens.map((generator) => generator.active)]), reply.ntp, this.online, reply.reader?.source, reply.reader?.label, reply.reader2?.source, reply.reader2?.label, singleShape(reply), cddShape(reply), nrcShape(reply), subcarrierShape(reply)]);
      this.stamp++;
      const was = this.state ? JSON.stringify([this.state.offsets?.length, this.state.rates?.map((rate) => [rate.offset_s, rate.gens.map((generator) => generator.active)]), this.state.ntp, true, this.state.reader?.source, this.state.reader?.label, this.state.reader2?.source, this.state.reader2?.label, singleShape(this.state), cddShape(this.state), nrcShape(this.state), subcarrierShape(this.state)]) : '';
      this.state = reply;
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
  shift(rateKey: string, reference: Reference): number {
    const generator = this.state?.rates.find((rate) => rate.key === rateKey)?.gens.find((candidate) => candidate.ref === reference);
    if (generator) return generator.shift_s;
    return reference === 'computer' ? -new Date().getTimezoneOffset() * 60 : 0;
  }

  /** Tells if this generator runs (its RUN is on). Why: the RUN key and the screens show it. */
  active(rateKey: string, reference: Reference): boolean {
    return !!this.state?.rates.find((rate) => rate.key === rateKey)?.gens.find((candidate) => candidate.ref === reference)?.active;
  }

  /**
   * Starts or stops one generator: its flow and its transmitter.
   *
   * Why: the RUN key calls it. The key changes at once; the reply of the Tap then gives the true state.
   */
  async setActive(rateKey: string, reference: Reference, on: boolean): Promise<void> {
    const generator = this.state?.rates.find((rate) => rate.key === rateKey)?.gens.find((candidate) => candidate.ref === reference);
    if (generator) generator.active = on;
    this.emit();
    try {
      const reply = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ key: rateKey, ref: reference, active: on }) })).json();
      if (reply?.rates) this.state = reply;
    } catch { /* The next poll gives the state. */ }
    this.emit();
  }

  /** Sets the source of M752R receiver `readerIndex`: a flow id ('' = nothing). Why: the RECEIVER pick calls it. */
  async setReader(source: string, readerIndex = 0): Promise<void> {
    const reader = readerOf(this.state, readerIndex);
    if (reader) reader.source = source;
    try {
      const reply = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ [readerIndex ? `reader${readerIndex + 1}` : 'reader']: { source, channel: 0 } }) })).json();
      if (reply?.rates) this.state = reply;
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
  async setOffset(rateKey: string, seconds: number): Promise<void> {
    const rate = this.state?.rates.find((candidate) => candidate.key === rateKey);
    if (rate) { rate.offset_s = seconds; rate.gens.forEach((generator) => { if (generator.ref === 'offset') generator.shift_s = seconds; }); }
    try {
      const reply = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ key: rateKey, offset_s: seconds }) })).json();
      if (reply?.rates) this.state = reply;
    } catch { /* The next poll gives the state. */ }
    this.emit();
  }
}

/** The one client of the LTC rack. Why: each file of the face shares it. */
export const ltc = new Ltc();
