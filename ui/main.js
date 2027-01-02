import { azureRegion, azureUrl, onlineVoice, serviceAt, voicesFor } from './online-voices.js';
import { PROVIDERS, SPEECH } from './providers.js';
import { dueWords, findWord, nextReview, reviewCard, reviewed } from './review.js';
import { UI_LANGUAGES, languageName, say as text, systemLanguage, uiLanguage } from './strings.js';
import * as voice from './voice.js';
import { changes, find, words } from './words.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const all = (selector) => document.querySelectorAll(selector);
const [side, eyes] = [$('side'), $('eyes')];

const REST = 5000;

let settings = await invoke('get_settings');
let view = 'idle';
let under = 'idle'; // what the menu covers: the card or nothing
let near = false;
let card = null; // { source, lines, lang, id, explained, due }, with an id once saved. A corrected one also has { note, corrected, gone, added }
let picking = false; // whether the words of the card are buttons
let picked = null; // the chosen word: { line, at, lang, lines, word, said, failure, id }
let favorites = await invoke('get_favorites').catch(() => null); // null when the file is damaged
let kept = 'sentences'; // the saved list that is shown, or 'words'
let tab = 'language';
// The pages shown, which may not be switched on yet.
let engine = settings.engine;
let voiceEngine = settings.voice_engine;
let spoken = null; // the word being spoken
let silent = false; // whether the voice for it is still being made
let waking = false; // whether the model on this computer is being loaded
let sounding = null; // the button outside the card that is reading something aloud
let resting;
let agents = []; // { id, name, state }, only those on this computer
let guided = null; // the agent whose steps are open
const notes = {}; // what came of connecting an agent

const ui = () => uiLanguage(settings.ui);
const t = (key) => text(key, ui());

// ---- The shape ----

function go(next) {
  if (['read', 'settings', 'favorites', 'review'].includes(view) && next !== view) hush();
  if (!['think', 'review'].includes(next)) queue = [];
  if (picking && next !== 'read') pickWords(false);
  if ((view === 'settings') !== (next === 'settings')) invoke('accept_typing', { on: next === 'settings' });
  if (view === 'settings' && next !== 'settings' && settings.native_voice === false) invoke('ready'); // frees a speech model that was only being tried
  if (!['menu', 'settings', 'favorites', 'review'].includes(next)) under = next === 'read' ? next : 'idle';
  view = next;
  document.body.dataset.view = next;
  if (next === 'settings') openTab('language');
  if (next === 'favorites') drawFavorites();
  if (next === 'menu') findAgents();
  draw();
  settle();
  rest();
}

const goesBack = () => picking || ['menu', 'settings', 'favorites', 'review'].includes(view);

/** Goes back one level: from a word to its card, from a page to the menu, from the menu to what it covers. */
function back() {
  if (picking) {
    hush();
    pickWords(false);
    rest();
  } else go({ settings: 'menu', favorites: 'menu', review: 'favorites', menu: under }[view] ?? 'idle');
}

let shape = [];

/** Makes the shape as large as what it holds, and keeps it on the screen when its resting place is low. */
function settle() {
  const width = { idle: near ? 52 : 38, think: 104, nod: 104, menu: 320 }[view] ?? 476;
  const height = $(view)?.offsetHeight ?? 60;
  const top = Math.max(0, Math.min(settings.top, innerHeight - height - 8));
  const next = [innerWidth - width, top, innerWidth, top + height];
  if (next.join() === shape.join()) return;
  shape = next;
  for (const [name, size] of Object.entries({ width, height, top })) side.style.setProperty(`--${name}`, `${size}px`);
  invoke('set_shape', { shape }); // where it is going, once, and not every step on the way
}

/** Goes back to the edge by itself, unless the pointer is on it, it is still reading or a word is being picked. */
function rest(heard) {
  clearTimeout(resting);
  if (view === 'nod') resting = setTimeout(() => go('idle'), 1500); // as long as its animation
  if (near || spoken || picking || !['read', 'menu'].includes(view)) return;
  // Time to look over and then read as a learner does, 150 words a minute. A card that was read aloud needs less.
  const count = () => card.lines.flatMap((line) => words(line, card.lang)).filter(({ size }) => size).length;
  resting = setTimeout(() => go('idle'), view === 'read' && !heard ? 3000 + count() * 400 : REST);
}

function look(x, y, blink) {
  eyes.querySelector('svg').style.transform = `translate(${x / 0.34}%, ${y / 0.34}%) scaleY(${blink ? 0.12 : 1})`; // in units of its 34 wide viewBox
}

function gaze() {
  if (view === 'think') return [-4, -2];
  if (['settings', 'review'].includes(view)) return [-4, 1.5];
  if (view === 'idle') return near ? [-3, 0] : [0, 0];
  if (!spoken) return [0, 0];
  const lines = $('lines').getBoundingClientRect(), word = spoken.getBoundingClientRect();
  return [-6 + (4 * (word.left - lines.left)) / lines.width, -3 + (word.top - lines.top) / 14];
}

function draw() {
  side.classList.toggle('near', near);
  side.classList.toggle('asleep', settings.paused || view === 'problem' || (view === 'think' && waking) || document.activeElement?.type === 'password');
  look(...gaze());
  drawSound($('replay'), spoken ? 'playing' : '');
  if (spoken && silent) $('replay').dataset.state = 'preparing'; // it can be stopped already
  const label = view === 'idle' ? (card && !settings.paused ? 'last' : 'menu') : !goesBack() ? 'menu' : view === 'menu' && under === 'idle' ? 'fold' : 'back';
  eyes.setAttribute('aria-label', t(label));
}

setInterval(() => {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  look(...gaze(), true);
  setTimeout(() => look(...gaze()), 130);
}, 3800);

eyes.onclick = () => {
  if (view === 'idle') go(card && !settings.paused ? 'read' : 'menu');
  else if (goesBack()) back();
  else go('menu');
};

// A right click opens the menu from anywhere, so quitting is never far. In a text field it offers Paste.
side.oncontextmenu = (event) => {
  if (event.target.matches('input')) return;
  event.preventDefault();
  if (view !== 'menu') go('menu');
};

