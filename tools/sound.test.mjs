import assert from 'node:assert/strict';
import test from 'node:test';
import { boost, stretch } from '../ui/sound.js';

const RATE = 24000;
/** A voice-like tone: 150 Hz with overtones, half a second loud and a quarter silent, over and over. */
const tone = (seconds, volume) => Float32Array.from({ length: RATE * seconds }, (_, i) => {
  const t = i / RATE, wave = (n) => Math.sin(2 * Math.PI * 150 * n * t) / n;
  return t % 0.75 < 0.5 ? volume * (wave(1) + wave(2) + wave(3)) : 0;
});
const level = (wave) => Math.sqrt(wave.reduce((sum, sample) => sum + sample * sample, 0) / wave.length);
/** The length of one vibration, in samples: where the wave looks most like itself. */
const pitch = (wave) => {
  const alike = (by) => wave.subarray(0, 4000).reduce((sum, sample, i) => sum + sample * wave[i + by], 0);
  return Array.from({ length: 200 }, (_, i) => i + 60).reduce((best, by) => (alike(by) > alike(best) ? by : best));
};

test('slow speech is a third longer, as loud and no deeper', () => {
  const normal = tone(3, 0.3), slow = stretch(normal, RATE, 1 / 0.75);
  assert.equal(slow.length, RATE * 4);
  assert.ok(Math.abs(pitch(slow) - pitch(normal)) <= 2, `${pitch(slow)} and ${pitch(normal)}`);
  assert.ok(Math.abs(level(slow) / level(normal) - 1) < 0.05, `${level(slow)} and ${level(normal)}`);
  const silentAt = (wave, seconds) => level(wave.subarray(RATE * seconds, RATE * (seconds + 0.1))) < 0.01;
  assert.ok(silentAt(normal, 0.6) && silentAt(slow, 0.8), 'the pauses grow with the words');
});

test('quiet voices are played louder, loud ones are left alone and nothing is distorted', () => {
  const quiet = tone(1, 0.02), loud = tone(1, 0.4);
  assert.ok(Math.abs(level(quiet) * boost(quiet) - 0.1) < 0.001);
  assert.equal(boost(loud), 1);
  const click = quiet.with(100, 0.5);
  assert.ok(boost(click) * 0.5 <= 0.95);
  assert.ok(Number.isFinite(boost(new Float32Array(100))), 'silence');
});
