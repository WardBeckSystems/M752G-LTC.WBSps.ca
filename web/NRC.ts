/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M752S, the NRC (National Research Council Canada time service) time signal: in the minute before the mark a pip each second from 20 to 11 seconds to go, ten seconds
 * of silence, then the long tone on the mark. Each hour (the default) or each minute.
 *
 * Why: the user asked for it (user, 2026-12-17: "in the timing module, I would like a NRC tone generator … at the top
 * of the hour or at the next top of the minute a tone would beep 20..10 then ten seconds of silence then a TONE on the
 * hour. This should be on by default for the hour", "this can be wasm", "then there can be an MXL flow of it", "and a
 * MUTE to local speakers").
 *
 * - The signal is one piece of Rust (Ward-Beck-Generators rust/src/nrc.rs). The Tap writes it as the MXL (Media
 *   eXchange Layer) flow
 *   wbs-ltc-nrc (LTC.WBSps.ca rust/src/nrc.rs); this browser plays it on its speakers from the same code as
 *   WebAssembly (wbs-web-dsp.wasm, wbs_nrc) in an AudioWorklet.
 * - ON: the Tap's flow (lit while it is written and sent). HOUR / MINUTE: where the mark is. SOUND CARD: the person and the
 *   tones, mixed, on this computer's sound card (lit: on, the default). A browser plays only after a click: the speakers start at the first click on the page.
 * - The screen counts down to the mark; the lamp lights with each pip and with the tone.
 *
 * Why a separate file: the M752S is one module. index.ts calls `nrcHtml`, `paintNrc` and `wireNrc`.
 */

import { ltc } from './ltc';
import { tapBase } from '../../src/core/tap-base';
import { setDotName } from '../../src/views/xtm/lib/dot-name';
import { announcerHtml, wireAnnouncer, type MarkClock } from './nrc-announcer';

/** The Tap's part of GET /api/ltc "nrc" (nrc.rs). */
export interface NrcState { flow_id: string; label: string; on: boolean; minute: boolean; part: string; to_mark_s: number }
/** The address of the Tap. */
const DAEMON = tapBase();
/** The keys of this browser: its speakers muted, and the mark while no Tap answers. */
const MUTE_KEY = 'xtm.nrc.mute', MINUTE_KEY = 'xtm.nrc.minute';
const stored = (storageKey: string) => { try { return localStorage.getItem(storageKey) === '1'; } catch { return false; } };
const store = (storageKey: string, on: boolean) => { try { localStorage.setItem(storageKey, on ? '1' : '0'); } catch { /* private window */ } };

/** Gives the Tap's NRC, if it has the M752S. */
const tapNrc = (): NrcState | undefined => (ltc.state as unknown as { nrc?: NrcState } | null)?.nrc;
/** Gives the mark: each minute (true) or each hour; the Tap's while it answers, else this browser's. */
const everyMinute = (): boolean => tapNrc()?.minute ?? stored(MINUTE_KEY);

/** Gives seconds of the local day now. Why: the mark is the local top of the hour, as the Tap has it. */
const localSeconds = (milliseconds = Date.now()) => { const date = new Date(milliseconds); return ((milliseconds / 1000 - date.getTimezoneOffset() * 60) % 86400 + 86400) % 86400; };
/** Gives the part of the signal at `seconds` (nrc.rs `part`, the lamp only: the sound comes from the WebAssembly). */
function part(seconds: number, minute: boolean): 'idle' | 'pip' | 'gap' | 'silence' | 'dash' {
  const second = Math.floor(seconds) % 60, minuteOfHour = Math.floor(seconds / 60) % 60, fraction = seconds - Math.floor(seconds);
  const before = minute || minuteOfHour === 59, on = minute || minuteOfHour === 0;
  if (on && second === 0 && fraction < 1.0) return 'dash';
  if (before && second >= 40 && second <= 49) return fraction < 0.3 ? 'pip' : 'gap';
  if (before && second > 49) return 'silence';
  return 'idle';
}

/** What the announcer (M752A) reads of this module. */
const markClock: MarkClock = { everyMinute, muted: () => stored(MUTE_KEY), localSeconds: () => localSeconds() };

/**
 * The AudioWorklet: it runs wbs_nrc of the WebAssembly for each block, from the time of day of its first sample.
 * Why a Blob URL (Uniform Resource Locator): the face needs no file of its own on the server.
 */
const WORKLET = `
class NrcProcessor extends AudioWorkletProcessor {
  constructor(o) {
    super();
    this.x = new WebAssembly.Instance(o.processorOptions.module, {}).exports;
    this.at = o.processorOptions.at; this.minute = 0; this.mute = 1;
    this.port.onmessage = (e) => { Object.assign(this, e.data); };
  }
  process(_i, outs) {
    const out = outs[0], n = out[0].length;
    if (this.mute) { for (const c of out) c.fill(0); return true; }
    const t0 = ((this.at + currentFrame / sampleRate) % 86400 + 86400) % 86400;
    this.x.wbs_nrc(t0, n, sampleRate, this.minute);
    const io = new Float32Array(this.x.memory.buffer, this.x.wbs_io(), n);
    for (const c of out) c.set(io);
    return true;
  }
}
registerProcessor('wbs-nrc', NrcProcessor);`;

/** The speakers of this browser: the context, the worklet, and its state. */
const speakers = { ctx: null as AudioContext | null, node: null as AudioWorkletNode | null, starting: false };

/** Starts the speakers (from a click). Why: a browser plays only after the user did something on the page. */
async function startSpeakers(): Promise<void> {
  if (speakers.node || speakers.starting) return;
  speakers.starting = true;
  try {
    // The build names the WebAssembly with its digest in index.html (XTM.WBSps.ca#309); a page with no such name takes the plain one.
    const address = document.querySelector<HTMLMetaElement>('meta[name="wbs-web-dsp"]')?.content || './wbs-web-dsp.wasm';
    const module = await WebAssembly.compile(await (await fetch(address)).arrayBuffer());
    const audioContext = new AudioContext({ latencyHint: 'interactive' });
    const url = URL.createObjectURL(new Blob([WORKLET], { type: 'text/javascript' }));
    await audioContext.audioWorklet.addModule(url);
    URL.revokeObjectURL(url);
    // The time of day at frame 0 of the audio clock (getOutputTimestamp lines the clocks up), the output latency in.
    const timestamp = audioContext.getOutputTimestamp?.();
    const wall = timestamp?.performanceTime ? performance.timeOrigin + timestamp.performanceTime : Date.now();
    const at = localSeconds(wall) - (timestamp?.contextTime ?? audioContext.currentTime) + (audioContext.outputLatency || audioContext.baseLatency || 0);
    const node = new AudioWorkletNode(audioContext, 'wbs-nrc', { numberOfInputs: 0, outputChannelCount: [2], processorOptions: { module: module, at } });
    node.connect(audioContext.destination);
    Object.assign(speakers, { ctx: audioContext, node });
    tell();
  } catch { /* no WebAssembly or no audio: the speakers stay off */ }
  speakers.starting = false;
}
/** Tells the worklet the mark and MUTE. */
function tell(): void {
  speakers.node?.port.postMessage({ minute: everyMinute() ? 1 : 0, mute: stored(MUTE_KEY) ? 1 : 0 });
  if (speakers.ctx?.state === 'suspended') void speakers.ctx.resume();
}

/** Gives the HTML (HyperText Markup Language) of the M752S and, beside it, of the M752A announcer. Why: index.ts puts it in rack 2, after the M752D. */
export function nrcHtml(): string {
  const state = tapNrc(), minute = everyMinute(), mute = stored(MUTE_KEY);
  const key = (data: string, lit: boolean, colour: string, name: string, title: string, off = false) =>
    `<span class="nrc-key"><button type="button" class="ir-led ir-led-${colour} ir-led-sq nrc-btn${lit ? ' lit' : ''}" ${data} aria-pressed="${lit}" aria-label="${name}" title="${title}"${off ? ' disabled' : ''}></button><b>${name}</b></span>`;
  return `<section class="wbs-mod ltc-mod nrc-mod" aria-label="M752S NRC Time Signal" title="M752S: the NRC time signal, pips then ten seconds of silence, the tone on the mark">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M752S</span></div>
    <div class="wbs-mod-grp"><div class="ltc-legend">TO THE MARK</div><span class="dm-name nrc-count" data-nrc-count style="--dm-cols:5"></span>
      <div class="nrc-lamp-row"><i class="ir-led ir-led-amber nrc-lamp" data-nrc-lamp title="lit with each pip and with the tone"></i></div></div>
    <div class="wbs-mod-grp nrc-keys">
      ${key('data-nrc-on', !!state?.on, 'green', 'ON', ltc.online && state ? 'ON: the MXL flow wbs-ltc-nrc and its transmitter (lit while they run)' : 'the Tap makes the flow: start the Ward-Beck Audio Tap', !ltc.online || !state)}
      ${key('data-nrc-mark="hour"', !minute, 'green', 'HOUR', 'the mark: the top of each hour')}
      ${key('data-nrc-mark="minute"', minute, 'green', 'MINUTE', 'the mark: the top of each minute')}
      ${key('data-nrc-mute', !mute, 'green', 'SOUND CARD', 'SOUND CARD: the person and the tones, mixed, on this computer (lit). On by default; they play after the first click on the page.')}
    </div>
    <div class="wbs-mod-does">NRC Time</div>
  </section>${announcerHtml(markClock)}`;
}

/** Draws the countdown and the lamp, each frame while the rack shows. */
export function paintNrc(root: Element): void {
  const minute = everyMinute(), seconds = localSeconds();
  const period = minute ? 60 : 3600, left = Math.ceil(period - (seconds % period)) % period;
  setDotName(root.querySelector('[data-nrc-count]'), `${String(Math.floor(left / 60)).padStart(2, '0')}:${String(left % 60).padStart(2, '0')}`, 5, 'red');
  const signalPart = part(seconds, minute);
  root.querySelector('[data-nrc-lamp]')?.classList.toggle('lit', signalPart === 'pip' || signalPart === 'dash');
}

/** Wires the keys, and starts the speakers on the first click on the page. Why: index.ts calls it one time. */
export function wireNrc(element: HTMLElement, redraw: () => void): void {
  const first = () => { if (!stored(MUTE_KEY)) void startSpeakers(); };
  document.addEventListener('pointerdown', first, { once: true, capture: true });
  wireAnnouncer(element, markClock, redraw);
  const post = async (nrc: Record<string, unknown>) => {
    try {
      const reply = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ nrc }) })).json();
      if (reply?.rates) (ltc as unknown as { state: unknown }).state = reply;
    } catch { /* The next poll gives the state. */ }
    tell();
    redraw();
  };
  element.addEventListener('click', (clickEvent) => {
    const target = clickEvent.target as HTMLElement;
    const button = target.closest<HTMLButtonElement>('button[data-nrc-on], button[data-nrc-mark], button[data-nrc-mute]');
    if (!button || button.disabled) return;
    if (button.hasAttribute('data-nrc-on')) { void post({ on: !tapNrc()?.on }); return; }
    if (button.dataset.nrcMark) {
      const minute = button.dataset.nrcMark === 'minute';
      store(MINUTE_KEY, minute);
      if (tapNrc()) { void post({ minute }); return; }
      tell(); redraw(); return;
    }
    store(MUTE_KEY, !stored(MUTE_KEY));
    if (!stored(MUTE_KEY)) void startSpeakers();
    tell(); redraw();
  });
}

/** The shape of the M752S for the poll: what changes the HTML. */
export function nrcShape(state: unknown): string {
  const nrcState = (state as { nrc?: NrcState } | null)?.nrc;
  return JSON.stringify(nrcState ? [nrcState.on, nrcState.minute] : null);
}
