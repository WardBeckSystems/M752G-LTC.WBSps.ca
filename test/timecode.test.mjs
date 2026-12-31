// Checks the timecode arithmetic of the face: a label, its instant and back.
import assert from 'node:assert';
import { RATES, daySecondsOf, label } from '../web/timecode.ts';

// SKOTEL SET TIME and M752R count on from daySecondsOf(label): that instant must give the same label. Each frame of a
// day at the rates of the SKOTEL, and of the first two hours at each other rate.
for (const rate of RATES) {
  const framesPerSecond = rate.num / rate.den;
  const count = framesPerSecond <= 30 ? Math.floor(86_399 * framesPerSecond) : Math.floor(7_200 * framesPerSecond);
  for (let frame = 0; frame < count; frame++) {
    const written = label(rate, ((frame + 0.5) * rate.den) / rate.num);
    const back = label(rate, daySecondsOf(rate, written));
    if (back !== written) assert.fail(`${rate.name}: ${written} comes back as ${back}`);
  }
}
console.log('timecode: all pass');
