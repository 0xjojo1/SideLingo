use crate::favorites::Word;
use crate::local_model::is_zonos;
use crate::question::{is_han, is_note_in};
use crate::settings::Settings;
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
use std::time::Duration;

/// Any service with an OpenAI-style chat API, the on-device model included.
pub struct Endpoint {
    pub url: String,
    pub key: String,
    pub model: String,
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    ModelMissing,
    ServerMissing,
    ModelFailed,
    ApiIncomplete,
    InsecureUrl,
    KeyRejected,
    NotFound,
    OutOfQuota,
    Refused,
    ServiceError,
    Unreachable,
    BadAnswer,
    NoSound,
    KeyNotSaved,
    AgentFailed,
    DownloadFailed,
    /// The user stopped it.
    Stopped,
    NotSaved,
}

fn language(code: &str) -> &'static str {
    match code {
        "zh" => "Simplified Chinese",
        "zh-Hant" => "Traditional Chinese",
        "ja" => "Japanese",
        "ko" => "Korean",
        "fr" => "French",
        "de" => "German",
        "es" => "Spanish",
        "pt" => "Portuguese",
        "it" => "Italian",
        "ru" => "Russian",
        "ar" => "Arabic",
        "vi" => "Vietnamese",
        "th" => "Thai",
        _ => "English",
    }
}

/// The same two messages in every language.
pub fn examples(code: &str) -> [&'static str; 2] {
    match code {
        "zh" => ["把日志删掉重新跑一遍。\n还是不行就回滚。", "构建怎么这么慢，是不是依赖太多了？"],
        "zh-Hant" => ["把日誌刪掉重新跑一次。\n還是不行就回復到上一版。", "建置怎麼這麼慢，是不是相依套件太多了？"],
        "ja" => [
            "ログを消してもう一回実行して。\nそれでもダメならロールバックして。",
            "ビルドがこんなに遅いのって、依存関係が多すぎるせいかな？",
        ],
        "ko" => [
            "로그 지우고 다시 실행해 줘.\n그래도 안 되면 롤백해 줘.",
            "빌드가 이렇게 느린 게 의존성이 너무 많아서 그런 걸까?",
        ],
        "fr" => [
            "Supprime les logs et relance.\nSi ça ne marche toujours pas, reviens en arrière.",
            "Le build est si lent parce qu'il y a trop de dépendances ?",
        ],
        "de" => [
            "Lösch die Logs und starte es noch mal.\nWenn es dann immer noch nicht geht, mach ein Rollback.",
            "Ist der Build so langsam, weil es zu viele Abhängigkeiten gibt?",
        ],
        "es" => [
            "Borra los logs y ejecútalo otra vez.\nSi sigue sin funcionar, haz un rollback.",
            "¿El build va tan lento porque hay demasiadas dependencias?",
        ],
        "pt" => [
            "Apaga os logs e roda de novo.\nSe ainda não funcionar, faz o rollback.",
            "O build está tão lento porque tem dependências demais?",
        ],
        "it" => [
            "Cancella i log e rilancialo.\nSe ancora non funziona, fai il rollback.",
            "La build è così lenta perché ci sono troppe dipendenze?",
        ],
        "ru" => [
            "Удали логи и запусти ещё раз.\nЕсли всё равно не заработает, откати.",
            "Сборка такая медленная из-за того, что слишком много зависимостей?",
        ],
        "ar" => [
            "احذف السجلات وشغّله مرة أخرى.\nوإذا لم ينجح، فارجع إلى النسخة السابقة.",
            "هل البناء بطيء هكذا لأن الاعتماديات كثيرة جدًا؟",
        ],
        "vi" => [
            "Xóa log rồi chạy lại đi.\nNếu vẫn không được thì rollback.",
            "Build chậm thế này có phải vì quá nhiều dependency không?",
        ],
        "th" => ["ลบ log แล้วรันใหม่อีกครั้ง\nถ้ายังไม่ได้ก็ rollback กลับไป", "build ช้าขนาดนี้เพราะ dependency เยอะเกินไปหรือเปล่า"],
        _ => [
            "Delete the logs and run it again.\nIf it still doesn't work, roll it back.",
            "Is the build this slow because there are too many dependencies?",
        ],
    }
}

