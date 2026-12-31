<h1 align="center">
  <img src="src-tauri/icons/icon.svg" width="128" alt=""><br>
  SideLingo
</h1>

<p align="center"><a href="README.md">English</a></p>

<p align="center"><b>反正每天都要跟 AI 说话，不如顺便学门外语。</b></p>

https://github.com/user-attachments/assets/26006ea8-f772-4099-88f3-2e75c9aa7d18

你照常向 Claude Code、Codex 或 Google Antigravity（AGY）提问，屏幕边上的一双小眼睛会用你想学的语言把同一句话说一遍，还会读出来。原来的对话完全不受影响。

不用上课，不用打卡，学的就是你本来要说的话。

- **14 种语言**，想学哪种、用哪种提问都行。界面有 5 种语言。
- **只要填一个密钥。** 翻译从 30 多家 API 服务商里选一家。朗读用电脑自带的声音，想更好听可以接 Microsoft Azure 或 Google Cloud。
- **很小。** App 用 Rust 写成，下载不到 10 MB。

它只说你的提问，不管 AI 的回复。

## 安装

**Mac**

```bash
curl -fsSL https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh | sh
```

**Windows**（PowerShell）

```powershell
irm https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1 | iex
```

它会装好 App，接上你已有的 Claude Code、Codex 和 Antigravity，然后打开。以后要更新，再运行一次就行。

**也可以让 AI 帮你装。** 把这段话发给它：

```text
帮我在这台电脑上安装 SideLingo。Mac 的安装脚本是 https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh ，Windows 用同一位置的 install.ps1。先读一遍脚本，简单告诉我它会做什么，再运行。装好后告诉我还剩哪几步要自己做。API 密钥我会自己在 App 里填，不要问我要。
```

剩下两步要你自己来：

1. SideLingo 打开后就是翻译设置。选一家服务商，填上 API 密钥，点**测试并启用**。
2. 在你的 AI 工具里新开一个会话。用 Codex 的话，它会让你信任这个 Hook。

好了，去问点什么吧。

语言会按你的系统自动选好。想换语言或声音，右键点眼睛，打开“设置”。

