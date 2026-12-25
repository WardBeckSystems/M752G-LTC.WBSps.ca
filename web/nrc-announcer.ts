/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M752A, the NRC (National Research Council Canada time service) announcer beside the M752S: before each mark it says "At the tone, the time will be exactly …", then the
 * M752S gives its pips, its silence and its tone.
 *
 * Why: the user asked for it (user, 2026-12-25: "I would like beside the NRC time a tone that compliments the NRC. This
 * should be 'At the tone the time will be exactly XXXXX'", "this is the NRC announcers").
 *
 * On the sound card the person and the tones are mixed, on by default (the M752S SOUND CARD key); VOICE takes the person
 * out of the mix (user, 2026-12-25: "both play out the sound card", "they should be mixed"). The voice is this browser's
 * (speechSynthesis), so it is not in the Tap's flow. SAY speaks the next mark at once.
 *
 * Used by: NRC.ts.
 */
import { announcement, SPEAK_SECOND } from './nrc-words';

const VOICE_KEY = 'xtm.nrc.voice';
const voiceOn = (): boolean => { try { return localStorage.getItem(VOICE_KEY) !== '0'; } catch { return true; } };

/** What the announcer needs of the M752S: the mark, SOUND CARD off, and the local time of day in seconds. */
export interface MarkClock { everyMinute(): boolean; muted(): boolean; localSeconds(): number }

/** Gives the sentence for the next mark. */
function nextSentence(clock: MarkClock): string {
  const period = clock.everyMinute() ? 60 : 3600;
  return announcement((Math.floor(clock.localSeconds() / period) + 1) * period);
}

/** Says a sentence in an English voice. */
function say(sentence: string): void {
  if (!('speechSynthesis' in window)) return;
  window.speechSynthesis.cancel();
  const words = new SpeechSynthesisUtterance(sentence);
  words.lang = 'en-CA';
  words.rate = 0.95;
  window.speechSynthesis.speak(words);
}

export function announcerHtml(clock: MarkClock): string {
  const on = voiceOn();
  return `<section class="wbs-mod ltc-mod nrc-mod nrc-announcer" aria-label="M752A NRC Announcer" title="M752A: says the time before the tone of the M752S">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M752A</span></div>
    <div class="wbs-mod-grp"><div class="ltc-legend">ANNOUNCEMENT</div><p class="nrc-words" data-nrc-words>${nextSentence(clock)}</p></div>
    <div class="wbs-mod-grp nrc-keys">
      <span class="nrc-key"><button type="button" class="ir-led ir-led-green ir-led-sq nrc-btn${on ? ' lit' : ''}" data-nrc-voice aria-pressed="${on}" aria-label="VOICE OUT" title="VOICE OUT: the person says the time before each mark, on this computer's sound card (lit). Off by default."></button><b>VOICE OUT</b></span>
      <span class="nrc-key"><button type="button" class="ir-led ir-led-amber ir-led-sq nrc-btn" data-nrc-say aria-label="SAY" title="SAY: speak the next mark now"></button><b>SAY</b></span>
    </div>
    <div class="wbs-mod-does">Announcer</div>
  </section>`;
}

/** Wires the keys, and speaks before each mark from then on, also while the rack is not on screen. */
export function wireAnnouncer(element: HTMLElement, clock: MarkClock, redraw: () => void): void {
  element.addEventListener('click', (clickEvent) => {
    const target = clickEvent.target as HTMLElement;
    if (target.closest('[data-nrc-say]')) { say(nextSentence(clock)); return; }
    if (!target.closest('[data-nrc-voice]')) return;
    const on = !voiceOn();
    try { localStorage.setItem(VOICE_KEY, on ? '1' : '0'); } catch { /* private window */ }
    if (!on) window.speechSynthesis?.cancel();
    redraw();
  });
  let said = '';
  window.setInterval(() => {
    const sentence = nextSentence(clock), words = element.querySelector('[data-nrc-words]');
    if (words && words.textContent !== sentence) words.textContent = sentence;
    const seconds = clock.localSeconds(), period = clock.everyMinute() ? 60 : 3600;
    // The last minute before the mark, from SPEAK_SECOND; a page that wakes late stays silent rather than talk over the pips.
    const into = (seconds % period) - (period - 60);
    const mark = `${Math.floor(seconds / period)}:${period}`;
    if (into < SPEAK_SECOND || into >= SPEAK_SECOND + 2 || said === mark) return;
    said = mark;
    if (voiceOn() && !clock.muted()) say(sentence);
  }, 250);
}
