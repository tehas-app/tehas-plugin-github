//! The tickets realm's writes (tehas-app/tehas-plugin-github#56): a
//! ticket closed, a note on it, and its title or text edited. Each
//! method is one function here, called by the export with a [`Writer`]
//! that holds the call's words; every write leaves through it.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/port/writes.rs, `close_at`, `note` and `edit`,
//! 135 to 273) and its markers' (console/github/src/markers.rs, `write`,
//! `edit`, `render` and `foreign_text`), held to decision 1146:
//!
//! - A close reads the issue first: a closed one is done with nothing
//!   sent and answers its `closed_at`; an open one is one `PATCH` of
//!   `issues.update`, its state and the reason GitHub keeps.
//! - A note reads the issue first, then one `POST` of `issues.comment`,
//!   its body the call's text and the bytes [`render`] makes of the
//!   call's typed markers, laid out as [`written`] says. It answers the
//!   comment's REST id and its `#issuecomment` link.
//! - An edit reads the issue first and holds it to `since`, then one
//!   `PATCH` of what changes. Its body is re-rendered, never copied:
//!   the stored body is parsed into its typed layout, its text, each
//!   marker typed on its own lines and each line end as the reader reads
//!   it, LF, CRLF or a lone CR; the text and markers are changed as the
//!   call says, and the body is rendered again from the layout, byte
//!   equal to in-tree's ([`edited`], decisions 1164 and 1170). A stored
//!   body that does not render back to its own bytes does not parse,
//!   and is `Refused(Invalid)` with nothing sent. The item's own text and
//!   markers go back only as kept pieces of the issue they were read
//!   from, so a marker edit without text keeps them (decision 1163).
//! - A text of the call that holds marker syntax, a title, a note's
//!   body, a block's note, is `Refused(Invalid)` before any request
//!   ([`foreign_text`]).
//! - A write that may have landed is settled by one read and never sent
//!   again: the issue for a close and an edit, the issue's notes at the
//!   place the read before counted for a note.
//!
//! The marker reading is the crate's one reader, `reads_rest`'s; the
//! rendering is the factory's `table::marker_text` over the rows of
//! host/markers.tsv.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::markers_edit;
use crate::routes::{self, Call};
use crate::transport::Transport;
use crate::writes_rest::{Did, Field, Settled, Settler, Write, Writer};

/// The read of one issue: before every write, and the settle of a close
/// and an edit.
const ISSUE: &str = "issues.get";
/// The write of an issue's state, title and body.
const UPDATE: &str = "issues.update";
/// The write of a comment on an issue.
const COMMENT: &str = "issues.comment";
/// The read of an issue's notes, the settle of a note.
const NOTES: &str = "tickets.notes";
/// The notes the settle of a note reads on one page.
const PAGE: u64 = 100;

// ------------------------------------------------------------- the writes

/// `ticket_writes.close`: the ticket `key` closed for `reason`.
pub fn close<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    reason: &wit_site::CloseReason,
) -> Did<()> {
    close_at(w, key, reason).map(|_| ())
}

/// `ticket_writes.close-at`: the ticket `key` closed for `reason`, with
/// the time the site gives the close, when it gives one. The issue read,
/// then one `PATCH` of its state and the reason GitHub keeps; a closed
/// issue is done with nothing sent and keeps the reason it has
/// (writes.rs:145-166).
pub fn close_at<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    reason: &wit_site::CloseReason,
) -> Did<Option<wit_site::At>> {
    let number = ticket_number(key)?;
    let now = read_first(w, &number)?;
    if now.state()? == "closed" {
        return Ok(now.closed_at);
    }
    let why = match reason {
        wit_site::CloseReason::Done => "completed",
        wit_site::CloseReason::NotPlanned => "not_planned",
        wit_site::CloseReason::Duplicate(_) => "duplicate",
    };
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(vec![
            ("state", Field::Word("closed")),
            ("state_reason", Field::Word(why)),
        ]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], body: &[u8]| {
        let issue = issue_of(body, &number)?;
        match issue.state()? {
            "closed" => Ok(issue.closed_at),
            _ => Err(Outcome::Unread(Unread::Inconsistent)),
        }
    };
    let settle = |s: &mut Settler<'_, T>| match s
        .read(ISSUE, &issue_call(&number), |_, _, b| issue_of(b, &number))
    {
        Ok(again) if again.state == Some("closed") => Settled::Done(again.closed_at),
        Ok(again) if again.state == Some("open") => Settled::NotSent,
        _ => Settled::Unknown,
    };
    w.send_settled(&write, read, settle)
}

