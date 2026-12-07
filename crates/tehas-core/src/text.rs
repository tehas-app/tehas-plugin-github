//! The finder of one of our markers in a text: the copy of
//! `console/core/src/text.rs` at the revision `dist/PROVENANCE` names, taken to
//! the two items the adapter's core asks (the file's other rules stay in
//! the factory; a change to this rule is brought here by a commit that
//! says so).

/// Whether `text` has a marker, found as the factory's `disarm` and the
/// relay find one. Whatever a host builder posts of foreign text must
/// answer false.
pub fn has_marker(text: &str) -> bool {
    colons(text).next().is_some()
}

/// The byte offset of the colon of each `tehas:` that follows a `<!--`.
fn colons(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.match_indices("<!--").filter_map(move |(at, _)| {
        let start = at + 4;
        let rest = text[start..].trim_start_matches(char::is_whitespace);
        let word = text.len() - rest.len();
        rest.get(..6)
            .is_some_and(|w| w.eq_ignore_ascii_case("tehas:"))
            .then_some(word + 5)
    })
}
