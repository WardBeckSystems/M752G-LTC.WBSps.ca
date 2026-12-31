/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * LTC (Linear Timecode) out of the speakers of this browser. No Tap is necessary: an AudioWorklet writes SMPTE (Society
 * of Motion Picture and Television Engineers) ST 12-1 LTC, the same word
 * as the generator of the Tap (Ward-Beck-Audio-Tap Generators/rust/src/ltc.rs, ported here).
 *
 * Why: the user asked for it (user, 2026-12-12: "a sound out so the user can generate LTC in the browser over their
 * speaker outs ... with a warning to listen to this"). Why a separate file: the speaker is one job, apart from the
 * drawing (index.ts). index.ts imports `speaker`.
 *
 *   the word      Frame units 0-3, tens 8-9, drop frame 10, seconds 16-19 / 24-26, minutes 32-35 / 40-42, hours
 *                 48-51 / 56-57. The phase correction (bit 27 at 24 / 30, bit 59 at 25 and the high rates) gives an
 *                 even number of ones. The sync word is 64-79 (0011 1111 1111 1101).
 *   above 30 frames per second
 *                 Frame groups as the Tap has them: at 59.94 / 60 the frame pair, with bit 27 the second frame of the
 *                 pair. At 100 the frame quad, with the frame in the quad in bits 27 and 43.
 *   biphase mark  A transition at each bit cell, and for a 1 a second one half way. Each sample is the mean of the
 *                 square wave over 50 microseconds around its instant (16 sub samples): a ramp with the rise time of
 *                 ST 12-1, 40 ± 10 microseconds from 10 % to 90 %.
 *
 * Each sample is a function of its time of day. The audio clock is lined up with the wall clock of this computer one
 * time, at the start, through getOutputTimestamp. Thus it reads the same time as the screens and the generator of
 * the Tap with the same rate and reference. One generator at a time, at -20 decibels relative to full scale.
 *
 * Or pulses (user, 2026-12-12: "1PPS as audio to the speaker... then 10PPS"): the 1PPS / 10PPS keys of the MRI. A 2
 * millisecond click at -6 decibels relative to full scale on the leading edge of each pulse, on the UTC (Coordinated
 * Universal Time) second.
 */

/** The rate that the speaker plays: frames each second as a ratio, and drop frame. Why: `play` and `retune` take it. */
export interface SpeakerRate { num: number; den: number; drop: boolean }

/**
 * The source of the AudioWorklet: the LTC encoder and the pulse clicks.
 *
 * Why: each sample must come on the audio thread from its time of day. A Blob URL (Uniform Resource Locator) loads it, so that the face needs
 * no extra file.
 */
const WORKLET = `
class WbsLtcOut extends AudioWorkletProcessor {
  constructor() {
    super();
    this.on = false; this.pps = 0; this.num = 25; this.den = 1; this.drop = false; this.off = 0; this.level = 0.1;
    this.frame = -1; this.bits = new Uint8Array(80); this.starts = new Uint8Array(80);
    this.port.onmessage = (messageEvent) => { Object.assign(this, messageEvent.data); this.frame = -1; };
  }
  nominal() { return Math.ceil(this.num / this.den); }
  label(frameCount) {
    const framesPerSecond = this.nominal();
    if (this.drop) {
      const droppedPerMinute = framesPerSecond / 15, framesPerTenMinutes = framesPerSecond * 600 - 9 * droppedPerMinute, framesPerMinute = framesPerSecond * 60 - droppedPerMinute;
      const tens = Math.floor(frameCount / framesPerTenMinutes), remainder = frameCount % framesPerTenMinutes;
      frameCount += 9 * droppedPerMinute * tens + (remainder < droppedPerMinute ? 0 : droppedPerMinute * Math.floor((remainder - droppedPerMinute) / framesPerMinute));
    }
    const seconds = Math.floor(frameCount / framesPerSecond);
    return [Math.floor(seconds / 3600) % 24, Math.floor(seconds / 60) % 60, seconds % 60, frameCount % framesPerSecond];
  }
  build(frame) {
    this.frame = frame;
    const framesPerSecond = this.nominal();
    const group = framesPerSecond <= 30 ? 1 : framesPerSecond % 30 === 0 ? framesPerSecond / 30 : framesPerSecond / 25;
    let [hours, minutes, seconds, frames] = this.label(frame);
    const frameInGroup = frames % group; frames = Math.floor(frames / group);
    const bits = this.bits; bits.fill(0);
    const put = (first, bitCount, value) => { for (let bitIndex = 0; bitIndex < bitCount; bitIndex++) bits[first + bitIndex] = (value >> bitIndex) & 1; };
    put(0, 4, frames % 10); put(8, 2, Math.floor(frames / 10));
    put(16, 4, seconds % 10); put(24, 3, Math.floor(seconds / 10));
    put(32, 4, minutes % 10); put(40, 3, Math.floor(minutes / 10));
    put(48, 4, hours % 10); put(56, 2, Math.floor(hours / 10));
    bits[10] = this.drop ? 1 : 0;
    if (group > 1) { bits[27] = frameInGroup & 1; bits[43] = (frameInGroup & 2) ? 1 : 0; }
    [0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1].forEach((value, bitIndex) => { bits[64 + bitIndex] = value; });
    const correction = framesPerSecond % 25 === 0 || group > 1 ? 59 : 27;
    bits[correction] = 0;
    let ones = 0; for (let bitIndex = 0; bitIndex < 80; bitIndex++) ones += bits[bitIndex];
    bits[correction] = ones % 2;
    let level = 0;
    for (let bitIndex = 0; bitIndex < 80; bitIndex++) { level ^= 1; this.starts[bitIndex] = level; if (bits[bitIndex]) level ^= 1; }
  }
  at(daySeconds) {
    const cells = daySeconds * this.num * 80 / this.den;
    const cell = Math.floor(cells), half = cells - cell >= 0.5;
    const frame = Math.floor(cell / 80), bit = cell % 80;
    if (frame !== this.frame) this.build(frame);
    return (this.starts[bit] ^ (half && this.bits[bit] ? 1 : 0)) ? this.level : -this.level;
  }
  process(_inputs, outputs) {
    const output = outputs[0];
    if (!output || !output.length) return true;
    const sampleCount = output[0].length;
    if (!this.on) { for (const channel of output) channel.fill(0); return true; }
    const firstTime = currentTime + this.off, sampleTime = 1 / sampleRate;
    if (this.pps) {
      // pulses: a 2 millisecond click on the leading edge of each pulse, on the second (and every tenth of it at 10 pulses per second)
      for (let sampleIndex = 0; sampleIndex < sampleCount; sampleIndex++) {
        const time = firstTime + sampleIndex * sampleTime, phase = (((time * this.pps) % 1) + 1) % 1 / this.pps;
        const value = phase < 0.002 ? this.level * (1 - phase / 0.002) : 0;
        for (const channel of output) channel[sampleIndex] = value;
      }
      return true;
    }
    for (let sampleIndex = 0; sampleIndex < sampleCount; sampleIndex++) {
      let sum = 0;
      for (let subSample = 0; subSample < 16; subSample++) {
        // 50 microseconds around the instant of the sample: the rise time of ST 12-1.
        const time = firstTime + sampleIndex * sampleTime + ((subSample + 0.5) / 16 - 0.5) * 0.00005;
        sum += this.at(((time % 86400) + 86400) % 86400);
      }
      const value = sum / 16;
      for (const channel of output) channel[sampleIndex] = value;
    }
    return true;
  }
}
registerProcessor('wbs-ltc-out', WbsLtcOut);
`;

/**
 * The speaker of the page: one AudioContext and one worklet, one generator at a time.
 *
 * Why: LISTEN on each generator (index.ts) and the 1PPS / 10PPS keys use the same output.
 */
class LtcSpeaker {
  private audioContext: AudioContext | null = null;
  private node: AudioWorkletNode | null = null;
  /** The number of the generator that plays, 0 = none. */
  playing = 0;
  private listeners = new Set<() => void>();
  /** Calls `listener` when the speaker starts or stops. Why: the LISTEN keys show which generator plays. */
  onChange(listener: () => void): void { this.listeners.add(listener); }
  /** Tells each listener of a change. Why: one place for each change of state. */
  private emit(): void { this.listeners.forEach((listener) => listener()); }

  /**
   * Gives the seconds after midnight at time 0 of the audio clock, for a reference `shift` seconds from UTC.
   *
   * Why: the worklet makes each sample from its time of day. getOutputTimestamp lines the audio clock up with the
   * wall clock.
   */
  private offset(shift: number): number {
    const audioContext = this.audioContext!;
    const timestamp = audioContext.getOutputTimestamp?.();
    const contextTime = timestamp?.contextTime ?? audioContext.currentTime;
    const wall = timestamp?.performanceTime ? (performance.timeOrigin + timestamp.performanceTime) / 1000 : Date.now() / 1000;
    return (wall + shift) % 86400 - contextTime;
  }

  /**
   * Plays generator `generatorNumber` at `rate` and `shift`. With `pps` 1 or 10, it plays pulses (one click each) and not LTC; then
   * `rate` is not used.
   *
   * Why: LISTEN calls it after the warning. The first call makes the AudioContext, from a click of the user.
   */
  async play(generatorNumber: number, rate: SpeakerRate, shift: number, pps = 0): Promise<void> {
    if (!this.audioContext) {
      this.audioContext = new AudioContext({ latencyHint: 'interactive' });
      const url = URL.createObjectURL(new Blob([WORKLET], { type: 'text/javascript' }));
      await this.audioContext.audioWorklet.addModule(url);
      URL.revokeObjectURL(url);
      this.node = new AudioWorkletNode(this.audioContext, 'wbs-ltc-out', { numberOfInputs: 0, outputChannelCount: [2] });
      this.node.connect(this.audioContext.destination);
    }
    await this.audioContext.resume();
    this.node!.port.postMessage({ on: true, pps, num: rate.num, den: rate.den, drop: rate.drop, off: this.offset(shift), level: pps ? 0.5 : 0.1 });
    this.playing = generatorNumber;
    this.emit();
  }

  /** Sends a new rate or shift to the worklet while a generator plays. Why: the user can change them during LISTEN. */
  retune(rate: SpeakerRate, shift: number): void {
    if (!this.playing || !this.node) return;
    this.node.port.postMessage({ num: rate.num, den: rate.den, drop: rate.drop, off: this.offset(shift) });
  }

  /** Stops the sound and suspends the context. Why: LISTEN again, or another key, stops it. */
  stop(): void {
    this.node?.port.postMessage({ on: false });
    void this.audioContext?.suspend();
    this.playing = 0;
    this.emit();
  }
}

/** The one speaker of the page. Why: index.ts and the other faces share it. */
export const speaker = new LtcSpeaker();