// Dragging the eyes moves the whole shape along the edge.
eyes.onpointerdown = (down) => {
  if (down.button) return;
  const from = side.offsetTop;
  let moved = false;
  eyes.setPointerCapture(down.pointerId);
  eyes.onpointermove = (move) => {
    moved ||= Math.abs(move.clientY - down.clientY) > 4;
    if (!moved) return;
    side.classList.add('dragging');
    settings.top = Math.max(0, Math.min(from + move.clientY - down.clientY, innerHeight - side.offsetHeight));
    settle();
  };
  eyes.onpointerup = eyes.onpointercancel = () => {
    eyes.onpointermove = eyes.onpointerup = eyes.onpointercancel = null;
    if (!moved) return;
    side.classList.remove('dragging');
    change({ top: settings.top });
    addEventListener('click', (click) => click.stopPropagation(), { capture: true, once: true });
    setTimeout(() => dispatchEvent(new Event('click')), 0); // clears the line above if no click follows
  };
};

// ---- The card ----

function showCard(next) {
  $('read').scrollTop = 0;
  card = { ...next, explained: {}, due: dueWords(favorites, next.lang).filter(({ word }) => next.lines.some((line) => findWord(line, word))) };
  [card.gone, card.added] = card.corrected ? changes(card.source, card.lines[0], card.lang) : [[], []];
  $('due').replaceChildren(...card.due.map(({ word, lang }) => {
    const entry = element('span', '', element('b', '', word.text), element('span', 'soft', word.meaning));
    entry.firstChild.lang = lang;
    return entry;
  }));
  $('last').disabled = false;
  pickWords(false);
  drawCopy();
  drawSaved();
}

/** The same ranges mark a whole original or just the part inside a word button. */
function marked(text, pieces, mark, offset = 0) {
  const parts = [];
  let end = 0;
  for (const { at, size } of pieces) {
    const start = at - offset;
    if (start < 0 || start >= text.length) continue;
    parts.push(text.slice(end, start), mark(text.slice(start, start + size)));
    end = start + size;
  }
  return [...parts, text.slice(end)];
}

function drawLines() {
  $('lines').replaceChildren(...card.lines.map((line, i) => {
    const row = document.createElement(picking ? 'p' : 'button');
    row.lang = card.lang;
    row.dir = 'auto';
    if (!picking) {
      row.ariaLabel = line;
      row.title = t('replayOne');
      row.onclick = () => read(i, false);
    }
    const due = card.due.map(({ word }) => findWord(line, word)).filter(Boolean);
    row.append(...words(line, card.lang).flatMap(({ at, text, size }) => {
      const span = document.createElement('span');
      span.classList.toggle('due', due.some(({ from, to }) => at >= from && at < to));
      span.dataset.at = at;
      const word = document.createElement(picking ? 'button' : 'b');
      word.append(...marked(text.slice(0, size), card.added, (part) => element('span', 'fixed', part), at));
      if (picking) choosable(word, i, at, at + size);
      span.append(...(size ? [word] : []), text.slice(size));
      return [span, '\u200b']; // a line may end here, and nowhere else
    }));
    return row;
  }));
}

function drawCopy(copied) {
  $('copy').dataset.icon = copied ? 'done' : 'copy';
  $('copy').title = $('copy').ariaLabel = t(copied ? 'copied' : 'copy');
}

function drawSaved() {
  const saved = isSaved(card);
  $('save').title = $('save').ariaLabel = t(saved ? 'unsave' : 'save');
  $('save').disabled = !favorites;
  $('save').setAttribute('aria-pressed', saved);
}

/** Words up to `at` in sentence `line` are lit. Without a sentence, everything is. */
function light(line = Infinity, at = Infinity) {
  const next = [...$('lines').children[line]?.children ?? []].findLast((span) => span.dataset.at <= at);
  if (next && next === spoken) return; // asked many times a second, but a word lasts longer
  spoken = null;
  [...$('lines').children].forEach((button, i) => {
    for (const span of button.children) {
      const lit = i < line || (i === line && span.dataset.at <= at);
      span.classList.toggle('later', !lit);
      if (lit && i === line) spoken = span;
    }
  });
  draw();
}

function read(line, goOn) {
  clearTimeout(resting);
  silent = true;
  light(line, 0);
  if (goOn && line + 1 < card.lines.length) voice.prepare(card.lines[line + 1], card.lang, settings);
  voice.say(card.lines[line], card.lang, settings, (at) => {
    if (silent) {
      silent = false;
      draw();
    }
    light(line, at);
  }, (failure) => {
    explain(failure);
    if (goOn && line + 1 < card.lines.length) return read(line + 1, true);
    hush();
    rest(true);
  });
}

function hush() {
  voice.stop();
  light();
  if (sounding) drawSound(sounding);
  sounding = null;
}

// ---- Listen buttons ----

const SOUND = '<svg class="speaker" viewBox="0 0 20 20" aria-hidden="true"><path d="M3 8v4h2.6L10 15.5v-11L5.6 8z"/><path class="line" d="M13 7.6a3.4 3.4 0 0 1 0 4.8M15.2 5.2a6.8 6.8 0 0 1 0 9.6"/></svg>'
  + '<span class="bars"><i></i><i></i><i></i><i></i></span>';

/** `state` is empty, "preparing" while the voice is being made, or "playing". */
function drawSound(button, state = '') {
  if (!button.firstChild) button.innerHTML = button.matches('.icon') ? SOUND : `${SOUND}<span></span>`;
  button.dataset.state = state;
  const label = t({ preparing: 'preparing', playing: 'stop' }[state] ?? button.dataset.sound);
  if (button.matches('.icon')) button.title = button.ariaLabel = label;
  else button.lastChild.textContent = label;
}

/** Reads something aloud and shows it on the button. Pressing the button again stops it. */
function readFrom(button, line, lang) {
  const again = sounding === button;
  hush();
  if (again) return;
  sounding = button;
  drawSound(button, 'preparing');
  explain();
  voice.say(line, lang, settings, () => button.dataset.state === 'preparing' && drawSound(button, 'playing'), (failure) => {
    hush();
    explain(failure);
  });
}

/** Says on the voice page why another voice, or none, was heard. */
function explain(failure) {
  $('voice-status').textContent = !failure ? '' : failure === 'noVoice' ? t('noVoice') : t('fellBack') + reason(failure);
  if (view === 'settings') settle();
}

/** Why a voice could not be used. A missing model means something else here than for translations. */
const reason = (failure) => t(failure === 'model_missing' ? 'localVoiceMissing' : failure);

