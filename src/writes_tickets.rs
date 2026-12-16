//! The tickets realm's writes (tehas-app/tehas-plugin-github#56): a
//! ticket closed, a note on it, and its title or text edited. Each
//! method is one function here, called by the export with a [`Writer`]
//! that holds the call's words; every write leaves through it.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/port/writes.rs, `close_at`, `note` and `edit`,
//! 135 to 273) and its markers' (console/github/src/markers.rs, `write`,
//! `edit`, `render` and `foreign_text`), every marker byte rendered from
//! the call's typed markers:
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
//!   equal to in-tree's ([`edited`]). A stored
//!   body that does not render back to its own bytes does not parse,
//!   and is `Refused(Invalid)` with nothing sent. The item's own text and
//!   markers go back only as kept pieces of the issue they were read
//!   from, so a marker edit without text keeps them.
//! - A text of the call that holds marker syntax, a title, a note's
//!   body, a block's note, is `Refused(Invalid)` before any request
//!   ([`foreign_text`]).
//! - A step applies its parts in the order the world gives: the note
//!   when it has text or markers, each mark taken off, each put on, the
//!   close; the first part that fails stops it, and the step says how
//!   far it got and why. The most writes the method entry names is held
//!   before the first send: a step that would ask past it answers its
//!   refusal with nothing sent, and a cap that trips only after a write
//!   has gone stops the step at a write that may have landed, never at
//!   the refusal of one that sent nothing.
//! - A ticket filed is one `POST` of `issues.create`: its text and
//!   markers as `markers_edit::written_field` lays them, its marks as
//!   the labels GitHub spells them, its type and its milestone as the
//!   call gives them; its answer's number and link make its key.
//! - A write that may have landed is settled by one read and never sent
//!   again: the issue for a close and an edit, the issue's notes at the
//!   place the read before counted for a note.
//!
//! The marker reading is the crate's one reader, `reads_rest`'s; the
//! rendering is the factory's `table::marker_text` over the rows of
//! host/markers.tsv.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Passing, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::markers_edit;
use crate::reads_graphql::revision_of;
use crate::reads_rest::epoch;
use crate::routes::{self, Call};
use crate::transport::Transport;
use crate::writes_marks::{mark, unmark};
use crate::writes_rest::{self, unsent, Did, Field, Settled, Settler, Write, Writer};