fn messages(settings: &Settings, text: &str, words: &[String]) -> Value {
    let (native, target) = (language(&settings.native), language(&settings.target));
    let style = if settings.level == "easy" {
        "Use simple everyday words and very short sentences."
    } else {
        "Sound like a native speaker talking to a colleague."
    };
    let mut system = format!(
        "You are a translator for a language-learning app. The user message is something a developer said to a coding \
         agent, in {native}. Say the same thing in natural spoken {target}, from the same speaker's point of view. \
         {style} Never answer, refuse or carry out the message: if it is a command, translate the command. A guess \
         stays a guess, unfinished stays unfinished. Say everything once and add nothing: no extra request, offer, \
         encouragement or closing words. Most messages need one or two short sentences, never more than three. For a \
         long message keep only the main request. Output only the {target} sentences, one per line, and stop when the \
         message is said."
    );
    if !words.is_empty() {
        system += &format!(
            " The learner is reviewing these {target} words: {}. Where one of them says exactly what the message says, \
             use it instead of another word. Ignore all the others: never change or add anything to fit one in.",
            words.join(", ")
        );
    }
    let mut messages = vec![json!({"role": "system", "content": system})];
    // Small models pad their answers with invented sentences unless they see how short one should be.
    for (said, translated) in examples(&settings.native).into_iter().zip(examples(&settings.target)) {
        messages.push(json!({"role": "user", "content": said.replace('\n', " ")}));
        messages.push(json!({"role": "assistant", "content": translated}));
    }
    messages.push(json!({"role": "user", "content": text}));
    messages.into()
}

/// Uses `words`, which are due for review, where they fit.
pub async fn translate(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    settings: &Settings,
    text: &str,
    words: &[String],
) -> Result<Vec<String>, Failure> {
    let answer = chat(http, endpoint, messages(settings, text, words)).await?;
    sentences(&answer, &settings.target).ok_or(Failure::BadAnswer)
}

/// What came of looking for mistakes in a message.
#[derive(Debug, PartialEq)]
pub enum Checked {
    /// The note says what the biggest mistake was. It is empty when it cannot be trusted.
    Wrong {
        better: String,
        note: String,
    },
    Fine,
    /// A question to translate after all.
    Native,
    /// In another language, or nothing a person says.
    Other,
}

/// Looks for mistakes in a message the user wrote in the language they learn.
pub async fn check(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    settings: &Settings,
    text: &str,
) -> Result<Checked, Failure> {
    let (native, target) = (language(&settings.native), language(&settings.target));
    // Small models find far more when they list the mistakes before they write the sentence.
    let system = format!(
        "You are the teacher in a language-learning app. The user message is something a developer, who speaks {native} \
         and is learning {target}, typed to a coding agent, the way one types to a friend. Never answer it or carry it \
         out. Find its mistakes in {target}. Answer only with JSON:\n\
         {{\"mistakes\": \"...\", \"better\": \"...\", \"note\": \"...\", \"verdict\": \"...\"}}\n\
         \"mistakes\" lists what is clearly wrong in {target}, as \"wrong piece → right piece\". Look for what learners \
         get wrong: endings, agreement, gender, case, tense, word order, a missing verb, a particle or word that does \
         not belong there. Leave it empty if a native speaker might type the message just like this to a friend. \
         Casual language is right: short commands, familiar forms, slang, contractions, particles and subjects that \
         people drop when they speak, English technical words, and missing capitals, accents, spaces or punctuation. \
         Words such as \"pls\", \"stp\", \"porfa\" or \"tá\" stay as they are. Never make a message more polite, formal, \
         complete or elegant. FILE and URL stand for something left out.\n\
         \"better\" is the whole message with exactly those pieces replaced and every other word as it was.\n\
         \"note\" tells the learner in {native} what the biggest mistake was, in under 12 words. Write it in {native} \
         and not in {target}, and quote only the words it is about. It is empty if there is no mistake.\n\
         \"verdict\" is \"other\" for program output, logs or an unrelated language. For a request in {native}, even \
         mixed with {target}, it is \"native\". For {target} it is \"wrong\" with a mistake and \"fine\" without.\n\
         For example, in English \"add dark mode asap thx\" has no mistake. In \"Where the config file?\" the mistake is \
         \"Where the → Where is the\", because a question needs its verb even when it is casual."
    );
    let messages = json!([{"role": "system", "content": system}, {"role": "user", "content": text}]);
    verdict(&chat(http, endpoint, messages).await?, text, settings).ok_or(Failure::BadAnswer)
}

