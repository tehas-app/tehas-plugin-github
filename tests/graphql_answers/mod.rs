//! What the laws of the graphql readers share: a recorded answer's bytes, the
//! answers that are none, the port's word for an act, and the items of one page
//! of the open work.

use std::fs;

use github_adapter::bindings::exports::tehas::adapter::site::WorkItem;
use github_adapter::bindings::tehas::adapter::outcome::Act;
use github_adapter::reads_open_work::{work_page, Events, ItemAnswer};
use tehas_ports::Unread;

/// The bytes of a recording: the whole file, or, when it carries a
/// whole http answer (status line, headers, blank line), the bytes
/// after the blank line.
pub fn recorded(path: &str) -> Vec<u8> {
    let bytes = fs::read(format!(
        "{}/tests/recorded/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("the recording {path} is not there: {e}"));
    if !bytes.starts_with(b"HTTP/") {
        return bytes;
    }
    let text = String::from_utf8(bytes).expect("a recording is utf-8");
    let body = text
        .find("\r\n\r\n")
        .map(|i| i + 4)
        .or_else(|| text.find("\n\n").map(|i| i + 2));
    body.map_or_else(
        || text.clone().into_bytes(),
        |i| text.as_bytes()[i..].to_vec(),
    )
}

/// The answers that are no answer at all: no JSON, a non-empty errors
/// list, a null data, and a data the answer does not carry.
pub const UNREADABLE: [&[u8]; 4] = [
    b"this is no json at all",
    br#"{"errors":[{"type":"OOPS","message":"no"}]}"#,
    br#"{"data":null}"#,
    br#"{}"#,
];

/// The port's word for an act, spelled as the port's table holds it.
pub fn act_word(act: &Act) -> &'static str {
    match act {
        Act::Approve => "Approve",
        Act::Plan => "Plan",
        Act::Refine => "Refine",
        Act::Finish => "Finish",
        Act::Block => "Block",
        Act::Pause => "Pause",
        Act::Unknown => "Unknown",
    }
}

/// The items of a page, each its number and its own answer.
pub type WorkItems = Vec<(String, Result<WorkItem, Unread>)>;

/// The items of one page of the open work; the page's own words are its
/// walk's.
pub fn work_items(body: &[u8], events: Events, changes: bool) -> Result<WorkItems, Unread> {
    let item = |answer| match answer {
        ItemAnswer::Whole(work) => Ok(*work),
        ItemAnswer::Unread(word) => Err(word),
        ItemAnswer::Forbidden => panic!("no answer of these laws refuses one issue"),
    };
    Ok(work_page(body, events, changes, &[], false)?
        .items
        .into_iter()
        .map(|read| (read.number, item(read.answer)))
        .collect())
}
