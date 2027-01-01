// Reads sentences aloud with the system's voices, an on-device model or an online service.
import { onlineVoice } from './online-voices.js';
import { boost, stretch } from './sound.js';

const { invoke } = window.__TAURI__.core;

export const LANGUAGES = {
  zh: 'zh-CN', 'zh-Hant': 'zh-TW', en: 'en-US', ja: 'ja-JP', ko: 'ko-KR', fr: 'fr-FR', de: 'de-DE', es: 'es-ES',
  pt: 'pt-BR', it: 'it-IT', ru: 'ru-RU', ar: 'ar-SA', vi: 'vi-VN', th: 'th-TH',
};
export const SAMPLES = {
  zh: '这个接口为什么这么慢？', 'zh-Hant': '這個介面為什麼這麼慢？', en: 'Why is this API so slow?', ja: 'このAPI、なんでこんなに遅いんだろう？',
  ko: '이 API 왜 이렇게 느리지?', fr: 'Pourquoi cette API est-elle si lente ?', de: 'Warum ist diese API so langsam?',
  es: '¿Por qué va tan lenta esta API?', pt: 'Por que esta API está tão lenta?', it: 'Perché questa API è così lenta?',
  ru: 'Почему этот API такой медленный?', ar: 'لماذا هذه الواجهة بطيئة هكذا؟', vi: 'Sao API này chậm thế?', th: 'ทำไม API นี้ช้าจัง',
};

speechSynthesis.getVoices(); // the list loads late, so ask now in case it has to step in
// Not an <audio> element: macOS pauses those halfway when another app touches the sound.
const output = new AudioContext();
let playing, sleeping;
const made = new Map(); // sounds already made, so a replay is instant and costs nothing
let current = 0; // changes whenever something starts or stops, so late events are ignored
let localVoices = {}; // by language, once asked
const SLOW = 0.75;
const isZonos = (voice) => /_[FM]_\d+$/.test(voice);

/** Natural voices first. Apple's joke and robot voices are left out. */
export function systemVoices(lang) {
  const tag = (voice) => voice.lang.replace('_', '-');
  const rank = (voice) => (/premium|高级|優質|优质/i.test(voice.name + voice.voiceURI) ? 0 : /enhanced|natural|增强|增強/i.test(voice.name + voice.voiceURI) ? 1 : 2) + (tag(voice) === LANGUAGES[lang] ? 0 : 3);
  return speechSynthesis.getVoices()
    .filter((voice) => tag(voice).startsWith(LANGUAGES[lang].slice(0, 2)) && !/com\.apple\.(speech\.synthesis\.voice|eloquence)\./.test(voice.voiceURI))
    .sort((a, b) => rank(a) - rank(b));
}

export async function voicesOnThisComputer(lang) {
  if (!localVoices[lang]) {
    const all = await invoke('local_voices');
    // Kokoro marks English with a and b ("af_heart"), ZONOS writes the language ("Leonor_pt_F_1").
    const zonos = new RegExp(`_${lang}(-[a-z]+)?_[FM]_`, 'i');
    const native = all.filter((name) => (lang === 'en' && /^[ab][fm]_/.test(name)) || zonos.test(name));
    // Without a native voice the others can do it too, except the witch and her friends.
    localVoices[lang] = native.length ? native : all.filter((name) => !/witch|anime|asrm|announcer|energetic/.test(name));
  }
  return localVoices[lang];
}

async function make(text, lang, settings) {
  let voice = onlineVoice(lang, settings);
  if (settings.voice_engine === 'local') {
    const voices = await voicesOnThisComputer(lang);
    voice = voices.includes(settings.local_voice) ? settings.local_voice : voices[0] ?? '';
  }
  const name = [settings.voice_engine, settings.speech_url, settings.speech_model, settings.speed, voice, text].join('\n');
  if (!made.has(name)) {
    if (made.size > 40) made.clear();
    // ZONOS hardly listens when it is asked to speak slowly, so that is done here.
    const times = settings.voice_engine === 'local' && settings.speed === 'slow' && isZonos(voice) ? 1 / SLOW : 1;
    made.set(name, invoke('read_aloud', { text, voice }).then((file) => measure(file, times)));
    made.get(name).catch(() => made.delete(name));
  }
  return made.get(name);
}