$('replay').onclick = () => {
  if (!spoken) return read(0, true);
  hush();
  rest();
};
let copying;
$('copy').onclick = () => {
  // navigator.clipboard needs a window with the focus, which this one never takes from the user's work.
  const area = element('textarea', '');
  area.value = card.lines.join('\n');
  area.style.position = 'fixed'; // selecting it must not scroll the page
  document.body.append(area);
  area.select();
  drawCopy(document.execCommand('copy'));
  area.remove();
  clearTimeout(copying);
  copying = setTimeout(drawCopy, 1500);
};
$('save').onclick = async () => {
  card.id ??= Date.now();
  await keep(card, !isSaved(card));
  drawSaved();
};

// ---- Picking a word ----

let drag = null; // the word a press began on, and how far it has been dragged: { line, at, end, from, to }

/** A press picks one word. Dragging over several, or a press with Shift, picks everything in between. */
function choosable(word, line, at, end) {
  word.ariaLabel = word.textContent;
  word.onclick = ({ shiftKey }) => {
    if (shiftKey && picked?.line === line) pick(line, Math.min(picked.from, at), Math.max(picked.to, end));
    else pick(line, at, end);
  };
  word.onpointerdown = () => { drag = { line, at, end }; };
  word.onpointerenter = ({ buttons }) => {
    if (!buttons || drag?.line !== line) return;
    drag.from = Math.min(drag.at, at);
    drag.to = Math.max(drag.end, end);
    lightWords(line, drag.from, drag.to);
  };
}
addEventListener('pointerup', () => {
  if (picking && drag?.to - drag?.from > drag?.end - drag?.at) pick(drag.line, drag.from, drag.to); // or else it is a click
  drag = null;
});

/** Turns the words of the card into buttons, or the card back into sentences to listen to. */
function pickWords(on) {
  picking = on;
  picked = null;
  $('card-row').hidden = on;
  $('word-row').hidden = !on;
  $('due').hidden = on || !card.due.length;
  $('note').textContent = on ? '' : card.note ?? '';
  $('note').lang = settings.native;
  $('note').dir = settings.native === 'ar' ? 'rtl' : 'ltr'; // not by its first word, which may be a quoted one
  drawLines();
  drawWord();
  draw();
}

/** Asks what the word at `at` means. It may be longer than `text`, which is only what `words` made of it. */
const lookUp = (line, at, text, lang, question) => invoke('explain_word', { place: [line.slice(0, at), text, line.slice(at + text.length)], lang, question });

async function pick(line, at, end) {
  hush();
  const { lang, explained } = card, source = card.corrected ? '' : card.source, text = card.lines[line].slice(at, end), mine = picked = { line, at, lang, lines: [card.lines[line]], word: { text } };
  const place = `${line} ${at} ${end}`;
  drawWord();
  readFrom($('say-word'), text, lang);
  try {
    [mine.word, mine.said] = await (explained[place] ??= lookUp(mine.lines[0], at, text, lang, source));
    if (isSaved(mine)) keep(mine, true); // it was saved before its meaning was known
  } catch (failure) {
    delete explained[place]; // the next press tries again
    mine.failure = failure;
  }
  if (picked === mine) drawWord();
}

function drawWord() {
  const { word, lines, line, at, said, failure } = picked ?? {};
  if (picked) {
    picked.from = lines[0].lastIndexOf(word.text, at);
    picked.to = picked.from + word.text.length;
  }
  lightWords(line, picked?.from, picked?.to);
  drawSource(said);
  $('word').hidden = $('keep-word').hidden = !picked;
  $('pick-hint').hidden = Boolean(picked);
  if (picked) {
    picked.id ??= favorites?.find((each) => each.word?.text === word.text && each.lines[0] === lines[0])?.id;
    describe($('meaning'), word, picked.lang, failure ? t('noMeaning') + t(failure) : t('lookingUp'));
    drawKeepWord();
  }
  settle();
}

function lightWords(line, from, to) {
  [...$('lines').children].forEach((row, i) => {
    for (const span of row.children) {
      const start = Number(span.dataset.at), inside = i === line && start >= from && start < to;
      span.classList.toggle('on', inside && start + span.textContent.length < to);
      span.querySelector('button')?.setAttribute('aria-pressed', inside);
    }
  });
}

function drawKeepWord() {
  const saved = isSaved(picked);
  $('keep-word').textContent = t(saved ? 'saved' : 'save');
  $('keep-word').setAttribute('aria-pressed', saved);
  $('keep-word').disabled = !favorites;
}

/** Shows the question, with the words lit that the picked one stands for. */
function drawSource(said) {
  const { source, lang, corrected, gone } = card, from = find(source, said);
  $('source').classList.toggle('corrected', Boolean(corrected));
  if (corrected) {
    const label = element('span', '', t('youWrote'));
    label.dataset.t = 'youWrote'; // follows the language of the app
    const wrote = element('bdi', '', ...marked(source, gone, (part) => element('s', '', part)));
    wrote.lang = lang;
    return $('source').replaceChildren(label, wrote);
  }
  if (from < 0) {
    $('source').textContent = source;
    return;
  }
  const mark = document.createElement('mark');
  mark.textContent = source.slice(from, from + said.length);
  const start = (at) => $('source').replaceChildren((at ? '…' : '') + source.slice(at, from), mark, source.slice(from + said.length));
  start(0);
  // Only two lines of a long question are visible.
  if (mark.getBoundingClientRect().bottom > $('source').getBoundingClientRect().bottom + 2) start(Math.max(0, from - 8));
}

/** Fills a node with a word and its meaning, or with `instead` while that is not known. */
function describe(node, { text, base, meaning, note }, lang, instead) {
  node.className = 'entry';
  node.innerHTML = '<p><b></b><span class="soft"></span></p><p><span></span> <span class="soft"></span></p>';
  const [name, form, means, more] = node.querySelectorAll('b, span');
  name.textContent = text;
  name.lang = form.lang = lang;
  form.textContent = base ? `${t('baseForm')} ${base}` : '';
  means.textContent = meaning || instead;
  means.classList.toggle('soft', !meaning);
  means.classList.toggle('waiting', !meaning && instead === t('lookingUp'));
  more.textContent = note ?? '';
}

