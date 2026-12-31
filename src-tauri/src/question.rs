//! Turns a raw hook event into the plain words worth translating, or nothing.
use regex::Regex;
use serde::Deserialize;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

#[derive(Debug, PartialEq)]
pub struct Question {
    pub id: String,
    pub text: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum HookEvent {
    ClaudeOrCodex {
        hook_event_name: String,
        prompt: String,
        session_id: String,
        #[serde(alias = "turn_id")] // Codex
        prompt_id: String, // Claude Code
    },
    #[serde(rename_all = "camelCase")]
    Antigravity {
        hook_event_name: String,
        last_user_input: String,
        conversation_id: String,
        root_conversation_id: Option<String>,
    },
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
    pub fn from_hook(json: &[u8], native: &str) -> Option<Self> {
        let (session, turn, prompt) = match serde_json::from_slice(json).ok()? {
            HookEvent::ClaudeOrCodex { hook_event_name, prompt, session_id, prompt_id }
                if hook_event_name == "UserPromptSubmit" =>
            {
                (session_id, prompt_id, prompt)
            }
            // Fires before every model call, so the turn is told apart by what was asked.
            HookEvent::Antigravity { hook_event_name, last_user_input, conversation_id, root_conversation_id }
                if hook_event_name == "PreInvocation"
                    && root_conversation_id.as_ref().is_none_or(|root| root.is_empty() || *root == conversation_id) =>
            {
                let mut hash = DefaultHasher::new();
                last_user_input.hash(&mut hash);
                (conversation_id, hash.finish().to_string(), user_request(&last_user_input).to_string())
            }
            _ => return None,
        };
        Some(Self { id: format!("{session}/{turn}"), text: clean(&prompt, native)? })
    }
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
    let text = CODE_BLOCK.replace_all(prompt, " ");
    let text = without_tagged_blocks(&text);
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
        let close = format!("</{}>", &tag[1]);
        match out[open.end..].find(&close) {
            Some(at) => {
                let end = open.end + at + close.len();
                out.replace_range(open.start..end, " ");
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

    fn event(value: serde_json::Value) -> Vec<u8> {
        value.to_string().into_bytes()
    }

    #[test]
    fn reads_both_clients() {
        let claude = json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt_id": "p", "prompt": "为什么这么慢"});
        let codex =
            json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "turn_id": "t", "prompt": "为什么这么慢"});
        assert_eq!(Question::from_hook(&event(claude), "zh").unwrap().id, "s/p");
        assert_eq!(Question::from_hook(&event(codex), "zh").unwrap().id, "s/t");
    }

    #[test]
    fn reads_antigravity_once_per_question() {
        let call = |n: u32, input: &str| {
            Question::from_hook(
                &event(
                    json!({"hookEventName": "PreInvocation", "conversationId": "c", "rootConversationId": "c", "invocationNum": n, "lastUserInput": input}),
                ),
                "zh",
            )
        };
        let first = call(0, "为什么这么慢").unwrap();
        assert_eq!(first.text, "为什么这么慢");
        assert_eq!(call(1, "为什么这么慢").unwrap().id, first.id);
        assert_ne!(call(0, "那先加个索引").unwrap().id, first.id);
        let wrapped =
            "<USER_REQUEST>\n为什么这么慢\n</USER_REQUEST><ADDITIONAL_METADATA>现在的时间是</ADDITIONAL_METADATA>";
        assert_eq!(call(0, wrapped).unwrap().text, "为什么这么慢");
        let subagent = json!({"hookEventName": "PreInvocation", "conversationId": "c2", "rootConversationId": "c", "lastUserInput": "检查一下所有的测试"});
        assert_eq!(Question::from_hook(&event(subagent), "zh"), None);
    }

    #[test]
    fn ignores_other_events_and_broken_input() {
        for bad in [
            event(json!({"hook_event_name": "Stop", "prompt_id": "p", "last_assistant_message": "已经修好了"})),
            event(json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt": "没有编号的提问"})),
            b"not json".to_vec(),
            vec![],
        ] {
            assert_eq!(Question::from_hook(&bad, "zh"), None);
        }
    }

    #[test]
    fn keeps_only_the_users_words() {
        for (prompt, expected) in [
            ("看看这段代码哪里会泄漏\n```js\nleak()\n```\n我怀疑是定时器", "看看这段代码哪里会泄漏 我怀疑是定时器"),
            ("<system-reminder>内部提示不要翻译</system-reminder>帮我改一下按钮", "帮我改一下按钮"),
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
