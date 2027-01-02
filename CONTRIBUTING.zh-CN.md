# 参与贡献 SideLingo

谢谢你愿意帮忙！不会写代码也没关系，一份清楚的问题反馈、一处更自然的翻译，同样很有用。[English](CONTRIBUTING.md)

## 流程

**1. 找点事做。** 标着 [good first issue](https://github.com/0xjojo1/SideLingo/labels/good%20first%20issue) 或 [help wanted](https://github.com/0xjojo1/SideLingo/labels/help%20wanted) 的 Issue 都可以认领。先留个言，免得两个人做同一件事。

**2. 改动大的话，先问一声。**

| 可以直接提 PR | 先开 Issue，等到同意再动手 |
| --- | --- |
| 修复明确的 Bug | 新功能、新设置 |
| 错别字、文档、翻译 | 会改变界面样子的改动，请附上设计图 |
| 添加兼容 OpenAI 格式的服务商 | 支持新的 AI 工具或操作系统 |
| 补测试 | 新增依赖，或大范围调整代码 |

这样你就不会白写一份没法合并的代码。

**3. 动手改。** Fork 仓库，从 `main` 拉一个分支，一次只做一件事。

**4. 自己先检查。** 对照[规范](#规范)看一遍，跑下面的测试，再在真正的 App 里试一下。

**5. 提交 PR。** 写清楚用户会感觉到什么变化、你怎么测的。看得见的改动请附图。GitHub 会自动在 Mac 和 Windows 上检查格式、跑测试。如果是你的第一个 PR，需要维护者点一下才会开始。

**6. 审查。** 每个改动都会有维护者看，可能会请你调整。直接追加提交就行，合并时会压成一个。一周没回复的话，留言提醒一下。

**7. 发布。** 你的改动会进入下一个版本，发布说明里会写上你的名字。

## 这些改动大概率不会接受

- 把提问发到用户没有选择的地方，例如统计跟踪、账号系统、我们自己的服务器。
- 把提问写进硬盘或日志。
- 让本机模型变成必需品。它只是给想折腾的人准备的。
- 给界面加框架或构建步骤。只用普通的 HTML、CSS 和 JavaScript，是有意为之。

## 规范

审查时就按这份清单来。标了**必须**的，缺一条都不会合并。

### 隐私和安全（必须）

- 提问内容不写进硬盘、日志或报错信息，也不发到用户所选服务以外的任何地方。
- 密钥只存在系统钥匙串里，每个服务地址分开存。设置、日志和网址里都不能出现。
- 联网一律用 `https`。普通 `http` 只能用于本机。
- 来自 AI 工具、在线服务和文件的内容都不可信。界面上一律用 `textContent` 显示，`innerHTML` 只能用于我们自己写在代码里的标记。
- 在线服务要测试成功后才能启用。
- 代码、测试、截图和 Issue 里不出现真实的密钥、邮箱或提问。

### PR 和提交（必须）

- 一个 PR 只做一件事。除去自动生成的文件，改动超过大约 400 行，就拆开或先问一声。
- 标题和提交说明统一用英文。
- 所有检查都通过，并在 PR 里写明在哪个系统上试过。

### 标题和提交的写法（推荐）

推荐用[约定式提交](https://www.conventionalcommits.org/zh-hans/)。不强制，不会因为标题格式拒绝 PR，维护者合并时会顺手调整。

```text
类型(范围): 改了什么
```

| 类型 | 用于 | 例子 |
| --- | --- | --- |
| `feat` | 用户能用到的新东西 | `feat(voice): add Azure and Google Cloud` |
| `fix` | 修 Bug | `fix(voice): keep the Azure region after reopening settings` |
| `docs` | 只改文档 | `docs: explain local models in one prompt` |
| `perf` | 更快或更小 | `perf(translate): reuse the connection` |
| `refactor` | 行为不变，代码更好 | `refactor(ui): move voice choice to its own file` |
| `test` | 只改测试 | `test(hook): cover long questions` |
| `build` | 安装包、依赖、GitHub Actions | `build: add an installer for Windows on ARM` |
| `chore` | 其他杂项 | `chore: refresh the provider list` |

- 范围可以不写。常用的有：`voice`、`translate`、`hook`、`ui`、`install`、`i18n`。
- 动词原形开头（写 add，不写 added），末尾不加句号，不超过 72 个字符。
- 如果用户更新后需要自己做点什么，加一个 `!`，例如 `feat(hook)!: move the socket`，并在正文里写清楚要做什么。
- 分支名可以用同样的开头：`fix/azure-region`、`feat/dutch`。
- 正文写为什么要改。能关闭某个 Issue 的话，最后写上 `Fixes #12`。

### 测试（必须）

- 修 Bug 要带一个测试：没有这次修复，它就会失败。
- 新逻辑要带测试。Rust 写在同一个文件里，JavaScript 写在 `tools/*.test.mjs`。
- 测试不能依赖网络、密钥或已安装的 App。
- 声音、窗口这类只能人工检查的，在 PR 里写下你做了什么、看到了什么。

### Rust

- `cargo fmt` 和 `cargo clippy` 都没有意见。GitHub 会自动检查。
- 用户可能遇到的错误，要做成 `Failure`，并在 `ui/strings.js` 里写好提示。不能悄悄失败，外部的任何问题也不能让 App 崩溃。
- 只针对某个系统的代码放在 `#[cfg(...)]` 里。macOS 13 及以上、Windows x64 和 ARM 都要能编译。

### 界面

- 只用普通的 HTML、CSS 和 JavaScript 模块：两个空格缩进，单引号，写分号。不用框架，没有构建步骤，不装依赖包。
- 只用黑、白、灰，颜色取自 `ui/style.css` 开头的变量。浅色和深色模式都要看一遍。
- 所有功能都能用键盘操作，也有给读屏软件的名称。系统要求减少动态效果时，动画要停。
- `ui/providers.js` 是自动生成的。改 `tools/providers.mjs`，再运行它。

### 文字

- 界面文字都放在 `ui/strings.js`，补齐五种语言：简体中文、繁体中文、英文、日文、韩文。可以先用机器翻译，说明一下就好。
- 用简短、日常的句子。告诉用户该怎么做，而不是内部出了什么错。
- 代码、注释、提交说明和 PR 用英文。Issue 用中文或英文都可以。
- 注释写为什么，不写做了什么。
- `README.md` 和 `README.zh-CN.md` 要一起改，这份指南也一样。

### 依赖

- 先用标准库、系统功能和已有的依赖。要加新的，先在 Issue 里得到同意。
- 许可证要能和 MIT 兼容，并且有人在维护。用了别人的字体、数据或图片，要写进 `THIRD-PARTY-NOTICES.md`。

### 使用 AI

可以用，这个 App 本来就是给用 AI 的人做的。但结果由你负责：要读过、看懂、测过，审查意见也请自己回复。没有人试过的 PR 会被关闭。

## 编译和测试

需要 [Rust](https://rustup.rs)、Node.js 22 或更新版本，以及 [Tauri 在你的系统上要求的东西](https://v2.tauri.app/start/prerequisites/)。

```bash
cd src-tauri && cargo fmt && cargo clippy --all-targets && cargo test && cd .. && node --test tools/*.test.mjs
```

```bash
npx @tauri-apps/cli@2 dev
```

运行自己编译的版本前，先退出已安装的 SideLingo。两者共用同一份设置，也在同一个位置接收提问。

```bash
npx @tauri-apps/cli@2 build
```

第一次推送前，先打开隐私检查。它会拦下带有密钥、邮箱等隐私内容的推送。Git 的每个提交都会公开你的邮箱，所以建议用 [GitHub 提供的隐私邮箱](https://docs.github.com/account-and-profile/how-tos/email-preferences/setting-your-commit-email-address)：

```bash
cp tools/pre-push .git/hooks/
```

### 代码在哪里

| 位置 | 内容 |
| --- | --- |
| `src-tauri/src/question.rs` | 读取三种工具的提问，过滤代码和密钥 |
| `src-tauri/src/hook.rs` | 把提问从 Hook 送到 App |
| `src-tauri/src/translate.rs` | 调用翻译和语音接口，检查返回的内容 |
| `src-tauri/src/speech.rs` | Azure 和 Google Cloud 语音接口的不同之处 |
| `src-tauri/src/local_model.rs` | 启动和关闭本机模型 |
| `src-tauri/src/download.rs` | 下载推荐的模型 |
| `src-tauri/src/favorites.rs` | 保存收藏的句子和单词 |
| `src-tauri/src/main.rs` | 窗口、菜单栏图标、设置 |
| `ui/` | 界面。文字在 `strings.js`，朗读在 `voice.js`，拉平音量和放慢语速在 `sound.js`，把句子拆成词在 `words.js`，哪些单词该复习在 `review.js`，在线音色的挑选在 `online-voices.js`，服务商列表 `providers.js` 由脚本生成 |
| `plugin/` | 三种工具的 Hook，Windows 用其中的 `*.windows.json` |
| `tools/smoke.mjs` | 在构建机器上检查装好的 App |

## 发现安全问题？

请不要开 Issue，改为[私下报告](https://github.com/0xjojo1/SideLingo/security/advisories/new)。我们会先修好，再公开说明。

## 给维护者

- 检查全部通过后，用 **Squash and merge** 合并。标题会成为提交说明，也会出现在发布说明里，不合适就先改好。有 `feat` 就升版本号的中间一位，只有 `fix` 就升最后一位。
- 发布前运行 `node tools/providers.mjs` 更新服务商。翻译服务商来自 [models.dev](https://models.dev)，语音服务商写在脚本里，Microsoft Azure 和 Google Cloud 排在最前面。
- 发布新版时，先改 `tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 和三个 `plugin.json` 里的版本号，再推送 `v0.2.0` 这样的标签。Mac（苹果芯片和 Intel）和 Windows（x64 和 ARM）的安装包大约 15 分钟后出现在 Releases 里。平时不会打包。想试打一次又不发布，到 Actions › Release 点 **Run workflow**。发版前不久在 `main` 上先试打一次最好：编译好的依赖会留下来，正式发布会更快。

## 许可证

提交贡献，即表示你同意以 [MIT 许可证](LICENSE)发布它。
