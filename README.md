<h1 align="center">
  <img src="src-tauri/icons/icon.svg" width="128" alt=""><br>
  SideLingo
</h1>

<p align="center"><a href="README.zh-CN.md">简体中文</a></p>

<p align="center"><b>You talk to your coding agent all day anyway. Might as well pick up a language.</b></p>

https://github.com/user-attachments/assets/26006ea8-f772-4099-88f3-2e75c9aa7d18

Ask Claude Code, Codex or Google Antigravity (AGY) something, the way you always do. A little pair of eyes at the edge of your screen says the same thing in the language you're learning, out loud. Your agent never notices.

No lessons, no streaks. Just the things you were going to say anyway.

- **14 languages** to learn or to ask in, and an interface in 5.
- **Happy to stay home.** Translation and voices can run entirely on your computer.
- **Happy to go out, too.** Bring your own API: more than 30 providers are built in, with their addresses and models filled in.
- **Tiny.** A 7 MB app written in Rust. Models are separate.

It only repeats your questions, not the agent's replies.

## Get it running (Mac)

### 1. Build the app

There's no ready-made download yet, so you get to build it yourself. You need [Rust](https://rustup.rs) and Node.js.

```bash
git clone https://github.com/0xjojo1/SideLingo.git && cd SideLingo
```

```bash
npx @tauri-apps/cli@2 build --bundles app && cp -R src-tauri/target/release/bundle/macos/SideLingo.app /Applications/
```

Open SideLingo, and the eyes appear at the right edge of your screen.

### 2. Tell it your languages

The first time it opens, SideLingo guesses that you ask in your system's language and want to learn English (or Chinese, if your system is in English). To change that, right-click the eyes and open Settings › Language:

- **My language** is the one you ask your agent in. Get this one right, or your questions may be skipped.
- **Learning** is the one you want to hear.
- **Sentences** can be Simple or Natural.

### 3. Give it a translator

