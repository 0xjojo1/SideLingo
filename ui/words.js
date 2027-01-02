/** Splits a sentence into words. `text` includes the punctuation that follows a word, `size` is the length without it. */
export function words(text, lang) {
  const out = [];
  for (const part of new Intl.Segmenter(lang, { granularity: 'word' }).segment(text)) {
    if (part.isWordLike || !out.length) out.push({ at: part.index, text: part.segment, size: part.isWordLike ? part.segment.length : 0 });
    else out.at(-1).text += part.segment;
  }
  return out;
}

const LETTER = /[\p{Script=Latin}\p{Script=Cyrillic}]/u;

/** Where `part` is in `text`, in capitals or not, but not inside another word: there is no "is" in "this". -1 if it is nowhere. */
export function find(text, part) {
  [text, part] = [text.toLowerCase(), part?.toLowerCase()];
  const cuts = (at) => LETTER.test(text[at - 1] ?? '') && LETTER.test(text[at] ?? '');
  let at = part ? text.indexOf(part) : -1;
  while (at >= 0 && (cuts(at) || cuts(at + part.length))) at = text.indexOf(part, at + 1);
  return at;
}