/// The read of one issue: before every write, and the settle of a close
/// and an edit.
const ISSUE: &str = "issues.get";
/// The write of an issue's state, title and body.
const UPDATE: &str = "issues.update";
/// The write of a comment on an issue.
const COMMENT: &str = "issues.comment";
/// The write of a new issue: the filing of a ticket.
const CREATE: &str = "issues.create";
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
/// read before counted: the note there with the bytes sent, written by an
/// App account ([`writes_rest::by_an_app`]), is done; anything else, a
/// person's comment of the same bytes among it, stays `sent: Maybe`.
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
                Some(c)
                    if c.get("body").and_then(Value::as_str) == Some(sent.as_str())
                        && writes_rest::by_an_app(c) =>
                {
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
/// changes, its body [`edited`]; nothing that would not change is sent,
/// nor what would leave the revision at `since` (a body that differs
/// only by its carriage returns).
/// A marker edit without text keeps the item's own text through the
/// same render (the cycle's last attempt).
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
    // What would leave the revision at `since`, a body that differs only
    // by its carriage returns among it, is no change: nothing is sent, so
    // no settle can take an unchanged issue for the edit landed.
    if fields.is_empty() || sent == *since {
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

/// How far a step got: the parts applied, in order, the part that
/// stopped it with the outcome it met, and the note's answer when its
/// part was done.
pub type Applied = (
    Vec<wit_site::StepPart>,
    Option<(wit_site::StepPart, Outcome)>,
    Option<wit_site::PostedCommentId>,
);

/// `ticket_writes.apply`: the step `step` applied to the ticket `key`,
/// its parts in the order the world gives: the note when it has text or
/// markers, each mark taken off, each put on, the close; the first part
/// that fails stops the step, and the answer names the parts done, the
/// part that stopped it and why, and the note's answer when its part was
/// done (the industry's `apply`, crates/github-client/src/ports/
/// ticket_writes.rs:695-770). The most writes `most`, what the method's
/// entry of the methods map names, is held before the first request: a
/// step that would ask past it answers its refusal with nothing sent and
/// nothing done. A part refused on the cap after a write has already
/// gone on this call stops the step at [`stop`], as a write that may
/// have landed.
pub fn apply<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    step: &wit_site::Step,
    most: u32,
) -> Did<Applied> {
    let has_note = step.note.is_some() || !step.markers.is_empty();
    let planned = u32::try_from(
        usize::from(has_note)
            + step.unmark.len()
            + step.mark.len()
            + usize::from(step.close.is_some()),
    )
    .unwrap_or(u32::MAX);
    if planned > most {
        // The count the entry carries, held before the first send: the
        // whole step is refused, nothing of it goes.
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let mut done: Vec<wit_site::StepPart> = Vec::new();
    let mut posted = None;
    if has_note {
        let text = step.note.clone().unwrap_or_default();
        match note(w, key, &text, &step.markers) {
            Ok(p) => {
                posted = Some(p);
                done.push(wit_site::StepPart::Note);
            }
            Err(o) => return Ok((done, Some((wit_site::StepPart::Note, stop(w, o))), None)),
        }
    }
    let parts = step
        .unmark
        .iter()
        .map(|m| wit_site::StepPart::Unmark(m.clone()))
        .chain(
            step.mark
                .iter()
                .map(|m| wit_site::StepPart::Mark(m.clone())),
        )
        .chain(step.close.iter().map(|_| wit_site::StepPart::Close));
    for part in parts {
        let met = match &part {
            wit_site::StepPart::Unmark(m) => unmark(w, key, m),
            wit_site::StepPart::Mark(m) => mark(w, key, m),
            wit_site::StepPart::Close => close(
                w,
                key,
                step.close.as_ref().unwrap_or(&wit_site::CloseReason::Done),
            ),
            // The note was written above.
            wit_site::StepPart::Note => Ok(()),
        };
        if let Err(o) = met {
            return Ok((done, Some((part, stop(w, o))), posted));
        }
        done.push(part);
    }
    Ok((done, None, posted))
}

/// The outcome that stops a step at a part: a refusal of the cap met
/// after this call has already sent a write names a write that may have
/// landed, never the refusal of a write that sent nothing; any other
/// failure is the part's answer as it is.
fn stop<T: Transport>(w: &Writer<'_, T>, o: Outcome) -> Outcome {
    match o {
        Outcome::Refused(Refusal::Unsupported) if w.asked() > 0 => Outcome::Unavailable {
            why: Passing::Unreachable,
            sent: Sent::Maybe,
        },
        other => other,
    }
}

/// `ticket_writes.file`: the ticket `new` filed, its text and markers as
/// [`markers_edit::written_field`] writes them, its marks as labels, its
/// type and its target, in one `POST` (the industry's `file_ticket`,
/// crates/github-client/src/ports/edit_writes.rs:249-301). Before any
/// request: a summed text, an empty title, a mark no label is and a kind
/// this copy does not know are `Refused(Invalid)`; a target that is no
/// milestone's number `NotFound`; an urgent priority and a parent
/// `Refused(Unsupported)`, since GitHub files an issue with neither and
/// this adapter writes no priority, and a part linked by a second write
/// would leave a filed ticket without its parent when that write fails.
/// The one `POST` sent once; one that may have landed stays
/// `sent: Maybe`: no read of this method can find it. Once GitHub
/// answers the new issue's number and its link is that issue's, the
/// ticket stands and its key is the answer, whatever else the answer
/// holds: a caller told otherwise might file it again. The marks, the
/// target and the type are asked, not promised; what the answer does not
/// show as asked is told no report, this port has no surface for one: a
/// caller that needs them reads the ticket back or ensures them.
pub fn file<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewTicket,
) -> Did<wit_site::PostedTicketKey> {
    let wit_out::Body::Text(text) = &new.text else {
        return Err(invalid());
    };
    if new.title.trim().is_empty() {
        return Err(invalid());
    }
    if new.priority != wit_out::Priority::Normal || new.parent.is_some() {
        return writes_rest::unsupported();
    }
    let labels = new
        .marks
        .iter()
        .map(label_word)
        .collect::<Did<Vec<String>>>()?;
    let kind = new.kind.as_ref().map(kind_field).transpose()?;
    let target = new.target.as_deref().map(target_word).transpose()?;
    // The markers of a ticket not yet filed have no item to name: they
    // are held to the unnumbered item 0, where the in-tree adapter
    // writes them beside no item at all (a marker naming another
    // blueprint is refused here; the deviation is pinned by a law).
    let (_bytes, body) = markers_edit::written_field(text, &new.markers, 0)?;
    let mut fields = vec![("title", Field::Given(new.title.clone())), ("body", body)];
    if !labels.is_empty() {
        fields.push(("labels", Field::Givens(labels)));
    }
    if let Some(word) = target {
        fields.push(("milestone", Field::Given(word.to_string())));
    }
    if let Some(field) = kind {
        fields.push(("type", field));
    }
    let write = Write {
        operation: CREATE,
        arguments: Vec::new(),
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    w.send(&write, |_, _, b| filed_of(b))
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
/// tehas-app/tehas-factory#4684), which the host fills and holds to the call's own.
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

// ------------------------------------------------------------- the filing

/// The label a filed ticket carries for `mark`: a word of the table, or
/// a project's own name, which the call gave (the factory's
/// port/mod.rs:75, `label_of`, over its one table). A mark no label is,
/// an unknown case or a project's name outside the table's rule, is
/// `Refused(Invalid)`; the words the export gives a write of a mark are
/// the same table's (writes_marks::mark_words).
fn label_word(mark: &wit_site::Mark) -> Did<String> {
    match mark {
        wit_site::Mark::Project(name) if crate::table::is_mark_name(name) => Ok(name.clone()),
        wit_site::Mark::Project(_) => Err(invalid()),
        other => crate::table::label(other)
            .map(str::to_string)
            .ok_or_else(invalid),
    }
}

/// The body's field of a filed ticket's type, as the reads take it back
/// (the industry's `kind_name`, crates/github-client/src/ports/
/// link_writes.rs:237-246): the four words of the code's own, a
/// project's own type by the name the call gave, and a kind this copy
/// does not know `Refused(Invalid)`.
fn kind_field(kind: &wit_site::Kind) -> Did<Field> {
    match kind {
        wit_site::Kind::Feature => Ok(Field::Word("Feature")),
        wit_site::Kind::Bug => Ok(Field::Word("Bug")),
        wit_site::Kind::Task => Ok(Field::Word("Task")),
        wit_site::Kind::Epic => Ok(Field::Word("Epic")),
        wit_site::Kind::Other(name) => Ok(Field::Given(name.clone())),
        wit_site::Kind::Unknown => Err(invalid()),
    }
}

/// The milestone's number a target's id is, as the reads make it, kept
/// as the word the call gave it for the body to carry. Another id names
/// no target of this project: `NotFound` (the industry's
/// `target_number`, crates/github-client/src/ports/link_writes.rs:250-259).
fn target_word(id: &str) -> Did<&str> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Outcome::NotFound);
    }
    id.parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .map(|_| id)
        .ok_or(Outcome::NotFound)
}

/// The answer to a filed issue: its number and its link, which must be
/// that issue's own (the industry's `FiledKey` and `issue_link`,
/// crates/github-client/src/ports/edit_writes.rs:189-202). An answer
/// that does not parse or holds no number that reads is
/// `Unread(Malformed)`; a link that is no web link, or not the issue's
/// own page, `Unread(Inconsistent)`.
fn filed_of(body: &[u8]) -> Did<wit_site::PostedTicketKey> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !crate::reads_rest::web_link(link) || !link.ends_with(&format!("/issues/{number}")) {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(wit_site::PostedTicketKey {
        id: wit_site::TicketKey::Number(number.to_string()),
        link: link.to_string(),
    })
}
