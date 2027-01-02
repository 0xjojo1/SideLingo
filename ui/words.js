/** Splits a sentence into words. `text` includes the punctuation that follows a word, `size` is the length without it. */
export function words(text, lang) {
  const out = [];
  for (const part of new Intl.Segmenter(lang, { granularity: 'word' }).segment(text)) {
    if (part.isWordLike || !out.length) out.push({ at: part.index, text: part.segment, size: part.isWordLike ? part.segment.length : 0 });
    else out.at(-1).text += part.segment;
  }
  return out;
}

/** What a correction changed: the pieces, as { at, size }, that are only in `before`, and those that are only in `after`. */
export function changes(before, after, lang) {
  // Without spaces, one wrong character moves the borders of the words around it, so characters are compared there.
  const pieces = ({ at, text, size }) => {
    const word = text.slice(0, size);
    if (!NO_SPACES.test(word)) return [{ at, size, word: word.toLowerCase() }];
    return Array.from(new Intl.Segmenter(lang).segment(word), (each) => ({ at: at + each.index, size: each.segment.length, word: each.segment }));
  };
  const split = (text) => words(text, lang).filter(({ size }) => size).flatMap(pieces);
  const a = split(before), b = split(after);
  const common = Array.from({ length: a.length + 1 }, () => Array(b.length + 1).fill(0)); // how many pieces follow in both
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      common[i][j] = a[i].word === b[j].word ? common[i + 1][j + 1] + 1 : Math.max(common[i + 1][j], common[i][j + 1]);
    }
  }
  const gone = [], added = [];
  for (let i = 0, j = 0; i < a.length || j < b.length;) {
    if (a[i]?.word === b[j]?.word) [i, j] = [i + 1, j + 1];
    else if (j === b.length || (i < a.length && common[i + 1][j] >= common[i][j + 1])) gone.push(a[i++]);
    else added.push(b[j++]);
  }
  return [gone, added];
}

const NO_SPACES = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Thai}]/u;
const LETTER = /[\p{Script=Latin}\p{Script=Cyrillic}]/u;

/** Where `part` is in `text`, in capitals or not, but not inside another word: there is no "is" in "this". -1 if it is nowhere. */
export function find(text, part) {
  [text, part] = [text.toLowerCase(), part?.toLowerCase()];
  const cuts = (at) => LETTER.test(text[at - 1] ?? '') && LETTER.test(text[at] ?? '');
  let at = part ? text.indexOf(part) : -1;
  while (at >= 0 && (cuts(at) || cuts(at + part.length))) at = text.indexOf(part, at + 1);
  return at;
}
