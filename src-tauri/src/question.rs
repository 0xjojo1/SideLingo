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
re!(LATIN, r"[\p{Latin}&&\p{L}]");
re!(SIMPLIFIED, r"[这个为么请帮检两档错还删试开关说写码运账号发应动过让从现对吗该学体转换简读设处页显报问题]");
re!(TRADITIONAL, r"[這個為麼請幫檢兩檔錯還刪試開關說寫碼運帳號發應動過讓從現對嗎該學體轉換簡讀設處頁顯報問題]");
re!(
    LOG,
    r"(?x)^(?:
        (?:Uncaught\s+(?:\(in\s+promise\)\s+)?)?[\w.]*(?:Error|Exception|Warning): | Traceback\s+\(most\s+recent\s+call\s+last\):
        | (?:\[?\d{4}-\d\d-\d\d[T\x20]\d\d:\d\d:\d\d\S*\s+)? \[?(?:TRACE|DEBUG|INFO|WARN(?:ING)?|ERROR|FATAL)\b
        | (?:error|warning)(?:\[E\d+\])?: | npm\s+ERR!
    )"
);
re!(CODE_BLOCK, r"(?s)```.*?(```|$)");
re!(OPEN_TAG, r"<([A-Za-z][A-Za-z0-9_-]*)[^<>]*>");
re!(URL, r"https?://[^\s\p{Han}，。；）]+");
re!(QUOTED_PATH, r#"@?"[^"\n]*[/\\][^"\n]*""#);
re!(PATH, r"@?(?:[A-Za-z]:)?[A-Za-z0-9_.~-]*(?:[/\\][A-Za-z0-9_.@-]+){2,}[/\\]?");
re!(SPACES, r"\s+");
re!(QUOTE, r#"["“„][^"“”]*["”“]|「[^」]*」|«[^»]*»"#);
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

#[derive(Debug, PartialEq)]
pub enum Action {
    Translate,
    Correct,
}

/// A declined or pasted correction must never go out as a translation.
pub fn prepare(prompt: &str, native: &str, target: &str, correct: bool) -> Option<(String, Action)> {
    let text = said(prompt, " ")?;
    match classify(&text, native, target)? {
        Action::Translate => Some((text.chars().take(600).collect(), Action::Translate)),
        Action::Correct if correct => {
            // A missing file name would look like a mistake.
            let text = if prompt.contains(['/', '\\']) { said(prompt, " FILE ")? } else { text };
            (text.chars().count() <= 240).then_some((text, Action::Correct))
        }
        Action::Correct => None,
    }
}

/// The user's own words, with `path` in place of every file path. Nothing for a command or a possible secret.
fn said(prompt: &str, path: &str) -> Option<String> {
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
    let text = QUOTED_PATH.replace_all(&text, path);
    let text = PATH.replace_all(&text, path).replace('`', "");
    (!LOG.is_match(text.trim_start())).then(|| SPACES.replace_all(text.trim(), " ").trim().to_string())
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

pub fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{9fff}')
}

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}')
}

/// Whether a letter belongs to it, and how many of them are worth learning from.
type Script = (fn(char) -> bool, usize);

/// Nothing for a language that is written in Latin letters.
fn script(code: &str) -> Option<Script> {
    Some(match code {
        "zh" | "zh-Hant" => (is_han, 4),
        "ja" => (|c| is_han(c) || is_kana(c), 4),
        "ko" => (|c| matches!(c, '\u{ac00}'..='\u{d7af}'), 4),
        "ru" => (|c| matches!(c, '\u{0400}'..='\u{04ff}'), 8),
        "ar" => (|c| matches!(c, '\u{0600}'..='\u{06ff}'), 8),
        "th" => (|c| matches!(c, '\u{0e00}'..='\u{0e7f}'), 8),
        _ => return None,
    })
}

/// Something in the script of this language and enough said. Shorter bits ("继续", "ok") repeat all day and teach nothing.
fn is_in(text: &str, code: &str) -> bool {
    let kana = text.contains(is_kana);
    let Some((own, least)) = script(code) else {
        return !kana && !text.contains(is_han) && LATIN.find_iter(text).take(12).count() == 12;
    };
    // Chinese and Japanese share characters, but only Japanese has kana.
    if matches!(code, "zh" | "zh-Hant" | "ja") && kana != (code == "ja") {
        return false;
    }
    // Learners mix languages ("fix the login bug 谢谢"), so each word in another script counts like one character.
    let others = text.split(|c: char| c.is_whitespace() || own(c)).filter(|word| word.contains(char::is_alphabetic));
    let written = text.chars().filter(|c| own(*c)).count();
    written > 0 && written + others.count() >= least
}

/// Words that are in most messages and tell the languages with Latin letters apart.
const COMMON: [(&str, &str); 7] = [
    (
        "en",
        "the a is are this that it to and of for with why what how can please not does my you from but when if add fix",
    ),
    (
        "fr",
        "le la les un une des du de et est pas pour dans que qui pourquoi ce cette avec sur je tu il ne c l d ça si",
    ),
    ("de", "der die das den dem ein eine und ist nicht mit für auf warum ich du es zu von im bitte noch mal wie weil"),
    ("es", "el la los las un una y es no de que por para con en se lo del al qué cómo está mi pero porque hay si"),
    ("pt", "o a os as um uma e é não de que por para com em no na do da está tá isso eu você porque se ao mais"),
    ("it", "il lo la i gli le un una e è non di che per con in del della perché sono questo questa mi si ci se ho"),
    ("vi", "và là không có này cho của được tôi trong với đi thế nào lại một các sao khi thì mình vẫn rồi vì quá"),
];

/// How many of the words are common ones of this language.
fn common(text: &str, code: &str) -> usize {
    let Some((_, list)) = COMMON.iter().find(|(each, _)| *each == code) else { return 0 };
    let text = text.to_lowercase();
    text.split(|c: char| !c.is_alphabetic()).filter(|word| list.split(' ').any(|each| each == *word)).count()
}

/// Native and mixed questions get a translation. When the scripts overlap, the service can check our guess.
fn classify(text: &str, native: &str, target: &str) -> Option<Action> {
    use Action::{Correct, Translate};
    let ours = is_in(text, native).then_some(Translate);
    if !is_in(text, target) {
        return ours;
    }
    if matches!((native, target), ("zh", "zh-Hant") | ("zh-Hant", "zh")) {
        let own = if native == "zh" { &SIMPLIFIED } else { &TRADITIONAL };
        return if own.is_match(text) { ours } else { Some(Correct) };
    }
    match (script(native), script(target)) {
        (None, None) => {
            let (own, learned) = (common(text, native), common(text, target));
            if native != "en" && target != "en" && common(text, "en") > own.max(learned) {
                return None;
            }
            // A shared alphabet alone is not enough evidence to send a translation.
            if learned >= own { Some(Correct) } else { ours }
        }
        (Some(_), _) if ours.is_some() => ours,
        (_, Some((learned, _))) => {
            // "fix the 로그인 bug please" is not Korean yet.
            let (theirs, others): (Vec<&str>, _) = text.split_whitespace().partition(|word| word.contains(learned));
            if theirs.len() >= others.len() { Some(Correct) } else { ours }
        }
        (Some((own, _)), None) => {
            (!text.contains(own) && (target == "en" || common(text, target) > common(text, "en"))).then_some(Correct)
        }
    }
}

/// Whether a note is in the user's own language, apart from the words it quotes.
pub fn is_note_in(note: &str, native: &str, target: &str) -> bool {
    let note = QUOTE.replace_all(note, " ");
    let count = |test: fn(char) -> bool| note.chars().filter(|c| test(*c)).count();
    match script(native) {
        Some((own, _)) if native == "ja" => count(own) > 2 && count(is_kana) > 0,
        Some((own, _)) => count(own) > 2 && count(own) > count(is_kana),
        None => {
            let own = common(&note, native);
            LATIN.find_iter(&note).count() > 8
                && own > common(&note, target)
                && (native == "en" || own > common(&note, "en"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{Correct, Translate};
    use serde_json::json;

    fn clean(prompt: &str, native: &str) -> Option<String> {
        let target = if native == "en" { "zh" } else { "en" };
        prepare(prompt, native, target, false).map(|(text, _)| text)
    }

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
        for prompt in [
            "/loop 每五分钟检查一次部署",
            "继续",
            "提交 commit",
            "继续 `some_function_name`",
            "fix the login bug please",
            "```\n只有代码块里有中文\n```",
        ] {
            assert_eq!(clean(prompt, "zh"), None, "{prompt}");
        }
    }

    #[test]
    fn takes_a_message_mixed_with_another_language() {
        for (prompt, native) in [
            ("fix the login bug 谢谢", "zh"),
            ("The API is slow，是不是缺索引", "zh"),
            ("fix the login bug お願い", "ja"),
            ("fix the login bug 부탁", "ko"),
            ("fix the login bug спасибо", "ru"),
        ] {
            assert_eq!(clean(prompt, native).as_deref(), Some(prompt));
        }
        assert_eq!(clean("fix the login bug お願い", "zh"), None);
    }

    #[test]
    fn only_translates_native_or_mixed_questions_without_opt_in() {
        let ask = |prompt: &str, correct| prepare(prompt, "fr", "en", correct);
        let english = "Why this API so slow?";
        assert_eq!(ask(english, false), None);
        assert_eq!(ask(english, true), Some((english.into(), Correct)));
        assert_eq!(prepare(english, "fr", "pt", true), None);
        assert_eq!(ask("fix login bug pls", false), None);
        assert_eq!(prepare("La aplicación falla", "fr", "es", false), None);
        assert_eq!(prepare("Add a login button", "en", "pt", false), Some(("Add a login button".into(), Translate)));
        assert_eq!(prepare("Create a login button", "en", "pt", true), Some(("Create a login button".into(), Correct)));
        assert_eq!(ask(&"why is it slow? ".repeat(16), true), None);
        assert_eq!(prepare("請幫我檢查這個兩個檔案", "zh", "zh-Hant", false), None);
        for correct in [true, false] {
            let french = "Pourquoi cette API est si lente ?";
            assert_eq!(ask(french, correct), Some((french.into(), Translate)));
            let mixed = "fix the login bug 谢谢";
            assert_eq!(prepare(mixed, "zh", "en", correct), Some((mixed.into(), Translate)));
        }
    }

    fn to_correct(prompt: &str, native: &str, target: &str) -> Option<String> {
        prepare(prompt, native, target, true).and_then(|(text, action)| (action == Correct).then_some(text))
    }

    #[test]
    fn finds_what_is_written_in_the_language_to_learn() {
        for (prompt, native, target) in [
            ("Why this API so slow?", "zh", "en"),
            ("fix login bug pls", "zh", "en"),
            ("請幫我檢查這個兩個檔案", "zh", "zh-Hant"),
            ("请帮我检查这个两个文件", "zh-Hant", "zh"),
            ("このAPIは遅いだから、キャッシュを追加して", "zh", "ja"),
            ("このAPIは遅いだから、キャッシュを追加して", "en", "ja"),
            ("请帮我检查一下这个两个文件", "en", "zh"),
            ("请帮我检查一下这个两个文件", "ja", "zh"),
            ("이 버튼이 안 눌러요", "zh", "ko"),
            ("이 API의 useEffect가 두 번 실행돼요", "en", "ko"),
            ("Почему этот кнопка не работает?", "zh", "ru"),
        ] {
            assert_eq!(to_correct(prompt, native, target).as_deref(), Some(prompt), "{native} {target}");
        }
        for (prompt, native, target) in [
            ("为什么这个接口这么慢", "zh", "en"),
            ("为什么这个接口这么慢", "zh", "ja"),
            ("为什么这个接口这么慢", "zh", "zh-Hant"),
            ("為什麼這個介面這麼慢", "zh-Hant", "zh"),
            ("fix the login bug 谢谢", "zh", "en"),
            ("이 버튼이 안 눌러요 谢谢", "zh", "ko"),
            ("fix the 로그인 bug please", "en", "ko"),
            ("fix the login bug please", "zh", "fr"),
            ("why is this so slow", "en", "ja"),
            ("ok go on", "zh", "en"),
            ("/review this change please", "zh", "en"),
            ("my password is hunter2secret please log in", "zh", "en"),
        ] {
            assert_eq!(to_correct(prompt, native, target), None, "{native} {target}: {prompt}");
        }
        assert_eq!(to_correct(&"why is it so slow ".repeat(20), "zh", "en"), None, "long ones are pasted");
        let path = "Can you look at src/app/main.ts why it fail";
        assert_eq!(to_correct(path, "zh", "en").as_deref(), Some("Can you look at FILE why it fail"));
    }

    #[test]
    fn skips_other_scripts_and_logs_but_keeps_questions_about_errors() {
        for prompt in [
            "Почему эта кнопка не работает?",
            "이 버튼이 동작하지 않는 이유는?",
            "لماذا لا يعمل هذا الزر؟",
            "ทำไมปุ่มนี้ไม่ทำงาน",
            "TypeError: Cannot read properties of undefined (reading 'name')",
            "Traceback (most recent call last):\nValueError: invalid literal",
            "2026-12-31T15:56:20Z ERROR failed to open the file",
            "[WARN] Connection to the server failed",
        ] {
            assert_eq!(prepare(prompt, "zh", "en", true), None, "{prompt}");
            assert_eq!(prepare(prompt, "en", "fr", false), None, "{prompt}");
        }
        assert!(to_correct("Pourquoi ça ne marche pas ?", "zh", "fr").is_some());
        assert!(to_correct("Why do I get this TypeError?", "zh", "en").is_some());
    }

    #[test]
    fn tells_languages_with_latin_letters_apart() {
        for (target, _) in COMMON {
            for (native, _) in COMMON.iter().filter(|(native, _)| *native != target) {
                for said in crate::translate::examples(target) {
                    assert_eq!(classify(said, native, target), Some(Correct), "{native} {target}: {said}");
                }
                for said in crate::translate::examples(native) {
                    assert_eq!(classify(said, native, target), Some(Translate), "{native} {target}: {said}");
                }
            }
        }
    }

    #[test]
    fn a_note_has_to_be_in_the_users_language() {
        assert!(is_note_in("“遅い”后面直接接“から”，不加“だ”。", "zh", "ja"));
        assert!(!is_note_in("「AだからB」は「AなのでB」と言います。", "zh", "ja"));
        assert!(!is_note_in("“prueba” es femenino, así que se usa “la”.", "zh", "es"));
        assert!(is_note_in("“option” is feminine, so use “une” and not “un”.", "en", "fr"));
        assert!(!is_note_in("“option” est féminin, il faut dire “une option”.", "en", "fr"));
        for target in ["en", "ja"] {
            assert!(!is_note_in("Missing auxiliary verb.", "fr", target));
            assert!(is_note_in("Il manque un verbe.", "fr", target));
        }
        assert!(!is_note_in("This needs a verb.", "pt", "ja"));
        assert!(!is_note_in("", "zh", "en"));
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
