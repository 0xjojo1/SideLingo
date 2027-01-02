import assert from 'node:assert/strict';
import test from 'node:test';
import { find, words } from '../ui/words.js';

test('a word can be picked without its punctuation', () => {
  const picked = (text, lang) => words(text, lang).filter((each) => each.size).map((each) => text.slice(each.at, each.at + each.size));
  assert.deepEqual(picked("If it still doesn't work, roll it back.", 'en'), ['If', 'it', 'still', "doesn't", 'work', 'roll', 'it', 'back']);
  assert.deepEqual(picked('¿Por qué?', 'es'), ['Por', 'qué']);
  for (const [text, lang] of [['¿Por qué?', 'es'], ['ログを消して、もう一回。', 'ja']]) {
    assert.equal(words(text, lang).map((each) => each.text).join(''), text);
  }
});

test('the words of the question are found, but not inside other words', () => {
  assert.equal(find('This is slow', 'is'), 5);
  assert.equal(find('This', 'is'), -1);
  assert.equal(find('Roll it back', 'roll'), 0);
  assert.equal(find('把日志删掉重新跑一遍', '删掉'), 3);
  assert.equal(find('这个API接口很慢', '接口'), 5);
  assert.equal(find('这个API接口很慢', ''), -1);
  assert.equal(find('这个接口很慢', '数据库'), -1);
});
