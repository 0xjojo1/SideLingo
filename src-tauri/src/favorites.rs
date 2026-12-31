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
        assert_eq!(list, [Favorite { id: 1, lang: "ja".into(), lines: vec!["なぜ遅い？".into()], word: None }]);
    }

    #[test]
    fn keeps_what_was_saved_and_never_replaces_a_damaged_file() {
        let path = std::env::temp_dir().join(format!("sidelingo-favorites-{}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        assert_eq!(read(&path).unwrap(), []);
        let favorite = |id, word| Favorite { id, lang: "ja".into(), lines: vec!["なぜ遅い？".into()], word };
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