// The pressed button disappears. Whoever pressed it with the keyboard (no `detail`) goes on from the next one.
$('pick').onclick = ({ detail }) => {
  hush();
  pickWords(true);
  if (!detail) $('lines').querySelector('button')?.focus();
};
$('picked').onclick = ({ detail }) => {
  back();
  if (!detail) $('pick').focus();
};
$('say-word').onclick = () => readFrom($('say-word'), picked.word.text, picked.lang);
$('keep-word').onclick = async () => {
  const mine = picked;
  mine.id ??= Date.now();
  await keep(mine, !isSaved(mine));
  if (picked) drawKeepWord();
};

// ---- Favorites ----

const isSaved = (entry) => Boolean(entry?.id && favorites?.some((each) => each.id === entry.id));

let saving = Promise.resolve();

/** One at a time, because a meaning can arrive while something else is being saved. */
function keep(entry, on) {
  const save = async () => {
    const { id, lang, lines, word } = entry;
    const others = favorites.filter((each) => each.id !== id);
    // A word picked again from its card does not know how its reviews went.
    const review = entry.review ?? favorites.find((each) => each.id === id)?.review;
    const list = on ? [...others, { id, lang, lines, word, review }].sort((a, b) => b.id - a.id) : others;
    await invoke('save_favorites', { list });
    favorites = list;
    drawDue();
  };
  return saving = saving.then(save, save);
}

/** A removed one stays in view until the list is closed, so a slip can be undone. */
function drawFavorites() {
  const shown = (favorites ?? []).filter((entry) => Boolean(entry.word) === (kept === 'words'));
  for (const node of all('[data-list]')) node.setAttribute('aria-pressed', node.dataset.list === kept);
  $('no-favorites').textContent = !favorites ? t('favoritesBroken') : shown.length ? '' : t(kept === 'words' ? 'noWords' : 'noFavorites');
  const day = new Intl.DateTimeFormat(ui(), { dateStyle: 'medium' });
  const unknown = [];
  $('kept').replaceChildren(...shown.map((entry) => {
    const row = document.createElement('li');
    row.innerHTML = `<div><p></p><small class="soft"><span></span><span></span></small></div>
      <button class="icon" data-sound="tryVoice"></button>
      <button class="icon mark" aria-pressed="true"><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M5.5 3.5h9v13L10 13l-4.5 3.5z"/></svg></button>`;
    const [text, sound, mark] = [row.querySelector('p'), ...row.querySelectorAll('button')];
    if (entry.word) {
      const show = (instead) => drawKeptWord(row.firstElementChild, entry, instead);
      show(t('lookingUp'));
      if (!entry.word.meaning) unknown.push([entry, show]);
    } else {
      text.append(...entry.lines.flatMap((line) => [document.createElement('br'), line]).slice(1));
      text.lang = entry.lang;
      text.dir = 'auto';
      const [language, date] = row.querySelectorAll('small span');
      language.textContent = languageName(entry.lang, ui());
      date.textContent = day.format(entry.id);
    }
    drawSound(sound);
    sound.onclick = () => readFrom(sound, entry.word?.text ?? entry.lines.join(' '), entry.lang);
    const drawMark = () => {
      mark.setAttribute('aria-pressed', isSaved(entry));
      mark.title = mark.ariaLabel = t(isSaved(entry) ? 'unsave' : 'save');
    };
    drawMark();
    mark.onclick = async () => {
      await keep(entry, !isSaved(entry));
      drawMark();
      drawSaved();
    };
    return row;
  }));
  lookUpAgain(unknown);
  drawDue();
}

/** Offers a review when words are due, or else says when the next ones are. */
function drawDue() {
  const { length: count } = dueWords(favorites, settings.target), next = nextReview(favorites, settings.target);
  $('start-review').hidden = kept !== 'words' || !count;
  $('start-review').textContent = fill('startReview', { count });
  $('next-review').textContent = kept === 'words' && !count && next ? sayWhen(next) : '';
}

function sayWhen({ days, count }) {
  const when = new Intl.RelativeTimeFormat(ui(), { numeric: 'auto' }).format(days, 'day');
  return fill('nextReview', { when, count });
}

function drawKeptWord(node, { word, lang, lines: [line] }, instead) {
  const entry = document.createElement('div'), sentence = document.createElement('small'), name = document.createElement('em');
  const from = line.indexOf(word.text);
  describe(entry, word, lang, instead);
  name.textContent = word.text;
  sentence.className = 'soft';
  sentence.lang = lang;
  sentence.dir = 'auto';
  sentence.append(line.slice(0, from), name, line.slice(from + word.text.length));
  node.replaceChildren(entry, sentence);
}

let round = 0;

/** Tries once more for the words that were saved without a meaning. */
async function lookUpAgain(entries) {
  const mine = ++round;
  let stop = settings.paused;
  for (const [entry, show] of entries) {
    if (mine !== round) return; // the list was drawn again
    const [line] = entry.lines, { text } = entry.word;
    try {
      if (stop) throw stop;
      [entry.word] = await lookUp(line, line.indexOf(text), text, entry.lang, '');
      if (isSaved(entry)) keep(entry, true);
      show();
    } catch (failure) {
      show(t('noMeaningYet'));
      stop = failure !== 'bad_answer'; // anything else would go wrong for the next word too
    }
    settle();
  }
}

for (const node of all('[data-list]')) {
  node.onclick = () => {
    hush();
    kept = node.dataset.list;
    drawFavorites();
    settle();
  };
}

// ---- Review ----

const PATIENCE = 6000; // how long a new sentence may take before the saved one is shown instead
let queue = []; // the words still to come, beginning with the one that is shown
let shown = null; // { entry, turned } and what `reviewCard` says
let forgotten = new Set(); // the words that come again in this round
let written = new Map(); // the new sentences of this round, by id

/** Has a new sentence written for a word. Nothing is sent while SideLingo is paused, and without one the saved sentence will do. */
function write({ id, lang, lines: [line], word }) {
  if (!written.has(id)) written.set(id, settings.paused ? undefined : invoke('new_sentence', { word, line, lang }).catch(() => {}));
  return written.get(id);
}

$('start-review').onclick = ({ detail }) => {
  queue = dueWords(favorites, settings.target);
  forgotten = new Set();
  written = new Map();
  nextWord(!detail);
};

