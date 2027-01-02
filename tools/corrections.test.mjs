import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { say } from '../ui/strings.js';

// Run the card and switch handlers without a webview or a running app.
class Element {
  dataset = {};
  style = { setProperty() {} };
  classes = new Set();
  classList = { toggle: (name, on) => on ? this.classes.add(name) : this.classes.delete(name) };
  parts = [];
  constructor(tag) { this.tag = tag; }
  get children() { return this.parts.filter((child) => child instanceof Element); }
  get textContent() { return this.parts.map((part) => part.textContent ?? part).join(''); }
  set textContent(text) { this.parts = [text]; }
  append(...parts) { this.parts.push(...parts); }
  replaceChildren(...parts) { this.parts = parts; }
  setAttribute(name, value) { this[name] = String(value); }
  querySelector(tag) { return this.children.find((child) => child.tag === tag); }
}

const nodes = {}, events = {}, get = (id) => nodes[id] ??= new Element();
get('correct').dataset.switch = 'correct';
get('eyes').append(new Element('svg'));
Object.assign(get('replay'), { dataset: { sound: 'replay' }, matches: () => false, lastChild: {} });
for (const id of ['api', 'speech']) get(id).elements = { provider: { addEventListener() {} }, model: {}, url: {}, region: {} };
const settings = { native: 'fr', target: 'en', ui: 'en', correct: true, can_correct: true, model_path: '', offers: {} };
let save;
async function invoke(name, args) {
  if (name === 'get_settings') return { ...settings };
  if (name === 'get_favorites' || name === 'get_agents') return [];
  if (name === 'change_settings') return save(args.patch);
}
Object.assign(globalThis, {
  document: {
    body: get('body'), documentElement: {}, createElement: (tag) => new Element(tag), getElementById: get,
    querySelector: (selector) => selector === '[data-switch="correct"]' ? get('correct') : get(selector),
    querySelectorAll: (selector) => selector === '[data-switch]' ? [get('correct')] : [],
  },
  window: { __TAURI__: { core: { invoke }, event: { listen: (name, handler) => { events[name] = handler; } } } },
  speechSynthesis: { getVoices: () => [], cancel() {} }, AudioContext: class {}, ResizeObserver: class {},
  innerWidth: 540, innerHeight: 600, addEventListener() {}, setInterval() {}, setTimeout() {},
});
await import('../ui/main.js');
const css = readFileSync(new URL('../ui/style.css', import.meta.url), 'utf8');

test('the correction switch shows only a saved choice and reports a failed opt-out', async () => {
  const toggle = get('correct'), pending = Promise.withResolvers();
  save = () => pending.promise;
  const changing = toggle.onclick();
  assert.equal(toggle['aria-checked'], 'true');
  pending.reject('not_saved');
  await changing;
  assert.equal(toggle['aria-checked'], 'true');
  assert.equal(get('settings-status').textContent, say('not_saved', 'en'));
  save = (patch) => Object.assign(settings, patch);
  await toggle.onclick();
  assert.equal(settings.correct, false);
  assert.equal(toggle['aria-checked'], 'false');
  assert.equal(get('settings-status').textContent, '');
});

test('long corrections scroll and an insertion alone reveals the whole original', () => {
  const source = 'The build has been slow since the last update. '.repeat(4) + 'Why this API so slow?';
  events.card({ payload: { source, lang: 'en', lines: [source.replace('Why', 'Why is')], corrected: true } });
  assert.ok(get('source').classes.has('corrected'));
  assert.ok(get('source').textContent.endsWith(source));
  assert.match(css, /#source:not\(\.corrected\)\s*\{[^}]*-webkit-line-clamp: 2/);
  assert.match(css, /#read\s*\{[^}]*overflow-y: auto/);
  events.card({ payload: { source: 'Pourquoi cette API est si lente ?', lang: 'en', lines: ['Why is this API so slow?'] } });
  assert.ok(!get('source').classes.has('corrected'));
});

test('a correction marks only the added character inside a word, even when picking it', () => {
  events.card({ payload: { source: 'ボタンを押すても反応しない', lang: 'ja', lines: ['ボタンを押しても反応しない'], corrected: true } });
  for (const tag of ['b', 'button']) {
    if (tag === 'button') get('pick').onclick({ detail: 1 });
    const word = get('lines').children[0].children.find((span) => span.dataset.at === 4).querySelector(tag);
    assert.equal(word.textContent, '押して');
    assert.deepEqual(word.children.filter((part) => part.className === 'fixed').map((part) => part.textContent), ['し']);
  }
});

test('the copy button takes every translated sentence and nothing else', () => {
  let taken;
  document.createElement = (tag) => Object.assign(new Element(tag), { select() { taken = this.value; }, remove() {} });
  events.card({ payload: { source: 'Le bouton ne marche pas.', lang: 'en', lines: ['The button does nothing.', 'Find out why.'] } });
  for (const [worked, icon, label] of [[false, 'copy', 'copy'], [true, 'done', 'copied']]) {
    document.execCommand = () => worked;
    get('copy').onclick();
    assert.equal(taken, 'The button does nothing.\nFind out why.');
    assert.equal(get('copy').dataset.icon, icon);
    assert.equal(get('copy').title, say(label, 'en'));
  }
  events.card({ payload: { source: 'Encore', lang: 'en', lines: ['Again.'] } });
  assert.equal(get('copy').dataset.icon, 'copy'); // a new sentence has not been copied yet
});
