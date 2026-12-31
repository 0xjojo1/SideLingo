import assert from 'node:assert/strict';
import test from 'node:test';
import { systemLanguage } from '../ui/strings.js';

test('the system language becomes one the app knows', () => {
  const pick = (system) => systemLanguage(['zh', 'zh-Hant', 'en', 'ja', 'ko', 'pt'], system);
  assert.equal(pick('en-US'), 'en');
  assert.equal(pick('pt-PT'), 'pt');
  assert.equal(pick('ja'), 'ja');
  assert.equal(pick('zh-CN'), 'zh');
  assert.equal(pick('zh-Hans-US'), 'zh');
  assert.equal(pick('zh-TW'), 'zh-Hant');
  assert.equal(pick('zh-Hant-HK'), 'zh-Hant');
  assert.equal(pick('kok-IN'), 'en'); // Konkani, not Korean
  assert.equal(pick('nl-NL'), 'en');
});
