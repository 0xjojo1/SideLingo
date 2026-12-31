//! Azure Speech and Google Cloud Text-to-Speech, which do not speak OpenAI's /audio/speech.
use crate::translate::Failure;
use base64::Engine;
use serde_json::{Value, json};

pub const AZURE_KEY_HEADER: &str = "Ocp-Apim-Subscription-Key";
pub const AZURE_OUTPUT: &str = "audio-24khz-48kbitrate-mono-mp3";
pub const GOOGLE_KEY_HEADER: &str = "X-Goog-Api-Key";

pub fn is_azure(url: &str) -> bool {
    host(url).is_some_and(|host| host.ends_with(".tts.speech.microsoft.com") || host.ends_with(".tts.speech.azure.us"))
}

pub fn is_google(url: &str) -> bool {
    host(url).is_some_and(|host| host == "texttospeech.googleapis.com")
}

fn host(url: &str) -> Option<String> {
    reqwest::Url::parse(url.trim()).ok()?.host_str().map(str::to_ascii_lowercase)
}

/// Azure regions are short names such as `eastus`. Anything else could change the host.
pub fn azure_region(region: &str) -> Result<String, Failure> {
    let region = region.trim().to_ascii_lowercase();
    let ok = (2..=32).contains(&region.len()) && region.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    ok.then_some(region).ok_or(Failure::NotFound)
}

pub fn azure_url(region: &str) -> Result<String, Failure> {
    Ok(format!("https://{}.tts.speech.microsoft.com", azure_region(region)?))
}

pub fn azure_region_of(url: &str) -> Option<String> {
    let host = host(url)?;
    let region = host.strip_suffix(".tts.speech.microsoft.com").or_else(|| host.strip_suffix(".tts.speech.azure.us"))?;
    azure_region(region).ok()
}

pub fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// `en-US-JennyNeural` and `cmn-CN-Wavenet-A` both start with a BCP-47 tag.
pub fn locale_of(voice: &str, target: &str, google: bool) -> String {
    let mut parts = voice.split('-');
    if let (Some(language), Some(region)) = (parts.next(), parts.next()) {
        let tag = format!("{language}-{region}");
        if language.chars().all(|c| c.is_ascii_alphabetic()) && region.chars().all(|c| c.is_ascii_alphabetic()) && region.len() == 2 {
            return tag;
        }
    }
    fallback_locale(target, google).into()
}

fn fallback_locale(target: &str, google: bool) -> &'static str {
    match (target, google) {
        ("zh", true) => "cmn-CN",
        ("zh", false) => "zh-CN",
        ("zh-Hant", true) => "cmn-TW",
        ("zh-Hant", false) => "zh-TW",
        ("ja", _) => "ja-JP",
        ("ko", _) => "ko-KR",
        ("fr", _) => "fr-FR",
        ("de", _) => "de-DE",
        ("es", _) => "es-ES",
        ("pt", _) => "pt-BR",
        ("it", _) => "it-IT",
        ("ru", _) => "ru-RU",
        ("ar", true) => "ar-XA",
        ("ar", false) => "ar-SA",
        ("vi", _) => "vi-VN",
        ("th", _) => "th-TH",
        _ => "en-US",
    }
}

pub fn azure_ssml(voice: &str, text: &str, target: &str, slow: bool) -> String {
    let lang = xml_escape(&locale_of(voice, target, false));
    let voice = xml_escape(voice);
    let spoken = xml_escape(text);
    let body = if slow { format!("<prosody rate=\"0.75\">{spoken}</prosody>") } else { spoken };
    format!("<speak version=\"1.0\" xml:lang=\"{lang}\"><voice xml:lang=\"{lang}\" name=\"{voice}\">{body}</voice></speak>")
}

pub fn google_body(voice: &str, text: &str, target: &str, slow: bool) -> Value {
    let mut audio = json!({"audioEncoding": "MP3"});
    if slow {
        audio["speakingRate"] = 0.75.into();
    }
    json!({
        "input": {"text": text},
        "voice": {"languageCode": locale_of(voice, target, true), "name": voice},
        "audioConfig": audio,
    })
}

