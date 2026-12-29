//! Alphabetical order, for people rather than computers.

use std::iter;

use unicode_normalization::{UnicodeNormalization as _, char::is_combining_mark};

/// Digits a number is padded to, so that "2" comes before "10".
const NUMBER_WIDTH: usize = 20;

/// Sorting by this ignores case and accents, and compares numbers by their value.
pub(crate) fn sort_key(name: &str) -> String {
    let plain = name
        .trim()
        .nfkd()
        .filter(|character| !is_combining_mark(*character))
        .flat_map(char::to_lowercase);
    let mut key = String::new();
    let mut number = String::new();
    for character in plain {
        if character.is_ascii_digit() {
            number.push(character);
        } else {
            push_number(&mut key, &mut number);
            key.push(character);
        }
    }
    push_number(&mut key, &mut number);
    key
}

fn push_number(key: &mut String, number: &mut String) {
    if !number.is_empty() {
        key.extend(iter::repeat_n(
            '0',
            NUMBER_WIDTH.saturating_sub(number.len()),
        ));
        key.push_str(number);
        number.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_like_people_do() {
        let mut names = [
            "zebra", "Éclair", "Part 10", "eagle", "Part 2", "Echo", "apple",
        ];
        names.sort_by_key(|name| sort_key(name));
        assert_eq!(
            names,
            [
                "apple", "eagle", "Echo", "Éclair", "Part 2", "Part 10", "zebra"
            ]
        );
    }
}
