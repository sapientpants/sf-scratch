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

/// The first word of `text`, split at white space as [`reversed_words`] splits
/// it, or `None` where `text` has no word.
///
/// ```
/// assert_eq!(sf_scratch::first_word("  one two"), Some("one"));
/// assert_eq!(sf_scratch::first_word(" \t\n"), None);
/// ```
#[must_use]
pub fn first_word(text: &str) -> Option<&str> {
    text.split_whitespace().next()
}

/// The words of `text`, split at white space as [`reversed_words`] splits it,
/// whose length in characters is greater than `length`, in their order.
///
/// ```
/// assert_eq!(
///     sf_scratch::words_longer_than("a bb ccc dddd", 2),
///     ["ccc", "dddd"]
/// );
/// assert_eq!(sf_scratch::words_longer_than(" \t\n", 0), Vec::<&str>::new());
/// ```
#[must_use]
pub fn words_longer_than(text: &str, length: usize) -> Vec<&str> {
    text.split_whitespace()
        .filter(|word| word.chars().count() > length)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{first_word, reversed_words, words_longer_than};

    #[test]
    fn the_words_longer_than_a_length_come_in_order() {
        assert_eq!(words_longer_than("a bb ccc dddd", 2), ["ccc", "dddd"]);
    }

    #[test]
    fn the_length_of_a_word_counts_characters_not_bytes() {
        assert_eq!(words_longer_than("élan", 3), ["élan"]);
        assert_eq!(words_longer_than("élan", 4), Vec::<&str>::new());
    }

    #[test]
    fn a_text_of_white_space_has_no_words_longer_than_a_length() {
        assert_eq!(words_longer_than(" \t\n", 0), Vec::<&str>::new());
        assert_eq!(words_longer_than("", 0), Vec::<&str>::new());
    }

    #[test]
    fn the_words_come_in_reverse_order() {
        assert_eq!(reversed_words("a b c"), "c b a");
    }

    #[test]
    fn a_text_of_white_space_has_no_words() {
        assert_eq!(reversed_words(" \t\n"), "");
    }

    #[test]
    fn the_first_word_follows_leading_white_space() {
        assert_eq!(first_word("  one two"), Some("one"));
    }

    #[test]
    fn a_text_of_white_space_has_no_first_word() {
        assert_eq!(first_word(" \t\n"), None);
        assert_eq!(first_word(""), None);
    }
}