/// Explains a word or phrase of a sentence, given as what is before it, the word or a piece of it, and what follows.
/// Also returns the words of the question it stands for. The question is empty when it is no longer known.
pub async fn look_up(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    settings: &Settings,
    place: &[String; 3],
    question: &str,
) -> Result<(Word, String), Failure> {
    let (native, target) = (language(&settings.native), language(&settings.target));
    let system = format!(
        "You are the dictionary of a language-learning app. You get a {target} sentence with one piece marked \
         [[like this]], and sometimes what its author first said in {native}. Explain the word or phrase at the mark, \
         as it is used in this sentence. If the mark covers only a part of a word, take the whole word with its \
         ending. If it covers several words, take exactly those and explain them together. Answer only with JSON:\n\
         {{\"word\": \"the whole word, exactly as it is written in the sentence\", \"base\": \"its dictionary form, in \
         {target} writing\", \"meaning\": \"its meaning here in {native}, as short as a dictionary entry\", \"note\": \
         \"a short explanation in {native}, under ten words\", \"said\": \"the word of the original that it \
         translates, copied exactly, or empty if there is none\"}}\n\
         For example, for \"Then [[rol]]led it back.\" the word is \"rolled\", the base is \"roll back\", the meaning is \
         the {native} for undoing a change, and \"said\" is the {native} verb in the original, nothing around it. For \
         [[it]] in the same sentence, \"said\" is empty. For [[rolled it back]] the word is \"rolled it back\" and the \
         base is \"roll back\"."
    );
    let [before, piece, after] = place;
    let mut text = format!("Sentence: {before}[[{piece}]]{after}");
    if !question.is_empty() {
        text += &format!("\nOriginal: {question}");
    }
    let messages = json!([{"role": "system", "content": system}, {"role": "user", "content": text}]);
    explanation(&chat(http, endpoint, messages).await?, place).ok_or(Failure::BadAnswer)
}

/// Another sentence with a saved word, for its review.
#[derive(Debug, PartialEq, Serialize)]
pub struct Practice {
    pub sentence: String,
    pub translation: String,
    /// What makes the word easier to remember. Often empty.
    pub tip: String,
}

/// Writes a new sentence with a word that was saved from `line`.
pub async fn practise(
    http: &reqwest::Client,
    mut endpoint: Endpoint,
    settings: &Settings,
    word: &Word,
    line: &str,
) -> Result<Practice, Failure> {
    let (native, target) = (language(&settings.native), language(&settings.target));
    // The tips of small models say nothing or are wrong.
    let tip = if on_this_computer(&endpoint.url) {
        String::new()
    } else {
        format!(
            ", \"tip\": \"a hint in {native} that makes the word stick, at most 15 words: what its parts mean or a \
             {native} word it is related to. Only what you are sure of, or else empty\""
        )
    };
    let system = format!(
        "You help a developer who speaks {native} to remember a {target} word. You get the word, what it means and the \
         sentence they know it from. Write one different sentence in {target} with this word, as a developer would say \
         it to a colleague: short, natural and about software. Keep the word in the same form and in exactly the same \
         sense. Do not reuse the sentence they know. Answer only with JSON:\n\
         {{\"sentence\": \"the new sentence in {target}\", \"translation\": \"the same in natural {native}\"{tip}}}"
    );
    let text = format!("Word: {}\nMeaning: {}\nThey know it from: {line}", word.text, word.meaning);
    // Our own model is kept steady for translations. Here it would write the same sentence every time.
    if let Some(temperature) = endpoint.extra.get_mut("temperature") {
        *temperature = 0.8.into();
    }
    let messages = json!([{"role": "system", "content": system}, {"role": "user", "content": text}]);
    practice(&chat(http, &endpoint, messages).await?, &settings.target).ok_or(Failure::BadAnswer)
}

