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
/// in their order, each with its first character in upper case, and joined by
/// one space.
///
/// A first character whose upper case is more than one character, such as
/// `ß`, becomes all of them.
///
/// ```
/// assert_eq!(sf_scratch::capitalised_words("one  two three"), "One Two Three");
/// assert_eq!(sf_scratch::capitalised_words("élan vital"), "Élan Vital");
/// assert_eq!(sf_scratch::capitalised_words(" \t\n"), "");
/// ```
#[must_use]
pub fn capitalised_words(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The words of `text`, split at white space as [`reversed_words`] splits it,
/// whose length in characters, not bytes, is greater than `length`, in their
/// order.
///
/// ```
/// assert_eq!(sf_scratch::words_longer_than("a bb ccc dddd", 2), ["ccc", "dddd"]);
/// assert_eq!(sf_scratch::words_longer_than("élan", 3), ["élan"]);
/// assert_eq!(sf_scratch::words_longer_than(" \t\n", 0), [] as [&str; 0]);
/// ```
#[must_use]
pub fn words_longer_than(text: &str, length: usize) -> Vec<&str> {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        if word.chars().count() > length {
            words.push(word);
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::{capitalised_words, first_word, reversed_words, words_longer_than};

    #[test]
    fn only_the_words_longer_than_the_length_come_in_order() {
        assert_eq!(words_longer_than("a bb ccc dddd", 2), ["ccc", "dddd"]);
    }

    #[test]
    fn a_word_is_measured_in_characters_not_bytes() {
        assert_eq!(words_longer_than("élan", 3), ["élan"]);
        assert_eq!(words_longer_than("élan", 4), [] as [&str; 0]);
    }

    #[test]
    fn a_text_of_white_space_has_no_words_longer_than_a_length() {
        assert_eq!(words_longer_than(" \t\n", 0), [] as [&str; 0]);
        assert_eq!(words_longer_than("", 0), [] as [&str; 0]);
    }

    #[test]
    fn a_word_of_exactly_the_length_is_left_out() {
        assert_eq!(words_longer_than("ab abc", 2), ["abc"]);
    }

    #[test]
    fn each_word_is_capitalised_in_order() {
        assert_eq!(capitalised_words("one two three"), "One Two Three");
    }

    #[test]
    fn a_non_ascii_first_character_is_capitalised() {
        assert_eq!(capitalised_words("élan vital"), "Élan Vital");
    }

    #[test]
    fn a_text_of_white_space_has_no_capitalised_words() {
        assert_eq!(capitalised_words(" \t\n"), "");
    }

    #[test]
    fn an_empty_text_has_no_words_to_capitalise() {
        assert_eq!(capitalised_words(""), "");
    }

    #[test]
    fn only_the_first_character_changes() {
        assert_eq!(capitalised_words("  mIxEd\tcase "), "MIxEd Case");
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
