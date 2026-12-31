import assert from 'node:assert/strict';
import test from 'node:test';
import { SPEECH } from '../ui/providers.js';

test('Azure and Google Cloud TTS are the first speech providers', () => {
  assert.deepEqual(SPEECH.slice(0, 2).map((provider) => provider.id), ['azure', 'google-tts']);
  assert.deepEqual(SPEECH.slice(2, 5).map((provider) => provider.id), ['siliconflow-cn', 'stepfun', 'openrouter']);
  const azure = SPEECH[0];
  const google = SPEECH[1];
  assert.match(azure.url, /^https:\/\/[a-z0-9]+\.tts\.speech\.microsoft\.com$/);
  assert.equal(google.url, 'https://texttospeech.googleapis.com');
  assert.ok(azure.models[0].voices.includes('en-US-JennyNeural'));
  assert.ok(google.models[0].voices.includes('en-US-Neural2-F'));
});