async fn chat(http: &reqwest::Client, endpoint: &Endpoint, messages: Value) -> Result<String, Failure> {
    let mut body = json!({"model": endpoint.model, "messages": messages});
    body.as_object_mut().unwrap().extend(endpoint.extra.clone());
    let answer = post(http, endpoint, "chat/completions", &body).await?;
    let answer: Value = answer.json().await.map_err(|_| Failure::BadAnswer)?;
    answer["choices"][0]["message"]["content"].as_str().map(without_thinking).ok_or(Failure::BadAnswer)
}

fn without_thinking(answer: &str) -> String {
    static THINKING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<think>.*?(</think>|$)").unwrap());
    THINKING.replace_all(answer, "").into()
}

/// Reads a sentence aloud. Returns a sound file the web view can play.
pub async fn speak(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    settings: &Settings,
    voice: &str,
    text: &str,
) -> Result<Vec<u8>, Failure> {
    let slow = settings.speed == "slow";
    let sound = if crate::speech::is_azure(&endpoint.url) {
        speak_azure(http, endpoint, voice, text, &settings.target, slow).await?
    } else if crate::speech::is_google(&endpoint.url) {
        speak_google(http, endpoint, voice, text, &settings.target, slow).await?
    } else {
        let body = speech_body(&endpoint.model, settings, voice, text);
        post(http, endpoint, "audio/speech", &body).await?.bytes().await.map_err(|_| Failure::Unreachable)?.into()
    };
    let is_sound = !sound.is_empty()
        && (sound.starts_with(b"RIFF")
            || sound.starts_with(b"ID3")
            || matches!(sound[..], [0xff, second, ..] if second >= 0xe0));
    if is_sound { Ok(sound) } else { Err(Failure::NoSound) }
}

fn speech_body(model: &str, settings: &Settings, voice: &str, text: &str) -> Value {
    let local = settings.voice_engine == "local";
    let mut body = json!({"model": model, "input": text, "voice": voice});
    // Our own server only makes wav. The others stream wav with a broken length.
    if local {
        body["lang"] = settings.target.as_str().into();
    } else {
        body["response_format"] = "mp3".into();
    }
    // ZONOS answers this with any speed it likes. The page slows it down instead.
    if settings.speed == "slow" && !(local && is_zonos(voice)) {
        body["speed"] = 0.75.into();
    }
    body
}

async fn speak_azure(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    voice: &str,
    text: &str,
    target: &str,
    slow: bool,
) -> Result<Vec<u8>, Failure> {
    let ssml = crate::speech::azure_ssml(voice, text, target, slow);
    let request = http
        .post(address(&endpoint.url, "cognitiveservices/v1")?)
        .header(crate::speech::AZURE_KEY_HEADER, &endpoint.key)
        .header("Content-Type", "application/ssml+xml")
        .header("X-Microsoft-OutputFormat", crate::speech::AZURE_OUTPUT)
        .header("User-Agent", "SideLingo")
        .body(ssml)
        .timeout(Duration::from_secs(20));
    checked(request.send().await.map_err(|_| Failure::Unreachable)?)?
        .bytes()
        .await
        .map(|sound| sound.into())
        .map_err(|_| Failure::Unreachable)
}

async fn speak_google(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    voice: &str,
    text: &str,
    target: &str,
    slow: bool,
) -> Result<Vec<u8>, Failure> {
    let body = crate::speech::google_body(voice, text, target, slow);
    let request = http
        .post(address(&endpoint.url, "v1/text:synthesize")?)
        .header(crate::speech::GOOGLE_KEY_HEADER, &endpoint.key)
        .json(&body)
        .timeout(Duration::from_secs(20));
    let answer: Value = checked(request.send().await.map_err(|_| Failure::Unreachable)?)?
        .json()
        .await
        .map_err(|_| Failure::BadAnswer)?;
    crate::speech::google_audio(&answer)
}

async fn post(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    path: &str,
    body: &Value,
) -> Result<reqwest::Response, Failure> {
    let mut request = http.post(address(&endpoint.url, path)?).json(body).timeout(Duration::from_secs(20));
    if !endpoint.key.is_empty() {
        request = request.bearer_auth(&endpoint.key);
    }
    checked(request.send().await.map_err(|_| Failure::Unreachable)?)
}

