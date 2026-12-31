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
- **可以不联网。** 翻译和朗读都能在你自己的电脑上完成。
- **也可以用自己的 API。** 内置 30 多家服务商，地址和模型名都填好了。
- **很小。** App 用 Rust 写成，只有 7 MB，模型另外下载。

它只说你的提问，不管 AI 的回复。

## 装起来（Mac）

### 1. 编译 App

目前没有现成的安装包，要自己动手编译。需要 [Rust](https://rustup.rs) 和 Node.js。

```bash
git clone https://github.com/0xjojo1/SideLingo.git && cd SideLingo
```

```bash
npx @tauri-apps/cli@2 build --bundles app && cp -R src-tauri/target/release/bundle/macos/SideLingo.app /Applications/
```

打开 SideLingo，屏幕右边就会出现那双眼睛。

### 2. 选好语言

第一次打开时，SideLingo 会把系统语言当作你的母语，默认学英语（系统是英文的话，默认学中文）。想改的话，右键点眼睛，打开“设置 › 语言”：

- **我的母语**：你平时用来提问的语言。这项要选对，不然提问可能会被跳过。
- **想学的语言**：你想听到的语言。
- **句子难度**：简单或自然。

### 3. 选一个翻译

**在自己的电脑上翻译：** 先装 [llama.cpp](https://github.com/ggml-org/llama.cpp)。

```bash
brew install llama.cpp
```

再从 [unsloth/Qwen3.5-4B-GGUF](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) 下载 `Qwen3.5-4B-Q4_K_M.gguf`（2.7 GB），放到 `~/models/Qwen3.5-4B/`。运行时大约占 3 GB 内存。有更喜欢的 GGUF 文件，可以在“设置 › 翻译模型”里换。这个模型目前只有英语测试合格，学其他语言建议用在线服务。

**用在线服务：** 什么都不用装。在“设置 › 翻译模型”里点“自己的 API”，选好服务商和模型，填上密钥，再点**测试并启用**。测试成功后才会切换。

### 4. 接上你的 AI 工具

以下命令都在本项目文件夹里运行，用哪个装哪个。装好后要新开一个会话才生效。

Claude Code：

```bash
claude plugin marketplace add ./ && claude plugin install sidelingo@sidelingo
```

Codex（装好后，Codex 会让你检查并信任这个 Hook）：

```bash
codex plugin marketplace add ./ && codex plugin add sidelingo@sidelingo
```

AGY：

```bash
agy plugin install ./plugin
```

好了，去问点什么吧。

### 选个声音（可选）

“设置 › 声音”里有三种可以选，还能把语速调慢：

- **系统声音**：不用装东西。如果电脑里没有这种语言的声音，就只显示句子，不朗读。在 Mac 的系统设置里装了新声音后，会出现在这里。
- **本机模型**：AI 语音，不联网。需要 llama.cpp 和下面的文件。学日、俄、阿、越、泰语时，还要在“音色”里选一个，可以先点**试听**。
- **自己的 API**：跟在线翻译一样，选服务商，填密钥，点**测试并启用**。列表最前面是 Microsoft Azure 和 Google Cloud TTS。Azure 还要填语音资源所在区域（例如 `eastus`）。Google Cloud TTS 使用已启用 Text-to-Speech API 的项目密钥。后面仍是硅基流动、阶跃星辰和 OpenRouter。

<details>
<summary>声音文件和存放位置</summary>

| 文件夹 | 从哪里下载 | 用于 |
| --- | --- | --- |
| `~/models/Kokoro-82M` | [ggml-org/Kokoro-82M-GGUF](https://huggingface.co/ggml-org/Kokoro-82M-GGUF)，两个 `.gguf`，共 270 MB | 英语 |
| `~/models/ZONOS3-Mini` | [ggml-org/ZONOS3-Mini-GGUF](https://huggingface.co/ggml-org/ZONOS3-Mini-GGUF)，`ZONOS3-Mini-Q8_0.gguf` 和 `mmproj-ZONOS3-Mini-F32.gguf`，共 2 GB | 法、德、西、意、葡、中、韩；也能说日、俄、阿、越、泰，但没有母语音色，可能带口音 |

</details>

## 那双眼睛怎么用

- **点一下**：重看上一次的句子。
- **拖动**：挡住东西了，就挪个地方。
- **右键**：打开菜单，里面有设置、收藏和退出，也可以在这里暂停，或者关掉自动朗读。

## 没有反应？

- SideLingo 打开了吗？右键菜单里的**接收提问**开着吗？
- **我的母语**是你现在提问用的语言吗？
- 接上 AI 工具后，新开会话了吗？用 Codex 的话，信任那个 Hook 了吗？
- App 在 `/Applications` 里吗？Hook 只会去那里找它。
- 太短的话（“继续”“ok”）、斜杠命令，以及看起来像密码的内容，会特意跳过。

## 你的提问会去哪里

- 用本机模型：提问不离开这台电脑。
- 用自己的 API：提问会发到你填的地址。语音 API 只会收到要朗读的句子，收不到你的提问原文。只有“测试并启用”成功后才会切换。
- 翻译前会去掉代码块、文件路径和粘贴的标签内容。疑似含密码或密钥的提问整条丢弃，不翻译。这是按规则识别的，不能保证认出所有密码。
- 提问原文不写进硬盘，也不写进日志。硬盘上只有设置和你收藏的句子，存在 `~/Library/Application Support/SideLingo`。API 密钥存在系统钥匙串里，每家服务商分开存。
- App 没开或已暂停时，提问直接丢弃，不会补发。
- 不录屏，也不需要屏幕录制或辅助功能权限。

## Windows 能用吗？

还不行。代码按 Windows 写了对应部分，但还没有人在 Windows 上编译或运行过。Hook 里写的是 Mac 的程序路径，也要改。想当第一个的话，欢迎试试。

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

再删掉 `SideLingo.app` 和 `~/Library/Application Support/SideLingo`。如果填过 API 密钥，在“钥匙串访问”里删掉名为 SideLingo 的条目。

</details>

<details>
<summary>开发</summary>

用 Rust 和 [Tauri 2](https://tauri.app) 写成，界面是普通的 HTML、CSS 和 JavaScript，用系统自带的网页引擎显示。

```bash
cargo test --manifest-path src-tauri/Cargo.toml && node --test tools/*.test.mjs
```

第一次推送前，先打开隐私检查。它会拦下带有密钥、邮箱等隐私内容的推送：

```bash
cp tools/pre-push .git/hooks/
```

内置的服务商、地址和模型名来自 [models.dev](https://models.dev)。语音服务最前面是 Microsoft Azure 和 Google Cloud TTS，然后是硅基流动、阶跃星辰，以及 OpenRouter 的公开列表。发布前运行一次，更新到最新：

```bash
node tools/providers.mjs
```

| 位置 | 内容 |
| --- | --- |
| `src-tauri/src/question.rs` | 读取三种工具的提问，过滤代码和密钥 |
| `src-tauri/src/hook.rs` | 把提问从 Hook 送到 App |
| `src-tauri/src/translate.rs` | 调用翻译和语音接口，检查返回的内容 |
| `src-tauri/src/local_model.rs` | 启动和关闭本机模型 |
| `src-tauri/src/favorites.rs` | 保存收藏的句子 |
| `src-tauri/src/main.rs` | 窗口、菜单栏图标、设置 |
| `ui/` | 界面。文字在 `strings.js`，朗读在 `voice.js`，服务商列表 `providers.js` 由脚本生成 |
| `plugin/` | 三种工具共用的 Hook |

</details>

## 许可证

[MIT](LICENSE)。内置的字体和服务商数据各有自己的许可，见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。