/// `ticket_writes.note`: a note of `body` with `markers` on the ticket
/// `key`. Its body is [`written`], refused before any request; then the
/// issue read, then one `POST` (writes.rs:175-184). A note that may have
/// landed is settled by one read of the issue's notes at the place the
/// read before counted: the note there with the bytes sent is done;
/// anything else stays `sent: Maybe`.
pub fn note<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    body: &str,
    markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    let number = ticket_number(key)?;
    let item = item_of(&number)?;
    let (sent, field) = markers_edit::written_field(body, markers, item)?;
    let now = read_first(w, &number)?;
    let write = Write {
        operation: COMMENT,
        arguments: bound(&number),
        body: Some(vec![("body", field)]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        comment_of(&v, &number)
    };
    let settle = |s: &mut Settler<'_, T>| {
        let Some(count) = now.comments else {
            return Settled::Unknown;
        };
        let call = Call {
            arguments: arguments(&number),
            query: vec![
                ("per_page".to_string(), PAGE.to_string()),
                ("page".to_string(), (count / PAGE + 1).to_string()),
            ],
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        let at = usize::try_from(count % PAGE).unwrap_or(usize::MAX);
        let found = s.read(NOTES, &call, |_, _, b| {
            let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
            let list = v.as_array().ok_or_else(malformed)?;
            match list.get(at) {
                Some(c) if c.get("body").and_then(Value::as_str) == Some(sent.as_str()) => {
                    comment_of(c, &number).map(Some)
                }
                _ => Ok(None),
            }
        });
        match found {
            Ok(Some(posted)) => Settled::Done(posted),
            _ => Settled::Unknown,
        }
    };
    w.send_settled(&write, read, settle)
}

/// `ticket_writes.edit`: the ticket `key`'s title and text edited, its
/// markers set and dropped by `markers`, where it still stands at
/// `since` (writes.rs:208-273). The guards refuse before any request.
/// The issue read and held to `since`; then one `PATCH` of what
/// changes, its body [`edited`]; nothing that would not change is sent.
/// A marker edit without text keeps the item's own text through the
/// same render (decision 1163; the cycle's last attempt).
/// A `PATCH` that may have landed is settled by one read: at the
/// revision of what was sent it is done, still at `since` it was not
/// sent, else it stays `sent: Maybe`.
pub fn edit<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    title: Option<&str>,
    text: Option<&str>,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    let number = ticket_number(key)?;
    let item = item_of(&number)?;
    markers_edit::guard_edit(text, markers)?;
    if title.is_some_and(markers_edit::foreign_text) {
        return Err(invalid());
    }
    let changes_markers = !markers.set.is_empty() || !markers.drop.is_empty();
    let now = read_first(w, &number)?;
    match &now.revision {
        Some(r) if r == since => {}
        Some(_) => return Err(Outcome::Conflict(Lost::Changed)),
        None => return Err(malformed()),
    }
    let body = match text.is_some() || changes_markers {
        true => markers_edit::edit_body(&now.body, text, markers, item)?,
        false => None,
    };
    let title = title.filter(|t| Some(*t) != now.title.as_deref());
    let mut fields = Vec::new();
    if let Some(t) = title {
        fields.push(("title", Field::Given(t.to_string())));
    }
    let sent = revision_of(
        title.or(now.title.as_deref()).unwrap_or_default(),
        body.as_ref().map_or(now.body.as_str(), |(b, _)| b.as_str()),
    );
    if let Some((_, field)) = body {
        fields.push(("body", field));
    }
    if fields.is_empty() {
        return Ok(now.link);
    }
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| issue_of(b, &number).map(|i| i.link);
    let settle = |s: &mut Settler<'_, T>| match s
        .read(ISSUE, &issue_call(&number), |_, _, b| issue_of(b, &number))
    {
        Ok(again) if again.revision.as_ref() == Some(&sent) => Settled::Done(again.link),
        Ok(again) if again.revision.as_ref() == Some(since) => Settled::NotSent,
        _ => Settled::Unknown,
    };
    w.send_settled(&write, read, settle)
}

// ------------------------------------------------------------ the issue

/// An issue as a read or a write answers it (writes.rs:393-438).
struct Issue {
    title: Option<String>,
    body: String,
    link: wit_site::WebLink,
    state: Option<&'static str>,
    closed_at: Option<wit_site::At>,
    comments: Option<u64>,
    revision: Option<wit_site::Revision>,
}

impl Issue {
    /// Its state, `open` or `closed`; any other answer does not read
    /// (writes.rs:474-481).
    fn state(&self) -> Did<&'static str> {
        self.state.ok_or_else(malformed)
    }
}