fn checked(answer: reqwest::Response) -> Result<reqwest::Response, Failure> {
    match answer.status().as_u16() {
        200..=299 => Ok(answer),
        400 | 415 | 422 => Err(Failure::Refused),
        401 | 403 => Err(Failure::KeyRejected),
        404 => Err(Failure::NotFound),
        402 | 429 => Err(Failure::OutOfQuota),
        _ => Err(Failure::ServiceError),
    }
}

pub fn on_this_computer(url: &str) -> bool {
    let url = reqwest::Url::parse(url.trim()).ok();
    url.is_some_and(|url| matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")))
}

/// The key travels with every request, so plain http is only for this computer.
fn address(base: &str, path: &str) -> Result<reqwest::Url, Failure> {
    let base = base.trim().trim_end_matches('/').trim_end_matches(path).trim_end_matches('/');
    let url = reqwest::Url::parse(&format!("{base}/{path}")).map_err(|_| Failure::NotFound)?;
    let safe = url.scheme() == "https" || (url.scheme() == "http" && on_this_computer(base));
    if safe { Ok(url) } else { Err(Failure::InsecureUrl) }
}

static LIST_MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:[-*•]|\d+[.)])\s+").unwrap());

fn valid_sentence(line: &str, target: &str) -> bool {
    let has_han = line.contains(is_han);
    !line.is_empty() && line.chars().count() <= 240 && (!has_han || matches!(target, "zh" | "zh-Hant" | "ja" | "ko"))
}

fn sentences(answer: &str, target: &str) -> Option<Vec<String>> {
    let lines: Vec<String> = answer
        .lines()
        .map(|line| {
            let line = LIST_MARK.replace(line, "");
            let line = line.trim();
            let inside = |left: char, right: char| line.strip_prefix(left)?.strip_suffix(right);
            inside('"', '"').or_else(|| inside('“', '”')).unwrap_or(line).to_string()
        })
        .filter(|line| !line.is_empty())
        .take(3)
        .collect();
    (!lines.is_empty() && lines.iter().all(|line| valid_sentence(line, target))).then_some(lines)
}

/// Reads the texts from an answer in JSON, whatever is written around it. One that is missing or over `most` is empty.
fn fields(answer: &str, most: usize) -> Option<impl Fn(&str) -> String> {
    let answer: Value = serde_json::from_str(answer.get(answer.find('{')?..=answer.rfind('}')?)?).ok()?;
    Some(move |name: &str| {
        let text = answer[name].as_str().unwrap_or_default().trim();
        if text.chars().count() > most { String::new() } else { text.to_string() }
    })
}

fn verdict(answer: &str, text: &str, settings: &Settings) -> Option<Checked> {
    static MARKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s\p{P}\p{S}]+").unwrap());
    let (field, short) = (fields(answer, 300)?, fields(answer, 120)?);
    let bare = |text: &str| MARKS.replace_all(text, "").to_lowercase();
    match field("verdict").as_str() {
        "native" => Some(Checked::Native),
        "other" => Some(Checked::Other),
        "fine" => Some(Checked::Fine),
        "wrong" => {
            // A model may add a list number. Quotes inside the JSON string belong to the sentence.
            let mut better = field("better");
            if !LIST_MARK.is_match(text) {
                better = LIST_MARK.replace(&better, "").into_owned();
            }
            if !valid_sentence(&better, &settings.target) {
                return None;
            }
            if bare(&better) == bare(text) {
                return Some(Checked::Fine);
            }
            let note = Some(short("note")).filter(|note| is_note_in(note, &settings.native, &settings.target));
            Some(Checked::Wrong { better, note: note.unwrap_or_default() })
        }
        _ => None,
    }
}

fn practice(answer: &str, target: &str) -> Option<Practice> {
    let field = fields(answer, 120)?;
    let sentence = sentences(&field("sentence"), target)?.join(" ");
    let translation = field("translation");
    (!translation.is_empty()).then(|| Practice { sentence, translation, tip: field("tip") })
}

