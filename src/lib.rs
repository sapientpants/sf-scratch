//! The crate of the scratch repository. The factory's runs on this repository
//! change it; nothing depends on it.

/// The words of `text`, split at white space, in reverse order and joined by
/// one space.
///
/// ```
/// assert_eq!(sf_scratch::reversed_words("one two  three"), "three two one");
/// ```
#[must_use]
pub fn reversed_words(text: &str) -> String {
    text.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

/// The longest word of `text`, split at white space as [`reversed_words`]
/// does, or `None` for a text without words. Length counts characters; of
/// words that share the greatest length, the first is returned.
///
/// ```
/// assert_eq!(sf_scratch::longest_word("a bb ccc dd"), Some("ccc"));
/// assert_eq!(sf_scratch::longest_word(" \t\n"), None);
/// ```
#[must_use]
pub fn longest_word(text: &str) -> Option<&str> {
    text.split_whitespace()
        .fold(None, |longest, word| match longest {
            Some(best) if best.chars().count() >= word.chars().count() => Some(best),
            _ => Some(word),
        })
}

#[cfg(test)]
mod tests {
    use super::{longest_word, reversed_words};

    #[test]
    fn the_words_come_in_reverse_order() {
        assert_eq!(reversed_words("a b c"), "c b a");
    }

    #[test]
    fn a_text_of_white_space_has_no_words() {
        assert_eq!(reversed_words(" \t\n"), "");
    }

    #[test]
    fn the_longest_word_is_returned() {
        assert_eq!(longest_word("a bb ccc dd"), Some("ccc"));
    }

    #[test]
    fn a_text_of_white_space_has_no_longest_word() {
        assert_eq!(longest_word(" \t\n"), None);
        assert_eq!(longest_word(""), None);
    }

    #[test]
    fn of_words_of_equal_length_the_first_is_returned() {
        assert_eq!(longest_word("ab cd ef"), Some("ab"));
        assert_eq!(longest_word("x abc def y"), Some("abc"));
    }

    #[test]
    fn length_counts_characters_not_bytes() {
        assert_eq!(longest_word("\u{e9}\u{e9} abc"), Some("abc"));
    }
}