/** Finds where the talking starts and ends, to light up words in time with it. */
async function measure(file, times = 1) {
  let buffer = await output.decodeAudioData(file);
  if (times > 1) {
    const longer = stretch(buffer.getChannelData(0), buffer.sampleRate, times);
    buffer = output.createBuffer(1, longer.length, buffer.sampleRate);
    buffer.copyToChannel(longer, 0);
  }
  const wave = buffer.getChannelData(0), loud = (sample) => Math.abs(sample) > 0.02;
  const from = Math.max(wave.findIndex(loud), 0), last = wave.findLastIndex(loud), to = last < 0 ? wave.length : last;
  return { buffer, from: from / buffer.sampleRate, to: to / buffer.sampleRate, volume: boost(wave.subarray(from, to)) };
}

// The model on this computer is loaded for the language being learned. An older sentence may be in another one.
const usesFile = (settings, lang) => settings.voice_engine === 'api' || (settings.voice_engine === 'local' && lang === settings.target && (settings.native_voice || (settings.native_voice === false && isZonos(settings.local_voice))));

/** Gets a sentence ready while the one before it is being read. */
export function prepare(text, lang, settings) {
  if (usesFile(settings, lang)) make(text, lang, settings).catch(() => {});
}

function halt() {
  current++;
  clearTimeout(sleeping); // or the next sound is cut off when it is ready just as the output goes to sleep
  speechSynthesis.cancel();
  playing?.stop();
  playing = undefined;
}

export function stop() {
  halt();
  // Lets headphones sleep. Not between two sentences, waking them up takes most of a second.
  sleeping = setTimeout(() => output.suspend(), 1000);
}

/** `follow` gets the position in the text, `done` gets the failure if another voice had to step in. */
export async function say(text, lang, settings, follow, done) {
  halt();
  const mine = current;
  let failure;
  if (usesFile(settings, lang)) {
    try {
      const sound = await make(text, lang, settings);
      if (mine !== current) return;
      return await play(sound, text.length, follow, done);
    } catch (error) {
      if (mine !== current) return;
      failure = typeof error === 'string' ? error : 'no_sound';
    }
  }
  speakWithSystem(text, lang, settings, mine, follow, (missing) => done(missing ?? failure));
}

async function play(sound, length, follow = () => {}, done = () => {}) {
  const mine = current;
  await output.resume();
  if (mine !== current) return;
  const source = playing = output.createBufferSource();
  source.buffer = sound.buffer;
  const volume = output.createGain();
  volume.gain.value = sound.volume;
  source.connect(volume).connect(output.destination);
  source.onended = () => mine === current && done();
  const start = output.currentTime + (output.outputLatency || 0);
  source.start();
  const step = () => {
    if (mine !== current || source !== playing) return;
    const at = output.currentTime - start;
    follow(Math.max(0, (at - sound.from) / (sound.to - sound.from)) * length);
    if (at < sound.to) setTimeout(step, 40); // often enough for words, and nothing is drawn in between
  };
  step();
}

/** Plays a sound the app just handed over. */
export async function playFile(file) {
  halt();
  await play(await measure(file), 0, undefined, stop);
}

function speakWithSystem(text, lang, settings, mine, follow, done) {
  const voices = systemVoices(lang);
  const voice = voices.find((each) => each.voiceURI === settings.system_voice) ?? voices[0];
  if (!voice) return done('noVoice');
  const speech = new SpeechSynthesisUtterance(text);
  speech.voice = voice;
  speech.lang = voice.lang;
  speech.rate = settings.speed === 'slow' ? SLOW : 1;
  const now = (run) => (event) => mine === current && run(event);
  let followed = false;
  speech.onboundary = now((event) => {
    followed = true;
    follow(event.charIndex);
  });
  // Some voices do not report words. Then the whole sentence lights up.
  speech.onstart = now(() => setTimeout(now(() => followed || follow(Infinity)), 500));
  speech.onend = speech.onerror = now(() => done());
  speechSynthesis.speak(speech);
}
