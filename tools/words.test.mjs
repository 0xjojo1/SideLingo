import assert from 'node:assert/strict';
import test from 'node:test';
import { changes, find, words } from '../ui/words.js';

test('a word can be picked without its punctuation', () => {
  const picked = (text, lang) => words(text, lang).filter((each) => each.size).map((each) => text.slice(each.at, each.at + each.size));
  assert.deepEqual(picked("If it still doesn't work, roll it back.", 'en'), ['If', 'it', 'still', "doesn't", 'work', 'roll', 'it', 'back']);
  assert.deepEqual(picked('¿Por qué?', 'es'), ['Por', 'qué']);
  for (const [text, lang] of [['¿Por qué?', 'es'], ['ログを消して、もう一回。', 'ja']]) {
    assert.equal(words(text, lang).map((each) => each.text).join(''), text);
  }
});

test('a correction shows which words it changed', () => {
  const show = (before, after, lang) => {
    const [gone, added] = changes(before, after, lang);
    const mark = (text, pieces) => pieces.reduceRight((text, { at, size }) => `${text.slice(0, at)}[${text.slice(at, at + size)}]${text.slice(at + size)}`, text);
    return [mark(before, gone), mark(after, added)];
  };
  assert.deepEqual(show('Why this API so slow?', 'Why is this API so slow?', 'en'), ['Why this API so slow?', 'Why [is] this API so slow?']);
  assert.deepEqual(show('how I can run this', 'How can I run this?', 'en'), ['how [I] can run this', 'How can [I] run this?']);
  assert.deepEqual(show('El prueba falla en CI', 'La prueba falla en CI', 'es'), ['[El] prueba falla en CI', '[La] prueba falla en CI']);
  assert.deepEqual(show('이 버튼이 안 눌러요', '이 버튼이 안 눌려요', 'ko'), ['이 버튼이 안 [눌러요]', '이 버튼이 안 [눌려요]']);
  assert.deepEqual(show('ボタンを押すても反応しない', 'ボタンを押しても反応しない', 'ja'), ['ボタンを押[す]ても反応しない', 'ボタンを押[し]ても反応しない']);
  assert.deepEqual(show('这个按钮是不工作', '这个按钮不工作', 'zh'), ['这个按钮[是]不工作', '这个按钮不工作']);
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