> Windows 版刚做好，目前只在 GitHub 的构建机器上试过。遇到问题请[告诉我们](https://github.com/0xjojo1/SideLingo/issues)。

<details>
<summary>手动安装</summary>

从 [Releases](https://github.com/0xjojo1/SideLingo/releases/latest) 下载 `SideLingo.dmg`（所有 Mac）、`SideLingo-setup.exe`（Windows）或 `SideLingo-setup-arm64.exe`（ARM 版 Windows），装在默认位置，Hook 只会去那里找它。App 没有购买签名证书，所以第一次打开时系统会拦一下：

- **Mac：** 先打开一次，再到“系统设置 › 隐私与安全性”里点**仍要打开**。
- **Windows：** 点**更多信息**，再点**仍要运行**。

接上 AI 工具：在 App 的 `agents` 文件夹里打开终端，用哪个就运行哪几行。Mac 上是 `/Applications/SideLingo.app/Contents/Resources/agents`，Windows 上是 `%LOCALAPPDATA%\SideLingo\agents`。

```bash
claude plugin marketplace add ./
claude plugin install sidelingo@sidelingo

codex plugin marketplace add ./
codex plugin add sidelingo@sidelingo

agy plugin install ./plugin
```

</details>

### 换更好听的声音（可选）

电脑自带的声音装好就能用。想要更自然的，打开“设置 › 声音 › 自己的 API”，排在最前面的是两家大云厂商：

- **Microsoft Azure：** 新建一个语音（Speech）资源，填上它的区域（例如 `eastus`）和密钥。
- **Google Cloud：** 在项目里启用 Cloud Text-to-Speech API，再填 API 密钥。

点**测试并启用**，马上就能听到一句。万一服务出错，会自动换回电脑自带的声音。硅基流动、阶跃星辰和 OpenRouter 也已内置。

### 进阶：在自己的电脑上跑模型

用 API 就够的话，这段可以跳过。用本机模型，内容不离开你的电脑，但需要约 3 GB 空闲内存和最多 5 GB 硬盘空间。

**让 AI 帮你装。** 把这段话发给它：

```text
帮我在这台电脑上给 SideLingo 装好本机模型。先问我在学哪种语言，检查空闲内存和硬盘空间，告诉我要下载什么、有多大。我同意后再继续：1）安装 llama.cpp（Mac 用 brew install llama.cpp，Windows 用 winget install llama.cpp），确认 llama-server 能运行。2）翻译模型：从 huggingface.co/unsloth/Qwen3.5-4B-GGUF 下载 Qwen3.5-4B-Q4_K_M.gguf，放到用户主目录的 models/Qwen3.5-4B。3）声音模型：学英语的话，从 huggingface.co/ggml-org/Kokoro-82M-GGUF 下载 Kokoro-82M-F32.gguf 和 mmproj-Kokoro-82M-F16.gguf，放到用户主目录的 models/Kokoro-82M；学其他语言（繁体中文除外）的话，从 huggingface.co/ggml-org/ZONOS3-Mini-GGUF 下载 ZONOS3-Mini-Q8_0.gguf 和 mmproj-ZONOS3-Mini-F32.gguf，放到用户主目录的 models/ZONOS3-Mini。文件夹名和文件名都不要改，SideLingo 按这些名字找。全部装好后，让我退出并重新打开 SideLingo，再到“设置 › 翻译模型”和“设置 › 声音”里选“本机模型”。
```

几点说明：

- **翻译**目前只有英语测试合格。想换别的 GGUF 对话模型，可以在“设置 › 翻译模型”里选。
- **声音**里，日、俄、阿、越、泰语没有母语音色，要在“音色”里选一个，可能带口音。
- **已经在用 Ollama 或 LM Studio？** 不用发这段话。在“设置 › 翻译模型 › 自己的 API”里选它，填上模型名就行，不用密钥。

## 那双眼睛怎么用

- **点一下**：重看上一次的句子。
- **拖动**：挡住东西了，就挪个地方。
- **右键**：打开菜单，里面有设置、收藏和退出，也可以在这里暂停，或者关掉自动朗读。

## 没有反应？

- SideLingo 打开了吗？右键菜单里的**接收提问**开着吗？
- **我的母语**是你现在提问用的语言吗？
- 接上 AI 工具后，新开会话了吗？用 Codex 的话，信任那个 Hook 了吗？
- App 还在安装时的位置吗？Hook 只会去那里找它。
- 没有声音？电脑里可能没有这种语言的声音，可以在系统设置里添加。
- 太短的话（“继续”“ok”）、斜杠命令，以及看起来像密码的内容，会特意跳过。

## 你的提问会去哪里

- 用本机模型：提问不离开这台电脑。
- 用自己的 API：提问会发到你填的地址。语音 API 只会收到要朗读的句子，收不到你的提问原文。只有“测试并启用”成功后才会切换。
- 翻译前会去掉代码块、文件路径和粘贴的标签内容。疑似含密码或密钥的提问整条丢弃，不翻译。这是按规则识别的，不能保证认出所有密码。
- 提问原文不写进硬盘，也不写进日志。硬盘上只有设置和你收藏的句子，存在 `~/Library/Application Support/SideLingo` 或 `%APPDATA%\SideLingo`。API 密钥存在系统钥匙串里，每家服务商分开存。
- App 没开或已暂停时，提问直接丢弃，不会补发。
- 不录屏，也不需要屏幕录制或辅助功能权限。

## 其他

<details>
<summary>卸载</summary>

接过哪个工具，就运行哪条命令：

```bash
claude plugin uninstall sidelingo@sidelingo && claude plugin marketplace remove sidelingo
```

```bash
codex plugin remove sidelingo@sidelingo && codex plugin marketplace remove sidelingo
```

```bash
agy plugin uninstall sidelingo
```

然后：

- **Mac：** 删掉 `SideLingo.app` 和 `~/Library/Application Support/SideLingo`，再到“钥匙串访问”里删掉名为 SideLingo 的条目。
- **Windows：** 在系统设置里卸载 SideLingo，再删掉 `%APPDATA%\SideLingo` 和“凭据管理器”里名为 SideLingo 的条目。

</details>

## 参与贡献

欢迎反馈问题、改进翻译、添加服务商或提交代码。流程、编译方法和代码结构都在[贡献指南](CONTRIBUTING.zh-CN.md)里。

## 许可证

[MIT](LICENSE)。内置的字体和服务商数据各有自己的许可，见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。