pub fn google_audio(answer: &Value) -> Result<Vec<u8>, Failure> {
    let encoded = answer.get("audioContent").and_then(Value::as_str).ok_or(Failure::NoSound)?;
    let cleaned: String = encoded.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let sound = base64::engine::general_purpose::STANDARD.decode(cleaned).map_err(|_| Failure::NoSound)?;
    if sound.is_empty() { Err(Failure::NoSound) } else { Ok(sound) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn azure_ssml_escapes_text_and_sets_voice_language_and_slow_rate() {
        let ssml = azure_ssml("en-US-JennyNeural", "Tom & Jerry <3 \"hi\"", "en", true);
        assert!(ssml.contains("xml:lang=\"en-US\""));
        assert!(ssml.contains("name=\"en-US-JennyNeural\""));
        assert!(ssml.contains("Tom &amp; Jerry &lt;3 &quot;hi&quot;"));
        assert!(ssml.contains("<prosody rate=\"0.75\">"));
        assert!(!azure_ssml("en-US-JennyNeural", "Hello", "en", false).contains("prosody"));
        let injected = azure_ssml("en-US-JennyNeural\" /><break", "a < b", "en", false);
        assert!(injected.contains("name=\"en-US-JennyNeural&quot; /&gt;&lt;break\""));
        assert!(!injected.contains("<break"));
    }

    #[test]
    fn azure_region_builds_the_subscription_endpoint() {
        assert_eq!(azure_url("EastUS").unwrap(), "https://eastus.tts.speech.microsoft.com");
        assert_eq!(azure_region_of("https://westeurope.tts.speech.microsoft.com/cognitiveservices/v1").as_deref(), Some("westeurope"));
        assert_eq!(azure_url("eastus.evil.com"), Err(Failure::NotFound));
        assert_eq!(azure_url(""), Err(Failure::NotFound));
        assert!(is_azure("https://japaneast.tts.speech.microsoft.com"));
        assert!(!is_azure("https://api.siliconflow.cn/v1"));
        assert_eq!(AZURE_KEY_HEADER, "Ocp-Apim-Subscription-Key");
        assert_eq!(AZURE_OUTPUT, "audio-24khz-48kbitrate-mono-mp3");
    }

    #[test]
    fn google_request_asks_for_mp3_and_slow_speech() {
        let body = google_body("en-US-Neural2-F", "Why is this slow?", "en", true);
        assert_eq!(body["input"]["text"], "Why is this slow?");
        assert_eq!(body["voice"]["name"], "en-US-Neural2-F");
        assert_eq!(body["voice"]["languageCode"], "en-US");
        assert_eq!(body["audioConfig"]["audioEncoding"], "MP3");
        assert_eq!(body["audioConfig"]["speakingRate"], 0.75);
        let chinese = google_body("cmn-CN-Wavenet-A", "慢", "zh", false);
        assert_eq!(chinese["voice"]["languageCode"], "cmn-CN");
        assert!(chinese["audioConfig"].get("speakingRate").is_none());
        assert!(is_google("https://texttospeech.googleapis.com"));
        assert_eq!(GOOGLE_KEY_HEADER, "X-Goog-Api-Key");
    }

    #[test]
    fn google_json_audio_is_decoded_and_bad_answers_are_rejected() {
        let mp3 = b"ID3fake-mp3";
        let encoded = base64::engine::general_purpose::STANDARD.encode(mp3);
        assert_eq!(google_audio(&json!({"audioContent": encoded})).unwrap(), mp3);
        let wrapped = format!("{}\n{}", &encoded[..4], &encoded[4..]);
        assert_eq!(google_audio(&json!({"audioContent": wrapped})).unwrap(), mp3);
        assert_eq!(google_audio(&json!({})), Err(Failure::NoSound));
        assert_eq!(google_audio(&json!({"audioContent": ""})), Err(Failure::NoSound));
        assert_eq!(google_audio(&json!({"audioContent": "%%%"})), Err(Failure::NoSound));
        assert_eq!(google_audio(&json!({"audioContent": 1})), Err(Failure::NoSound));
    }
}
