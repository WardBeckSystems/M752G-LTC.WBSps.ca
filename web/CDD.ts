/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M752D, the clock distribution driver (LEITCH (Leitch Technology) theme: CDD-5400): an LTC (Linear Timecode)
 * return-patch receiver for monitoring many lines of LTC, read from MXL (Media eXchange Layer) flows. Two modules, DRIVE 1 and DRIVE 2, two units each, in rack 2 of the LTC bucket.
 *
 * Why: the user asked for it (user, 2026-12-17: "add a leitch CDD5400 that is an LTC clock distribution amplifier that
 * checks the line to make sure it's getting the signal over sdp", "it should detect faults", "like feedback and return
 * patches", "it's a LTC return patch receiver that is only for monitoring lots of LTC", "so a signal is generated, from
 * it", "then it is sent to a device and sent back to a receiver and it is looked at", "since it's an MXL slow"), from a
 * photograph of the CDD-5400 (DRIVE 1 A B, ALARM OFF, FAILURE 1 … 16, `PWR`; DRIVE 2 the same).
 *
 * Each drive:
 * - DRIVE: a square lamp key, lit while its LTC (wbs-ltc-cdd-<n>, 30 frames per second, UTC (Coordinated Universal
 *   Time)) is written and its transmitter sends.
 * - The sixteen FAILURE lamps, one a return line: dark (not patched), green (ok), red (a fault). Push one to pick it.
 * - The picked line: its RETURN pick (the flow the device sends back) and, on its red screen, what the Tap judged.
 * - The dot alarm (big yellow, blinking) while a line is in fault; ALARM OFF silences it until all are ok again.
 * - `PWR` (power): lit while the Tap answers.
 *
 * The Tap judges (SUB MODULE - LTC.WBSps.ca/rust/src/cdd.rs): FEEDBACK, DOUBLE, CROSS, FOREIGN, LATE, FROZEN, NO LTC, NO SIGNAL. A
 * fault shows only after it held 3 seconds (MXL is slow).
 *
 * Why a separate file: the M752D is one module, apart from the generators (index.ts). index.ts calls `cddHtml`,
 * `paintCdd` and `wireCdd`.
 */

import { ltc } from './ltc';
import { tapBase } from '../../src/core/tap-base';
import { racks } from '../../src/audio/engine/racks';
import { heldOption } from '../../src/modules/flow-options';
import { setDotName, setDotAlarm, clearDotAlarm } from '../../src/views/xtm/lib/dot-name';
import { escapeMarkup } from '../../src/core/escape-markup';

/** The address of the Tap. Why: the POSTs go to the Tap that the poll reads. */
const DAEMON = tapBase();
/** One return line as GET /api/ltc "cdd" gives it. */
export interface CddLine { n: number; source: string; channel: number; label: string; state: string; delay_ms: number | null; tc: string | null; user: string | null; rms_dbfs: number }
/** One drive as GET /api/ltc "cdd" gives it. */
export interface CddDrive { n: number; flow_id: string; label: string; on: boolean; tc: string | null; user: string; faults: number; alarm: boolean; alarm_off: boolean; lines: CddLine[] }
/** The "cdd" part of GET /api/ltc. */
export interface CddState { drives: CddDrive[]; hold_fault_s: number; late_ms: number }

/** The words on the red screen for each verdict (8 columns). Why: the Tap's words are for the API (Application Programming Interface). */
const SAYS: Record<string, string> = {
  off: 'NO PATCH', ok: 'OK', 'no-signal': 'NO SIGNL', 'no-ltc': 'NO LTC', feedback: 'FEEDBACK', double: 'DOUBLE',
  cross: 'CROSS', foreign: 'FOREIGN', late: 'LATE', frozen: 'FROZEN',
};
/** What each verdict means, for the tooltip. */
const MEANS: Record<string, string> = {
  off: 'nothing patched to this line', ok: 'this drive\'s code is back, on time', 'no-signal': 'no flow, or silence',
  'no-ltc': 'sound, but no LTC', feedback: 'patched straight back to a drive: no device in the loop', double: 'the same return is on another line too',
  cross: 'the other drive\'s code: a return patched to the wrong line', foreign: 'LTC that no drive made: a return patch from somewhere else',
  late: 'this drive\'s code, but late', frozen: 'this drive\'s code, but its time stands still',
};
/** The line picked on each drive (from 0). Why: the RETURN pick and the red screen show one line. */
const picked = [0, 0];

/** Gives the state of drive `driveIndex` (from 0), if the Tap has the M752D. */
const driveOf = (driveIndex: number): CddDrive | undefined => (ltc.state as unknown as { cdd?: CddState } | null)?.cdd?.drives[driveIndex];

/** Gives the RETURN pick of the picked line of drive `driveIndex`: every flow but the M752D's own drives first, then those. */
function returnPick(driveIndex: number, drive: CddDrive | undefined): string {
  const line = drive?.lines[picked[driveIndex]], current = line?.source ?? '';
  const option = (id: string, label: string) => `<option value="${escapeMarkup(id)}"${id === current ? ' selected' : ''}>${escapeMarkup(label)}</option>`;
  const flows = racks.flows;
  // a source that is not in the list stays picked: its name and GONE, never its id (src/modules/flow-options.ts, XTM (Ward-Beck XTM console) issue 444)
  const lost = heldOption('ltc-drive-return', current, line?.label, 16, 1).option;
  const dis = !ltc.online ? ' disabled title="Start the Ward-Beck Audio Tap: it reads the returns"' : !drive ? ' disabled title="This Ward-Beck Audio Tap has no M752D: install the new one"' : '';
  return `<select class="cdd-rx" data-cdd-rx="${driveIndex}" aria-label="M752D drive ${driveIndex + 1} line ${picked[driveIndex] + 1} return"${dis}>
    <option value="">${!ltc.online ? 'no TAP' : '— no patch —'}</option>${lost}${flows.map((flow) => option(flow.id, `${flow.label} (${flow.channels})`)).join('')}</select>`;
}

/** Gives the HTML (HyperText Markup Language) of DRIVE `driveIndex` (from 0). Why: index.ts puts both in rack 2. */
export function cddHtml(driveIndex: number): string {
  const drive = driveOf(driveIndex), on = !!drive?.on;
  const lamps = Array.from({ length: 16 }, (_, lineIndex) => {
    const lineState = drive?.lines[lineIndex]?.state ?? 'off';
    const classes = lineState === 'ok' ? ' lit' : lineState === 'off' ? '' : ' lit cdd-fault';
    return `<button type="button" class="cdd-line${lineIndex === picked[driveIndex] ? ' cdd-picked' : ''}" data-cdd-line="${driveIndex}:${lineIndex}" aria-pressed="${lineIndex === picked[driveIndex]}" aria-label="Drive ${driveIndex + 1} line ${lineIndex + 1}: ${escapeMarkup(SAYS[lineState] ?? lineState)}" title="LINE ${lineIndex + 1}: ${escapeMarkup(MEANS[lineState] ?? lineState)}${drive?.lines[lineIndex]?.source ? ` (${escapeMarkup(drive.lines[lineIndex].label || drive.lines[lineIndex].source)})` : ''}"><i class="ir-led ir-led-${lineState === 'ok' ? 'green' : 'red'}${classes}"></i><b>${lineIndex + 1}</b></button>`;
  }).join('');
  return `<section class="wbs-mod ltc-mod cdd-mod" data-rack-units="2" style="--rack-units:2" data-cdd="${driveIndex}" aria-label="M752D Clock Distribution Driver, drive ${driveIndex + 1}" title="M752D drive ${driveIndex + 1}: sends LTC out, reads sixteen returns, lights a fault on any line">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span data-homage="CDD-5400">M752D</span></div>
    <div class="wbs-mod-grp cdd-head">
      <span class="cdd-key"><button type="button" class="ir-led ir-led-green ir-led-sq cdd-drive${on ? ' lit' : ''}" data-cdd-drive="${driveIndex}" aria-pressed="${on}" aria-label="DRIVE ${driveIndex + 1}"${ltc.online && drive ? ' title="DRIVE: the LTC out and its transmitter (lit while they run)"' : ' disabled'}></button><b>DRIVE ${driveIndex + 1}</b></span>
      <span class="cdd-key"><button type="button" class="ir-led ir-led-amber ir-led-sq cdd-alarm-off${drive?.alarm_off ? ' lit' : ''}" data-cdd-alarm-off="${driveIndex}" aria-pressed="${!!drive?.alarm_off}" aria-label="ALARM OFF"${ltc.online && drive?.faults ? ' title="ALARM OFF: quiet until every line is ok again"' : ' disabled'}></button><b>ALARM OFF</b></span>
      <span class="cdd-key"><i class="ir-led ir-led-green${ltc.online ? ' lit' : ''}" title="PWR: the Tap answers"></i><b>PWR</b></span>
    </div>
    <div class="wbs-mod-grp"><span class="dm-name cdd-tc" data-cdd-tc="${driveIndex}" style="--dm-cols:11" title="the time this drive sends"></span></div>
    <div class="wbs-mod-grp"><div class="ltc-legend">FAILURE</div><div class="cdd-lines">${lamps}</div></div>
    <div class="wbs-mod-grp"><div class="ltc-legend">LINE ${picked[driveIndex] + 1} RETURN</div>${returnPick(driveIndex, drive)}
      <span class="dm-name cdd-say" data-cdd-say="${driveIndex}" style="--dm-cols:8"></span><span class="dm-name cdd-ms" data-cdd-ms="${driveIndex}" style="--dm-cols:8" title="how far the return is behind the drive"></span></div>
    <div class="wbs-mod-grp"><span class="dm-alarm cdd-alarm" data-cdd-alarm="${driveIndex}"></span></div>
    <div class="wbs-mod-does">Clock Distribution Driver</div>
  </section>`;
}

/** Gives the two drives, rack 2 of the LTC bucket. Why: the rack of ten is full; the M752D starts the next. */
export function cddRackHtml(): string {
  return `<div style="display:contents" data-rack-break="rack">${cddHtml(0)}</div>${cddHtml(1)}`;
}

/** Draws the screens of both drives: the drive's time, the picked line's verdict and delay, the alarm. */
export function paintCdd(root: Element): void {
  for (let driveIndex = 0; driveIndex < 2; driveIndex++) {
    const drive = driveOf(driveIndex), line = drive?.lines[picked[driveIndex]];
    setDotName(root.querySelector(`[data-cdd-tc="${driveIndex}"]`), drive?.on && drive.tc ? drive.tc : '--:--:--:--', 11, drive?.on ? 'green' : 'red');
    setDotName(root.querySelector(`[data-cdd-say="${driveIndex}"]`), line ? SAYS[line.state] ?? line.state.toUpperCase() : ltc.online ? 'UPDATE' : 'NO TAP', 8, line?.state === 'ok' ? 'green' : 'red');
    const delayMilliseconds = line?.delay_ms;
    setDotName(root.querySelector(`[data-cdd-ms="${driveIndex}"]`), line && line.state !== 'off' && delayMilliseconds != null ? `${delayMilliseconds >= 0 ? '+' : ''}${delayMilliseconds} MS` : '', 8, line?.state === 'ok' ? 'green' : 'red');
    const alarmScreen = root.querySelector(`[data-cdd-alarm="${driveIndex}"]`);
    const bad = drive?.alarm ? drive.lines.find((candidate) => candidate.state !== 'ok' && candidate.state !== 'off') : undefined;
    if (bad) setDotAlarm(alarmScreen, `LINE ${bad.n}: ${SAYS[bad.state] ?? bad.state}`, 10);
    else clearDotAlarm(alarmScreen);
  }
}

/** Sends one change of the M752D to the Tap. */
async function post(cdd: Record<string, unknown>, redraw: () => void): Promise<void> {
  try {
    const reply = await (await fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ cdd }) })).json();
    if (reply?.rates) (ltc as unknown as { state: unknown }).state = reply;
  } catch { /* The next poll gives the state. */ }
  redraw();
}

