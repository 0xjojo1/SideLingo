# Contributing to SideLingo

Thanks for helping! You don't have to write code: a clear bug report or a better translation helps just as much. [中文](CONTRIBUTING.zh-CN.md)

## How it works

**1. Find something to do.** Issues marked [good first issue](https://github.com/0xjojo1/SideLingo/labels/good%20first%20issue) or [help wanted](https://github.com/0xjojo1/SideLingo/labels/help%20wanted) are free to take. Leave a comment so nobody does the same work twice.

**2. Ask first if it's big.**

| Send a pull request right away | Open an issue first and wait for a yes |
| --- | --- |
| A fix for a clear bug | A new feature or setting |
| Typos, docs and translations | Anything that changes how the app looks. Add a picture of your idea |
| A provider that follows the OpenAI format | Support for another agent or system |
| A missing test | A new dependency, or moving a lot of code around |

This saves you from writing something that can't be merged.

**3. Make the change.** Fork the repository, make a branch from `main`, and keep to one topic.

**4. Check it.** Go through the [standards](#standards), run the tests below and try the change in the real app.

**5. Open a pull request.** Say what changes for the user and how you tested it. Add a picture if it shows. GitHub then checks the style and runs the tests on Mac and Windows. If it's your first one, a maintainer has to start that.

**6. Review.** A maintainer reads every change and may ask for edits. Just add commits, they become one when merged. No answer after a week? Leave a comment.

**7. Release.** Your change is in the next version, and its release notes name you.

## What we will probably say no to

- Anything that sends questions somewhere the user did not choose: tracking, accounts, a server of our own.
- Anything that writes questions to disk or to a log.
- Making a local model necessary. It stays an extra for people who want it.
- A framework or build step for the interface. It is plain HTML, CSS and JavaScript on purpose.

## Standards

Reviews go by this list. **Must** means a pull request is not merged without it.

### Privacy and security (must)

- Never write a question to disk, a log or an error message. Never send it anywhere except to the service the user chose.
- Keys live in the system keychain only, one per service address. They never appear in settings, logs or addresses.
- Everything online uses `https`. Plain `http` is only for this computer.
- Treat what comes from an agent, a service or a file as untrusted. In the interface it goes into `textContent`. `innerHTML` is only for markup written in our own code.
- A service is switched on only after its test has worked.
- No real key, email address or question in code, tests, pictures or issues.

### Pull requests and commits (must)

- One topic per pull request. If it grows past about 400 changed lines, not counting generated files, split it or ask first.
- Titles and commits are in English.
- All checks are green, and the pull request says on which system you tried it.

### Titles and commits (recommended)

We like [Conventional Commits](https://www.conventionalcommits.org). Nothing is turned down for its title: a maintainer adjusts it when merging.

```text
type(scope): what changes
```

| Type | For | Example |
| --- | --- | --- |
| `feat` | Something new for the user | `feat(voice): add Azure and Google Cloud` |
| `fix` | A bug | `fix(voice): keep the Azure region after reopening settings` |
| `docs` | Guides and READMEs only | `docs: explain local models in one prompt` |
| `perf` | Faster or smaller | `perf(translate): reuse the connection` |
| `refactor` | Same behavior, better code | `refactor(ui): move voice choice to its own file` |
| `test` | Tests only | `test(hook): cover long questions` |
| `build` | Installers, dependencies, GitHub Actions | `build: add an installer for Windows on ARM` |
| `chore` | Anything else | `chore: refresh the provider list` |

- The scope is optional. The usual ones are `voice`, `translate`, `hook`, `ui`, `install` and `i18n`.
- Write it as an order ("add", not "added"), with no full stop and at most 72 characters.
- If people have to do something after updating, add a `!`, as in `feat(hook)!: move the socket`, and say what in the description.
- Branches can start the same way: `fix/azure-region`, `feat/dutch`.
- The description says why. End it with `Fixes #12` if it closes an issue.

### Tests (must)

- A bug fix comes with a test that fails without it.
- New logic comes with a test: in the same file for Rust, in `tools/*.test.mjs` for JavaScript.
- Tests need no internet, no key and no installed app.
- If something can only be checked by hand, such as sound or a window, write in the pull request what you did and saw.

### Rust

- `cargo fmt` and `cargo clippy` have nothing to say. GitHub checks both.
- What can go wrong for the user becomes a `Failure` with a text in `ui/strings.js`. Nothing fails silently, and nothing outside the app may crash it.
- Code for one system goes behind `#[cfg(...)]`. It has to build on macOS 13 and newer and on Windows, x64 and ARM.

### Interface

- Plain HTML, CSS and JavaScript modules: two spaces, single quotes, semicolons. No framework, no build step, no package.
- Black, white and gray only, through the variables at the top of `ui/style.css`. Check both light and dark mode.
- Everything works with the keyboard and has a name for screen readers. Movement stops when the system asks for less of it.
- `ui/providers.js` is generated. Change `tools/providers.mjs` and run it.

### Words

- Every text in the interface goes into `ui/strings.js` in all five languages: Simplified Chinese, Traditional Chinese, English, Japanese, Korean. Machine translation is fine as a start, just say so.
- Write short, everyday sentences. Say what to do, not what went wrong inside.
- Code, comments, commits and pull requests are in English. Issues can be in English or Chinese.
- Comments explain why, not what.
- `README.md` and `README.zh-CN.md` change together. The same goes for this guide.

### Dependencies

- Try the standard library, the platform and what is already installed first. A new one needs a yes in an issue.
- It has to fit the MIT license and be looked after. Fonts, data and pictures from others go into `THIRD-PARTY-NOTICES.md`.

### Using AI

It's fine, this app is made for people who do. But you are responsible for the result: read it, understand it, test it, and answer review comments yourself. Pull requests that nobody has tried will be closed.

## Build and test

You need [Rust](https://rustup.rs), Node.js 22 or newer, and what [Tauri asks for](https://v2.tauri.app/start/prerequisites/) on your system.

```bash
cd src-tauri && cargo fmt && cargo clippy --all-targets && cargo test && cd .. && node --test tools/*.test.mjs
```

```bash
npx @tauri-apps/cli@2 dev
```

Quit the installed SideLingo before you start your own. Both use the same settings and listen in the same place.

```bash
npx @tauri-apps/cli@2 build
```

Before your first push, turn on the check that stops keys, email addresses and other private things from being published. Git shows your email address in every commit, so use the [private one from GitHub](https://docs.github.com/account-and-profile/how-tos/email-preferences/setting-your-commit-email-address):

```bash
cp tools/pre-push .git/hooks/
```

### Where everything is

| Path | What it does |
| --- | --- |
| `src-tauri/src/question.rs` | Reads questions from the three agents and filters out code and secrets |
| `src-tauri/src/hook.rs` | Carries a question from the hook to the app |
| `src-tauri/src/translate.rs` | Talks to translation and speech services and checks their answers |
| `src-tauri/src/speech.rs` | What Azure and Google Cloud speech need differently |
| `src-tauri/src/local_model.rs` | Starts and stops local models |
| `src-tauri/src/download.rs` | Downloads the recommended models |
| `src-tauri/src/favorites.rs` | Stores saved sentences and words |
| `src-tauri/src/main.rs` | Window, menu bar icon and settings |
| `ui/` | The interface. Texts are in `strings.js`, reading aloud in `voice.js`, evening out how loud and how fast voices are in `sound.js`, splitting sentences into words in `words.js`, which saved words are due in `review.js`, the choice of an online voice in `online-voices.js`. `providers.js` is generated |
| `plugin/` | The hooks for all three agents. Windows has its own `*.windows.json` |
| `tools/smoke.mjs` | Checks the installed app on the build machines |

## Found a security problem?

Please don't open an issue. [Report it privately](https://github.com/0xjojo1/SideLingo/security/advisories/new) instead, and we'll fix it before talking about it.

## For maintainers

- Merge with **Squash and merge**, once the checks are green. The title becomes the commit and a line in the release notes, so correct it first if needed. `feat` raises the middle number of the version, `fix` the last one.
- Before a release, refresh the providers with `node tools/providers.mjs`. Translation providers come from [models.dev](https://models.dev). The speech ones are listed in the script, with Microsoft Azure and Google Cloud first.
- To release, raise the version in `tauri.conf.json`, `Cargo.toml`, `Cargo.lock` and the three `plugin.json` files, then push a tag such as `v0.2.0`. About 15 minutes later the installers for Mac (Apple and Intel chips) and Windows (x64 and ARM) appear under Releases. Nothing else builds them. To try a build without publishing it, use **Run workflow** under Actions › Release. Do that on `main` shortly before a release: it also keeps the compiled dependencies, so the release itself is faster.

## License

By contributing, you agree that your work is published under the [MIT License](LICENSE).