async function nextWord(byKeyboard) {
  const [entry] = queue;
  hush();
  if (entry) {
    const slow = setTimeout(() => { waking = false; go('think'); }, 150);
    const fresh = await Promise.race([write(entry), new Promise((resolve) => setTimeout(resolve, PATIENCE))]);
    clearTimeout(slow);
    if (queue[0] !== entry) return; // closed while waiting
    shown = { entry, ...reviewCard(entry, fresh) };
    if (queue[1]) write(queue[1]);
  } else shown = null;
  drawReview();
  go('review');
  if (shown && settings.sound) $('hear').click();
  if (byKeyboard) (shown ? $('turn') : $('review').querySelector('[data-go]')).focus();
}

function drawReview() {
  const { entry, turned, line, from, to, translation, tip, known } = shown ?? {};
  for (const id of ['turn', 'hear']) $(id).hidden = !entry || turned;
  for (const id of ['forgot', 'knew', 'review-word']) $(id).hidden = !turned;
  $('left').textContent = entry ? fill('left', { count: queue.length }) : '';
  const next = !entry && nextReview(favorites, settings.target);
  $('translation').textContent = turned ? translation ?? '' : next ? sayWhen(next) : '';
  $('translation').hidden = !$('translation').textContent;
  $('sentence').disabled = !entry;
  $('sentence').title = entry ? t('replayOne') : '';
  $('sentence').lang = entry?.lang ?? ui();
  if (!entry) {
    $('sentence').textContent = t('reviewDone');
    return;
  }
  // A line may end between two words, but not before the punctuation that follows one.
  const pieces = (text) => words(text, entry.lang).flatMap((each) => [element('span', '', each.text), '\u200b']);
  const after = words(line.slice(to), entry.lang), end = after[0]?.size ? '' : after[0]?.text ?? '';
  $('sentence').replaceChildren(...pieces(line.slice(0, from)), element('span', '', element('mark', '', line.slice(from, to)), end), '\u200b', ...pieces(line.slice(to + end.length)));
  describe($('review-meaning').firstElementChild, entry.word, entry.lang);
  // Without a tip, the sentence it was saved from helps too.
  $('tip').textContent = forgotten.has(entry.id) ? tip || known || '' : '';
  $('tip').lang = tip ? settings.native : entry.lang;
}

$('sentence').onclick = () => $('hear').click();
$('hear').onclick = () => readFrom($('hear'), shown.line, shown.entry.lang);
$('say-review').onclick = () => readFrom($('say-review'), shown.entry.word.text, shown.entry.lang);
// A new button appears under the pointer, so a double click means only the first one.
$('turn').onclick = ({ detail }) => {
  if (detail > 1) return;
  shown.turned = true;
  drawReview();
  settle();
  if (!detail) $('knew').focus();
};

async function answer(knew, detail) {
  if (detail > 1 || !shown.turned) return;
  shown.turned = false; // it is answered once, however long saving takes
  const entry = queue.shift();
  entry.review = reviewed(entry.review, knew);
  if (!knew) {
    forgotten.add(entry.id);
    queue.push(entry);
  }
  await keep(entry, true).finally(() => view === 'review' && nextWord(!detail)); // or else it was closed
}
$('forgot').onclick = ({ detail }) => answer(false, detail);
$('knew').onclick = ({ detail }) => answer(true, detail);

// ---- Menu and settings ----

async function change(patch) {
  try {
    await invoke('change_settings', { patch });
  } catch (failure) {
    $('settings-status').textContent = t(failure);
    drawSettings();
    return;
  }
  $('settings-status').textContent = '';
  Object.assign(settings, patch);
  if ('target' in patch || 'engine' in patch) {
    settings = await invoke('get_settings'); // whether there is an AI voice or a correction depends on them
  }
  drawSettings();
  draw();
}

function openTab(next) {
  tab = next;
  if (tab === 'agents') findAgents();
  engine = settings.engine;
  voiceEngine = settings.voice_engine;
  drawSettings();
  translation.fill();
  speech.fill();
  lookForModels();
}

function options(select, codes, name) {
  select.replaceChildren(...codes.map((code) => new Option(name(code), code)));
  select.value = settings[select.dataset.set];
}

function drawSettings() {
  document.documentElement.lang = ui();
  for (const node of all('[data-t]')) node.textContent = t(node.dataset.t);
  for (const node of all('[data-sound]')) drawSound(node, node.dataset.state);
  for (const node of all('[data-switch]')) {
    node.setAttribute('aria-checked', { listening: !settings.paused, sound: settings.sound, correct: settings.correct && settings.can_correct }[node.dataset.switch]);
  }
  document.querySelector('[data-switch="correct"]').disabled = !settings.can_correct;
  $('correct-note').textContent = t(settings.can_correct ? 'correctNote' : 'correctLocal');
  for (const node of all('[data-tab]')) node.setAttribute('aria-pressed', node.dataset.tab === tab);
  for (const node of all('[data-page]')) node.hidden = node.dataset.page !== tab;
  for (const node of all('[data-engine]')) node.setAttribute('aria-pressed', node.dataset.engine === engine);
  for (const node of all('[data-engine-page]')) node.hidden = node.dataset.enginePage !== engine;
  for (const node of all('button[data-set]')) node.setAttribute('aria-pressed', settings[node.dataset.set] === node.dataset.value);
  for (const node of all('select[data-set]')) {
    if (node.dataset.set === 'ui') options(node, ['auto', ...UI_LANGUAGES], (code) => (code === 'auto' ? t('auto') : languageName(code, code)));
    else options(node, Object.keys(voice.LANGUAGES), (code) => languageName(code, ui()));
  }
  for (const node of all('[data-voice-engine]')) node.setAttribute('aria-pressed', node.dataset.voiceEngine === voiceEngine);
  for (const node of all('[data-voice-page]')) node.hidden = (node.dataset.voicePage === 'api') !== (voiceEngine === 'api');
  for (const node of all('[data-label]')) node.setAttribute('aria-label', t(node.dataset.label));
  drawVoices();
  drawOffers();
  $('model-name').textContent = settings.model_path.split(/[/\\]/).at(-1);
  $('model-name').hidden = Boolean(settings.offers.translation);
  drawCopy();
  drawSaved();
  drawAgents();
  if (view === 'settings') settle();
}

