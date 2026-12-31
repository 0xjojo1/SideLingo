# SideLingo

[简体中文](README.zh-CN.md)

Learn a language while you talk to your coding agent. When you send a question to Claude Code, Codex or Google Antigravity (AGY), SideLingo says the same thing in the language you are learning, at the right edge of your screen, and reads it aloud. Your agent never notices.

![A card being read aloud, the saved sentences, and the settings](docs/screenshot.png)

- **14 languages** to learn or to ask in, and an interface in 5.
- **Private by default.** Translation and voices can run entirely on your computer.
- **Or bring your own API.** More than 30 providers are built in, with their addresses and models filled in.
- **Small.** A 7 MB app written in Rust. Models are separate.

It handles your questions only, not the agent's replies.

## Install (Mac)

There is no ready-made download yet, so you build it yourself. You need [Rust](https://rustup.rs) and Node.js.

```bash
git clone https://github.com/0xjojo1/SideLingo.git && cd SideLingo
```

```bash
npx @tauri-apps/cli@2 build --bundles app && cp -R src-tauri/target/release/bundle/macos/SideLingo.app /Applications/
```

### Translation

To translate on your computer, install [llama.cpp](https://github.com/ggml-org/llama.cpp):

```bash
brew install llama.cpp
```

Then download `Qwen3.5-4B-Q4_K_M.gguf` (2.7 GB) from [unsloth/Qwen3.5-4B-GGUF](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) into `~/models/Qwen3.5-4B/`. It uses about 3 GB of memory. You can choose another GGUF file in Settings › Translation.

To use an online service instead, open Settings › Translation › My own API, pick a provider and enter your key. A larger model translates better than the small local one, especially into languages other than English.

### Voices (optional)

Without these files, SideLingo uses the voices of your system. With them, it finds them by itself.

| Folder | Download | Languages |
| --- | --- | --- |
| `~/models/Kokoro-82M` | [ggml-org/Kokoro-82M-GGUF](https://huggingface.co/ggml-org/Kokoro-82M-GGUF): both `.gguf` files, 270 MB | English |
| `~/models/ZONOS3-Mini` | [ggml-org/ZONOS3-Mini-GGUF](https://huggingface.co/ggml-org/ZONOS3-Mini-GGUF): `ZONOS3-Mini-Q8_0.gguf` and `mmproj-ZONOS3-Mini-F32.gguf`, 2 GB | French, German, Spanish, Italian, Portuguese, Chinese, Korean. Also Japanese, Russian, Arabic, Vietnamese and Thai, but without a native voice, so expect an accent |

### Connect your agent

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

## Use

A pair of eyes sits at the right edge of the screen. Click them to see the last sentences again, drag them to move them, and right-click for the menu with settings, saved sentences and Quit.

## Privacy

- With local models, your questions never leave your computer.
- With your own API, questions go to the address you entered. A speech service receives only the sentences to read, never your question. Neither is used until its test has succeeded.
- Code blocks, file paths and pasted tags are removed first. A question that seems to hold a password or key is dropped completely. This works by rules, so it cannot promise to recognize every secret.
- Questions are never written to disk or to a log. Only your settings and the sentences you save are stored, in `~/Library/Application Support/SideLingo`. API keys are kept in the system keychain, separately for each provider.
- While the app is closed or paused, questions are dropped and not caught up on later.
- It does not record your screen and needs no screen recording or accessibility permission.

## Uninstall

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

## Develop

Built with Rust and [Tauri 2](https://tauri.app). The interface is plain HTML, CSS and JavaScript in the system's own web view.

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Providers and their models come from [models.dev](https://models.dev), speech models from OpenRouter's public list. Refresh them before a release:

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

## Windows

The code has the parts Windows needs, but nobody has compiled or run it there yet. The hook points to the Mac app and has to be changed.

## License

[MIT](LICENSE). The bundled font and provider data have their own licenses, listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
