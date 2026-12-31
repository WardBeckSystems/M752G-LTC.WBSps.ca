/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The timecode arithmetic of the face: the seven rates, the labels of an instant, and the way back.
 *
 * Why: the screens count at frame rate from the clock of this computer, without a request to the Tap for each frame.
 * The arithmetic is the same as the arithmetic of the Tap (wbs_generators::ltc, the drop-frame rules).
 * Why a separate file: the arithmetic is one job, apart from the client of the Tap (ltc.ts). ltc.ts re-exports each
 * item, so that index.ts, MXL.ts, TCR.ts, SKOTEL.ts and tcr-page.ts import them from './ltc'.
 */

/**
 * The seven rates as the Tap has them: key, model, frames each second as a ratio, drop frame.
 *
 * Why: the face shows the rack before the Tap answers. Each face shows M752G and its rate. `model` is
 * the older name of the rate, which other views still show (user, 2026-12-06:
 * "TCGXX and TCGMXL").
 */
export const RATES = [
  { key: '24', model: 'TCG24', num: 24, den: 1, drop: false, name: '24' },
  { key: '25', model: 'TCG25', num: 25, den: 1, drop: false, name: '25' },
  { key: '29df', model: 'TCG29', num: 30000, den: 1001, drop: true, name: '29.97 DF' },
  { key: '30', model: 'TCG30', num: 30, den: 1, drop: false, name: '30' },
  { key: '59df', model: 'TCG59', num: 60000, den: 1001, drop: true, name: '59.94 DF' },
  { key: '60', model: 'TCG60', num: 60, den: 1, drop: false, name: '60' },
  { key: '100', model: 'TCG100', num: 100, den: 1, drop: false, name: '100' },
] as const;
/** One of the seven rates. Why: the functions of this file take a rate. */
export type Rate = (typeof RATES)[number];

/** Gives a number as two digits. Why: each field of a label has two digits. */
const twoDigits = (value: number) => String(value).padStart(2, '0');

/**
 * Gives the mark before the frames: ';' for drop frame, '.' at 100 frames per second, else ':'.
 *
 * Why: at 100 frames per second the frames are hundredths (user, 2026-12-06: "the : at the end should be a . … .frames").
 */
export const separatorOf = (fps: number, drop: boolean): string => (drop ? ';' : fps >= 100 ? '.' : ':');
/** Gives `HH:MM:SS:FF` of a reader with the correct mark before the frames. Why: M752R shows the label that it read. */
export const tcText = (tc: string, fps: number, drop: boolean): string => tc.replace(/[:;.](\d+)$/, `${separatorOf(fps, drop)}$1`);

/**
 * Gives the label of the instant `daySeconds` seconds after midnight (the ltc::label of the Tap).
 *
 * Why: the screens show the label of each frame, from the clock of this computer.
 */
export function label(rate: Rate, daySeconds: number): string {
  const fps = Math.ceil(rate.num / rate.den);
  // The small addition keeps an instant made from a frame (daySecondsOf) inside that frame: floating point else gives
  // the frame before it.
  let frameCount = Math.floor((daySeconds * rate.num) / rate.den + 1e-6);
  if (rate.drop) {
    const droppedPerMinute = fps / 15, framesPerTenMinutes = fps * 600 - 9 * droppedPerMinute, framesPerMinute = fps * 60 - droppedPerMinute;
    const tens = Math.floor(frameCount / framesPerTenMinutes), remainder = frameCount % framesPerTenMinutes;
    frameCount += 9 * droppedPerMinute * tens + (remainder < droppedPerMinute ? 0 : droppedPerMinute * Math.floor((remainder - droppedPerMinute) / framesPerMinute));
  }
  const seconds = Math.floor(frameCount / fps);
  return `${twoDigits(Math.floor(seconds / 3600) % 24)}:${twoDigits(Math.floor(seconds / 60) % 60)}:${twoDigits(seconds % 60)}${separatorOf(rate.num / rate.den, rate.drop)}${twoDigits(frameCount % fps)}`;
}

/**
 * Gives the seconds after midnight of a label (for drop frame, without the skipped labels).
 *
 * Why: M752R and the SKOTEL count on from a label that they read or that the user set.
 */
export function daySecondsOf(rate: Rate, tc: string): number {
  const [hours = 0, minutes = 0, seconds = 0, frames = 0] = tc.split(/[:;.]/).map(Number);
  const fps = Math.ceil(rate.num / rate.den), totalMinutes = hours * 60 + minutes;
  let frameCount = (hours * 3600 + minutes * 60 + seconds) * fps + frames;
  if (rate.drop) frameCount -= (fps / 15) * (totalMinutes - Math.floor(totalMinutes / 10));
  return (frameCount * rate.den) / rate.num;
}

/** Gives an offset as text: "+05:30", "-03:30", "±00:00" (the offset_text of the Tap). Why: the OFFSET list shows it. */
export function offsetText(seconds: number): string {
  if (!seconds) return '±00:00';
  const minutes = Math.abs(seconds) / 60;
  return `${seconds < 0 ? '-' : '+'}${twoDigits(Math.floor(minutes / 60))}:${twoDigits(minutes % 60)}`;
}
