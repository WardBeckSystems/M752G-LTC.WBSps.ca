/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The split timecode screen: one line as two dot-matrix screens side by side, `HH:MM:SS:` and `FF`.
 *
 * Why: a new frame draws only its last two digits again (user, 2026-12-06: "just redraw the last two digits").
 * Why a separate file: the screen is one job, apart from the client of the Tap (ltc.ts). ltc.ts re-exports it for
 * MXL.ts and TCR.ts.
 */

import { setDotName } from '../../src/views/xtm/lib/dot-name';

/** Gives the markup of a split screen, with `attr` on its outer span. Why: MXL (Media eXchange Layer) and M752R put timecodes in it. */
export const tcSplitHtml = (attribute: string) =>
  `<span class="ltc-split" ${attribute}><span class="dm-name ltc-split-hms" style="--dm-cols:9"></span><span class="dm-name ltc-split-ff" style="--dm-cols:2"></span></span>`;
/**
 * Writes `text` into a split screen: `HH:MM:SS:` on the left, the two frame digits on the right.
 *
 * Why: a new frame draws only its last two digits again.
 */
export function paintTcSplit(element: Element | null, text: string, ink: import('../../src/views/xtm/lib/dot-name').DotColour): void {
  if (!element) return;
  const cut = Math.max(0, text.length - 2);
  setDotName(element.querySelector('.ltc-split-hms'), text.slice(0, cut), 9, ink);
  setDotName(element.querySelector('.ltc-split-ff'), text.slice(cut), 2, ink);
}
