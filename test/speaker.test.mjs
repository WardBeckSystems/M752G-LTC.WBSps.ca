// Checks the edges of the browser speaker: SMPTE (Society of Motion Picture and Television Engineers) ST 12-1 gives a rise time of 40 ± 10 microseconds from 10 % to 90 %.
import assert from 'node:assert';
import { readFileSync } from 'node:fs';

const source = readFileSync(new URL('../web/ltc-speaker.ts', import.meta.url), 'utf8');
const start = source.indexOf('const WORKLET = `') + 'const WORKLET = `'.length;
const worklet = source.slice(start, source.indexOf('`;', start));
// One sample each microsecond, so that the rise time is a count of samples.
let Processor;
const scope = { AudioWorkletProcessor: class { constructor() { this.port = {}; } }, registerProcessor: (_name, type) => { Processor = type; }, currentTime: 3600, sampleRate: 1_000_000 };
new Function(...Object.keys(scope), worklet)(...Object.values(scope));
const processor = new Processor();
Object.assign(processor, { on: true, num: 25, den: 1, drop: false, level: 0.5 });
const samples = new Float32Array(50_000);
processor.process([], [[samples]]);
let started = null, edges = 0;
for (let position = 1; position < samples.length; position++) {
  if (samples[position - 1] <= -0.4 && samples[position] > -0.4) started = position;
  if (started !== null && samples[position - 1] < 0.4 && samples[position] >= 0.4) {
    assert.ok(position - started >= 35 && position - started <= 45, `rise ${position - started} microseconds`);
    started = null;
    edges++;
  }
}
assert.ok(edges > 50, `${edges} rising edges`);
console.log('speaker: all pass');