**On your computer:** install [llama.cpp](https://github.com/ggml-org/llama.cpp).

```bash
brew install llama.cpp
```

Then download `Qwen3.5-4B-Q4_K_M.gguf` (2.7 GB) from [unsloth/Qwen3.5-4B-GGUF](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) into `~/models/Qwen3.5-4B/`. It uses about 3 GB of memory. Got another GGUF file you like better? Choose it in Settings › Translation. So far this model has passed our tests for English only, so for other languages go online.

**Online:** nothing to install. Open Settings › Translation › My own API, pick a provider and a model, enter your key, and press **Test and turn on**. Nothing changes until the test succeeds.

### 4. Introduce it to your agent

Run the command for each agent you use, from the project folder. Then start a new session in that agent.

Claude Code:

```bash
claude plugin marketplace add ./ && claude plugin install sidelingo@sidelingo
```

Codex, which will ask you to review and trust the hook:

```bash
codex plugin marketplace add ./ && codex plugin add sidelingo@sidelingo
```

AGY:

```bash
agy plugin install ./plugin
```

That's it. Go ask your agent something.

### Pick a voice (optional)

Settings › Voice has three to choose from, plus a slow reading speed:

- **System** works right away. If your computer has no voice for your language, you'll see the sentence but not hear it. Voices you add in your Mac's settings show up here.
- **On this computer** uses AI voices without the internet. It needs llama.cpp and the files below. For Japanese, Russian, Arabic, Vietnamese and Thai, also pick a voice from the list. Press **Listen** to try it first.
- **My own API** works like the online translator: provider, key, **Test and turn on**. Microsoft Azure and Google Cloud TTS are listed first. Azure also needs the Speech resource region (for example `eastus`). Google Cloud TTS uses an API key from a project with the Text-to-Speech API enabled. The other built-in choices are 硅基流动, 阶跃星辰 and OpenRouter.

<details>
<summary>Voice files and where they go</summary>

| Folder | Download | Languages |
| --- | --- | --- |
| `~/models/Kokoro-82M` | [ggml-org/Kokoro-82M-GGUF](https://huggingface.co/ggml-org/Kokoro-82M-GGUF): both `.gguf` files, 270 MB | English |
| `~/models/ZONOS3-Mini` | [ggml-org/ZONOS3-Mini-GGUF](https://huggingface.co/ggml-org/ZONOS3-Mini-GGUF): `ZONOS3-Mini-Q8_0.gguf` and `mmproj-ZONOS3-Mini-F32.gguf`, 2 GB | French, German, Spanish, Italian, Portuguese, Chinese, Korean. Also Japanese, Russian, Arabic, Vietnamese and Thai, but without a native voice, so expect an accent |

</details>

## Living with the eyes

- **Click** them to see the last sentences again.
- **Drag** them if they're in the way.
- **Right-click** for settings, saved sentences and Quit. You can also pause it or turn off reading aloud there.

## Nothing showing up?

- Is SideLingo open, with **Take questions** turned on in the right-click menu?
- Is **My language** the one you're asking in?
- Did you start a new session after connecting your agent? In Codex, did you trust the hook?
- Is the app in `/Applications`? The hook looks for it there.
- Very short messages ("ok", "go on"), slash commands and anything that looks like a password are skipped on purpose.

## What happens to your questions

- With local models, they never leave your computer.
- With your own API, they go to the address you entered. A speech service receives only the sentences to read, never your question. Neither is used until its test has succeeded.
- Code blocks, file paths and pasted tags are removed first. A question that seems to hold a password or key is dropped completely. This works by rules, so it cannot promise to recognize every secret.
- They are never written to disk or to a log. Only your settings and the sentences you save are stored, in `~/Library/Application Support/SideLingo`. API keys are kept in the system keychain, separately for each provider.
- While the app is closed or paused, questions are dropped and not caught up on later.
- It does not record your screen and needs no screen recording or accessibility permission.

## What about Windows?

Not yet. The code has the parts Windows needs, but nobody has compiled or run it there. The hook points to the Mac app and has to be changed. If you'd like to be the first, go for it.

## The fine print

<details>
<summary>Uninstall</summary>

Run the command for each agent you connected:

```bash
claude plugin uninstall sidelingo@sidelingo && claude plugin marketplace remove sidelingo
```

```bash
codex plugin remove sidelingo@sidelingo && codex plugin marketplace remove sidelingo
```

```bash
agy plugin uninstall sidelingo
```

Then delete `SideLingo.app` and `~/Library/Application Support/SideLingo`. If you entered API keys, delete the entries named SideLingo in Keychain Access.

</details>

<details>
<summary>Develop</summary>

Built with Rust and [Tauri 2](https://tauri.app). The interface is plain HTML, CSS and JavaScript in the system's own web view.

```bash
cargo test --manifest-path src-tauri/Cargo.toml && node --test tools/*.test.mjs
```

Before your first push, turn on the check that stops keys, email addresses and other private things from being published:

```bash
cp tools/pre-push .git/hooks/
```

Providers and their models come from [models.dev](https://models.dev). Speech lists Microsoft Azure and Google Cloud TTS first, then 硅基流动, 阶跃星辰 and OpenRouter's public list. Refresh them before a release:

```bash
node tools/providers.mjs
```

| Path | What it does |
| --- | --- |
| `src-tauri/src/question.rs` | Reads questions from the three agents and filters out code and secrets |
| `src-tauri/src/hook.rs` | Carries a question from the hook to the app |
| `src-tauri/src/translate.rs` | Talks to translation and speech services and checks their answers |
| `src-tauri/src/local_model.rs` | Starts and stops local models |
| `src-tauri/src/favorites.rs` | Stores saved sentences |
| `src-tauri/src/main.rs` | Window, menu bar icon and settings |
| `ui/` | The interface. Texts are in `strings.js`, reading aloud in `voice.js`. `providers.js` is generated |
| `plugin/` | The hook, shared by all three agents |

</details>

## License

[MIT](LICENSE). The bundled font and provider data have their own licenses, listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
