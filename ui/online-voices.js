// Picks the voice an online speech service should use for a language.
import { SPEECH } from './providers.js';

const AZURE = /^https:\/\/([a-z0-9]+)\.tts\.speech\.microsoft\.com(?:\/|$)/i;
export const azureRegion = (url) => url.match(AZURE)?.[1].toLowerCase();
/** The region ends up in the address the key is sent to, so only letters and digits pass. "East US" works too. */
export const azureUrl = (region) => `https://${region.toLowerCase().replace(/[^a-z0-9]/g, '')}.tts.speech.microsoft.com`;

/** The built-in service at this address. Azure has one address per region. */
export const serviceAt = (services, url) => services.find((each) => each.url === url || (each.id === 'azure' && azureRegion(url)));

// Azure and Google name a voice after its language ("ja-JP-NanamiNeural"), and it reads no other. Voices without one read them all.
const CHINESE = { zh: '(zh|cmn)-CN', 'zh-Hant': '(zh|cmn)-TW' };
const reads = (voice, lang) => !/^[a-z]{2,3}-[A-Z]{2}-/.test(voice) || /Multilingual/.test(voice) || new RegExp(`^${CHINESE[lang] ?? `${lang}-[A-Z]{2}`}-`).test(voice);

/** The voices that read this language, or the whole list when none does. */
export function voicesFor(lang, voices) {
  const able = voices.filter((voice) => reads(voice, lang));
  return able.length ? able : voices;
}

/** The chosen voice, or the service's first one for this language when the chosen one cannot read it. */
export function onlineVoice(lang, { speech_url, speech_model, speech_voice }) {
  if (reads(speech_voice, lang)) return speech_voice;
  const voices = serviceAt(SPEECH, speech_url)?.models.find((model) => model.id === speech_model)?.voices ?? [];
  return voices.find((voice) => reads(voice, lang)) ?? speech_voice;
}
