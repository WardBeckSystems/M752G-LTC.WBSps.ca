// Checks the words of the NRC (National Research Council Canada time service) announcer.
import assert from 'node:assert';
import { announcement } from '../web/nrc-words.ts';

assert.equal(announcement(13 * 3600), 'At the tone, the time will be exactly 13 hundred hours.');
assert.equal(announcement(86400), 'At the tone, the time will be exactly midnight.');
assert.equal(announcement(9 * 3600 + 60), 'At the tone, the time will be exactly 9 hours and 1 minute.');
assert.equal(announcement(23 * 3600 + 59 * 60), 'At the tone, the time will be exactly 23 hours and 59 minutes.');
console.log('nrc-words: all pass');
