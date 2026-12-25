/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The words of the NRC (National Research Council Canada time service) announcer. Text and arithmetic only, no page:
 * test/nrc-words.test.mjs runs it.
 */

/** When the announcer speaks, seconds into the minute before the mark: the words end before the pips start at 40. */
export const SPEAK_SECOND = 32;

/** Gives the sentence for a mark, `markSeconds` into the local day. */
export function announcement(markSeconds: number): string {
  const day = ((Math.round(markSeconds) % 86400) + 86400) % 86400;
  const hours = Math.floor(day / 3600), minutes = Math.floor(day / 60) % 60;
  const time = minutes ? `${hours} hours and ${minutes} ${minutes === 1 ? 'minute' : 'minutes'}`
    : hours === 0 ? 'midnight' : `${hours} hundred hours`;
  return `At the tone, the time will be exactly ${time}.`;
}
