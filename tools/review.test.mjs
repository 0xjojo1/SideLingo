import assert from 'node:assert/strict';
import test from 'node:test';
import { dueWords, findWord, nextReview, reviewCard, reviewed } from '../ui/review.js';

const at = (day, hour = 12) => new Date(2027, 0, day, hour).getTime();
const saved = (id, text, review, lang = 'en') => ({ id, lang, lines: [`It is ${text}.`], word: { text, base: '', meaning: '…' }, review });

test('a remembered word waits twice as long each time, a forgotten one starts over', () => {
  let review;
  const waits = [];
  for (const knew of [true, true, true, false, true]) {
    review = reviewed(review, knew, at(1));
    waits.push(review.days);
  }
  assert.deepEqual(waits, [1, 2, 4, 0, 1]);
});

test('a word comes back in the morning, whenever it was reviewed', () => {
  const list = [saved(at(1), 'stale', reviewed(undefined, true, at(1, 23)))];
  assert.equal(dueWords(list, 'en', at(1, 23)).length, 0);
  assert.equal(dueWords(list, 'en', at(2, 0)).length, 1);
});

test('only words of this language that have a meaning are due, the longest waiting first', () => {
  const unknown = saved(at(1), 'wrap');
  unknown.word.meaning = '';
  const list = [
    saved(at(3), 'flaky'), saved(at(2), '遅い', undefined, 'ja'), unknown, { id: at(1), lang: 'en', lines: ['Hi.'] },
    saved(at(1), 'stale', { days: 1, due: at(2) }), saved(at(1), 'sluggish', { days: 4, due: at(6) }),
  ];
  assert.deepEqual(dueWords(list, 'en', at(4)).map((each) => each.word.text), ['stale', 'flaky']);
  assert.deepEqual(dueWords(null, 'en'), []); // the file is damaged
});

test('the next review is the nearest day, with all its words', () => {
  const later = (days) => saved(at(1), 'stale', reviewed({ days: days / 2 }, true, at(1)));
  assert.deepEqual(nextReview([later(4), later(2), later(2)], 'en', at(1)), { days: 2, count: 2 });
  assert.equal(nextReview([saved(at(1), 'stale')], 'en', at(1)), undefined);
});

test('a review shows the new sentence only if the word is in it', () => {
  const entry = { lines: ['Roll back the last deploy.'], word: { text: 'Roll back', base: 'roll back' } };
  const fresh = (sentence) => ({ sentence, translation: '…', tip: '' });
  const shown = reviewCard(entry, fresh("Let's roll back now."));
  assert.equal(shown.line.slice(shown.from, shown.to), 'roll back');
  assert.equal(shown.known, entry.lines[0]);
  for (const nothing of [null, undefined, fresh('Undo it.'), fresh('We rolled back.')]) {
    assert.deepEqual(reviewCard(entry, nothing), { line: entry.lines[0], from: 0, to: 9 });
  }
});

test('a saved word is found as it was saved or in its dictionary form', () => {
  const word = { text: '消して', base: '消す' };
  assert.deepEqual(findWord('もう消していいよ。', word), { from: 2, to: 5 });
  assert.deepEqual(findWord('ログを消す。', word), { from: 3, to: 5 });
  assert.equal(findWord('ログを見る。', word), undefined);
  assert.equal(findWord('This is it.', { text: 'his', base: '' }), undefined);
});
