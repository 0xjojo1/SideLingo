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
- **Nothing to set up but a key.** Pick one of 30+ API providers for the translation. Your computer's own voices read aloud, or Microsoft Azure and Google Cloud if you want nicer ones.
- **Tiny.** Written in Rust, and the download is under 10 MB.

It only repeats your questions, not the agent's replies.

## Install

**Mac**

```bash
curl -fsSL https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh | sh
```

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1 | iex
```

This installs the app, connects it to Claude Code, Codex and Antigravity, whichever you have, and opens it. Run it again to update.

**Or let your agent do it.** Paste this:

```text
Install SideLingo on this computer. The script is https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh for Mac, or install.ps1 in the same place for Windows. Read it first, tell me briefly what it does, then run it. When it is done, tell me what is left for me to do. I will enter my API key in the app myself, so do not ask me for it.
```

Two things are left for you:

1. SideLingo opens on its translation settings. Choose a provider, enter your API key and press **Test and turn on**.
2. Start a new session in your agent. Codex will ask you to trust the hook.

That's it. Go ask your agent something.

SideLingo guesses your languages from your system. To change them, or the voice, right-click the eyes and open Settings.

> Windows support is new. So far only GitHub's build machines have tried it, so please [report](https://github.com/0xjojo1/SideLingo/issues) anything odd.

<details>
<summary>Install by hand</summary>

Get `SideLingo.dmg` (every Mac), `SideLingo-setup.exe` (Windows) or `SideLingo-setup-arm64.exe` (Windows on ARM) from [Releases](https://github.com/0xjojo1/SideLingo/releases/latest) and keep the suggested folder, because the hook looks for the app there. The app is not signed with a paid certificate, so your system will warn you the first time:

- **Mac:** try to open it once, then go to System Settings › Privacy & Security and click **Open Anyway**.
- **Windows:** click **More info**, then **Run anyway**.

To connect your agents, open a terminal in the app's `agents` folder, which is `/Applications/SideLingo.app/Contents/Resources/agents` or `%LOCALAPPDATA%\SideLingo\agents`, and run the lines you need:

```bash
claude plugin marketplace add ./
claude plugin install sidelingo@sidelingo

codex plugin marketplace add ./
codex plugin add sidelingo@sidelingo

agy plugin install ./plugin
```

</details>

### Better voices (optional)

Your computer's voices work right away. For more natural ones, open Settings › Voice › My own API. The two big clouds come first in the list:

- **Microsoft Azure:** create a Speech resource, then enter its region (for example `eastus`) and key.
- **Google Cloud:** turn on the Cloud Text-to-Speech API in your project, then enter an API key.

Press **Test and turn on**, and you hear the first sentence. If the service ever fails, your computer's voice steps in. 硅基流动, 阶跃星辰 and OpenRouter are built in too.

### Advanced: run the models yourself

Skip this if you're happy with an API. With local models nothing leaves your computer, but you need about 3 GB of free memory and up to 5 GB of disk space.

**Let your agent set it up.** Paste this:

```text
Set up local models for SideLingo on this computer. First ask which language I am learning, check my free memory and disk space, and tell me what you will download and how big it is. After I agree: 1) Install llama.cpp (Mac: brew install llama.cpp, Windows: winget install llama.cpp) and check that llama-server runs. 2) For translation, download Qwen3.5-4B-Q4_K_M.gguf from huggingface.co/unsloth/Qwen3.5-4B-GGUF into models/Qwen3.5-4B in my home folder. 3) For the voice, if I am learning English, download Kokoro-82M-F32.gguf and mmproj-Kokoro-82M-F16.gguf from huggingface.co/ggml-org/Kokoro-82M-GGUF into models/Kokoro-82M in my home folder. For any other language except Traditional Chinese, download ZONOS3-Mini-Q8_0.gguf and mmproj-ZONOS3-Mini-F32.gguf from huggingface.co/ggml-org/ZONOS3-Mini-GGUF into models/ZONOS3-Mini in my home folder. Keep the folder and file names exactly as they are, because SideLingo looks for them. When everything is there, ask me to quit and reopen SideLingo, then to choose "On this computer" under Settings > Translation and Settings > Voice.
```

Good to know:

- **Translation** has passed our tests for English only. You can choose any other GGUF chat model in Settings › Translation.
- **Voices** for Japanese, Russian, Arabic, Vietnamese and Thai are borrowed from other languages. Pick one from the list and expect an accent.
- **Already using Ollama or LM Studio?** Skip the prompt. Choose it under Settings › Translation › My own API and enter your model's name. No key needed.

## Living with the eyes

- **Click** them to see the last sentences again.
- **Drag** them if they're in the way.
- **Right-click** for settings, saved sentences and Quit. You can also pause it or turn off reading aloud there.

## Nothing showing up?

- Is SideLingo open, with **Take questions** turned on in the right-click menu?
- Is **My language** the one you're asking in?
- Did you start a new session after connecting your agent? In Codex, did you trust the hook?
- Is the app where the installer put it? The hook looks for it there.
- No sound? Your computer may have no voice for that language. Add one in the system settings.
- Very short messages ("ok", "go on"), slash commands and anything that looks like a password are skipped on purpose.

## What happens to your questions

- With local models, they never leave your computer.
- With your own API, they go to the address you entered. A speech service receives only the sentences to read, never your question. Neither is used until its test has succeeded.
- Code blocks, file paths and pasted tags are removed first. A question that seems to hold a password or key is dropped completely. This works by rules, so it cannot promise to recognize every secret.
- They are never written to disk or to a log. Only your settings and the sentences you save are stored, in `~/Library/Application Support/SideLingo` or `%APPDATA%\SideLingo`. API keys are kept in the system keychain, separately for each provider.
- While the app is closed or paused, questions are dropped and not caught up on later.
- It does not record your screen and needs no screen recording or accessibility permission.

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

Then:

- **Mac:** delete `SideLingo.app` and `~/Library/Application Support/SideLingo`, and the entries named SideLingo in Keychain Access.
- **Windows:** uninstall SideLingo in the system settings, then delete `%APPDATA%\SideLingo` and the entries named SideLingo in Credential Manager.

</details>

## Contributing

Bug reports, translations, new providers and code are all welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how it works, how to build the app and where everything is.

## License

[MIT](LICENSE). The bundled font and provider data have their own licenses, listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
