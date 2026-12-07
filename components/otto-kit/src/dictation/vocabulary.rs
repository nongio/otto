//! What the field expects to hear: names the app is offering, such as the
//! apps a launcher lists.
//!
//! A model spells a name it doesn't know the way it sounds: "Ghostty" comes
//! back as "ghost tea". The names go to otto-stt as custom words, which it
//! puts back when what was heard comes close to one, as Handy does.

// Rust guideline compliant 2026-02-21

/// Most words a name may span.
const MAX_WORDS: usize = 4;
/// Shortest name worth giving, in letters and digits: shorter ones match too
/// much of ordinary speech.
const MIN_KEY: usize = 4;

/// Names to recognise, as they are written.
#[derive(Debug, Clone, Default)]
pub struct Vocabulary {
    /// Each name, and its key: letters and digits only, in lower case.
    entries: Vec<(String, String)>,
}

impl Vocabulary {
    /// A vocabulary of `names`. Duplicates and names too short to correct to
    /// are left out.
    pub fn new(names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut entries: Vec<(String, String)> = Vec::new();
        for name in names {
            let name: String = name.into();
            let key = key(&name);
            let words = name.split_whitespace().count();
            if key.chars().count() >= MIN_KEY
                && words <= MAX_WORDS
                && !entries.iter().any(|(_, k)| *k == key)
            {
                entries.push((name, key));
            }
        }
        Self { entries }
    }

    /// Whether there is nothing to recognise.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The names, at most `max` of them, for a recogniser that takes a list.
    pub fn names(&self, max: usize) -> Vec<String> {
        self.entries
            .iter()
            .take(max)
            .map(|(name, _)| name.clone())
            .collect()
    }
}

/// Letters and digits only, in lower case: "Fire fox," and "Firefox" share it.
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_and_short_names_are_left_out() {
        let vocabulary = Vocabulary::new(["Ghostty", "ghostty", "Vim", "Firefox"]);
        assert_eq!(vocabulary.names(10), ["Ghostty", "Firefox"]);
        assert_eq!(vocabulary.names(1), ["Ghostty"]);
        assert!(Vocabulary::new(["Vim"]).is_empty());
    }
}
