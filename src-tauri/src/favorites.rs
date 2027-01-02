use crate::settings;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

/// A sentence or a word the user kept. Never the original question.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Favorite {
    /// When it was saved, in milliseconds since 1970.
    pub id: u64,
    pub lang: String,
    /// For a word, the sentence it came from.
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<Word>,
    /// How well a word is remembered, once it has been reviewed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
}

/// The interface sets both, by the rule in ui/review.js.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Review {
    /// How long it waits for its next review. 0 after it was forgotten.
    pub days: u32,
    /// When that is, in milliseconds since 1970.
    pub due: u64,
}

/// A word or phrase as it is written in its sentence. Without a meaning it has not been looked up yet.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Word {
    pub text: String,
    /// The form a dictionary lists it under, when that is a different one.
    pub base: String,
    pub meaning: String,
    pub note: String,
}

pub fn load() -> io::Result<Vec<Favorite>> {
    read(&settings::dir().join("favorites.json"))
}

pub fn save(list: &[Favorite]) -> io::Result<()> {
    write(&settings::dir().join("favorites.json"), list)
}

/// Up to five words of a language that are due for review, as a dictionary lists them. The longest waiting come first.
pub fn due_words(list: &[Favorite], lang: &str, now: u64) -> Vec<String> {
    let due = |each: &Favorite| each.review.as_ref().map_or(each.id, |review| review.due);
    let mut waiting: Vec<_> = list.iter().filter(|each| each.lang == lang && due(each) <= now).collect();
    waiting.sort_by_key(|each| due(each));
    let words = waiting.into_iter().filter_map(|each| each.word.as_ref()).filter(|word| !word.meaning.is_empty());
    words.map(|word| if word.base.is_empty() { &word.text } else { &word.base }).take(5).cloned().collect()
}

fn read(path: &Path) -> io::Result<Vec<Favorite>> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Refuses to replace a file it cannot read, so a damaged list is never lost for good.
fn write(path: &Path, list: &[Favorite]) -> io::Result<()> {
    read(path)?;
    let draft = path.with_extension("tmp");
    fs::write(&draft, serde_json::to_vec_pretty(list)?)?;
    fs::rename(draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_from_before_there_were_words_still_loads() {
        let old = r#"[{"id": 1, "lang": "ja", "lines": ["なぜ遅い？"]}]"#;
        let list: Vec<Favorite> = serde_json::from_str(old).unwrap();
        let sentence =
            Favorite { id: 1, lang: "ja".into(), lines: vec!["なぜ遅い？".into()], word: None, review: None };
        assert_eq!(list, [sentence]);
    }

    #[test]
    fn finds_the_words_that_are_due() {
        let saved = |id, lang: &str, text: &str, base: &str, due: Option<u64>| Favorite {
            id,
            lang: lang.into(),
            lines: vec![],
            word: Some(Word { text: text.into(), base: base.into(), meaning: "…".into(), note: String::new() }),
            review: due.map(|due| Review { days: 1, due }),
        };
        let mut list = vec![
            saved(50, "en", "flaky", "", None),
            saved(40, "ja", "遅い", "", None),
            saved(30, "en", "rolled it back", "roll back", Some(20)),
            saved(20, "en", "stale", "", Some(101)),
        ];
        list.push(Favorite { word: None, ..saved(10, "en", "", "", None) });
        list.push(Favorite {
            word: Some(Word { text: "wrap".into(), ..Word::default() }),
            ..saved(5, "en", "", "", None)
        });
        assert_eq!(due_words(&list, "en", 100), ["roll back", "flaky"]);
        assert_eq!(due_words(&list, "en", 101), ["roll back", "flaky", "stale"]);
    }

    #[test]
    fn keeps_what_was_saved_and_never_replaces_a_damaged_file() {
        let path = std::env::temp_dir().join(format!("sidelingo-favorites-{}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        assert_eq!(read(&path).unwrap(), []);
        let favorite = |id, word| Favorite {
            id,
            lang: "ja".into(),
            lines: vec!["なぜ遅い？".into()],
            word,
            review: Some(Review { days: 4, due: 9 }),
        };
        let word = Word { text: "遅い".into(), meaning: "慢".into(), ..Word::default() };
        let list = [favorite(2, Some(word)), favorite(1, None)];
        write(&path, &list).unwrap();
        assert_eq!(read(&path).unwrap(), list);
        fs::write(&path, "{broken").unwrap();
        assert!(write(&path, &list).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{broken");
        fs::remove_file(path).unwrap();
    }
}
