# SideLingo

[English](README.md)

![SideLingo 的卡片、收藏和设置](docs/screenshot.png)

你用中文向 Claude Code、Codex 或 AGY 提问，屏幕右边会用你想学的语言把同一句话说一遍，并读出来。它不影响原来的对话。

目前只处理你的提问，不处理 AI 的回复。

## 安装（Mac）

需要 [llama.cpp](https://github.com/ggml-org/llama.cpp) 和模型文件。如果翻译和声音都用自己的 API，这两样都不用装。

```bash
brew install llama.cpp
```

目前没有现成的安装包，要自己编译。需要 [Rust](https://rustup.rs) 和 Node.js：

```bash
git clone https://github.com/0xjojo1/SideLingo.git && cd SideLingo
```

```bash
npx @tauri-apps/cli@2 build --bundles app && cp -R src-tauri/target/release/bundle/macos/SideLingo.app /Applications/
```

翻译模型从 [unsloth/Qwen3.5-4B-GGUF](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) 下载 `Qwen3.5-4B-Q4_K_M.gguf`（2.7 GB），放到 `~/models/Qwen3.5-4B/`。也可以在“设置 › 翻译模型”里选别的 GGUF 文件，或者改用在线服务，里面已经填好了 30 多家的地址。

打开 App 后，屏幕右边会出现一双眼睛。点它看上一次的句子，右键打开菜单，里面有设置、收藏和退出。

本机 AI 语音是可选的。把下面的文件放进对应文件夹，App 会自己认出来；没有的话用系统声音。

| 文件夹 | 从哪里下载 | 用于 |
| --- | --- | --- |
| `~/models/Kokoro-82M` | [ggml-org/Kokoro-82M-GGUF](https://huggingface.co/ggml-org/Kokoro-82M-GGUF)，两个 `.gguf`，共 270 MB | 英语 |
| `~/models/ZONOS3-Mini` | [ggml-org/ZONOS3-Mini-GGUF](https://huggingface.co/ggml-org/ZONOS3-Mini-GGUF)，`ZONOS3-Mini-Q8_0.gguf` 和 `mmproj-ZONOS3-Mini-F32.gguf`，共 2 GB | 法、德、西、意、葡、中、韩；也能说日、俄、阿、越、泰，但没有母语音色，可能带口音 |

然后把 Hook 装进你用的工具。以下命令都在本项目文件夹里运行，用哪个装哪个。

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

装好后要新开一个会话才生效。

## 卸载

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

## 隐私

- 本机模型：提问不离开这台电脑。
- 自己的 API：提问会发到你填的地址。语音 API 只会收到要朗读的句子，收不到你的提问原文。只有“测试并启用”成功后才会切换。
- 发送前会去掉代码块、文件路径和粘贴的标签内容。疑似含密码或密钥的提问整条丢弃，不翻译。这是按规则识别的，不能保证认出所有密码。
- 提问原文不写进硬盘，也不写进日志。硬盘上只有设置和你收藏的句子（`favorites.json`）。API 密钥存在系统钥匙串里，每家服务商分开存。
- App 没开或已暂停时，提问直接丢弃，不会补发。
- 不录屏，也不需要屏幕录制或辅助功能权限。

## 开发

用 Rust 和 [Tauri 2](https://tauri.app) 写成，界面是普通的 HTML、CSS 和 JavaScript，用系统自带的网页引擎显示。

内置的服务商、地址和模型名来自 [models.dev](https://models.dev)（MIT 许可），语音模型来自 OpenRouter 的公开列表。发布前运行一次，更新到最新：

```bash
node tools/providers.mjs
```

测试：

```bash
cargo test --manifest-path src-tauri/Cargo.toml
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

## Windows

代码按 Windows 写了对应部分，但还没有在 Windows 上编译或运行过。Hook 里写的是 Mac 的程序路径，在 Windows 上要改。

## 许可证

[MIT](LICENSE)。内置的字体和服务商数据各有自己的许可，见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。
