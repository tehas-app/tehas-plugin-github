//! The blueprints a change's text says it closes: the factory's reading
//! of GitHub's closing words, `closes_issue` and `negated` of
//! console/core/src/issue_pull.rs:26-120 and `says_closes` of
//! console/github/src/port/code_host/change.rs:897-919, ported whole. A
//! pure module: a text in, an answer out.
//!
//! One departure, so that every text the site gives has an answer: the
//! factory finds the last word's start one byte past the white space
//! before it (issue_pull.rs:76-79), which is no character's boundary where
//! that white space is wider than a byte. Here the word starts past the
//! whole white space, which is the reading the factory means.
//!
//! A text is read in one pass: each reference is judged once, by the few
//! words before it, so the work grows with the length of the text.

use std::collections::BTreeSet;

/// The words of closing the factory reads (issue_pull.rs:31-33).
const WORDS: [&str; 9] = [
    "closes", "close", "closed", "fixes", "fix", "fixed", "resolves", "resolve", "resolved",
];

/// The words that deny a closing word (issue_pull.rs:115).
const NO: [&str; 3] = ["not", "no", "never"];

/// The signs of the longest word of closing, with the mark on its end.
const LONGEST: usize = "resolves:".len();

/// Told of the signs that a reading looks at, which the tests count: the
/// work on a text is known by them, whatever the machine is.
#[cfg(not(test))]
fn read(_signs: usize) {}
#[cfg(test)]
use tests::read;

/// Whether a text closes the blueprint `issue`: a word of closing, the
/// reference, and no longer number after it (issue_pull.rs:26-104).
/// `#70` does not name 7, and a bare `#7` names nothing.
pub fn closes_issue(text: &str, issue: u64) -> bool {
    let issue = issue.to_string();
    let lower = text.to_ascii_lowercase();
    let is_said =
        references(&lower).any(|(at, digits)| digits == issue && is_closed(&lower, at, digits));
    is_said
}

/// Each `#` of a text with the digits that stand right after it, none of
/// them for a `#` before another sign.
fn references(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.match_indices('#').map(|(at, _)| {
        let rest = &text[at + 1..];
        let end = rest.bytes().take_while(u8::is_ascii_digit).count();
        read(1 + end);
        (at, &rest[..end])
    })
}

/// Whether the reference at `at` of `lower`, a text in small letters, is
/// one that a word of closing closes. It looks back no further than the
/// white space before the reference, the longest word of closing and the
/// two words before that one.
fn is_closed(lower: &str, at: usize, digits: &str) -> bool {
    // What may stand after the reference: white space, or the punctuation
    // a body puts after it.
    let ends = |one: u8| {
        one.is_ascii_whitespace() || matches!(one, b'.' | b',' | b';' | b':' | b')' | b']')
    };
    let after = lower.as_bytes().get(at + 1 + digits.len());
    if after.is_some_and(|one| !ends(*one)) {
        return false;
    }
    // The reference is a word of its own: white space, or one of the
    // writer's marks, stands before its `#`.
    let upto = &lower[..at];
    if !upto.ends_with(|one: char| one.is_whitespace() || one == ':' || one == '.') {
        return false;
    }
    // The words that came before the number. The last one is a word of
    // closing with the one mark a writer may leave on its end: `close: #7`,
    // `This fixes #7.`.
    let before = upto.trim_end();
    read(upto.len() - before.len() + LONGEST);
    let word = before.strip_suffix([':', '.']).unwrap_or(before);
    let is_word = WORDS.iter().any(|one| {
        // A word of closing is a word of its own.
        (word.strip_suffix(one))
            .is_some_and(|lead| lead.is_empty() || lead.ends_with(char::is_whitespace))
    });
    // Asked last: it reads whole words, and those before a word of closing
    // alone, so none is read for more than the two references after it.
    is_word && !negated(before)
}

/// Whether the words before a closing word deny it: the word before it,
/// the one before that, or a word ending in `n't` (issue_pull.rs:106-120).
fn negated(before: &str) -> bool {
    before
        .rsplit(char::is_whitespace)
        .take(3)
        .inspect(|word| read(word.len() + 1))
        .any(|word| NO.contains(&word) || word.ends_with("n't"))
}

/// The blueprints of this project the text names with GitHub's closing
/// syntax, each once, in the order they first stand in the text
/// (change.rs:897-919). `text` is the body without this item's markers. A
/// link or `<owner>/<repo>#5` is not read: this reads fewer, never more. A
/// number no blueprint can carry, 0 or past a u64, names nothing.
pub fn says_closes(text: &str) -> Vec<u64> {
    let lower = text.to_ascii_lowercase();
    let number = |digits: &str| digits.parse::<u64>().ok().filter(|n| *n > 0);
    let mut closed: BTreeSet<u64> = references(&lower)
        // `#07` is no reference to 7.
        .filter(|(at, digits)| !digits.starts_with('0') && is_closed(&lower, *at, digits))
        .filter_map(|(_, digits)| number(digits))
        .collect();
    // Where a number first stands may be before the words that close it.
    let mut said: Vec<u64> = references(&lower)
        .filter_map(|(_, digits)| number(digits))
        .collect();
    said.retain(|n| closed.remove(n));
    said
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// The most signs a body can have on the site.
    const MOST: usize = 65_536;

    thread_local!(static READ: Cell<usize> = const { Cell::new(0) });

    pub(super) fn read(signs: usize) {
        READ.with(|sum| sum.set(sum.get() + signs));
    }

    /// A text is read in one pass: the signs looked at stay within a fixed
    /// number for each sign of the text, whatever stands in it.
    #[test]
    fn the_work_on_a_text_grows_with_its_length_alone() {
        let many = |piece: &str| piece.repeat(MOST / piece.len());
        let word = "x".repeat(MOST - 20);
        let numbers: String = (1..9000).map(|n| format!("fix #{n}.")).collect();
        for text in [
            many("#7."),
            many("#7 "),
            many("#"),
            many(".#07"),
            many("fixes #7."),
            many("fixes:#7 "),
            many("no fix #7 "),
            many("\u{2003}#7"),
            numbers[..numbers.len().min(MOST)].to_string(),
            format!("{word}.#7.#8.#9"),
            format!("{word} fix #7 fix #8"),
            format!("fix{}#7 #7 #7", " ".repeat(MOST - 20)),
            format!("#{}", "9".repeat(MOST - 1)),
        ] {
            READ.with(|sum| sum.set(0));
            says_closes(&text);
            let work = READ.with(Cell::get);
            let front: String = text.chars().take(12).collect();
            // At most: its references twice, and before each of them the
            // longest word of closing and three words.
            assert!(work <= 12 * text.len(), "{front:?}: {work} signs read");
            assert!(work > 0, "{front:?}: nothing was counted");
        }
    }
}