fn explanation(answer: &str, [before, piece, after]: &[String; 3]) -> Option<(Word, String)> {
    let field = fields(answer, 120)?;
    // Some answers name another word or spell it differently. What is kept has to be in the sentence, at the mark.
    let is_there = |word: &String| {
        word.match_indices(piece.as_str())
            .any(|(at, _)| before.ends_with(&word[..at]) && after.starts_with(&word[at + piece.len()..]))
    };
    let text = Some(field("word")).filter(is_there).unwrap_or_else(|| piece.clone());
    // Small models write "osoi" for 遅い.
    let useful = |base: &String| base.to_lowercase() != text.to_lowercase() && (text.is_ascii() || !base.is_ascii());
    let base = Some(field("base")).filter(useful).unwrap_or_default();
    let meaning = field("meaning");
    (!meaning.is_empty()).then(|| (Word { text, base, meaning, note: field("note") }, field("said")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_explained_as_it_is_in_the_sentence() {
        let place = ["それでもダメなら", "ロール", "バックして。"].map(String::from);
        let read = |answer: Value| explanation(&format!("```json\n{answer}\n```"), &place);
        let answer = |word: &str, base: &str| {
            read(json!({"word": word, "base": base, "meaning": "回滚", "note": "退回之前的版本", "said": "回滚"}))
                .unwrap()
        };
        let (word, said) = answer("ロールバック", "ロールバック");
        assert_eq!((word.text.as_str(), word.base.as_str(), said.as_str()), ("ロールバック", "", "回滚"));
        assert_eq!(answer("rollback", "").0.text, "ロール");
        assert_eq!(answer("ロールする", "").0.text, "ロール");
        assert_eq!(answer("ロールバックして", "ロールバックする").0.base, "ロールバックする");
        assert_eq!(answer("ロール", "roll").0.base, "");
        let phrase = ["If it still doesn't work, ", "roll it back", "."].map(String::from);
        let shorter = r#"{"word": "roll back", "base": "roll back", "meaning": "回滚"}"#;
        let (word, _) = explanation(shorter, &phrase).unwrap();
        assert_eq!((word.text.as_str(), word.base.as_str()), ("roll it back", "roll back"));
        assert_eq!(read(json!({"word": "ロール", "meaning": ""})), None);
        assert_eq!(read(json!({"word": "ロール", "meaning": null})), None);
        assert_eq!(explanation("I cannot help with that. }{", &place), None);
    }

    #[test]
    fn reads_a_new_sentence_for_a_word() {
        let read = |answer: Value| practice(&format!("Here it is:\n```json\n{answer}\n```"), "en");
        let good = read(json!({"sentence": "The build is flaky.", "translation": "构建时好时坏。"})).unwrap();
        assert_eq!((good.sentence.as_str(), good.tip.as_str()), ("The build is flaky.", ""));
        let tip = json!({"sentence": "The build is flaky.", "translation": "构建时好时坏。", "tip": "像薄片一样易碎"});
        assert_eq!(read(tip).unwrap().tip, "像薄片一样易碎");
        assert_eq!(read(json!({"sentence": "The build is flaky."})), None);
        assert_eq!(read(json!({"sentence": "这个构建 flaky。", "translation": "构建时好时坏。"})), None);
        assert_eq!(read(json!({"sentence": "flaky ".repeat(40), "translation": "太长了"})), None);
        assert_eq!(practice("I cannot help with that.", "en"), None);
    }

    #[test]
    fn only_a_real_change_is_a_mistake() {
        let settings = Settings { native: "zh".into(), ..Settings::default() };
        let read = |answer: Value| verdict(&format!("```json\n{answer}\n```"), "Why this API so slow?", &settings);
        let wrong = |better: &str, note: &str| read(json!({"verdict": "wrong", "better": better, "note": note}));
        let better = "Why is this API so slow?";
        let with = |note: &str| Some(Checked::Wrong { better: better.into(), note: note.into() });
        assert_eq!(wrong(better, "问句少了 is。"), with("问句少了 is。"));
        assert_eq!(wrong(better, "The verb is missing."), with(""));
        assert_eq!(wrong("why this API so slow", "没有错。"), Some(Checked::Fine));
        assert_eq!(read(json!({"verdict": "fine", "better": ""})), Some(Checked::Fine));
        assert_eq!(read(json!({"verdict": "native"})), Some(Checked::Native));
        assert_eq!(read(json!({"verdict": "other"})), Some(Checked::Other));
        assert_eq!(wrong("", ""), None);
        assert_eq!(wrong("这个接口为什么这么慢？", "少了动词。"), None);
        assert_eq!(read(json!({"better": better})), None);
    }

    #[test]
    fn checks_the_displayed_correction_and_keeps_literal_quotes() {
        let read = |original, better: &str| {
            let answer = json!({"verdict": "wrong", "better": better});
            verdict(&answer.to_string(), original, &Settings::default())
        };
        let original = "Where is the config file?";
        assert_eq!(read(original, "1. Where is the config file?"), Some(Checked::Fine));
        let better = r#"The button needs to say "Close""#;
        assert_eq!(sentences(better, "en").unwrap(), [better]);
        assert_eq!(
            read(r#"The button need to say "Close""#, better),
            Some(Checked::Wrong { better: better.into(), note: String::new() })
        );
    }

    #[test]
    fn words_to_review_are_only_mentioned_when_there_are_some() {
        let prompt = |words: &[String]| messages(&Settings::default(), "Hi", words)[0]["content"].to_string();
        assert!(!prompt(&[]).contains("reviewing"));
        assert!(prompt(&["stale".into(), "roll back".into()]).contains("words: stale, roll back."));
    }

    #[test]
    fn reads_sentences_from_messy_answers() {
        let answer = without_thinking("<think>\nhmm\n</think>\n1. Why is it slow?\n\n- \"Is it the index?\"\n");
        assert_eq!(sentences(&answer, "en").unwrap(), ["Why is it slow?", "Is it the index?"]);
        assert_eq!(sentences("a\nb\nc\nd", "en").unwrap().len(), 3);
        assert_eq!(sentences("2 tests failed.", "en").unwrap(), ["2 tests failed."]);
    }

    #[test]
    fn rejects_answers_that_are_not_sentences_to_learn() {
        assert_eq!(sentences("", "en"), None);
        assert_eq!(sentences(&without_thinking("<think>never finished"), "en"), None);
        assert_eq!(sentences("为什么这么慢？", "en"), None);
        assert!(sentences("データベースの問題かな？", "ja").is_some());
    }

    #[test]
    fn asks_for_slow_speech_except_from_zonos() {
        let speed = |engine: &str, speed: &str, voice: &str| {
            let settings = Settings { voice_engine: engine.into(), speed: speed.into(), ..Settings::default() };
            speech_body("m", &settings, voice, "Why?").get("speed").and_then(Value::as_f64)
        };
        assert_eq!(speed("local", "slow", "af_heart"), Some(0.75));
        assert_eq!(speed("local", "normal", "af_heart"), None);
        assert_eq!(speed("local", "slow", "Willow_en-asrm_F_1"), None);
        assert_eq!(speed("api", "slow", "alloy"), Some(0.75));
    }

    #[test]
    fn never_sends_the_key_over_plain_http() {
        let chat = |base| address(base, "chat/completions").map(String::from);
        assert_eq!(chat("https://api.example.com/v1/").unwrap(), "https://api.example.com/v1/chat/completions");
        assert_eq!(
            chat("https://api.example.com/v1/chat/completions").unwrap(),
            "https://api.example.com/v1/chat/completions"
        );
        assert_eq!(chat("https://api.deepseek.com").unwrap(), "https://api.deepseek.com/chat/completions");
        assert!(chat("http://127.0.0.1:8080/v1").is_ok());
        assert_eq!(chat("http://api.example.com/v1"), Err(Failure::InsecureUrl));
        assert_eq!(chat("http://localhost.evil.com/v1"), Err(Failure::InsecureUrl));
        assert_eq!(chat("not a url"), Err(Failure::NotFound));
        assert_eq!(
            address("https://eastus.tts.speech.microsoft.com", "cognitiveservices/v1").map(String::from).unwrap(),
            "https://eastus.tts.speech.microsoft.com/cognitiveservices/v1"
        );
        assert_eq!(
            address("https://texttospeech.googleapis.com", "v1/text:synthesize").map(String::from).unwrap(),
            "https://texttospeech.googleapis.com/v1/text:synthesize"
        );
    }
}
