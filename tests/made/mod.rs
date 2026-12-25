//! The answers made by hand in `tests/made`, for what cannot be recorded
//! on demand. `README.md` beside this file says what one holds.

use std::path::Path;

use serde_json::Value;

/// One made answer: its status, its headers and its body.
pub type Made = (u16, Vec<(String, String)>, Vec<u8>);

/// The made answer `name`, once for each status its file gives. A file
/// that does not say it is made, or names no page of GitHub's
/// documentation, is refused.
pub fn answers(name: &str) -> Vec<Made> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/made")
        .join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    let file: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let word = |key: &str| file[key].as_str().unwrap_or_default().to_string();
    assert!(
        word("made").starts_with("by hand"),
        "{name}: not marked as made"
    );
    assert!(
        word("follows").starts_with("https://docs.github.com/"),
        "{name}: names no page of GitHub's documentation"
    );
    let headers: Vec<(String, String)> =
        serde_json::from_value(file["headers"].clone()).expect("pairs of a name and a value");
    let statuses: Vec<u16> =
        serde_json::from_value(file["statuses"].clone()).expect("a list of statuses");
    assert!(!statuses.is_empty(), "{name}: no status");
    let body = file["body"].to_string().into_bytes();
    statuses
        .into_iter()
        .map(|status| (status, headers.clone(), body.clone()))
        .collect()
}
