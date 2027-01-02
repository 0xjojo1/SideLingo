//! Turns a raw hook event into the plain words worth translating, or nothing.
use regex::Regex;
use serde_json::Value;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

/// A question as the agent passed it on, before anything is taken out.
#[derive(Debug, PartialEq)]
pub struct Question {
    pub agent: &'static str,
    /// The same for a repeated event. Some agents give none, but they send every question just once.
    pub id: Option<String>,
    pub prompt: String,
}

macro_rules! re {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
    };
}
re!(SLASH_COMMAND, r"^/[A-Za-z]");
re!(CODE_BLOCK, r"(?s)```.*?(```|$)");
re!(OPEN_TAG, r"<([A-Za-z][A-Za-z0-9_-]*)[^<>]*>");
re!(URL, r"https?://[^\s\p{Han}，。；）]+");
re!(QUOTED_PATH, r#"@?"[^"\n]*[/\\][^"\n]*""#);
re!(PATH, r"@?(?:[A-Za-z]:)?[A-Za-z0-9_.~-]*(?:[/\\][A-Za-z0-9_.@-]+){2,}[/\\]?");
re!(SPACES, r"\s+");
// `(?-u:\b)` so that a key glued to Chinese text ("这个sk-…") still counts as starting a word.
re!(
    KEY_PREFIX,
    r"(?-u:\b)(?:(?:sk|pk|rk|ghp|gho|ghs|hf|xox[a-z]|glpat|github_pat)[-_][A-Za-z0-9_-]{8,}|(?:AKIA|AIza|eyJ)[A-Za-z0-9_-]{12,})"
);
re!(PRIVATE_KEY, r"-----BEGIN [A-Z ]*PRIVATE KEY");
re!(
    NAMED_SECRET,
    r#"(?i)(?:password|passwd|pwd|secret|token|api[ _-]?key|密码|口令|密钥|令牌)["']?\s*(?:是|为|[:=：])\s*["']?[!-~]{6,}"#
);
// "is" also starts ordinary sentences ("the password is incorrect"), so what follows has to look like a secret.
re!(
    SPOKEN_SECRET,
    r#"(?i)(?:password|passwd|pwd|secret|token|api[ _-]?key)\s+is\s+(?:["'`][!-~]{6,}|[!-~]*(?:[a-z][!-~]*[0-9]|[0-9][!-~]*[a-z]|[0-9]{4}))"#
);
re!(LONG_NUMBER, r"[0-9]{15,}");
re!(LONG_RUN, r"[A-Za-z0-9+_=-]{32,}");

impl Question {
    /// Reads what `hook::forward` sent: the name the hook was given, a line break and the event.
    pub fn from_hook(message: &[u8]) -> Option<Self> {
        // The hook may be from an older copy of the app, which sent only the event.
        let (name, event) = match message.iter().position(|byte| *byte == b'\n') {
            Some(end) if !message.starts_with(b"{") => (&message[..end], &message[end + 1..]),
            _ => (&message[..0], message),
        };
        // Grok Build's desktop app uses PowerShell on Windows, which puts one or two byte order marks first.
        let event = &event[event.iter().position(|byte| *byte == b'{')?..];
        let event: Value = serde_json::from_slice(event).ok()?;
        if event["hookEventName"] == "PreInvocation" {
            return Self::from_antigravity(&event);
        }
        let text =
            |fields: &[&str]| fields.iter().find_map(|field| event[*field].as_str()).filter(|text| !text.is_empty());
        let agent = match crate::agents::known(name) {
            Some(agent) => agent,
            // Claude Code and Codex share a hook that does not say whose it is, and Grok Build runs Claude Code's too.
            None if event["hookEventName"].is_string() => "grok",
            None if event["turn_id"].is_string() => "codex",
            None => "claude",
        };
        if !matches!(text(&["hook_event_name"])?, "UserPromptSubmit" | "beforeSubmitPrompt") {
            return None;
        }
        let session = text(&["session_id", "conversation_id"])?;
        // Claude Code and others, Codex, Grok Build in the terminal, its desktop app, Copilot
        let turn = text(&["prompt_id", "turn_id", "promptId", "generation_id", "timestamp"]);
        if turn.is_none() && name.is_empty() {
            return None;
        }
        let prompt = match &event["prompt"] {
            Value::String(prompt) => prompt.clone(),
            // Kimi Code and DeepSeek Harness send the text and the pictures as a list.
            Value::Array(parts) => parts.iter().filter_map(|part| part["text"].as_str()).collect::<Vec<_>>().join("\n"),
            _ => return None,
        };
        // What is asked while the agent works belongs to the same turn, so the turn alone does not tell questions apart.
        Some(Self { agent, id: turn.map(|turn| format!("{session}/{turn}/{}", hash(&prompt))), prompt })
    }

    /// Fires before every model call, so the turn is told apart by what was asked.
    fn from_antigravity(event: &Value) -> Option<Self> {
        let (input, conversation) = (event["lastUserInput"].as_str()?, event["conversationId"].as_str()?);
        let root = event["rootConversationId"].as_str().unwrap_or_default();
        if !(root.is_empty() || root == conversation) {
            return None;
        }
        let id = Some(format!("{conversation}/{}", hash(input)));
        Some(Self { agent: "antigravity", id, prompt: user_request(input).to_string() })
    }
}

fn hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// Antigravity's own logs keep the typed words inside this tag, next to metadata.
fn user_request(input: &str) -> &str {
    let inner = input.split_once("<USER_REQUEST>").and_then(|(_, rest)| rest.split_once("</USER_REQUEST>"));
    inner.map_or(input, |(request, _)| request)
}

/// Returns nothing when there is no safe or useful text left.
pub fn clean(prompt: &str, native: &str) -> Option<String> {
    let prompt = prompt.trim();
    if SLASH_COMMAND.is_match(prompt) {
        return None;
    }
    // Before code blocks, as an unclosed one inside a paste would take the closing tag with it.
    let text = without_tagged_blocks(prompt);
    let text = CODE_BLOCK.replace_all(&text, " ");
    let text = URL.replace_all(&text, "URL");
    // After the parts that are never sent, whose ids look like keys. Before paths, which could cut a key in two.
    if contains_secret(&text) {
        return None;
    }
    let text = QUOTED_PATH.replace_all(&text, " ");
    let text = PATH.replace_all(&text, " ").replace('`', "");
    let text = SPACES.replace_all(text.trim(), " ");
    is_native(&text, native).then(|| text.chars().take(600).collect())
}

/// Text the client or a paste wrapped in tags is not something the user said.
fn without_tagged_blocks(text: &str) -> String {
    let mut out = text.to_string();
    let mut from = 0;
    while let Some(tag) = OPEN_TAG.captures_at(&out, from) {
        let open = tag.get(0).unwrap().range();
        // Claude Code repeats the id in the closing tag: `<pasted_content id="0b73">…</pasted_content id="0b73">`.
        let closes = [format!("</{}", &tag[0][1..]), format!("</{}>", &tag[1])];
        let rest = &out[open.end..];
        match closes.iter().find_map(|close| Some(rest.find(close)? + close.len())) {
            Some(len) => {
                out.replace_range(open.start..open.end + len, " ");
                from = open.start;
            }
            None => from = open.end,
        }
    }
    out
}

fn contains_secret(text: &str) -> bool {
    [&KEY_PREFIX, &PRIVATE_KEY, &NAMED_SECRET, &SPOKEN_SECRET, &LONG_NUMBER].iter().any(|re| re.is_match(text))
        // Any long run mixing letters and digits may be a key. Commit hashes go too, which is fine.
        || LONG_RUN.find_iter(text).any(|run| {
            let run = run.as_str();
            run.contains(|c: char| c.is_ascii_digit()) && run.contains(|c: char| c.is_ascii_alphabetic())
        })
}

/// Enough text in the user's own script. Shorter bits ("继续", "ok") repeat all day and teach nothing.
/// shortcut: languages that share the Latin alphabet are not told apart, add detection if that matters.
fn is_native(text: &str, native: &str) -> bool {
    let count = |test: fn(char) -> bool| text.chars().filter(|c| test(*c)).count();
    let kana = count(|c| matches!(c, '\u{3040}'..='\u{30ff}'));
    let han = count(|c| matches!(c, '\u{3400}'..='\u{9fff}'));
    match native {
        "zh" | "zh-Hant" => han >= 4 && kana == 0,
        "ja" => kana >= 1 && kana + han >= 4,
        "ko" => count(|c| matches!(c, '\u{ac00}'..='\u{d7af}')) >= 4,
        "ru" => count(|c| matches!(c, '\u{0400}'..='\u{04ff}')) >= 8,
        "ar" => count(|c| matches!(c, '\u{0600}'..='\u{06ff}')) >= 8,
        "th" => count(|c| matches!(c, '\u{0e00}'..='\u{0e7f}')) >= 8,
        _ => han + kana == 0 && count(|c| c.is_alphabetic()) >= 12,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn asked(hook: &str, event: Value) -> Option<Question> {
        Question::from_hook(format!("{hook}\n{event}").as_bytes())
    }

    #[test]
    fn reads_every_agent() {
        let grok = json!({"hookEventName": "user_prompt_submit", "hook_event_name": "UserPromptSubmit", "sessionId": "s", "session_id": "s", "promptId": "p", "timestamp": "2026-12-31T14:06:37Z", "prompt": "为什么这么慢"});
        let desktop = json!({"hook_event_name": "beforeSubmitPrompt", "conversation_id": "s", "generation_id": "p", "prompt": "为什么这么慢", "attachments": []});
        let copilot = json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "timestamp": "p", "prompt": "为什么这么慢"});
        for (hook, agent, event) in [
            (
                "",
                "claude",
                json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt_id": "p", "prompt": "为什么这么慢"}),
            ),
            (
                "",
                "codex",
                json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "turn_id": "p", "prompt": "为什么这么慢"}),
            ),
            ("grok", "grok", grok.clone()),
            ("", "grok", grok),
            ("grok", "grok", desktop),
            ("copilot", "copilot", copilot),
        ] {
            let id = Some(format!("s/p/{}", hash("为什么这么慢")));
            let expected = Some(Question { agent, id, prompt: "为什么这么慢".into() });
            if hook.is_empty() {
                assert_eq!(Question::from_hook(event.to_string().as_bytes()), expected, "from an older hook");
            }
            for marks in ["\u{feff}", "\u{feff}\u{feff}"] {
                let message = format!("{hook}\n{marks}{event}\r\n");
                assert_eq!(Question::from_hook(message.as_bytes()), expected, "from PowerShell");
            }
            assert_eq!(asked(hook, event), expected);
        }
        let parts = json!([{"type": "text", "text": "为什么"}, {"type": "image"}, {"type": "text", "text": "这么慢"}]);
        let kimi = asked("kimi", json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt": parts}));
        assert_eq!(kimi, Some(Question { agent: "kimi", id: None, prompt: "为什么\n这么慢".into() }));
    }

    #[test]
    fn tells_apart_what_is_asked_in_one_turn() {
        for turn in ["prompt_id", "turn_id"] {
            let ask = |prompt: &str| {
                asked(
                    "",
                    json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", turn: "p", "prompt": prompt}),
                )
                .unwrap()
                .id
            };
            assert_ne!(ask("为什么这么慢"), ask("那先加个索引"), "{turn}");
            assert_eq!(ask("为什么这么慢"), ask("为什么这么慢"), "{turn}");
        }
    }

    #[test]
    fn reads_antigravity_once_per_question() {
        let call = |n: u32, input: &str| {
            asked(
                "antigravity",
                json!({"hookEventName": "PreInvocation", "conversationId": "c", "rootConversationId": "c", "invocationNum": n, "lastUserInput": input}),
            )
        };
        let first = call(0, "为什么这么慢").unwrap();
        assert_eq!(first.prompt, "为什么这么慢");
        assert_eq!(call(1, "为什么这么慢").unwrap().id, first.id);
        assert_ne!(call(0, "那先加个索引").unwrap().id, first.id);
        let wrapped =
            "<USER_REQUEST>\n为什么这么慢\n</USER_REQUEST><ADDITIONAL_METADATA>现在的时间是</ADDITIONAL_METADATA>";
        assert_eq!(call(0, wrapped).unwrap().prompt.trim(), "为什么这么慢");
        let subagent = json!({"hookEventName": "PreInvocation", "conversationId": "c2", "rootConversationId": "c", "lastUserInput": "检查一下所有的测试"});
        assert_eq!(asked("antigravity", subagent), None);
    }

    #[test]
    fn ignores_other_events_and_broken_input() {
        let stop = json!({"hook_event_name": "Stop", "session_id": "s", "prompt_id": "p", "prompt": "已经修好了"});
        assert_eq!(asked("", stop), None);
        let unnumbered = json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt": "没有编号的提问"});
        assert_eq!(asked("", unnumbered), None);
        for bad in ["", "\n", "kimi", "kimi\nnot json", "\n[]"] {
            assert_eq!(Question::from_hook(bad.as_bytes()), None);
        }
    }

    #[test]
    fn keeps_only_the_users_words() {
        for (prompt, expected) in [
            ("看看这段代码哪里会泄漏\n```js\nleak()\n```\n我怀疑是定时器", "看看这段代码哪里会泄漏 我怀疑是定时器"),
            ("<system-reminder>内部提示不要翻译</system-reminder>帮我改一下按钮", "帮我改一下按钮"),
            (
                "<pasted_content id=\"0b73\">\n别人写的</pasted_content>还没完\n</pasted_content id=\"0b73\">\n这个怎么看",
                "这个怎么看",
            ),
            (
                "<pasted_content id=\"0b73\">\n别人的日志\n```\n没贴完\n</pasted_content id=\"0b73\">\n这个怎么看",
                "这个怎么看",
            ),
            ("把 Vec<String> 换成切片可以吗", "把 Vec<String> 换成切片可以吗"),
            ("看下 /Users/me/app/src/a.ts为什么报错", "看下 为什么报错"),
            (r"看下 C:\work\app\a.ts 为什么报错", "看下 为什么报错"),
            ("@\"/Users/me/下载/需求.md\" 这个想法怎么样", "这个想法怎么样"),
            ("打开https://example.com/a?b=1，看看哪里不对", "打开URL，看看哪里不对"),
            ("这个 `useEffect` 为啥执行两次", "这个 useEffect 为啥执行两次"),
        ] {
            assert_eq!(clean(prompt, "zh").as_deref(), Some(expected));
        }
    }

    #[test]
    fn skips_what_is_not_worth_learning() {
        for prompt in ["/loop 每五分钟检查一次部署", "继续", "fix the login bug please", "```\n只有代码块里有中文\n```"]
        {
            assert_eq!(clean(prompt, "zh"), None, "{prompt}");
        }
    }

    #[test]
    fn drops_the_whole_message_when_it_may_hold_a_secret() {
        for prompt in [
            "用这个 key 调接口 sk-test_abcdefgh12345678",
            "这个sk-test_abcdefgh12345678能用吗",
            "数据库密码是 hunter2hunter2 帮我连上",
            "api_key=\"abc123def456\" 为什么报错",
            "这个令牌 a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6 过期了吗",
            "我的卡号 6222020000000000000 帮我填进去",
            "AKIAIOSFODNN7EXAMPLE 这个账号没有权限", // the example key from the AWS docs, privacy-ok
            "这个 Ab1Ab1Ab1Ab1Ab1Ab1Ab1Ab1Ab1+Cd2Cd/x/y+zz 过期了吗", // removing paths would leave half of it
        ] {
            assert_eq!(clean(prompt, "zh"), None, "{prompt}");
        }
        for prompt in [
            "my password is hunter2secret please log in",
            "the api key is \"abcdefgh\" can you try it",
            "the password is 123456 for the test account",
        ] {
            assert_eq!(clean(prompt, "en"), None, "{prompt}");
        }
        assert!(clean("why does it say the password is incorrect", "en").is_some());
        assert!(clean("the token is expired, please refresh it", "en").is_some());
    }

    #[test]
    fn ids_in_removed_parts_do_not_drop_the_message() {
        let id = "3f2b8c1e-77aa-4d0e-9b1c-5e2f6a7d8c90";
        for wrapped in [
            format!("```\nrequest {id} failed\n```"),
            format!("<pasted id=\"{id}\">request {id} failed</pasted>"),
            format!("https://example.com/runs/{id}"),
        ] {
            assert!(clean(&format!("帮我看看这个报错 {wrapped}"), "zh").is_some(), "{wrapped}");
            assert_eq!(clean(&format!("数据库密码是 hunter2hunter2 {wrapped}"), "zh"), None, "{wrapped}");
        }
    }

    #[test]
    fn follows_the_native_language() {
        assert!(clean("why is this endpoint so slow", "en").is_some());
        assert!(clean("为什么这个接口这么慢", "en").is_none());
        assert!(clean("このボタンが動かない", "ja").is_some());
        assert!(clean("为什么这个接口这么慢", "ja").is_none());
        assert!(clean("이 버튼이 안 눌려요", "ko").is_some());
    }
}
