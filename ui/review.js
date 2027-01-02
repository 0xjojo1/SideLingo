// Which saved words are due, and when they come back. Nothing here needs a model, so it is free and works offline.
import { find } from './words.js';

const DAY = 24 * 60 * 60 * 1000;

/** The start of the day in `days` days. By the calendar, because a day with a clock change has 23 or 25 hours. */
function dayIn(days, now) {
  const day = new Date(now);
  day.setHours(0, 0, 0, 0);
  day.setDate(day.getDate() + days);
  return day.getTime();
}

// A new word is due since it was saved, which is its id. One without a meaning has to be looked up first.
const dueAt = ({ id, review }) => review?.due ?? id;
const reviewable = (favorites, lang) => (favorites ?? []).filter((each) => each.lang === lang && each.word?.meaning);

/** The words of a language that are due, the longest waiting first. */
export const dueWords = (favorites, lang, now = Date.now()) => reviewable(favorites, lang)
  .filter((each) => dueAt(each) <= now)
  .sort((a, b) => dueAt(a) - dueAt(b));

/** A remembered word waits twice as long as the last time: 1, 2, 4, 8 days. A forgotten one starts over. */
export function reviewed(review, knew, now = Date.now()) {
  const days = knew ? review?.days * 2 || 1 : 0;
  return { days, due: dayIn(days, now) };
}

/** In how many days the next words are due, and how many there are. Nothing if none are waiting. */
export function nextReview(favorites, lang, now = Date.now()) {
  const later = reviewable(favorites, lang).map(dueAt).filter((due) => due > now);
  const due = Math.min(...later);
  return later.length ? { days: Math.round((due - dayIn(0, now)) / DAY), count: later.filter((each) => each === due).length } : undefined;
}

/** Where a saved word is in a sentence, as it was saved or as a dictionary lists it. */
export function findWord(line, { text, base }) {
  const part = [text, base].find((each) => find(line, each) >= 0);
  return part && { from: find(line, part), to: find(line, part) + part.length };
}

/** What a review shows: the new sentence if the word is in it, or else the saved one. */
export function reviewCard({ word, lines: [line] }, fresh) {
  const place = fresh && findWord(fresh.sentence, word);
  if (place) return { line: fresh.sentence, ...place, translation: fresh.translation, tip: fresh.tip, known: line };
  const from = line.indexOf(word.text);
  return { line, from, to: from + word.text.length };
}