/** "af_heart", "Rupert_en-British_M_1" and "ja-JP-NanamiNeural" read as "Heart (female)", "Rupert (British, male)" and "Nanami". */
function voiceName(id, foreign) {
  const [, kokoroSex, kokoroName] = id.match(/^[a-z]([fm])_(\w+)$/) ?? [];
  const [, zonosName, zonosSex] = id.match(/^([^_]+)_[a-z]{2}(?:-[^_]+)?_([FM])_\d+$/) ?? [];
  const [, cloudName] = id.match(/^[a-z]{2,3}-[A-Z]{2}-([^:]+?)(?:Neural)?(?::|$)/) ?? [];
  const sex = (kokoroSex ?? zonosSex)?.toLowerCase();
  const name = kokoroName ?? zonosName ?? cloudName ?? id.split(/[:/]/).at(-1);
  const from = foreign && id.match(/_([a-z]{2})(?:-[^_]+)?_[FM]_/)?.[1];
  const notes = [from && languageName(from, ui()), /^b[fm]_|-British|^en-GB-/i.test(id) && t('british'), sex && t(sex === 'f' ? 'female' : 'male')].filter(Boolean);
  return name[0].toUpperCase() + name.slice(1) + (notes.length ? ` (${notes.join(', ')})` : '');
}

async function drawVoices() {
  const lang = settings.target, local = voiceEngine === 'local', select = $('own-voice');
  const list = (choices, chosen) => {
    select.replaceChildren(...choices.map(([id, name]) => new Option(name, id)));
    select.value = choices.some(([id]) => id === chosen) ? chosen : choices[0]?.[0];
    select.disabled = !choices.length;
  };
  if (!local) {
    const voices = voice.systemVoices(lang);
    $('voice-note').textContent = t(voices.length ? 'systemVoiceNote' : 'noVoice');
    return list(voices.length ? [['', t('autoVoice')], ...voices.map((each) => [each.voiceURI, each.name])] : [], settings.system_voice);
  }
  const native = settings.native_voice;
  $('voice-note').textContent = t(native ? 'localVoiceNote' : native === false ? 'borrowedVoiceNote' : 'localVoiceMissing');
  list([]);
  if (native === null || view !== 'settings' || tab !== 'voice') return; // asking for the list loads the model
  $('voice-status').textContent = t('loadingModel');
  $('voice-status').classList.add('waiting');
  try {
    const voices = await voice.voicesOnThisComputer(lang);
    if (voiceEngine === 'local' && settings.target === lang) {
      const choices = voices.map((id) => [id, voiceName(id, !native)]);
      list(native ? choices : [['', t('systemVoice')], ...choices], settings.local_voice);
    }
    if ($('voice-status').classList.contains('waiting')) $('voice-status').textContent = '';
  } catch (failure) {
    $('voice-status').textContent = reason(failure);
  }
  $('voice-status').classList.remove('waiting');
}

$('own-voice').onchange = async () => {
  await change({ [voiceEngine === 'local' ? 'local_voice' : 'system_voice']: $('own-voice').value });
  hush();
  $('try-voice').click();
};
$('try-voice').onclick = () => readFrom($('try-voice'), voice.SAMPLES[settings.target], settings.target);
for (const node of all('[data-voice-engine]')) {
  node.onclick = () => {
    voiceEngine = node.dataset.voiceEngine;
    $('voice-status').textContent = '';
    // As with translations, an online service is switched on by its test.
    const ready = { system: true, local: !settings.offers.voice }[voiceEngine]; // a download switches to it when it is done
    if (ready && settings.voice_engine !== voiceEngine) change({ voice_engine: voiceEngine });
    else drawSettings();
  };
}

for (const node of all('[data-go]')) node.onclick = () => go(node.dataset.go);
for (const node of all('[data-tab]')) node.onclick = () => openTab(node.dataset.tab);
for (const node of all('button[data-set]')) node.onclick = () => change({ [node.dataset.set]: node.dataset.value });
for (const node of all('select[data-set]')) {
  node.onchange = () => {
    const name = node.dataset.set, patch = { [name]: node.value };
    const other = { native: 'target', target: 'native' }[name];
    if (other && settings[other] === node.value) patch[other] = settings[name]; // never learn your own language
    change(patch);
  };
}
for (const node of all('[data-engine]')) {
  node.onclick = () => {
    engine = node.dataset.engine;
    // Your own API is switched on by the test and a model by its download, not by looking at their pages.
    if (engine === 'local' && settings.engine !== 'local' && !settings.offers.translation) change({ engine });
    else drawSettings();
  };
}
all('[data-switch]').forEach((node) => {
  node.onclick = () => {
    const name = { listening: 'paused' }[node.dataset.switch] ?? node.dataset.switch;
    return change({ [name]: !settings[name] });
  };
});

$('last').onclick = () => go('read');

// ---- Agents ----

const GROUPS = { agentsConnected: ['heard', 'waiting'], agentsTrust: ['trust'], agentsAvailable: ['available'], agentsUnsupported: ['unsupported'] };
const fill = (key, values) => t(key).replace(/{(\w+)}/g, (_, name) => values[name]);

async function findAgents() {
  agents = await invoke('get_agents');
  drawAgents();
  settle();
}

async function connect({ id }) {
  notes[id] = 'connecting';
  drawAgents();
  notes[id] = await invoke('connect_agent', { id }).then(() => 'connectedNow', (failure) => failure);
  await findAgents();
}

function element(tag, className, ...content) {
  const node = document.createElement(tag);
  node.className = className;
  node.append(...content);
  return node;
}

function drawAgents() {
  const connected = agents.filter(({ state }) => GROUPS.agentsConnected.includes(state)).map(({ name }) => name);
  // Chinese lists have no space around the "and", which looks wrong between Latin names.
  const names = new Intl.ListFormat(ui(), { type: 'conjunction' }).format(connected).replace('和', ' 和 ');
  const listening = connected.length > 3 ? 'listeningToMany' : names ? 'listeningTo' : 'noneConnected';
  $('status').textContent = settings.paused ? t('pausedNow') : fill(listening, { names, count: connected.length });
  $('agent-count').textContent = agents.length ? fill('agentCount', { connected: connected.length, all: agents.length }) : '';

  const focused = document.activeElement?.dataset.agent;
  $('agents').replaceChildren(...Object.entries(GROUPS).flatMap(([title, states]) => {
    const group = agents.filter(({ state }) => states.includes(state));
    return group.length ? [element('h2', '', t(title)), ...group.flatMap(drawAgent)] : [];
  }));
  if (!agents.length) $('agents').append(element('p', 'lead', t('noAgents')), element('p', 'soft note', t('noAgentsHelp')));
  if (focused) $('agents').querySelector(`[data-agent="${focused}"]`)?.focus();
}

