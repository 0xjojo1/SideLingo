import assert from 'node:assert/strict';
import test from 'node:test';
import { azureRegion, azureUrl, onlineVoice, serviceAt, voicesFor } from '../ui/online-voices.js';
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

test('an Azure address in any region is still Azure', () => {
  assert.equal(serviceAt(SPEECH, 'https://japaneast.tts.speech.microsoft.com').id, 'azure');
  assert.equal(serviceAt(SPEECH, 'https://texttospeech.googleapis.com').id, 'google-tts');
  assert.equal(serviceAt(SPEECH, 'https://eastus.tts.speech.microsoft.com.evil.com'), undefined);
  assert.equal(azureUrl('East US'), 'https://eastus.tts.speech.microsoft.com');
  assert.equal(azureRegion(azureUrl('evil.com/')), 'evilcom'); // never another host
});

test('Azure and Google have a voice for every language, and only those are offered', () => {
  const languages = ['zh', 'zh-Hant', 'en', 'ja', 'ko', 'fr', 'de', 'es', 'pt', 'it', 'ru', 'ar', 'vi', 'th'];
  for (const { id, models: [{ voices }] } of SPEECH.slice(0, 2)) {
    for (const lang of languages) assert.ok(voicesFor(lang, voices).length < voices.length, `${id} ${lang}`);
  }
  assert.deepEqual(voicesFor('ja', SPEECH[0].models[0].voices), ['ja-JP-NanamiNeural', 'ja-JP-KeitaNeural']);
  assert.deepEqual(voicesFor('zh-Hant', SPEECH[1].models[0].voices), ['cmn-TW-Wavenet-A', 'cmn-TW-Wavenet-B']);
  assert.deepEqual(voicesFor('ja', ['george', 'sarah']), ['george', 'sarah']);
});

test('a voice that cannot read the language makes way for one that can', () => {
  const azure = { speech_url: 'https://japaneast.tts.speech.microsoft.com', speech_model: 'neural', speech_voice: 'ja-JP-KeitaNeural' };
  assert.equal(onlineVoice('ja', azure), 'ja-JP-KeitaNeural');
  assert.equal(onlineVoice('fr', azure), 'fr-FR-DeniseNeural');
  assert.equal(onlineVoice('ja', { ...azure, speech_voice: 'en-US-AvaMultilingualNeural' }), 'en-US-AvaMultilingualNeural');
  assert.equal(onlineVoice('ja', { ...azure, speech_url: 'https://api.stepfun.com/v1', speech_voice: 'xiaoyue' }), 'xiaoyue');
  assert.equal(onlineVoice('ja', { speech_url: '', speech_model: '', speech_voice: '' }), '');
});
