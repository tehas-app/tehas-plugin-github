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

/// The words of closing the factory reads (issue_pull.rs:31-33).
const WORDS: [&str; 9] = [
    "closes", "close", "closed", "fixes", "fix", "fixed", "resolves", "resolve", "resolved",
];

/// The words that deny a closing word (issue_pull.rs:115).
const NO: [&str; 3] = ["not", "no", "never"];

/// Whether a text closes the blueprint `issue`: a word of closing, the
/// reference, and no longer number after it (issue_pull.rs:26-104).
/// `#70` does not name 7, and a bare `#7` names nothing.
pub fn closes_issue(text: &str, issue: u64) -> bool {
    let reference = format!("#{issue}");
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let at = reference.as_bytes();
    // What may stand after the reference: white space, or the punctuation
    // a body puts after it. A digit would make the number longer.
    let ends = |one: u8| {
        one.is_ascii_whitespace() || matches!(one, b'.' | b',' | b';' | b':' | b')' | b']')
    };
    bytes
        .windows(at.len())
        .enumerate()
        .filter(|(_, w)| *w == at)
        .any(|(i, _)| {
            if bytes.get(i + at.len()).is_some_and(|one| !ends(*one)) {
                return false;
            }
            // `#` is one byte, so `i` is a character's boundary.
            let Some(upto) = lower.get(..i) else {
                return false;
            };
            // The reference is a word of its own: white space, or one of
            // the writer's marks, stands before its `#`.
            match upto.chars().last() {
                None => return false,
                Some(one) if one.is_whitespace() || one == ':' || one == '.' => {}
                Some(_) => return false,
            }
            // The words that came before the number.
            let before = upto.trim_end();
            if negated(before) {
                return false;
            }
            // Where the last word begins: just past the last white space,
            // the whole of it, or at the text's own beginning.
            let head = before
                .char_indices()
                .rev()
                .find(|(_, c)| c.is_whitespace())
                .map_or(0, |(k, c)| k + c.len_utf8());
            let (lead, tail) = before.split_at(head);
            // A word of closing is a word of its own.
            if !lead.is_empty() && !lead.ends_with(char::is_whitespace) {
                return false;
            }
            // The word of closing, and the one mark a writer may leave on
            // its end: `close: #7`, `This fixes #7.`.
            WORDS.iter().any(|word| match tail.strip_prefix(*word) {
                None => false,
                Some(rest) => rest.is_empty() || rest == ":" || rest == ".",
            })
        })
}

/// Whether the words before a closing word deny it: the word before it,
/// the one before that, or a word ending in `n't` (issue_pull.rs:106-120).
fn negated(before: &str) -> bool {
    before
        .rsplit(char::is_whitespace)
        .take(3)
        .any(|word| NO.contains(&word) || word.ends_with("n't"))
}

/// The blueprints of this project the text names with GitHub's closing
/// syntax, each once, in the order they first stand in the text
/// (change.rs:897-919). `text` is the body without this item's markers. A
/// link or `<owner>/<repo>#5` is not read: this reads fewer, never more. A
/// number no blueprint can carry, 0 or past a u64, names nothing.
pub fn says_closes(text: &str) -> Vec<u64> {
    let mut said: Vec<u64> = Vec::new();
    for (i, _) in text.match_indices('#') {
        let digits: String = text
            .get(i + 1..)
            .unwrap_or("")
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        let Some(n) = digits.parse::<u64>().ok().filter(|n| *n > 0) else {
            continue;
        };
        if !said.contains(&n) && closes_issue(text, n) {
            said.push(n);
        }
    }
    said
}
