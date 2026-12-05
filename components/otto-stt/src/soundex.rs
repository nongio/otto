//! Soundex comparison of two words, for matching custom words.
//!
//! Ported from `natural` 0.5.0 (`src/phonetics.rs`, MIT), the crate Handy
//! uses, with the same encoding: the first character is kept as it is, the
//! rest map to digits for lowercase ASCII letters, runs collapse after `h`
//! and `w` are dropped, vowels are dropped, and the code is padded or cut to
//! four characters.

// Rust guideline compliant 2026-02-21

/// Whether `a` and `b` have the same Soundex code.
///
/// # Panics
///
/// Panics if either word is empty; callers only pass non-empty keys.
pub(crate) fn soundex(a: &str, b: &str) -> bool {
    encode(a) == encode(b)
}

fn encode(word: &str) -> [char; 4] {
    let mut chars = word.chars();
    let first = chars.next().expect("soundex needs a non-empty word");
    let mut digits: Vec<char> = std::iter::once(first)
        .chain(chars.map(digit))
        .filter(|&c| c != '9')
        .collect();
    digits.dedup();
    digits.retain(|&c| c != '0');

    let mut code = ['0'; 4];
    for (slot, c) in code.iter_mut().zip(digits) {
        *slot = c;
    }
    code
}

/// The Soundex digit of `c`. `9` marks `h` and `w` and `0` a vowel (or any
/// other character); both are removed after encoding.
fn digit(c: char) -> char {
    match c {
        'b' | 'f' | 'p' | 'v' => '1',
        'c' | 'g' | 'j' | 'k' | 'q' | 's' | 'x' | 'z' => '2',
        'd' | 't' => '3',
        'l' => '4',
        'm' | 'n' => '5',
        'r' => '6',
        'h' | 'w' => '9',
        _ => '0',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similar_names_share_a_code() {
        assert!(soundex("robert", "rupert"));
        assert!(soundex("chargebee", "chargeb"));
        assert!(!soundex("robert", "rubin"));
    }

    #[test]
    fn short_words_are_padded() {
        assert_eq!(encode("lee"), ['l', '0', '0', '0']);
    }

    #[test]
    fn the_first_letter_is_kept_as_it_is() {
        // As in `natural`: the first character is not encoded, so a first
        // letter that would collapse with the next one does not.
        assert_eq!(encode("pfister"), ['p', '1', '2', '3']);
    }
}