/** Wires the keys, the lamps and the RETURN picks. Why: index.ts calls it one time. */
export function wireCdd(element: HTMLElement, redraw: () => void): void {
  element.addEventListener('click', (clickEvent) => {
    const target = clickEvent.target as HTMLElement;
    const line = target.closest<HTMLButtonElement>('button[data-cdd-line]');
    if (line) { const [driveIndex, lineIndex] = line.dataset.cddLine!.split(':').map(Number); picked[driveIndex] = lineIndex; redraw(); return; }
    const driveKey = target.closest<HTMLButtonElement>('button[data-cdd-drive]');
    if (driveKey && !driveKey.disabled) { const driveIndex = +driveKey.dataset.cddDrive!; void post({ drive: driveIndex + 1, on: !driveOf(driveIndex)?.on }, redraw); return; }
    const off = target.closest<HTMLButtonElement>('button[data-cdd-alarm-off]');
    if (off && !off.disabled) { const driveIndex = +off.dataset.cddAlarmOff!; void post({ drive: driveIndex + 1, alarm_off: !driveOf(driveIndex)?.alarm_off }, redraw); }
  });
  element.addEventListener('change', (changeEvent) => {
    const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-cdd-rx]');
    if (!select) return;
    const driveIndex = +select.dataset.cddRx!;
    void post({ drive: driveIndex + 1, line: picked[driveIndex] + 1, source: select.value, channel: 0 }, redraw);
  });
}

