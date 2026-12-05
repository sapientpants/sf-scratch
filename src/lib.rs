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

/// How many words `text` holds, split at white space as [`reversed_words`]
/// splits them.
///
/// ```
/// assert_eq!(sf_scratch::word_count("one two  three"), 3);
/// assert_eq!(sf_scratch::word_count(" \t\n"), 0);
/// ```
#[must_use]
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::{reversed_words, word_count};

    #[test]
    fn the_words_of_a_text_are_counted() {
        assert_eq!(word_count("one two  three"), 3);
    }

    #[test]
    fn a_text_of_white_space_counts_no_words() {
        assert_eq!(word_count(" \t\n"), 0);
    }

    #[test]
    fn the_words_come_in_reverse_order() {
        assert_eq!(reversed_words("a b c"), "c b a");
    }

    #[test]
    fn a_text_of_white_space_has_no_words() {
        assert_eq!(reversed_words(" \t\n"), "");
    }
}
