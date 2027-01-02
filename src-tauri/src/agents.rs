//! Finds the coding agents on this computer and connects them.
use crate::translate::Failure;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use std::{env, fs, io};

struct Agent {
    id: &'static str,
    name: &'static str,
    /// Its commands and its apps. One of them has to be there: settings folders outlive the program.
    programs: &'static [&'static str],
    apps: &'static [&'static str],
    /// The file in the user's folder that connects it. Without one it is only recognised.
    file: &'static str,
}

const fn agent(
    id: &'static str,
    name: &'static str,
    programs: &'static [&'static str],
    apps: &'static [&'static str],
    file: &'static str,
) -> Agent {
    Agent { id, name, programs, apps, file }
}

const AGENTS: &[Agent] = &[
    agent("claude", "Claude Code", &["claude"], &[], ".claude/settings.json"),
    agent("codex", "Codex", &["codex"], &[], ".codex/config.toml"),
    agent("antigravity", "Antigravity", &["agy"], &["Antigravity"], ".gemini/config/plugins/sidelingo/hooks.json"),
    // Cursor was renamed to Grok Build and kept its hooks.
    agent("grok", "Grok Build", &["grok", "cursor-agent"], &["Grok Build", "Cursor"], ".grok/hooks/sidelingo.json"),
    // Visual Studio Code comes with it, and has another name on Windows.
    agent(
        "copilot",
        "GitHub Copilot",
        &["copilot"],
        &["Visual Studio Code", "Microsoft VS Code"],
        ".copilot/hooks/sidelingo.json",
    ),
    agent("opencode", "OpenCode", &["opencode"], &["OpenCode"], ".config/opencode/plugins/sidelingo/index.js"),
    agent("dsh", "DeepSeek Harness", &["dsh"], &["DeepSeek Harness"], ".dsh/profiles"),
    agent("kimi", "Kimi Code", &["kimi"], &[], ".kimi-code/config.toml"),
    agent("qwen", "Qwen Code", &["qwen"], &[], ".qwen/settings.json"),
    agent("codebuddy", "CodeBuddy", &["codebuddy"], &[], ".codebuddy/settings.json"),
    agent("qoder", "Qoder", &["qodercli"], &[], ".qoder/settings.json"),
    agent("pi", "Pi", &["pi"], &[], ".pi/agent/extensions/sidelingo.ts"),
    agent("droid", "Factory Droid", &["droid"], &[], ".factory/hooks.json"),
    agent(
        "devin",
        "Devin",
        &["devin"],
        &[],
        if cfg!(windows) { "AppData/Roaming/devin/config.json" } else { ".config/devin/config.json" },
    ),
    // Its hooks are accepted but do not run: https://github.com/zai-org/feedback/issues/167
    agent("zcode", "ZCode", &["zcode"], &["ZCode"], ""),
    agent("kiro", "Kiro", &["kiro-cli"], &["Kiro"], ""),
    agent("trae", "Trae", &[], &["Trae", "Trae CN"], ""),
    agent("auggie", "Auggie", &["auggie"], &[], ""),
    agent("goose", "Goose", &[], &["Goose"], ""), // its command shares a name with a database tool
    agent("aider", "Aider", &["aider"], &[], ""),
    agent("amp", "Amp", &["amp"], &[], ""),
    agent("crush", "Crush", &["crush"], &[], ""),
];

/// The app's own name for the agent, if it can say where a question came from.
pub fn known(id: &[u8]) -> Option<&'static str> {
    AGENTS.iter().map(|agent| agent.id).find(|known| known.as_bytes() == id)
}

fn can_connect(agent: &Agent) -> bool {
    !agent.file.is_empty()
}

/// Where the installer puts the app. All the plugins look there, so a file that names it is connected.
/// On Windows each shell writes the folder in its own way, and only the name is always the same.
const APP: &str = if cfg!(windows) { "sidelingo.exe" } else { "/Applications/SideLingo.app/Contents/MacOS/sidelingo" };
const PLUGIN: &str = "sidelingo@sidelingo";
/// Grok Build's desktop app has its hooks here since it was called Cursor.
const DESKTOP: &str = ".cursor/hooks.json";
/// What the user changes about DeepSeek Harness, and our line in it.
const DSH_PATCH: &str = "cordis.patch.yml";
const DSH_ENTRY: &str = "id: sidelingo";

