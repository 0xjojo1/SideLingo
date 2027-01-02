<h1 align="center">
  <img src="src-tauri/icons/icon.svg" width="128" alt=""><br>
  SideLingo
</h1>

<p align="center"><a href="README.md">English</a></p>

<p align="center"><b>反正每天都要跟 AI 说话，不如顺便学门外语。</b></p>

https://github.com/user-attachments/assets/26006ea8-f772-4099-88f3-2e75c9aa7d18

你照常向 Claude Code、Codex、OpenCode 或[其他 AI 工具](#支持的-ai-工具)提问，屏幕边上的一双小眼睛会用你想学的语言再说一遍，还会读出来：

| 你问 | 你会看到并听到 |
| --- | --- |
| 这个接口为什么这么慢？ | **英语：** Why is this API so slow? <br> **日语：** このAPI、なんでこんなに遅いんだろう？ <br> **法语：** Pourquoi cette API est-elle si lente ? |

不用上课，不用打卡。支持 14 种语言，Mac 和 Windows 都能用，下载不到 10 MB。原来的对话完全不受影响。

## 安装

**1. 运行一条命令。** 它会装好 App，并接上你已有的 AI 工具。以后要更新，再运行一次就行。

Mac：

```bash
curl -fsSL https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh | sh
```

Windows（PowerShell）：

```powershell
irm https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1 | iex
```

**2. 选一家翻译。** SideLingo 打开后就是这一页。从 30 多家服务商里选一家，填上 API 密钥，点**测试并启用**。

**3. 在 AI 工具里新开一个会话**，问点什么。用 Codex 的话，要先按提示信任 Hook。

**想让 AI 帮你装？** 把这段话发给它：

```text
帮我在这台电脑上安装 SideLingo。
Mac：https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh
Windows：https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1
先读一遍脚本，简单告诉我它会做什么，再运行。
装好后，告诉我还剩哪几步要自己做。
API 密钥我会自己在 App 里填，不要问我要。
```

> Windows 版刚做好，只在 GitHub 的构建机器上试过。遇到问题请[告诉我们](https://github.com/0xjojo1/SideLingo/issues)。

## 支持的 AI 工具

右键点眼睛，打开 **Agent**。这里能看到电脑上哪些工具已经接上，没接的点一下就能连，还差哪一步也会告诉你。

| | |
| --- | --- |
| **Mac 和 Windows** | Claude Code、Codex、Google Antigravity（AGY）、Grok Build（原来的 Cursor）、GitHub Copilot、OpenCode、DeepSeek Harness、Kimi Code、Qwen Code、CodeBuddy、Qoder、Pi、Factory Droid、Devin |
| **暂不支持** | ZCode、Kiro、Trae、Auggie、Goose、Aider、Amp、Crush |

没有你用的？[告诉我们](https://github.com/0xjojo1/SideLingo/issues/new?template=idea.yml)。

## 选声音

右键点眼睛，打开“设置 › 声音”。

| | 声音 | 需要准备 |
| --- | --- | --- |
| **最省事** | 电脑自带的声音 | 什么都不用，默认就是它 |
| **更自然** | **Microsoft Azure** | 语音（Speech）资源的区域（例如 `eastus`）和密钥 |
| | **Google Cloud** | API 密钥，并启用 Cloud Text-to-Speech API |
| | 硅基流动、阶跃星辰、OpenRouter | API 密钥 |
| **进阶** | 本机 AI 语音 | 见[下面](#进阶在自己的电脑上跑模型) |

在线声音出错时，会自动换回电脑自带的声音。

## 进阶：在自己的电脑上跑模型

大多数人用不到。好处是内容不离开你的电脑，但需要约 3 GB 空闲内存和最多 5 GB 硬盘空间。

在“设置 › 翻译”或“设置 › 声音”里选**本机模型**，里面有 llama.cpp 的安装命令，推荐的模型点**下载**就行。也可以让 AI 帮你装，把这段话发给它：

```text
帮我在这台电脑上给 SideLingo 装好本机模型。
先问我在学哪种语言，再检查空闲内存和硬盘空间。
告诉我要下载什么、有多大，等我同意后再开始。

1. 安装 llama.cpp，确认 llama-server 能运行。
   Mac：brew install llama.cpp   Windows：winget install llama.cpp
2. 翻译模型：从 huggingface.co/unsloth/Qwen3.5-4B-GGUF
   下载 Qwen3.5-4B-Q4_K_M.gguf
   放到用户主目录的 models/Qwen3.5-4B
3. 声音模型，学英语的话：从 huggingface.co/ggml-org/Kokoro-82M-GGUF
   下载 Kokoro-82M-F32.gguf 和 mmproj-Kokoro-82M-F16.gguf
   放到用户主目录的 models/Kokoro-82M
   学其他语言（繁体中文除外）：从 huggingface.co/ggml-org/ZONOS3-Mini-GGUF
   下载 ZONOS3-Mini-Q8_0.gguf 和 mmproj-ZONOS3-Mini-F32.gguf
   放到用户主目录的 models/ZONOS3-Mini

文件夹名和文件名都不要改，SideLingo 按这些名字找。
最后让我退出并重新打开 SideLingo，
再到“设置 › 翻译模型”和“设置 › 声音”里选“本机模型”。
```

- **已经在用 Ollama 或 LM Studio？** 不用装这些。在“设置 › 翻译模型 › 自己的 API”里选它，填上模型名就行，不用密钥。
- **翻译**：这个模型目前只有英语测试合格。
- **声音**：日、俄、阿、越、泰语会带口音，要在“音色”里选一个。

## 怎么用

| 对那双眼睛 | 会怎样 |
| --- | --- |
| **点一下** | 重看上一次的句子；在打开的页面上，退回上一层 |
| **拖动** | 挪个地方，别挡住东西 |
| **右键** | 打开设置和收藏，也可以暂停、静音或退出 |

卡片上有不认识的词？点**选词**，再点那个词，或按住拖过几个词，就能听到读音、看到意思，以及对应你原话里的哪几个字。点**收藏**，会连同句子一起存下来。

收藏的单词会回来找你。右键那双眼睛，打开**我的收藏 › 单词**，点**复习**：每个词都放在一句新的话里，你来说记不记得。记得的词过 1 天再出现，之后是 2、4、8 天，依次翻倍。不记得的词这一轮会再出现一次，并从头算起。

已经在用想学的语言提问了？到“设置 › 语言”打开**纠正我写的外语**。写错了，卡片会给出正确的句子，标出改了哪里，并说明错在哪；没写错，那双眼睛只会点点头。这个功能要用在线翻译服务。

## 没有反应？

1. SideLingo 打开了吗？右键菜单里的**接收提问**开着吗？**Agent** 里接上你用的工具了吗？
2. 在 AI 工具里新开会话了吗？用 Codex 的话，信任那个 Hook 了吗？
3. “设置 › 语言”里的**我的母语**，是你提问用的语言吗？
4. App 还在安装时的位置吗？Hook 只会去那里找它。

看得到句子却没有声音？电脑里可能没有这种语言的声音。到系统设置里添加一个，或者换成在线声音。

“继续”“ok”、斜杠命令，以及看起来像密码的内容，会特意跳过。

## 你的提问只属于你

- **发到哪里：** 只发给你选的翻译服务；用本机模型就哪儿都不发。打开**纠正我写的外语**后，你用想学的语言写的提问也会发给它。查单词时会再问一次这个服务。复习时会把单词、它的意思和收藏时的句子发给它，换一句新的话。用在线服务时，每次提问还会附上最多五个该复习的单词，合适就用进译文里。语音服务只收到要朗读的句子，收不到你的提问原文。
- **先去掉什么：** 代码块、文件路径和粘贴的标签内容。疑似含密码或密钥的提问整条丢弃。这是按规则识别的，不能保证认出所有密码。
- **保存什么：** 只有设置，以及你收藏的句子和单词，还有单词下次复习的日期。提问原文不保存，日志里也没有。API 密钥存在系统钥匙串里。
- **能看到什么：** 只有你发给 AI 的提问。看不到 AI 的回复，也看不到你的屏幕。

## 更多

<details>
<summary>手动安装</summary>

从 [Releases](https://github.com/0xjojo1/SideLingo/releases/latest) 下载对应的文件，装在默认位置，因为 Hook 只会去那里找它。

| 电脑 | 文件 | 第一次打开（App 没有购买签名证书） |
| --- | --- | --- |
| 所有 Mac | `SideLingo.dmg` | 先打开一次，再到“系统设置 › 隐私与安全性”点**仍要打开** |
| Windows | `SideLingo-setup.exe` | 点**更多信息**，再点**仍要运行** |
| ARM 版 Windows | `SideLingo-setup-arm64.exe` | 同上 |

接上 AI 工具：在 `/Applications/SideLingo.app/Contents/Resources/agents` 或 `%LOCALAPPDATA%\SideLingo\agents` 里打开终端，用哪个就运行哪几行：

```bash
claude plugin marketplace add ./
claude plugin install sidelingo@sidelingo

codex plugin marketplace add ./
codex plugin add sidelingo@sidelingo

agy plugin install ./plugin
```

在 Mac 上，运行 `/Applications/SideLingo.app/Contents/MacOS/sidelingo connect` 会接上找到的所有工具，包括上面三个。

</details>

<details>
<summary>卸载</summary>

接过哪个工具，就运行哪几行：

```bash
claude plugin uninstall sidelingo@sidelingo
claude plugin marketplace remove sidelingo

codex plugin remove sidelingo@sidelingo
codex plugin marketplace remove sidelingo

agy plugin uninstall sidelingo
```

其他工具：删掉我们的文件，或者从它们的配置里去掉我们那一条，搜 `sidelingo` 就能找到：

| 工具 | 删除 | 去掉其中一条 |
| --- | --- | --- |
| 没有 `agy` 命令的 Antigravity | `~/.gemini/config/plugins/sidelingo` | |
| Grok Build | `~/.grok/hooks/sidelingo.json` | `~/.cursor/hooks.json` |
| GitHub Copilot | `~/.copilot/hooks/sidelingo.json` | |
| OpenCode | `~/.config/opencode/plugins/sidelingo` | |
| Pi | `~/.pi/agent/extensions/sidelingo.ts` | |
| DeepSeek Harness | `~/.dsh/profiles/*/sidelingo.mjs` | `~/.dsh/profiles/*/cordis.patch.yml` |
| Kimi Code | | `~/.kimi-code/config.toml` |
| Qwen Code、CodeBuddy、Qoder | | `~/.qwen`、`~/.codebuddy`、`~/.qoder` 里的 `settings.json` |
| Factory Droid | | `~/.factory/hooks.json` |
| Devin | | `~/.config/devin/config.json`，Windows 上是 `%APPDATA%\devin\config.json` |

再删掉 App、数据和密钥：

| | App | 数据 | 名为 SideLingo 的密钥 |
| --- | --- | --- | --- |
| Mac | `/Applications/SideLingo.app` | `~/Library/Application Support/SideLingo` | “钥匙串访问” |
| Windows | 在系统设置里卸载 | `%APPDATA%\SideLingo` | “凭据管理器” |

</details>

## 参与贡献

欢迎反馈问题、改进翻译、添加服务商或提交代码，先看[贡献指南](CONTRIBUTING.zh-CN.md)。

## 许可证

[MIT](LICENSE)。内置的字体和服务商数据[各有自己的许可](THIRD-PARTY-NOTICES.md)。