function drawAgent(agent) {
  const { id, name, state } = agent, open = guided === id;
  const button = (key, main, onclick) => {
    const node = element('button', main ? 'pill main' : 'pill', t(key));
    node.dataset.icon = { connect: 'connect', connecting: 'connect', howTo: 'steps', fold: 'close', askForAgent: 'open' }[key];
    node.dataset.agent = id;
    node.setAttribute('aria-label', `${t(key)}: ${name}`);
    node.onclick = onclick;
    return node;
  };
  // What came of connecting matters until the agent has shown by itself that it works.
  const note = state === 'trust' ? 'trustFirst' : ['heard', 'unsupported'].includes(state) || notes[id] === 'connecting' ? null : notes[id];
  const about = element('div', '', name);
  if (note) about.append(element('small', 'soft', fill(note, { name })));
  const row = element('div', 'agent', about);
  if (state === 'trust') {
    const steps = button(open ? 'fold' : 'howTo', false, () => { guided = open ? null : id; drawAgents(); settle(); });
    steps.setAttribute('aria-expanded', open);
    row.append(steps);
    if (open) return [row, element('ol', '', ...['trustOpen', 'trustAllow', 'trustAsk'].map((key) => element('li', '', t(key))))];
  } else if (state === 'available') {
    const busy = notes[id] === 'connecting';
    const join = button(busy ? 'connecting' : 'connect', true, () => busy || connect(agent));
    join.setAttribute('aria-disabled', busy);
    row.append(join);
  } else if (state === 'unsupported') {
    row.append(button('askForAgent', false, () => invoke('open_agent_page', { id })));
  } else {
    row.append(element('span', 'soft', t(state)));
  }
  return [row];
}

$('open-agents').onclick = () => { go('settings'); openTab('agents'); };
$('look-again').onclick = findAgents;
$('which-agents').onclick = () => invoke('open_agent_page', { id: null });
$('last').disabled = true;
$('quit').onclick = () => invoke('quit');
for (const node of all('[type=password]')) node.onfocus = node.onblur = draw;

/** A form for an online service: pick a provider and the address, models and voices fill themselves in. */
function serviceForm(id, providers, saved, submit) {
  const form = $(id), field = form.elements, status = form.querySelector('.status');
  const OTHER = '\n'; // never a real name
  const provider = () => providers.find((each) => each.id === field.provider.value);
  const model = () => provider()?.models.find((each) => each.id === field.model.value);
  const value = (name) => (field[name].value === OTHER ? field[`${name}Text`].value.trim() : field[name].value);

  function show(key) {
    status.textContent = key ? t(key) : '';
    settle();
  }
  function choose(name, ids, chosen, label = (each) => each) {
    field[name].replaceChildren(...ids.map((each) => new Option(label(each), each)), new Option(t('other'), OTHER));
    field[name].value = chosen && !ids.includes(chosen) ? OTHER : (chosen || ids[0]) ?? OTHER;
    field[name].hidden = !ids.length;
    field[`${name}Text`].value = field[name].value === OTHER ? chosen ?? '' : '';
    typed(name);
  }
  function typed(name) {
    field[`${name}Text`].hidden = field[name].value !== OTHER;
    settle();
  }
  const chooseVoice = (chosen) => field.voice && choose('voice', voicesFor(settings.target, model()?.voices ?? []), chosen, (id) => voiceName(id));
  async function keyHint() {
    const url = field.url.value;
    const kept = await invoke('has_key', { url });
    if (url !== field.url.value) return;
    const here = /^http:\/\/(localhost|127\.0\.0\.1|\[::1\])[:/]/.test(url);
    field.key.placeholder = kept ? t('keyKept') : here ? t('keyOptional') : '';
  }
  function useProvider(chosenModel, chosenVoice) {
    choose('model', provider()?.models.map((each) => each.id) ?? [], chosenModel);
    chooseVoice(chosenVoice);
    keyHint();
  }

  field.provider.onchange = () => {
    field.url.value = provider()?.url ?? '';
    field.key.value = '';
    show();
    useProvider();
  };
  field.model.onchange = () => { typed('model'); chooseVoice(); };
  if (field.voice) field.voice.onchange = () => typed('voice');
  field.url.onchange = keyHint;
  form.onsubmit = async (event) => {
    event.preventDefault();
    const button = form.querySelector('.main');
    button.disabled = true;
    show('trying');
    try {
      await submit({ url: field.url.value, key: field.key.value, model: value('model'), voice: field.voice && value('voice'), extra: model()?.quick ?? {} });
      settings = await invoke('get_settings');
      field.key.value = '';
      drawSettings();
      keyHint();
      show('apiWorks');
    } catch (failure) {
      show(typeof failure === 'string' ? failure : 'no_sound');
    }
    button.disabled = false;
  };
  return {
    fill() {
      const now = saved();
      field.provider.replaceChildren(...providers.map((each) => new Option(each.name, each.id)), new Option(t('custom'), 'custom'));
      field.provider.value = now.url ? serviceAt(providers, now.url)?.id ?? 'custom' : providers[0].id;
      field.url.value = now.url || providers[0].url;
      field.key.value = '';
      show();
      useProvider(now.model, now.voice);
    },
  };
}

const translation = serviceForm('api', PROVIDERS,
  () => ({ url: settings.api_url, model: settings.api_model }),
  ({ url, key, model, extra }) => invoke('use_api', { url, key, model, extra }));
const speech = serviceForm('speech', SPEECH,
  () => ({ url: settings.speech_url, model: settings.speech_model, voice: onlineVoice(settings.target, settings) }),
  async (service) => {
    const file = await invoke('use_speech_api', { ...service, text: voice.SAMPLES[settings.target] });
    await voice.playFile(file);
  });

/** Azure has one address per region, so its form asks for the region and works out the address. */
function useRegion(region) {
  const field = $('speech').elements, azure = field.provider.value === 'azure';
  $('speech-region').hidden = !azure;
  field.url.readOnly = azure;
  if (!azure) return;
  field.url.value = azureUrl(region);
  field.region.value = azureRegion(field.url.value) ?? '';
  field.url.onchange(); // each region has its own key
}
$('speech').elements.provider.addEventListener('change', () => useRegion(settings.speech_region));
$('speech').elements.region.onchange = (event) => useRegion(event.target.value);
const fillSpeech = speech.fill;
speech.fill = () => {
  fillSpeech();
  useRegion(azureRegion(settings.speech_url) ?? settings.speech_region);
};