/// The hook for one agent. The agent must not notice when the app is gone.
fn hook(id: &str) -> Value {
    if cfg!(windows) {
        return windows_hook(id);
    }
    json!({"type": "command", "command": format!("{APP} hook {id} 2>/dev/null || true")})
}

/// On Windows each agent starts its hooks in another way.
fn windows_hook(id: &str) -> Value {
    match id {
        // Without a shell.
        "grok" | "qwen" | "qoder" => {
            json!({"type": "command", "command": "cmd.exe", "args": ["/d", "/c", windows_command(id)]})
        }
        // In Git Bash. Never cmd.exe here: Git Bash turns its /c into a folder, and it would then run the question.
        "codebuddy" | "devin" => {
            let command = format!(r#""$LOCALAPPDATA/SideLingo/sidelingo.exe" hook {id} 2>/dev/null || true"#);
            json!({"type": "command", "command": command})
        }
        // In cmd.exe or PowerShell. This works in both.
        _ => json!({"type": "command", "command": format!("cmd.exe /d /c \"{}\"", windows_command(id))}),
    }
}

/// For cmd.exe.
fn windows_command(id: &str) -> String {
    format!(r"cd /d %LOCALAPPDATA%\SideLingo 2>nul && .\sidelingo.exe hook {id} || exit 0")
}

/// Grok Build's desktop app waits for an answer before it sends the question. On Windows it uses PowerShell.
fn desktop_hook() -> Value {
    let answer = r#"'{"continue":true}'"#;
    json!({"command": if cfg!(windows) {
        format!("cmd.exe /d /c \"{}\"; {answer}", windows_command("grok"))
    } else {
        format!("{APP} hook grok 2>/dev/null; echo {answer}")
    }})
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// A question has arrived since the app started.
    Heard,
    Waiting,
    /// Connected, but the user still has to trust the hook in the agent itself.
    Trust,
    Available,
    Unsupported,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Found {
    pub id: &'static str,
    pub name: &'static str,
    pub state: State,
}

pub struct Computer {
    home: PathBuf,
    programs: Vec<PathBuf>,
    apps: Vec<PathBuf>,
    /// The folder with the plugin for the first three.
    package: PathBuf,
}

impl Computer {
    pub fn this() -> Self {
        let home = dirs::home_dir().unwrap_or_default();
        // An app gets a shorter PATH than a terminal does.
        // shortcut: a program in an unusual folder is not seen, ask the login shell for its PATH if that comes up.
        let mut programs: Vec<_> = env::var_os("PATH").iter().flat_map(env::split_paths).collect();
        let usual = [".local/bin", ".grok/bin", ".kimi-code/bin", ".opencode/bin", ".bun/bin", ".npm-global/bin"];
        programs.extend(usual.iter().chain(&[".volta/bin", ".cargo/bin", "Library/pnpm"]).map(|bin| home.join(bin)));
        programs.push(home.join("AppData/Roaming/npm"));
        programs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
        let node = fs::read_dir(home.join(".nvm/versions/node")).into_iter().flatten().flatten();
        programs.extend(node.map(|version| version.path().join("bin")));

        let folder = env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_path_buf())).unwrap_or_default();
        let package = if cfg!(debug_assertions) {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
        } else if cfg!(target_os = "macos") {
            folder.join("../Resources/agents")
        } else {
            folder.join("agents")
        };
        let apps = if cfg!(windows) {
            let everyone = env::var_os("ProgramFiles").map(PathBuf::from);
            everyone.into_iter().chain([home.join("AppData/Local/Programs")]).collect()
        } else {
            vec!["/Applications".into(), home.join("Applications")]
        };
        Self { home, programs, apps, package }
    }

    fn program(&self, name: &str) -> Option<PathBuf> {
        let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
        let files =
            self.programs.iter().flat_map(|bin| endings.iter().map(move |end| bin.join(format!("{name}{end}"))));
        files.into_iter().find(|file| file.is_file())
    }

    fn has(&self, agent: &Agent) -> bool {
        let ending = if cfg!(windows) { "" } else { ".app" };
        agent.programs.iter().any(|name| self.program(name).is_some())
            || agent.apps.iter().any(|name| self.apps.iter().any(|apps| apps.join(format!("{name}{ending}")).is_dir()))
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.home.join(file)).unwrap_or_default()
    }

    fn is_connected(&self, agent: &Agent) -> bool {
        match agent.id {
            "claude" => serde_json::from_str::<Value>(&self.read(agent.file))
                .is_ok_and(|settings| settings["enabledPlugins"][PLUGIN] == true),
            "codex" => {
                toml_table(&self.read(agent.file), &format!("[plugins.\"{PLUGIN}\"]"), "enabled") == Some("true".into())
            }
            "antigravity" => {
                let hooks = self.home.join(agent.file);
                // `agy` keeps its own list of plugins and writes no plugin.json at the root.
                hooks.is_file() && (self.program("agy").is_some() || hooks.with_file_name("plugin.json").is_file())
            }
            "grok" => [agent.file, DESKTOP].iter().all(|file| self.read(file).contains(APP)),
            "dsh" => self
                .dsh_profiles()
                .iter()
                .any(|profile| fs::read_to_string(profile.join(DSH_PATCH)).is_ok_and(|text| text.contains(DSH_ENTRY))),
            _ => can_connect(agent) && self.read(agent.file).contains(APP),
        }
    }

    /// One for each way DeepSeek Harness has been started: the desktop app, the browser and so on.
    fn dsh_profiles(&self) -> Vec<PathBuf> {
        let folders = fs::read_dir(self.home.join(".dsh/profiles")).into_iter().flatten().flatten();
        folders.map(|folder| folder.path()).filter(|folder| folder.join(DSH_PATCH).is_file()).collect()
    }

    /// Codex runs a hook only after the user has trusted it, and notes that down.
    fn is_trusted(&self, id: &str) -> bool {
        let table = format!("[hooks.state.\"{PLUGIN}:hooks/hooks.json:user_prompt_submit:0:0\"]");
        id != "codex" || toml_table(&self.read(".codex/config.toml"), &table, "trusted_hash").is_some()
    }

    /// The agents on this computer, in the order of the list above.
    pub fn agents(&self, heard: &BTreeSet<&'static str>) -> Vec<Found> {
        let state = |agent: &Agent| {
            Some(match self.is_connected(agent) {
                true if heard.contains(agent.id) => State::Heard,
                true if !self.is_trusted(agent.id) => State::Trust,
                true => State::Waiting,
                false if !self.has(agent) => return None,
                false if can_connect(agent) => State::Available,
                false => State::Unsupported,
            })
        };
        AGENTS.iter().filter_map(|agent| Some(Found { id: agent.id, name: agent.name, state: state(agent)? })).collect()
    }

    pub fn connect(&self, id: &str) -> Result<(), Failure> {
        let agent = AGENTS.iter().find(|agent| agent.id == id && can_connect(agent)).ok_or(Failure::AgentFailed)?;
        let run = |name: &str, args: &str| self.run(name, args).ok_or(io::Error::other("its own command failed"));
        let file = self.home.join(agent.file);
        // Claude Code's way of writing hooks, which most of the others took over.
        let entry = json!({"hooks": [hook(id)]});
        let nested = ["hooks", "UserPromptSubmit"];
        let done = match id {
            // Adding the marketplace fails when an older copy of it is there. That one works too.
            "claude" => {
                let _ = run("claude", "plugin marketplace add ./");
                run("claude", "plugin install sidelingo@sidelingo")
            }
            "codex" => {
                let _ = run("codex", "plugin marketplace add ./");
                run("codex", "plugin add sidelingo@sidelingo")
            }
            "antigravity" if self.program("agy").is_some() => run("agy", "plugin install ./plugin"),
            // The desktop app alone has no command to install with, and reads plugin.json at the plugin root.
            "antigravity" => [
                (".antigravity-plugin/plugin.json", "plugin.json"),
                (".antigravity-plugin/plugin.json", ".antigravity-plugin/plugin.json"),
                ("hooks.json", "hooks.json"),
            ]
            .iter()
            .try_for_each(|(source, target)| {
                let text = fs::read_to_string(self.package.join("plugin").join(source))?;
                replace(&file.with_file_name(target), &text)
            }),
            "grok" => {
                // The terminal and the desktop app read different files. When both are read, the question counts once.
                add_hook(&file, json!({}), &nested, entry).and_then(|()| {
                    let file = self.home.join(DESKTOP);
                    add_hook(&file, json!({"version": 1}), &["hooks", "beforeSubmitPrompt"], desktop_hook())
                })
            }
            "copilot" => add_hook(&file, json!({"version": 1}), &nested, hook(id)),
            "droid" => self.add_droid_hook(&file, entry),
            "kimi" => add_kimi_hook(&file),
            "dsh" => self.add_dsh_plugin(),
            "opencode" => replace(&file, include_str!("../hooks/opencode.js")),
            "pi" => replace(&file, include_str!("../hooks/pi.ts")),
            _ => add_hook(&file, json!({}), &nested, entry),
        };
        done.map_err(|error| {
            eprintln!("cannot connect {id}: {error}");
            Failure::AgentFailed
        })
    }

    /// Droid's hooks.json takes the place of hooks kept elsewhere, so it is not added next to those.
    fn add_droid_hook(&self, file: &Path, entry: Value) -> io::Result<()> {
        let older = !file.exists() && self.home.join(".factory/hooks/hooks.json").exists();
        if older || self.read(".factory/settings.json").contains("UserPromptSubmit") {
            return Err(io::Error::other("its hooks are kept in another file"));
        }
        add_hook(file, json!({}), &["UserPromptSubmit"], entry)
    }

    fn add_dsh_plugin(&self) -> io::Result<()> {
        let profiles = self.dsh_profiles();
        if profiles.is_empty() {
            return Err(io::Error::other("it has not been opened yet"));
        }
        profiles.iter().try_for_each(|profile| {
            let patch = profile.join(DSH_PATCH);
            let text = fs::read_to_string(&patch)?;
            // The plugin first: an entry without its file would be reported at every start.
            replace(&profile.join("sidelingo.mjs"), include_str!("../hooks/dsh.mjs"))?;
            if text.contains(DSH_ENTRY) {
                return Ok(());
            }
            let mut used = text.lines().filter(|line| !line.trim().is_empty() && !line.starts_with('#'));
            let kept = match used.next() {
                None => text.clone(),
                Some("[]") => text.replacen("\n[]", "\n", 1).trim_start_matches("[]").to_string(),
                Some(line) if line.starts_with("- ") => text.clone(),
                Some(_) => return Err(io::Error::other("cordis.patch.yml is not in the expected form")),
            };
            replace(
                &patch,
                &format!("{}\n- insert:\n    - {DSH_ENTRY}\n      name: ./sidelingo.mjs\n", kept.trim_end()),
            )
        })
    }

    /// Runs one of the agent's own commands. Nothing when it fails or takes longer than a minute.
    fn run(&self, name: &str, args: &str) -> Option<()> {
        let mut command = Command::new(self.program(name)?);
        command.args(args.split(' ')).current_dir(&self.package);
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if let Ok(path) = env::join_paths(&self.programs) {
            command.env("PATH", path); // some of them are scripts that need Node.js
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = command.spawn().ok()?;
        for _ in 0..600 {
            if let Some(status) = child.try_wait().ok()? {
                return status.success().then_some(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
        None
    }
}

/// For the installer: connects every agent it finds and names the ones that work.
pub fn connect_all() -> String {
    let computer = Computer::this();
    let found = computer.agents(&BTreeSet::new());
    let usable = found.iter().filter(|agent| agent.state != State::Unsupported);
    let connected = usable.filter(|agent| computer.connect(agent.id).is_ok());
    connected.map(|agent| agent.name).collect::<Vec<_>>().join(", ")
}

/// Where to ask for an agent, or to read which ones work.
pub fn page(id: Option<&str>) -> String {
    let repository = "https://github.com/0xjojo1/SideLingo";
    match AGENTS.iter().find(|agent| Some(agent.id) == id) {
        Some(agent) => {
            format!("{repository}/issues/new?template=idea.yml&title=Support%20{}", agent.name.replace(' ', "%20"))
        }
        None => format!("{repository}#agents"),
    }
}

/// The value of a key in a table of a TOML file.
/// shortcut: understands only the way Codex itself writes them, use a TOML parser if more is needed.
fn toml_table(text: &str, table: &str, key: &str) -> Option<String> {
    let lines = text.lines().map(str::trim).skip_while(|line| *line != table).skip(1);
    let mut pairs = lines.take_while(|line| !line.starts_with('[')).filter_map(|line| line.split_once('='));
    pairs.find(|(name, _)| name.trim() == key).map(|(_, value)| value.trim().to_string())
}

/// Swaps the file in one step, so a crash cannot leave half of it. Links and permissions stay as they are.
fn replace(file: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(file.parent().unwrap())?;
    let file = fs::canonicalize(file).unwrap_or(file.to_path_buf());
    let draft = file.with_extension("sidelingo");
    if file.exists() {
        fs::copy(&file, &draft)?;
    }
    fs::write(&draft, text)?;
    fs::rename(draft, file)
}

fn read_or_empty(file: &Path) -> io::Result<String> {
    match fs::read_to_string(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        text => Ok(text.unwrap_or_default()),
    }
}

/// Adds the entry to the list at `path`. `empty` is what a new file starts with.
/// The file belongs to the user and may hold much more, so one that is not understood is left alone.
fn add_hook(file: &Path, empty: Value, path: &[&str], entry: Value) -> io::Result<()> {
    let text = read_or_empty(file)?;
    if text.contains(APP) {
        return Ok(());
    }
    let mut all = if text.trim().is_empty() { empty } else { serde_json::from_str(&text)? };
    let unknown = || io::Error::other("the file is not in the expected form");
    let mut at = &mut all;
    for (depth, name) in path.iter().enumerate() {
        let missing = if depth + 1 == path.len() { json!([]) } else { json!({}) };
        at = at.as_object_mut().ok_or_else(unknown)?.entry(*name).or_insert(missing);
    }
    at.as_array_mut().ok_or_else(unknown)?.push(entry);
    replace(file, &format!("{all:#}\n"))
}

fn add_kimi_hook(file: &Path) -> io::Result<()> {
    let text = read_or_empty(file)?;
    if text.contains(APP) {
        return Ok(());
    }
    // `hooks = […]` cannot be extended with `[[hooks]]`: Kimi Code would refuse the whole file.
    if text.lines().any(|line| line.split_once('=').is_some_and(|(key, _)| key.trim() == "hooks")) {
        return Err(io::Error::other("config.toml lists its hooks in another form"));
    }
    // JSON and TOML write such a text in the same way.
    let entry = format!("[[hooks]]\nevent = \"UserPromptSubmit\"\ncommand = {}\n", hook("kimi")["command"]);
    replace(file, &if text.is_empty() { entry } else { format!("{}\n\n{entry}", text.trim_end()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up computer in a folder of its own.
    fn computer(name: &str, files: &[(&str, &str)]) -> Computer {
        let home = env::temp_dir().join(format!("sidelingo-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        for (file, text) in files {
            fs::create_dir_all(home.join(file).parent().unwrap()).unwrap();
            fs::write(home.join(file), text).unwrap();
        }
        Computer { programs: vec![home.join("bin")], apps: vec![home.join("apps")], package: home.clone(), home }
    }

    fn states(computer: &Computer, heard: &[&'static str]) -> Vec<(&'static str, State)> {
        computer.agents(&heard.iter().copied().collect()).iter().map(|found| (found.id, found.state)).collect()
    }

    #[cfg(target_os = "macos")]
    const TRUSTED: &str =
        "[hooks.state.\"sidelingo@sidelingo:hooks/hooks.json:user_prompt_submit:0:0\"]\ntrusted_hash = \"sha256:1\"\n";

    #[test]
    fn a_settings_folder_alone_is_not_an_agent() {
        assert_eq!(
            states(&computer("leftover", &[(".cursor/hooks.json", "{}"), (".copilot/config.json", "{}")]), &[]),
            []
        );
    }

    #[test]
    #[cfg(unix)]
    fn tells_what_is_installed_connected_and_heard() {
        let plugin = "[plugins.\"sidelingo@sidelingo\"]\nenabled = true\n\n";
        let claude = r#"{"enabledPlugins": {"sidelingo@sidelingo": true}}"#;
        let here = computer(
            "states",
            &[
                ("bin/claude", ""),
                ("bin/codex", ""),
                ("bin/agy", ""),
                ("bin/zcode", ""),
                (".claude/settings.json", claude),
            ],
        );
        let codex = |text: &str| {
            fs::create_dir_all(here.home.join(".codex")).unwrap();
            fs::write(here.home.join(".codex/config.toml"), text).unwrap();
            states(&here, &["claude"])[1].1
        };
        assert_eq!(codex(&plugin.replace("true", "false")), State::Available);
        assert_eq!(codex(plugin), State::Trust);
        assert_eq!(codex(&format!("{plugin}{TRUSTED}")), State::Waiting);
        let hooks = here.home.join(".gemini/config/plugins/sidelingo/hooks.json");
        replace(&hooks, "{}").unwrap(); // `agy` writes no plugin.json next to it
        assert_eq!(states(&here, &[])[2], ("antigravity", State::Waiting));
        fs::remove_file(hooks).unwrap();
        assert_eq!(
            states(&here, &["claude"]),
            [
                ("claude", State::Heard),
                ("codex", State::Waiting),
                ("antigravity", State::Available),
                ("zcode", State::Unsupported)
            ]
        );
    }

    #[test]
    fn connecting_keeps_what_the_user_has() {
        #[cfg(unix)]
        use std::os::unix::fs::PermissionsExt;
        let desktop = r#"{"version": 1, "hooks": {"stop": [{"command": "mine"}], "afterFileEdit": []}, "own": 1}"#;
        let kimi = "default_model = \"k\"\n\n[[hooks]]\nevent = \"Stop\"\ncommand = \"mine\"";
        let here = computer(
            "connect",
            &[
                (".cursor/hooks.json", desktop),
                (".kimi-code/config.toml", kimi),
                (".dsh/profiles/web/cordis.patch.yml", "# mine\n[]\n"),
                (".dsh/profiles/desktop/cordis.patch.yml", "# mine\n- id: ui-chat\n  config: {}\n"),
            ],
        );
        #[cfg(unix)]
        let private = here.home.join(".kimi-code/config.toml");
        #[cfg(unix)]
        fs::set_permissions(&private, fs::Permissions::from_mode(0o600)).unwrap();

        // The first three install our plugin with their own commands.
        let ids: Vec<_> = AGENTS[3..].iter().filter(|agent| can_connect(agent)).map(|agent| agent.id).collect();
        for id in &ids {
            here.connect(id).unwrap();
        }
        assert_eq!(states(&here, &[]), ids.iter().map(|id| (*id, State::Waiting)).collect::<Vec<_>>());
        let files = [
            ".cursor/hooks.json",
            ".kimi-code/config.toml",
            ".qwen/settings.json",
            ".dsh/profiles/web/cordis.patch.yml",
        ];
        let before = files.map(|file| here.read(file));
        for id in &ids {
            here.connect(id).unwrap();
        }
        assert_eq!(files.map(|file| here.read(file)), before, "a second time changes nothing");

        let after: Value = serde_json::from_str(&before[0]).unwrap();
        assert_eq!(after["hooks"]["stop"], json!([{"command": "mine"}]));
        assert_eq!(after["hooks"]["beforeSubmitPrompt"].as_array().unwrap().len(), 1);
        assert_eq!(after.as_object().unwrap().keys().collect::<Vec<_>>(), ["version", "hooks", "own"]);
        assert!(before[1].starts_with(kimi));
        #[cfg(unix)]
        assert_eq!(fs::metadata(private).unwrap().permissions().mode() & 0o777, 0o600, "it holds the user's keys");
        let entry = "- insert:\n    - id: sidelingo\n      name: ./sidelingo.mjs\n";
        assert_eq!(before[3], format!("# mine\n{entry}"));
        assert_eq!(
            here.read(".dsh/profiles/desktop/cordis.patch.yml"),
            format!("# mine\n- id: ui-chat\n  config: {{}}\n{entry}")
        );
    }

    #[test]
    fn antigravity_works_without_its_command() {
        let folder = ".gemini/config/plugins/sidelingo";
        let app =
            if cfg!(windows) { "apps/Antigravity/Antigravity.exe" } else { "apps/Antigravity.app/Contents/Info.plist" };
        let mut here = computer("desktop", &[(app, "")]);
        here.package = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        assert_eq!(states(&here, &[]), [("antigravity", State::Available)]);
        here.connect("antigravity").unwrap();
        assert_eq!(states(&here, &[]), [("antigravity", State::Waiting)]);
        let manifest = include_str!("../../plugin/.antigravity-plugin/plugin.json");
        assert_eq!(here.read(&format!("{folder}/hooks.json")), include_str!("../../plugin/hooks.json"));
        assert_eq!(here.read(&format!("{folder}/plugin.json")), manifest);
        assert_eq!(here.read(&format!("{folder}/.antigravity-plugin/plugin.json")), manifest);

        // An older copy is replaced, and a missing root plugin.json is noticed and repaired.
        fs::write(here.home.join(folder).join("hooks.json"), "{}").unwrap();
        fs::remove_file(here.home.join(folder).join("plugin.json")).unwrap();
        assert_eq!(states(&here, &[]), [("antigravity", State::Available)]);
        here.connect("antigravity").unwrap();
        assert_eq!(states(&here, &[]), [("antigravity", State::Waiting)]);
        assert_eq!(here.read(&format!("{folder}/hooks.json")), include_str!("../../plugin/hooks.json"));
        assert_eq!(here.read(&format!("{folder}/plugin.json")), manifest);
        assert_eq!(here.read(&format!("{folder}/.antigravity-plugin/plugin.json")), manifest);
    }

    #[test]
    fn git_bash_never_starts_cmd() {
        for id in ["codebuddy", "devin"] {
            assert!(!windows_hook(id).to_string().contains("cmd"), "{id}");
        }
    }

    #[test]
    fn a_file_that_is_not_understood_is_left_alone() {
        for (id, file, text) in [
            ("grok", ".cursor/hooks.json", "{ // my notes\n}"),
            ("grok", ".cursor/hooks.json", r#"{"hooks": []}"#),
            ("qwen", ".qwen/settings.json", r#"{"hooks": {"UserPromptSubmit": {}}}"#),
            ("kimi", ".kimi-code/config.toml", "hooks = []\n"),
            ("dsh", ".dsh/profiles/web/cordis.patch.yml", "[{id: ui-chat}]\n"),
            ("droid", ".factory/settings.json", r#"{"hooks": {"UserPromptSubmit": []}}"#),
            ("droid", ".factory/hooks/hooks.json", "{}"),
        ] {
            let here = computer("strange", &[(file, text)]);
            assert_eq!(here.connect(id), Err(Failure::AgentFailed), "{id}");
            assert_eq!(here.read(file), text);
            assert!(!here.home.join(".factory/hooks.json").exists());
        }
        assert_eq!(computer("new", &[]).connect("dsh"), Err(Failure::AgentFailed));
        assert_eq!(computer("new", &[]).connect("zcode"), Err(Failure::AgentFailed));
    }

    #[test]
    fn only_known_agents_reach_the_browser() {
        assert!(page(Some("kiro")).ends_with("title=Support%20Kiro"));
        assert_eq!(page(Some("x\" & calc")), page(None));
    }
}
