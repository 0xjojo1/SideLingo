import assert from 'node:assert/strict';
import test from 'node:test';
import { boost } from '../ui/sound.js';

const RATE = 24000;
/** A voice-like tone: 150 Hz with overtones, half a second loud and a quarter silent, over and over. */
const tone = (seconds, volume) => Float32Array.from({ length: RATE * seconds }, (_, i) => {
  const t = i / RATE, wave = (n) => Math.sin(2 * Math.PI * 150 * n * t) / n;
  return t % 0.75 < 0.5 ? volume * (wave(1) + wave(2) + wave(3)) : 0;
});
const level = (wave) => Math.sqrt(wave.reduce((sum, sample) => sum + sample * sample, 0) / wave.length);
test('quiet voices are played louder, loud ones are left alone and nothing is distorted', () => {
  const quiet = tone(1, 0.02), loud = tone(1, 0.4);
  assert.ok(Math.abs(level(quiet) * boost(quiet) - 0.1) < 0.001);
  assert.equal(boost(loud), 1);
  const click = quiet.with(100, 0.5);
  assert.ok(boost(click) * 0.5 <= 0.95);
  assert.ok(Number.isFinite(boost(new Float32Array(100))), 'silence');
});
