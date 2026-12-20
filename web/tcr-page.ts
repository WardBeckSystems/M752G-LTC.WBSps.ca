/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The pop-out pages of M752R: /tcr (the TCR (Timecode Reader)) and /tcrc (the TCRC (Timecode Reader Compare) of the
 * two receivers).
 *
 * Why: the user asked for a pop-out (user, 2026-12-06: "a pop out for the TCR … so it can be displayed in a url with a
 * large scalable dot matrix"). Why a separate file: the pages replace the console, apart from the M752R module
 * (TCR.ts). src/app.ts imports `TCR_PAGE`, `mountTcrPage`, `TCRC_PAGE` and `mountTcrcPage`; index.ts imports `popOutTcr`.
 *
 * - `/tcr` (or `?tcr`) is the address of the console with only what M752R reads: one dot-matrix screen as wide as the
 *   window. It is an SVG (Scalable Vector Graphics), so it scales to any size (a wall display or a corner of a monitor).
 * - The screen is green while it reads, and red when the timecode is lost. The rate and the source are small below
 *   it, and fade after 30 seconds.
 * - Without a Tap, it shows UTC (Coordinated Universal Time) at 100 frames per second from the clock of this computer. The skin comes from the address or the
 *   last one used.
 * - The page polls the Tap (/api/ltc) while it shows. The POP OUT key of the M752R module opens it.
 */

import { dotNameSvg } from '../../src/views/xtm/lib/dot-name';
import { ltc, tcText, label, RATES, readerOf, compareText } from './ltc';

/** The 100 frames per second rate. Why: without a Tap, the page shows UTC at 100 frames per second. */
const R100 = RATES.find((rate) => rate.key === '100')!;

/** Gives a screen as wide as its text. Why: then the full width of the window is letters. */
const face = (text: string, ink: 'green' | 'red') => dotNameSvg(text, Math.max(1, text.length), ink);

/** True on the address …/tcr or ?tcr (user, 2026-12-06: "should be https://ward-beck.ca/tcr"). Why: src/app.ts then mounts the page. */
export const TCR_PAGE = /\/tcr\/?$/.test(location.pathname) || new URLSearchParams(location.search).has('tcr');

/** Replaces the console with the big reader. Why: src/app.ts calls it on the /tcr address. */
export function mountTcrPage(): void {
  document.title = 'M752R · XTM';
  document.documentElement.classList.add('tcr-page-on');
  const page = document.createElement('main');
  page.className = 'tcr-page';
  page.innerHTML = `<div class="tcr-page-tc" aria-live="off"></div><div class="tcr-page-sub"></div>`;
  document.body.replaceChildren(page);
  ltc.watch(page);
  const timecodeElement = page.querySelector<HTMLElement>('.tcr-page-tc')!, subtitleElement = page.querySelector<HTMLElement>('.tcr-page-sub')!;
  let shown = '', sub = '';
  let subAt = 0;
  const draw = () => {
    const reader = ltc.state?.reader;
    const formatTimecode = (timecode: string) => tcText(timecode, parseFloat(reader?.rate ?? '') || 0, !!reader?.drop);
    // No Tap: UTC from the clock of this computer at 100 frames per second (user, 2026-12-06: "without a tap should display UTC").
    const tc = !ltc.online || !reader ? label(R100, ((Date.now() / 1000) % 86400 + 86400) % 86400)
      : reader.tc ? formatTimecode(reader.tc) : reader.source ? 'NO LTC' : 'NO SOURCE';
    const ink = !ltc.online || !reader || reader.locked ? 'green' : 'red';
    const key = `${tc}|${ink}`;
    if (key !== shown) { shown = key; timecodeElement.innerHTML = face(tc, ink); timecodeElement.title = tc; }
    const subtitle = !ltc.online || !reader ? 'UTC · 100 FPS' : reader.label ? `${reader.label}${reader.rate ? ` · ${reader.rate} fps` : ''}` : '';
    if (subtitle !== sub) { sub = subtitle; subAt = performance.now(); subtitleElement.innerHTML = subtitle ? face(subtitle.toUpperCase(), ink) : ''; }
    // The source line (its rate in FPS (frames per second)) fades after 30 seconds with no change (user, 2026-12-06: "fade the LTC 100 UTC 100 FPS after 30
    // seconds"). A change shows it again.
    subtitleElement.classList.toggle('faded', performance.now() - subAt > 30000);
    requestAnimationFrame(draw);
  };
  requestAnimationFrame(draw);
}

/** Opens the pop-out in its own window: M752R, or TCRC (the compare). Why: the POP OUT and TCRC keys of M752R call it. */
export function popOutTcr(compare = false): void {
  const url = location.pathname.replace(/[^/]*$/, '') + (compare ? 'tcrc' : 'tcr');
  const popup = window.open(url, compare ? 'xtm-tcrc' : 'xtm-tcr', `popup,width=${Math.min(screen.availWidth, 1600)},height=${compare ? 520 : 420}`);
  popup?.focus();
}

/*
 * TCRC, the timecode reader compare: `/tcrc`.
 *
 * The user asked for it (user, 2026-12-10: "a separate pop out called TCRC … that takes 2 time codes and displays them
 * and then displays the difference in the middle as a number"; "and possibly a VU meter"). A VU (Volume Unit) meter: the level bars below.
 * - RECEIVER 1 is on the left, RECEIVER 2 on the right. Each has its big dot-matrix timecode, its source and its level
 *   (an LTC (Linear Timecode) level bar: RMS (Root Mean Square) and peak on −60 … 0 decibels relative to full scale).
 * - Between them: B − A in frames (at the rate of A) above milliseconds. The Tap calculates it from the end of each
 *   word in its own samples.
 * - Green while both read, red when one is lost.
 */
/** True on the address …/tcrc or ?tcrc. Why: src/app.ts then mounts the TCRC page. */
export const TCRC_PAGE = /\/tcrc\/?$/.test(location.pathname) || new URLSearchParams(location.search).has('tcrc');

/** Replaces the console with the TCRC page. Why: src/app.ts calls it on the /tcrc address. */
export function mountTcrcPage(): void {
  document.title = 'TCRC · XTM';
  document.documentElement.classList.add('tcr-page-on');
  const page = document.createElement('main');
  page.className = 'tcrc-page';
  const side = (readerIndex: number) => `<section class="tcrc-side"><div class="tcrc-name">${face(readerIndex ? 'RECEIVER 2' : 'RECEIVER 1', 'green')}</div>
    <div class="tcrc-tc" data-tcrc-tc="${readerIndex}"></div><div class="tcrc-src" data-tcrc-src="${readerIndex}"></div>
    <div class="tcrc-vu" title="LTC level: RMS bar, peak tick (−60 … 0 dBFS)"><i class="tcrc-rms" data-tcrc-rms="${readerIndex}"></i><i class="tcrc-pk" data-tcrc-pk="${readerIndex}"></i></div>
    <div class="tcrc-scale"><span>-60</span><span>-40</span><span>-20</span><span>-6</span><span>0</span></div></section>`;
  page.innerHTML = `${side(0)}<section class="tcrc-mid"><div class="tcrc-name">${face('B - A', 'green')}</div><div class="tcrc-f"></div><div class="tcrc-ms"></div></section>${side(1)}`;
  document.body.replaceChildren(page);
  ltc.watch(page);
  const shown = new Map<Element, string>();
  const put = (element: Element | null, text: string, ink: 'green' | 'red') => {
    if (!element) return;
    const key = `${text}|${ink}`;
    if (shown.get(element) !== key) { shown.set(element, key); element.innerHTML = text ? face(text, ink) : ''; (element as HTMLElement).title = text; }
  };
  const percentOf = (decibels: number | undefined) => `${Math.max(0, Math.min(100, (((decibels ?? -120) + 60) / 60) * 100)).toFixed(1)}%`;
  const draw = () => {
    for (const readerIndex of [0, 1]) {
      const reader = readerOf(ltc.state, readerIndex);
      const tc = !ltc.online ? 'NO TAP' : !reader ? 'OLD TAP' : reader.tc ? tcText(reader.tc, parseFloat(reader.rate ?? '') || 0, !!reader.drop) : reader.source ? 'NO LTC' : 'NO SOURCE';
      put(page.querySelector(`[data-tcrc-tc="${readerIndex}"]`), tc, reader?.locked ? 'green' : 'red');
      put(page.querySelector(`[data-tcrc-src="${readerIndex}"]`), reader?.label ? `${reader.label}${reader.rate ? ` · ${reader.rate}` : ''}`.toUpperCase() : '', reader?.locked ? 'green' : 'red');
      page.querySelector<HTMLElement>(`[data-tcrc-rms="${readerIndex}"]`)?.style.setProperty('width', percentOf(reader?.rms_dbfs));
      page.querySelector<HTMLElement>(`[data-tcrc-pk="${readerIndex}"]`)?.style.setProperty('left', percentOf(reader?.peak_dbfs));
    }
    const comparison = ltc.state?.compare, compared = compareText(comparison), ink = comparison?.locked ? 'green' : 'red';
    put(page.querySelector('.tcrc-f'), ltc.online && ltc.state?.reader2 ? compared.f : ltc.online ? 'UPDATE TAP' : 'NO TAP', ink);
    put(page.querySelector('.tcrc-ms'), compared.ms, ink);
    requestAnimationFrame(draw);
  };
  requestAnimationFrame(draw);
}
