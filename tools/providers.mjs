// Writes ui/providers.js from https://models.dev (MIT), the open list OpenCode uses.
// Run `node tools/providers.mjs` before a release to pick up new models.
import { writeFileSync } from 'node:fs';

// Ours: which providers to show, in this order, and what models.dev leaves out.
// `off` is how that service switches reasoning off, for the models that allow it.
const THINKING_OFF = { thinking: { type: 'disabled' } };
const PROVIDERS = {
  deepseek: { off: THINKING_OFF },
  opencode: {},
  'opencode-go': {},
  zhipuai: { name: '智谱 GLM', off: THINKING_OFF },
  'moonshotai-cn': { name: 'Kimi 月之暗面', off: THINKING_OFF },
  'alibaba-cn': { name: '阿里云百炼', off: { enable_thinking: false } },
  volcengine: { name: '火山方舟（豆包）', off: THINKING_OFF },
  'siliconflow-cn': { name: '硅基流动', off: { enable_thinking: false } },
  'minimax-cn': { name: 'MiniMax 中国', url: 'https://api.minimax.cn/v1' },
  stepfun: { name: '阶跃星辰' },
  'tencent-tokenhub': { name: '腾讯混元 TokenHub' },
  xiaomi: { name: '小米 MiMo', off: THINKING_OFF },
  longcat: { name: '美团 LongCat' },
  modelscope: { name: '魔搭 ModelScope', off: { enable_thinking: false } },
  openai: { url: 'https://api.openai.com/v1' },
  anthropic: { url: 'https://api.anthropic.com/v1' },
  google: { name: 'Google Gemini', url: 'https://generativelanguage.googleapis.com/v1beta/openai' },
  xai: { name: 'xAI Grok', url: 'https://api.x.ai/v1' },
  mistral: { url: 'https://api.mistral.ai/v1' },
  openrouter: {},
  groq: { url: 'https://api.groq.com/openai/v1' },
  cerebras: { url: 'https://api.cerebras.ai/v1' },
  togetherai: { url: 'https://api.together.xyz/v1' },
  'fireworks-ai': {},
  deepinfra: { url: 'https://api.deepinfra.com/v1/openai' },
  nvidia: { name: 'NVIDIA' },
  huggingface: {},
  cohere: { url: 'https://api.cohere.ai/compatibility/v1' },
  zai: { name: 'Z.AI (GLM)', off: THINKING_OFF },
  moonshotai: { name: 'Kimi (Global)', off: THINKING_OFF },
  alibaba: { name: 'Alibaba Cloud (Global)', off: { enable_thinking: false } },
  siliconflow: { name: 'SiliconFlow (Global)', off: { enable_thinking: false } },
  minimax: { name: 'MiniMax (Global)', url: 'https://api.minimax.io/v1' },
  'ollama-cloud': {},
  lmstudio: { name: 'LM Studio' },
  ollama: { name: 'Ollama', url: 'http://127.0.0.1:11434/v1', unlisted: true },
};
const SMALL = /flash|(?<!ge)mini(?!max)|haiku|lite|turbo|nano|small|air|instant|luna|8b|\b20b/i;
const NOT_FOR_THIS = /vision|image|video|audio|tts|asr|live|embed|rerank|ocr|guard|safety|code|legal|healthcare|preview|exp|alpha|beta|search|research|robot|math|translate|:tee|-spot|sovereign/i;

const all = await (await fetch('https://models.dev/api.json')).json();
const out = Object.entries(PROVIDERS).map(([id, ours]) => {
  if (ours.unlisted) return { id, name: ours.name, url: ours.url, models: [] };
  const listed = all[id];
  if (!listed) throw new Error(`${id} is no longer on models.dev`);
  const url = (ours.url ?? listed.api)?.replace(/\/$/, '');
  if (!url || url.includes('$')) throw new Error(`${id} has no usable address`);
  const models = Object.values(listed.models)
    .filter((model) => !model.modalities || (model.modalities.output.join() === 'text' && model.modalities.input.includes('text')))
    .filter((model) => model.status !== 'deprecated' && !NOT_FOR_THIS.test(model.id))
    .sort((a, b) => (b.release_date ?? '').localeCompare(a.release_date ?? ''));
  // Translating a sentence needs no reasoning. Each model gets the least it accepts.
  const quick = ({ reasoning_options: options = [] }) => {
    if (ours.off && options.some((option) => option.type === 'toggle')) return ours.off;
    const least = options.find((option) => option.type === 'effort')?.values[0];
    return least && { reasoning_effort: least };
  };
  // Small models come first: one or two sentences need speed, not depth.
  const small = models.filter((model) => SMALL.test(model.id));
  const rest = models.filter((model) => !SMALL.test(model.id));
  return { id, name: ours.name ?? listed.name, url, models: [...small.slice(0, 8), ...rest.slice(0, 6)].map((model) => ({ id: model.id, quick: quick(model) })) };
});