/** Gives the shape of the M752D for the poll: what changes the HTML (not the times). Why: ltc.ts draws again on a new shape. */
export function cddShape(state: unknown): string {
  const cddState = (state as { cdd?: CddState } | null)?.cdd;
  return JSON.stringify(cddState?.drives.map((drive) => [drive.on, drive.alarm_off, drive.faults, drive.lines.map((line) => [line.state, line.source, line.label])]) ?? null);
}

/** The return lines that the clocks' routing filled (flow id by "drive:line"), kept so that a line a person patched is never taken. */
const ROUTED_KEY = 'xtm.cdd.routed.v1';
const routedLines = (): Record<string, string> => { try { return JSON.parse(localStorage.getItem(ROUTED_KEY) ?? '{}'); } catch { return {}; } };
/** The wanted flows last routed, so that a repeat of the same set posts nothing. */
let lastRouted = '';

/**
 * Routes the output of each clock that is patched to a return line of the M752D (user, 2026-12-22: "all of the clocks on
 * the screen that are ever patched, their outputs needs to be routed here for feedback"): each flow in `flowIds` takes the
 * first free line of drive 1, then drive 2 (thirty-two lines). A line that a person patched is never taken; a line the
 * routing filled is given back when its clock is no longer patched.
 */
export function routeClockReturns(flowIds: string[]): void {
  const wanted = [...new Set(flowIds.filter(Boolean))].sort();
  const signature = wanted.join('|');
  const drives = (ltc.state as unknown as { cdd?: CddState } | null)?.cdd?.drives;
  if (!ltc.online || !drives?.length || signature === lastRouted) return;
  lastRouted = signature;
  const routed = routedLines();
  const posts: Record<string, unknown>[] = [];
  const present = new Set<string>(), freed = new Set<string>();
  for (const drive of drives) for (const line of drive.lines) if (line.source) present.add(line.source);
  // give back what the routing filled and no clock now needs
  for (const [place, flow] of Object.entries(routed)) {
    if (wanted.includes(flow)) continue;
    const [driveNumber, lineNumber] = place.split(':').map(Number);
    if (drives[driveNumber! - 1]?.lines[lineNumber! - 1]?.source === flow) { posts.push({ drive: driveNumber, line: lineNumber, source: '', channel: 0 }); freed.add(place); }
    delete routed[place];
  }
  for (const flow of wanted) {
    if (present.has(flow)) continue;
    outer: for (const drive of drives) for (const line of drive.lines) {
      const place = `${drive.n}:${line.n}`;
      // free: nothing patched, or what the routing gave back just now
      if (line.source && !freed.has(place)) continue;
      if (place in routed) continue;
      routed[place] = flow;
      posts.push({ drive: drive.n, line: line.n, source: flow, channel: 0 });
      break outer;
    }
  }
  try { localStorage.setItem(ROUTED_KEY, JSON.stringify(routed)); } catch { /* private window */ }
  posts.forEach((cdd, order) => window.setTimeout(() => { void fetch(`${DAEMON}/api/ltc`, { method: 'POST', body: JSON.stringify({ cdd }) }).catch(() => undefined); }, order * 60));
}
