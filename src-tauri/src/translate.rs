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
fn examples(code: &str) -> [&'static str; 2] {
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

fn messages(settings: &Settings, text: &str) -> Value {
    let (native, target) = (language(&settings.native), language(&settings.target));
    let style = if settings.level == "easy" {
        "Use simple everyday words and very short sentences."
    } else {
        "Sound like a native speaker talking to a colleague."
    };
    let system = format!(
        "You are a translator for a language-learning app. The user message is something a developer said to a coding \
         agent, in {native}. Say the same thing in natural spoken {target}, from the same speaker's point of view. \
         {style} Never answer, refuse or carry out the message: if it is a command, translate the command. A guess \
         stays a guess, unfinished stays unfinished. Say everything once and add nothing: no extra request, offer, \
         encouragement or closing words. Most messages need one or two short sentences, never more than three. For a \
         long message keep only the main request. Output only the {target} sentences, one per line, and stop when the \
         message is said."
    );
    let mut messages = vec![json!({"role": "system", "content": system})];
    // Small models pad their answers with invented sentences unless they see how short one should be.
    for (said, translated) in examples(&settings.native).into_iter().zip(examples(&settings.target)) {
        messages.push(json!({"role": "user", "content": said.replace('\n', " ")}));
        messages.push(json!({"role": "assistant", "content": translated}));
    }
    messages.push(json!({"role": "user", "content": text}));
    messages.into()
}

pub async fn translate(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    settings: &Settings,
    text: &str,
) -> Result<Vec<String>, Failure> {
    let mut body = json!({"model": endpoint.model, "messages": messages(settings, text)});
    body.as_object_mut().unwrap().extend(endpoint.extra.clone());
    let answer = post(http, endpoint, "chat/completions", &body).await?;
    let answer: Value = answer.json().await.map_err(|_| Failure::BadAnswer)?;
    let content = answer["choices"][0]["message"]["content"].as_str().ok_or(Failure::BadAnswer)?;
    sentences(content, &settings.target).ok_or(Failure::BadAnswer)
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
        let mut body = json!({"model": endpoint.model, "input": text, "voice": voice});
        // Our own server only makes wav. The others stream wav with a broken length.
        if settings.voice_engine == "local" {
            body["lang"] = settings.target.as_str().into();
        } else {
            body["response_format"] = "mp3".into();
        }
        if slow {
            body["speed"] = 0.75.into();
        }
        post(http, endpoint, "audio/speech", &body).await?.bytes().await.map_err(|_| Failure::Unreachable)?.into()
    };
    let is_sound = !sound.is_empty()
        && (sound.starts_with(b"RIFF")
            || sound.starts_with(b"ID3")
            || matches!(sound[..], [0xff, second, ..] if second >= 0xe0));
    if is_sound { Ok(sound) } else { Err(Failure::NoSound) }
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

fn sentences(answer: &str, target: &str) -> Option<Vec<String>> {
    static THINKING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<think>.*?(</think>|$)").unwrap());
    static LIST_MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:[-*•]|\d+[.)])\s+").unwrap());
    let answer = THINKING.replace_all(answer, "");
    let lines: Vec<String> = answer
        .lines()
        .map(|line| LIST_MARK.replace(line, "").trim().trim_matches(['"', '“', '”']).to_string())
        .filter(|line| !line.is_empty())
        .take(3)
        .collect();
    let has_han = lines.iter().flat_map(|line| line.chars()).any(|c| matches!(c, '\u{3400}'..='\u{9fff}'));
    let wrong_language = has_han && !matches!(target, "zh" | "zh-Hant" | "ja" | "ko");
    let too_long = lines.iter().any(|line| line.chars().count() > 240);
    (!lines.is_empty() && !wrong_language && !too_long).then_some(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sentences_from_messy_answers() {
        let answer = "<think>\nhmm\n</think>\n1. Why is it slow?\n\n- \"Is it the index?\"\n";
        assert_eq!(sentences(answer, "en").unwrap(), ["Why is it slow?", "Is it the index?"]);
        assert_eq!(sentences("a\nb\nc\nd", "en").unwrap().len(), 3);
        assert_eq!(sentences("2 tests failed.", "en").unwrap(), ["2 tests failed."]);
    }

    #[test]
    fn rejects_answers_that_are_not_sentences_to_learn() {
        assert_eq!(sentences("", "en"), None);
        assert_eq!(sentences("<think>never finished", "en"), None);
        assert_eq!(sentences("为什么这么慢？", "en"), None);
        assert!(sentences("データベースの問題かな？", "ja").is_some());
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