// Speech services. Azure and Google Cloud come first: they are the usual cloud voices.
// The others follow OpenAI's /audio/speech and can send mp3.
// OpenAI itself is missing on purpose: its speech models stop on 6 January 2027.
const AZURE_VOICES = ['zh-CN-XiaoxiaoNeural', 'zh-CN-YunxiNeural', 'zh-TW-HsiaoChenNeural', 'zh-TW-YunJheNeural', 'en-US-JennyNeural', 'en-US-GuyNeural', 'en-GB-SoniaNeural', 'ja-JP-NanamiNeural', 'ja-JP-KeitaNeural', 'ko-KR-SunHiNeural', 'ko-KR-InJoonNeural', 'fr-FR-DeniseNeural', 'fr-FR-HenriNeural', 'de-DE-KatjaNeural', 'de-DE-ConradNeural', 'es-ES-ElviraNeural', 'es-ES-AlvaroNeural', 'pt-BR-FranciscaNeural', 'pt-BR-AntonioNeural', 'it-IT-ElsaNeural', 'it-IT-DiegoNeural', 'ru-RU-SvetlanaNeural', 'ru-RU-DmitryNeural', 'ar-SA-ZariyahNeural', 'ar-SA-HamedNeural', 'vi-VN-HoaiMyNeural', 'vi-VN-NamMinhNeural', 'th-TH-PremwadeeNeural', 'th-TH-NiwatNeural'];
const GOOGLE_VOICES = ['cmn-CN-Wavenet-A', 'cmn-CN-Wavenet-B', 'cmn-TW-Wavenet-A', 'cmn-TW-Wavenet-B', 'en-US-Neural2-F', 'en-US-Neural2-D', 'ja-JP-Neural2-B', 'ja-JP-Neural2-C', 'ko-KR-Neural2-A', 'ko-KR-Neural2-C', 'fr-FR-Neural2-F', 'fr-FR-Neural2-G', 'de-DE-Neural2-G', 'de-DE-Neural2-H', 'es-ES-Neural2-A', 'es-ES-Neural2-F', 'pt-BR-Neural2-A', 'pt-BR-Neural2-B', 'it-IT-Neural2-A', 'it-IT-Neural2-F', 'ru-RU-Wavenet-A', 'ru-RU-Wavenet-B', 'ar-XA-Wavenet-A', 'ar-XA-Wavenet-B', 'vi-VN-Neural2-A', 'vi-VN-Neural2-D', 'th-TH-Neural2-C'];
const COSY = 'FunAudioLLM/CosyVoice2-0.5B';
const SPEECH = [
  { id: 'azure', name: 'Microsoft Azure', url: 'https://eastus.tts.speech.microsoft.com', models: [{ id: 'neural', voices: AZURE_VOICES }] },
  { id: 'google-tts', name: 'Google Cloud TTS', url: 'https://texttospeech.googleapis.com', models: [{ id: 'default', voices: GOOGLE_VOICES }] },
  { id: 'siliconflow-cn', name: '硅基流动', url: 'https://api.siliconflow.cn/v1', models: [
    { id: COSY, voices: ['anna', 'bella', 'claire', 'diana', 'alex', 'benjamin', 'charles', 'david'].map((voice) => `${COSY}:${voice}`) },
  ] },
  { id: 'stepfun', name: '阶跃星辰', url: 'https://api.stepfun.com/v1', models: ['stepaudio-3-tts', 'stepaudio-2.5-tts', 'step-tts-2'].map((id) => ({
    id, voices: ['elegantgentle-female', 'livelybreezy-female', 'qingshunvsheng', 'tianrunnvsheng', 'qingjuannvsheng', 'nuanxinlizi', 'xiaoyue', 'kailangqingnian', 'linjiagege', 'zixinnansheng', 'wenroushunv', 'jingdiannvsheng'],
  })) },
];
const ON_OPENROUTER = ['elevenlabs/eleven-v4-turbo', 'elevenlabs/eleven-v4', 'elevenlabs/eleven-flash-v2.5', 'minimax/speech-2.8-turbo', 'inworld/inworld-tts-2-flash', 'qwen/qwen-audio-3.1-tts-flash', 'microsoft/mai-voice-2.1-flash', 'x-ai/grok-voice-tts-1.0', 'deepgram/aura-2', 'hexgrad/kokoro-82m'];
const speech = (await (await fetch('https://openrouter.ai/api/v1/audio/speech/models')).json()).data;
SPEECH.push({ id: 'openrouter', name: 'OpenRouter', url: 'https://openrouter.ai/api/v1', models: ON_OPENROUTER.flatMap((id) => {
  const accepts = speech.find((model) => model.id === id)?.endpoints[0]?.output_modalities[0]?.supported_parameters;
  const voices = accepts?.voice?.values;
  if (!voices?.length || !accepts.response_format?.values.includes('mp3')) return console.warn('left out', id), [];
  return { id, voices: voices.slice(0, 40) };
}) });

writeFileSync(
  new URL('../ui/providers.js', import.meta.url),
  `// Made by tools/providers.mjs from https://models.dev (MIT). Do not edit by hand.\nexport const PROVIDERS = [\n${out.map((p) => `  ${JSON.stringify(p)},\n`).join('')}];\nexport const SPEECH = [\n${SPEECH.map((p) => `  ${JSON.stringify(p)},\n`).join('')}];\n`,
);
for (const p of out) console.log(p.id.padEnd(17), p.models.length, p.models.slice(0, 3).map((m) => `${m.id} ${JSON.stringify(m.quick) ?? ''}`).join('  '));
for (const p of SPEECH) console.log('speech', p.id, p.models.map((m) => `${m.id} (${m.voices.length})`).join('  '));
