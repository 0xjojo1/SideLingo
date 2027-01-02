<h1 align="center">
  <img src="src-tauri/icons/icon.svg" width="128" alt=""><br>
  SideLingo
</h1>

<p align="center"><a href="README.zh-CN.md">简体中文</a></p>

<p align="center"><b>You talk to your coding agent all day anyway. Might as well pick up a language.</b></p>

https://github.com/user-attachments/assets/26006ea8-f772-4099-88f3-2e75c9aa7d18

Ask Claude Code, Codex, OpenCode or [another agent](#agents) something, the way you always do. A little pair of eyes at the edge of your screen says it again in the language you're learning, out loud:

| You ask | You see and hear |
| --- | --- |
| Why is this API so slow? | **Japanese:** このAPI、なんでこんなに遅いんだろう？ <br> **French:** Pourquoi cette API est-elle si lente ? <br> **Spanish:** ¿Por qué va tan lenta esta API? |

No lessons, no streaks. 14 languages, for Mac and Windows, in a download under 10 MB. Your agent never notices.

## Install

**1. Run one command.** It installs the app and connects it to the agents you have. Run it again to update.

Mac:

```bash
curl -fsSL https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1 | iex
```

**2. Choose a translator.** SideLingo opens on the right page. Pick one of 30+ providers, enter your API key and press **Test and turn on**.

**3. Start a new session in your agent** and ask it something. Codex will ask you to trust the hook first.

**Rather let your agent install it?** Paste this:

```text
Install SideLingo on this computer.
Mac:     https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh
Windows: https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1
Read the script first and tell me briefly what it does, then run it.
When it is done, tell me what is left for me to do.
I will enter my API key in the app myself, so do not ask me for it.
```

> Windows support is new and has only been tried on GitHub's build machines. Please [report](https://github.com/0xjojo1/SideLingo/issues) anything odd.

## Agents

Right-click the eyes and open **Agents**. It shows which agents on your computer are connected, connects the others with one click, and tells you if something is left to do.

| | |
| --- | --- |
| **Mac and Windows** | Claude Code, Codex, Google Antigravity (AGY), Grok Build (it used to be Cursor), GitHub Copilot, OpenCode, DeepSeek Harness, Kimi Code, Qwen Code, CodeBuddy, Qoder, Pi, Factory Droid, Devin |
| **Not yet** | ZCode, Kiro, Trae, Auggie, Goose, Aider, Amp, Crush |

Missing yours? [Ask for it](https://github.com/0xjojo1/SideLingo/issues/new?template=idea.yml).

## Choose your voice

Right-click the eyes and open Settings › Voice.

| | Voice | What you need |
| --- | --- | --- |
| **Easiest** | The voices of your computer | Nothing, they are on from the start |
| **More natural** | **Microsoft Azure** | A Speech resource: its region (such as `eastus`) and key |
| | **Google Cloud** | An API key, with the Cloud Text-to-Speech API turned on |
| | 硅基流动, 阶跃星辰, OpenRouter | An API key |
| **Advanced** | AI voices on your computer | See [below](#advanced-run-the-models-yourself) |

If an online voice fails, your computer's voice steps in.

## Advanced: run the models yourself

Most people don't need this. Nothing leaves your computer, but it takes about 3 GB of free memory and up to 5 GB of disk space.

Choose **On this computer** under Settings › Translation or Settings › Voice. It shows how to install llama.cpp and has a **Download** button for the recommended model. Or let your agent do the work and paste this:

```text
Set up local models for SideLingo on this computer.
First ask which language I am learning, and check my free memory and disk space.
Tell me what you will download and how big it is, and wait for my OK.

1. Install llama.cpp and check that llama-server runs.
   Mac: brew install llama.cpp   Windows: winget install llama.cpp
2. Translation: download Qwen3.5-4B-Q4_K_M.gguf
   from huggingface.co/unsloth/Qwen3.5-4B-GGUF
   into models/Qwen3.5-4B in my home folder.
3. Voice, if I am learning English: download
   Kokoro-82M-F32.gguf and mmproj-Kokoro-82M-F16.gguf
   from huggingface.co/ggml-org/Kokoro-82M-GGUF
   into models/Kokoro-82M in my home folder.
   Any other language except Traditional Chinese: download
   ZONOS3-Mini-Q8_0.gguf and mmproj-ZONOS3-Mini-F32.gguf
   from huggingface.co/ggml-org/ZONOS3-Mini-GGUF
   into models/ZONOS3-Mini in my home folder.

Keep these folder and file names, SideLingo looks for them.
Then ask me to quit and reopen SideLingo, and to choose "On this computer"
under Settings > Translation and Settings > Voice.
```

- **Already using Ollama or LM Studio?** Skip this. Choose it under Settings › Translation › My own API and enter your model's name. No key needed.
- **Translation** with this model has passed our tests for English only.
- **Voices** for Japanese, Russian, Arabic, Vietnamese and Thai have an accent. Pick one from the list.

## Use it

| Do this to the eyes | To |
| --- | --- |
| **Click** | See the last sentences again, or go back from an open page |
| **Drag** | Move them out of the way |
| **Right-click** | Open settings and what you saved, pause, mute or quit |

Don't know a word on the card? Press **Words**, then the word, or drag over several. You hear it and see what it means, and which part of your question it stands for. **Save** keeps it together with its sentence.

Saved words come back. Right-click the eyes, open **Saved** › **Words** and press **Review**: each word is shown in a new sentence, and you say whether you remembered it. A word you remember waits 1 day, then 2, 4, 8 and so on. One you forgot comes again in the same round and starts over.

Already writing in the language you're learning? Turn on **Correct what I write** in Settings › Language. If there is a mistake, the card shows the right sentence with the changes marked, and tells you what was wrong. If not, the eyes just nod. This needs an online translation service.

## Nothing showing up?

1. Is SideLingo open, with **Take questions** turned on in the right-click menu? Is your agent connected under **Agents**?
2. Did you start a new session in your agent? In Codex, did you trust the hook?
3. Is Settings › Language › **My language** the one you ask in?
4. Is the app still where the installer put it? The hook looks for it there.

You see the sentence but hear nothing? Your computer may have no voice for that language. Add one in the system settings, or choose an online voice.

"OK", "go on", slash commands and anything that looks like a password are skipped on purpose.

## Your questions stay yours

- **Where they go:** only to the translation service you choose, or nowhere with local models. With **Correct what I write** turned on, that includes what you write in the language you're learning. Looking up a word asks that service once more. A review sends it each word with its meaning and the sentence you saved it from, to get a new sentence. An online service also gets up to five words that are due for review along with each question, to use them where they fit. A speech service gets the sentence to read, never your question.
- **What is removed first:** code blocks, file paths and pasted tags. A question that seems to hold a password or key is dropped. This works by rules, so it can't catch every secret.
- **What is stored:** your settings, and the sentences and words you save, with the dates of their next review. Never your questions, not even in a log. API keys are in the system keychain.
- **What it can see:** your questions to the agent. Not its answers, and not your screen.

## More

<details>
<summary>Install by hand</summary>

Get the file for your computer from [Releases](https://github.com/0xjojo1/SideLingo/releases/latest) and keep the suggested folder, because the hook looks for the app there.

| Computer | File | The first time, because the app has no paid certificate |
| --- | --- | --- |
| Any Mac | `SideLingo.dmg` | Open it once, then System Settings › Privacy & Security › **Open Anyway** |
| Windows | `SideLingo-setup.exe` | **More info**, then **Run anyway** |
| Windows on ARM | `SideLingo-setup-arm64.exe` | The same |

To connect your agents, open a terminal in `/Applications/SideLingo.app/Contents/Resources/agents` or `%LOCALAPPDATA%\SideLingo\agents` and run the lines you need:

```bash
claude plugin marketplace add ./
claude plugin install sidelingo@sidelingo

codex plugin marketplace add ./
codex plugin add sidelingo@sidelingo

agy plugin install ./plugin
```

On a Mac, `/Applications/SideLingo.app/Contents/MacOS/sidelingo connect` connects all the agents it finds, these three included.

</details>

<details>
<summary>Uninstall</summary>

Run the lines for the agents you connected:

```bash
claude plugin uninstall sidelingo@sidelingo
claude plugin marketplace remove sidelingo

codex plugin remove sidelingo@sidelingo
codex plugin marketplace remove sidelingo

agy plugin uninstall sidelingo
```

For the others, delete our file or take our entry out of theirs. Look for `sidelingo`:

| Agent | Delete | Take the entry out of |
| --- | --- | --- |
| Antigravity without `agy` | `~/.gemini/config/plugins/sidelingo` | |
| Grok Build | `~/.grok/hooks/sidelingo.json` | `~/.cursor/hooks.json` |
| GitHub Copilot | `~/.copilot/hooks/sidelingo.json` | |
| OpenCode | `~/.config/opencode/plugins/sidelingo` | |
| Pi | `~/.pi/agent/extensions/sidelingo.ts` | |
| DeepSeek Harness | `~/.dsh/profiles/*/sidelingo.mjs` | `~/.dsh/profiles/*/cordis.patch.yml` |
| Kimi Code | | `~/.kimi-code/config.toml` |
| Qwen Code, CodeBuddy, Qoder | | `settings.json` in `~/.qwen`, `~/.codebuddy`, `~/.qoder` |
| Factory Droid | | `~/.factory/hooks.json` |
| Devin | | `~/.config/devin/config.json`, on Windows `%APPDATA%\devin\config.json` |

Then remove the app, its data and its keys:

| | App | Data | Keys named SideLingo |
| --- | --- | --- | --- |
| Mac | `/Applications/SideLingo.app` | `~/Library/Application Support/SideLingo` | Keychain Access |
| Windows | Uninstall it in the system settings | `%APPDATA%\SideLingo` | Credential Manager |

</details>

## Contributing

Bug reports, translations, new providers and code are all welcome. Start with the [contributing guide](CONTRIBUTING.md).

## License

[MIT](LICENSE). The bundled font and provider data have [their own licenses](THIRD-PARTY-NOTICES.md).