// ---- Downloading the recommended models ----

const downloads = {}; // by name: { done, running, failure }

for (const node of all('[data-offer]')) {
  node.className = 'offer';
  node.innerHTML = `<div class="server"><p class="note soft"></p><code></code><button class="pill" data-icon="copy"></button></div>
    <div class="model"><div><b></b><small class="soft"></small></div><button></button><i><i></i></i><p class="note status" role="status"></p></div>`;
  const copy = node.querySelector('.server button');
  copy.onclick = () => {
    getSelection().selectAllChildren(node.querySelector('code'));
    copy.textContent = t(document.execCommand('copy') ? 'copied' : 'copy');
  };
  node.querySelector('.model button').onclick = () => {
    const { name } = settings.offers[node.dataset.offer];
    if (downloads[name]?.running) invoke('stop_download', { name });
    else download(node.dataset.offer, name);
  };
}

const gigabytes = (bytes) => (bytes < 1e9 ? `${Math.round(bytes / 1e6)} MB` : `${(bytes / 1e9).toFixed(1)} GB`);

function drawOffers() {
  for (const node of all('[data-offer]')) {
    const offer = settings.offers[node.dataset.offer], command = settings.missing_server, [server, model] = node.children;
    node.hidden = !(offer || command) || (node.dataset.offer === 'voice' && (voiceEngine !== 'local' || settings.target === 'zh-Hant'));
    server.hidden = !command;
    server.querySelector('p').textContent = t('needsServer');
    server.querySelector('code').textContent = command;
    server.querySelector('button').textContent = t('copy');
    model.hidden = !offer;
    if (!offer) continue;
    const { done = 0, running, failure } = downloads[offer.name] ?? {}, [about, button, bar, status] = model.children;
    const ending = running && done === offer.size;
    const part = ending ? t('almostDone') : done ? `${gigabytes(done)} / ${gigabytes(offer.size)}` : gigabytes(offer.size);
    about.children[0].textContent = offer.name;
    about.children[1].textContent = `${t('recommended')} · ${part}`;
    button.hidden = ending; // too late to stop it
    button.className = running ? 'pill' : 'pill main';
    button.dataset.icon = running ? 'stop' : 'download';
    button.textContent = t(running ? 'stop' : 'download');
    bar.hidden = !done && !running;
    bar.className = running && !done ? 'bar waiting' : 'bar';
    bar.firstChild.style.transform = `scaleX(${done / offer.size})`;
    status.className = failure ? 'note status' : 'note status soft';
    status.textContent = failure ? t(failure) : done || running ? '' : t('downloadNote');
  }
}

async function download(kind, name) {
  downloads[name] = { ...downloads[name], running: true, failure: null };
  drawOffers();
  try {
    await invoke('download_model', { name });
    delete downloads[name];
    settings = await invoke('get_settings');
    if (kind === 'voice') voiceEngine = settings.voice_engine;
    else engine = settings.engine;
  } catch (failure) {
    Object.assign(downloads[name], { running: false, failure: failure === 'stopped' ? null : failure });
  }
  drawSettings();
}

/** Models and llama.cpp may have been put there by hand in the meantime. */
async function lookForModels() {
  const { offers, missing_server, native_voice } = await invoke('get_settings'), found = { offers, missing_server, native_voice };
  if (Object.entries(found).every(([name, value]) => JSON.stringify(settings[name]) === JSON.stringify(value))) return;
  Object.assign(settings, found);
  drawSettings();
}

async function pickModel() {
  if (!(await invoke('pick_model'))) return;
  settings = await invoke('get_settings');
  engine = 'local';
  drawSettings();
  if (view === 'problem') go('idle');
}
document.querySelector('[data-pick]').onclick = pickModel;

function showProblem(failure) {
  const local = ['model_missing', 'server_missing', 'model_failed'].includes(failure);
  $('problem-title').textContent = t(local ? failure : failure === 'api_incomplete' ? 'model' : 'apiProblem');
  $('problem-help').textContent = t(local ? `${failure}_help` : failure);
  const [label, icon, run] = {
    model_failed: ['pickModel', 'file', pickModel],
  }[failure] ?? ['openSettings', 'settings', () => { go('settings'); openTab('model'); }];
  $('fix').textContent = t(label);
  $('fix').dataset.icon = icon;
  $('fix').onclick = run;
  go('problem');
}

// ---- What the app tells us ----

const unlessBusy = (run) => (event) => view !== 'settings' && run(event.payload);

await Promise.all([
  listen('thinking', unlessBusy((asleep) => { queue = []; waking = asleep; go('think'); })), // a question ends a review
  listen('nothing', unlessBusy(() => view === 'think' && go('idle'))),
  listen('fine', unlessBusy(() => view === 'think' && go('nod'))), // nothing to correct
  listen('problem', unlessBusy(showProblem)),
  listen('menu', () => (view === 'menu' ? back() : go('menu'))),
  listen('agents', findAgents),
  listen('download', ({ payload: { name, done } }) => {
    if (downloads[name]?.running) downloads[name].done = done;
    drawOffers();
  }),
  listen('near', (event) => { near = event.payload; draw(); settle(); rest(); }),
  listen('card', (event) => {
    if (view === 'read') hush();
    showCard(event.payload);
    if (settings.sound) voice.prepare(card.lines[0], card.lang, settings);
    if (view === 'settings') return;
    go('read');
    if (settings.sound) setTimeout(() => view === 'read' && read(0, true), 380);
  }),
]);
addEventListener('keydown', (event) => event.key === 'Escape' && back());
addEventListener('resize', settle);
speechSynthesis.onvoiceschanged = drawSettings;
const sizes = new ResizeObserver(settle);
for (const section of all('section')) sizes.observe(section);
drawSettings();
go('idle');
findAgents();
if (!settings.native) { // first launch
  const native = systemLanguage(Object.keys(voice.LANGUAGES));
  change(native === settings.target ? { native, target: 'zh' } : { native });
  if (settings.engine === 'api') { // nothing can translate until a service is chosen
    go('settings');
    openTab('model');
  }
}
invoke('ready');