/// The issue of GitHub's answer `body`, held to be the issue `number`:
/// an answer that does not parse or lacks a field every issue has is
/// `Unread(Malformed)`; a pull request is `NotFound`; an answer of
/// another number, or a link that is not that issue's, is
/// `Unread(Inconsistent)` (writes.rs:384-438).
fn issue_of(body: &[u8], number: &str) -> Did<Issue> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let text = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(malformed()),
    };
    if v.get("pull_request").is_some_and(|p| !p.is_null()) {
        return Err(Outcome::NotFound);
    }
    if got.to_string() != number
        || !crate::reads_rest::web_link(link)
        || !link.ends_with(&format!("/issues/{number}"))
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    let title = v.get("title").and_then(Value::as_str).map(str::to_string);
    let state = match v.get("state").and_then(Value::as_str) {
        Some("open") => Some("open"),
        Some("closed") => Some("closed"),
        _ => None,
    };
    let closed_at = match v.get("closed_at") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(epoch(s).ok_or_else(malformed)?),
        Some(_) => return Err(malformed()),
    };
    let revision = title.as_deref().map(|t| revision_of(t, &text));
    Ok(Issue {
        title,
        body: text,
        link: link.to_string(),
        state,
        closed_at,
        comments: v.get("comments").and_then(Value::as_u64),
        revision,
    })
}

/// The comment of GitHub's answer `v`: its REST id and its link, which
/// must be the comment's on the issue `number`
/// (blueprint_writes.rs:378-396).
fn comment_of(v: &Value, number: &str) -> Did<wit_site::PostedCommentId> {
    let id = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !crate::reads_rest::web_link(link)
        || !link.ends_with(&format!("/issues/{number}#issuecomment-{id}"))
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(wit_site::PostedCommentId {
        id: id.to_string(),
        link: link.to_string(),
    })
}

/// The issue's read before a write, held to be the issue `number`. A
/// failure of the read is its outcome, with nothing sent
/// (writes.rs:381-391).
fn read_first<T: Transport>(w: &mut Writer<'_, T>, number: &str) -> Did<Issue> {
    w.read(ISSUE, &issue_call(number), |_, _, b| issue_of(b, number))
        .map_err(unsent)
}

/// A failure before any write: whatever it met, nothing was sent.
fn unsent(o: Outcome) -> Outcome {
    match o {
        Outcome::Unavailable { why, .. } => Outcome::Unavailable {
            why,
            sent: Sent::No,
        },
        other => other,
    }
}

/// The revision of a title and a body: the two sums joined by a colon,
/// the title's with carriage returns and newlines dropped and the body's
/// with carriage returns dropped (the factory's `text_revision`,
/// blueprint_writes.rs:301; the reads' `revision_of`,
/// src/reads_graphql.rs:971).
fn revision_of(title: &str, body: &str) -> String {
    let title = title.replace(['\r', '\n'], "");
    let body = body.replace('\r', "");
    format!(
        "{}:{}",
        tehas_core::sum::sha256_hex(title.as_bytes()),
        tehas_core::sum::sha256_hex(body.as_bytes())
    )
}

/// Seconds since the epoch of GitHub's `YYYY-MM-DDTHH:MM:SSZ`, None for
/// any other text (the reads' `epoch`, src/reads_rest.rs:197).
fn epoch(text: &str) -> Option<i64> {
    let b = text.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return None;
    }
    let num = |from: usize, to: usize| -> Option<i64> {
        let s = text.get(from..to)?;
        s.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| s.parse().ok())?
    };
    let (y, m, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (hh, mm, ss) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let month = usize::try_from(m.checked_sub(1)?).ok()?;
    if month > 11 || d < 1 || d > *days_in.get(month)? || hh > 23 || mm > 59 || ss > 59 {
        return None;
    }
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hh * 3_600 + mm * 60 + ss)
}

// ------------------------------------------------------------ the words

/// The number of a ticket the issue routes take: a decimal of the
/// mapping's `number` type, no leading zero, never 0; a key is no
/// number. `Refused(Invalid)` with nothing sent (the factory's
/// `port::number`, console/github/src/port/mod.rs:66-71).
fn ticket_number(key: &wit_site::TicketKey) -> Did<String> {
    match key {
        wit_site::TicketKey::Number(word)
            if routes::check_value("number", word).is_ok() && !word.starts_with('0') =>
        {
            Ok(word.clone())
        }
        _ => Err(invalid()),
    }
}

/// The item a ticket's markers are read on: its number.
fn item_of(number: &str) -> Did<u64> {
    number.parse().map_err(|_| invalid())
}

/// The arguments of a read of the issue `number`.
fn arguments(number: &str) -> Vec<(String, String)> {
    vec![("number".to_string(), number.to_string())]
}

/// The arguments of a write to the issue `number`: the shared issue
/// writes bind their issue as the intent's `no` (src/routes.json,
/// decision 1155), which the host fills and holds to the call's own.
fn bound(number: &str) -> Vec<(String, String)> {
    vec![("no".to_string(), number.to_string())]
}

fn issue_call(number: &str) -> Call {
    Call {
        arguments: arguments(number),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}
