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
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::routes::{self, Call};
use crate::transport::Transport;
use crate::writes_rest::{Did, Field, Piece, Settled, Settler, Write, Writer};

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
    let text = compose_checked(Part::Call(body.to_string()), &called(markers), item)?;
    let now = read_first(w, &number)?;
    let sent = text.bytes();
    let write = Write {
        operation: COMMENT,
        arguments: bound(&number),
        body: Some(vec![("body", text.field())]),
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
    guard_edit(text, markers)?;
    if title.is_some_and(foreign_text) {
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
        true => edit_body(&now.body, text, markers, item)?,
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

// ---------------------------------------------------------- the markers

/// The table's words for one marker (the factory's `table::marker_text`,
/// console/github/src/table.rs:136-262, over host/markers.tsv): None for
/// a marker the table cannot write, one whose payload does not read back
/// as itself, a block whose note holds marker syntax, and a project's
/// own marker, whose words are the consumer's.
pub fn render(marker: &wit_site::Marker) -> Option<String> {
    let words = table_words(marker)?;
    let (text, markers) = crate::reads_rest::read_markers(&words);
    let back = match markers.as_slice() {
        [one] => table_words(one),
        _ => None,
    };
    (text.is_empty() && back.as_deref() == Some(words.as_str())).then_some(words)
}

/// The rendered bytes of the call's typed markers, each [`render`]s, in
/// the order given: the words the export adds to the call's words for a
/// note, a comment and the set of a marker edit (decision 1146). Pure in
/// the typed markers: a marker [`render`] cannot write gives none.
pub fn marker_words(markers: &[wit_site::Marker]) -> Vec<String> {
    markers.iter().filter_map(render).collect()
}

/// Whether a text a caller gives may not go into a body: it holds our
/// wrapper anywhere, opening or closing, in a quote or code too, or
/// anything the reader reports as a marker, bare too
/// (markers.rs:249-256, `tehas_core::text::has_marker` within).
pub fn foreign_text(text: &str) -> bool {
    wrappers(text) > 0 || !crate::reads_rest::read_markers(text).1.is_empty()
}

/// The body of `text` and `markers` written on the item `item`, as the
/// factory's `markers::write` makes it (markers.rs:166-186): a leading
/// marker alone on the first line, the text on the next; the rest after
/// the text and a blank line, each alone on its line in the order given.
/// A text with no marker is kept as it is. `Refused(Invalid)`: a text
/// that holds marker syntax, a marker that cannot be written or is of
/// another item, a text the reader would trim beside a marker, a whole
/// that would not read back as given. `Refused(Unsupported)`: a
/// project's own marker, two markers that would each be the first line.
pub fn written(text: &str, markers: &[wit_site::Marker], item: u64) -> Did<String> {
    compose_checked(Part::Call(text.to_string()), &called(markers), item).map(|c| c.bytes())
}

/// The body an edit leaves (decisions 1146, 1164 and 1170), byte equal
/// to the factory's `markers::edit` for the same inputs: `body` parsed
/// into its typed layout (its text, each marker typed on its own lines,
/// each line end LF, CRLF or a lone CR as the reader reads it), the text
/// and markers changed as `text` and `edit` say (markers.rs:315-479), and
/// the body rendered again from the layout. The line ends read are kept;
/// a line end the edit adds is a LF, as in-tree adds it. None when the
/// body would not change. `Refused(Invalid)`: a body that does not parse
/// (a marker sharing its line with text, a marker that does not read or
/// is of another item, marker syntax in the text, in code too), what
/// [`written`] refuses, and a result with more of our wrappers than its
/// markers; `Refused(Unsupported)`: a marker set of another item, a
/// second marker that would be the first line, a text to replace that
/// does not stand in the body in one piece, a result that does not read
/// back as asked.
pub fn edited(
    body: &str,
    text: Option<&str>,
    edit: &wit_site::MarkerEdit,
    item: u64,
) -> Did<Option<String>> {
    edit_body(body, text, edit, item).map(|b| b.map(|(bytes, _)| bytes))
}

/// [`edited`] with the field that sends it: the one render of an edited
/// body, for any item whose stored body carries markers, a ticket's and
/// a comment's alike. `item` is the item the markers are read on: the
/// ticket's number, or for a comment the blueprint it stands on. None
/// when the body would not change; else its bytes, the sum the settle
/// compares, and its field of the call's words, the code's words and the
/// item's own bytes.
pub fn edit_body(
    body: &str,
    text: Option<&str>,
    edit: &wit_site::MarkerEdit,
    item: u64,
) -> Did<Option<(String, Field)>> {
    guard_edit(text, edit)?;
    edit_parts(body, text, edit, item).map(|b| b.map(|c| (c.bytes(), c.field())))
}

/// The guards of an edit before any request (writes.rs:217-220): each
/// marker set writable, the text free of marker syntax.
fn guard_edit(text: Option<&str>, edit: &wit_site::MarkerEdit) -> Did<()> {
    for m in &edit.set {
        rendered(m)?;
    }
    if text.is_some_and(foreign_text) {
        return Err(invalid());
    }
    Ok(())
}

/// Where a piece of a body came from: the call's own words, the code's,
/// or bytes the item's own stored body holds, which the writer binds to
/// the item they were read from.
#[derive(Clone, Debug)]
enum Part {
    Call(String),
    Site(String),
    Word(&'static str),
}

impl Part {
    fn text(&self) -> &str {
        match self {
            Part::Call(s) | Part::Site(s) => s,
            Part::Word(w) => w,
        }
    }

    /// The bytes `a..b` of this part, from where it came from.
    fn cut(&self, a: usize, b: usize) -> Part {
        match self {
            Part::Call(s) => Part::Call(s[a..b].to_string()),
            Part::Site(s) => Part::Site(s[a..b].to_string()),
            Part::Word(w) => {
                let w: &'static str = w;
                Part::Word(&w[a..b])
            }
        }
    }

    /// The piece the writer takes this part as: the call's words, the
    /// code's, or bytes kept from the item's own stored body, which the
    /// writer lets through only into the update of the item it read
    /// (decision 1163).
    fn piece(&self) -> Piece {
        match self {
            Part::Call(s) => Piece::Given(s.clone()),
            Part::Site(s) => Piece::Kept(s.clone()),
            Part::Word(w) => Piece::Word(w),
        }
    }
}

/// A body laid out of its parts.
#[derive(Clone, Debug)]
struct Composed(Vec<Part>);

impl Composed {
    fn bytes(&self) -> String {
        self.0.iter().map(Part::text).collect()
    }

    /// The bytes `s..e` of the body, each part cut where it crosses an
    /// end and keeping where it came from.
    fn slice(&self, s: usize, e: usize) -> Composed {
        let mut out = Vec::new();
        let mut at = 0;
        for p in &self.0 {
            let len = p.text().len();
            let (a, b) = (s.max(at), e.min(at + len));
            if a < b {
                out.push(p.cut(a - at, b - at));
            }
            at += len;
        }
        Composed(out)
    }

    /// The bytes `s..e` of the body replaced by `with`.
    fn splice(&mut self, s: usize, e: usize, with: Vec<Part>) {
        let end = self.bytes().len();
        let mut parts = self.slice(0, s).0;
        parts.extend(with);
        parts.extend(self.slice(e, end).0);
        self.0 = parts;
    }

    fn field(&self) -> Field {
        Field::Text(
            self.0
                .iter()
                .filter(|p| !p.text().is_empty())
                .map(Part::piece)
                .collect(),
        )
    }
}

/// A marker with where its words came from.
type Placed = (wit_site::Marker, Part);

/// The call's own markers, each with its rendered words, or the words of
/// none for one that cannot be rendered (refused when composed).
fn called(markers: &[wit_site::Marker]) -> Vec<(wit_site::Marker, Option<Part>)> {
    markers
        .iter()
        .map(|m| (m.clone(), render(m).map(Part::Call)))
        .collect()
}

/// [`written`] over parts: the refusals first, the composed body, and
/// its read back.
fn compose_checked(
    text: Part,
    markers: &[(wit_site::Marker, Option<Part>)],
    item: u64,
) -> Did<Composed> {
    if foreign_text(text.text()) {
        return Err(invalid());
    }
    let mut placed: Vec<Placed> = Vec::new();
    let mut unsupported = false;
    for (m, words) in markers {
        match (rendered(m), words) {
            (Ok(_), Some(words)) => placed.push((m.clone(), words.clone())),
            (Err(Outcome::Refused(Refusal::Unsupported)), _) => unsupported = true,
            _ => return Err(invalid()),
        }
    }
    if unsupported {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    if placed.iter().any(|(m, _)| of_another(m, item)) {
        return Err(invalid());
    }
    compose_placed(text, &placed)
}

/// `text` and `placed` laid out, held to read back as given: the text
/// as the reader keeps it, the markers in their laid out order, and no
/// wrapper of ours but theirs (markers.rs:174-185).
fn compose_placed(text: Part, placed: &[Placed]) -> Did<Composed> {
    if placed.is_empty() {
        return Ok(Composed(vec![text]));
    }
    if kept(text.text()) != text.text() {
        return Err(invalid());
    }
    let (lead, rest): (Vec<&Placed>, Vec<&Placed>) = placed.iter().partition(|(m, _)| leads(m));
    if lead.len() > 1 {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let mut parts = Vec::new();
    if let Some((_, words)) = lead.first() {
        parts.push(words.clone());
        if !text.text().is_empty() || !rest.is_empty() {
            parts.push(Part::Word("\n"));
        }
    }
    let has_text = !text.text().is_empty();
    if has_text {
        parts.push(text.clone());
    }
    for (i, (_, words)) in rest.iter().enumerate() {
        match (i, has_text) {
            (0, true) => parts.push(Part::Word("\n\n")),
            (0, false) => {}
            _ => parts.push(Part::Word("\n")),
        }
        parts.push(words.clone());
    }
    let composed = Composed(parts);
    let body = composed.bytes();
    let (back_text, back) = crate::reads_rest::read_markers(&body);
    let want: Vec<&Placed> = lead.into_iter().chain(rest).collect();
    let same = back.len() == want.len()
        && back
            .iter()
            .zip(&want)
            .all(|(b, (m, _))| render(b).is_some() && table_words(b) == table_words(m));
    let blocks = want
        .iter()
        .filter(|(m, _)| matches!(m, wit_site::Marker::LastAttempt(_)))
        .count();
    if back_text != text.text() || !same || wrappers(&body) != want.len() + blocks {
        return Err(invalid());
    }
    Ok(composed)
}

/// A line end as the reader takes one (markers.rs:26, 703-717): a LF, a
/// CRLF or a lone CR. A typed word, never a byte copied from the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Eol {
    Lf,
    CrLf,
    Cr,
}

impl Eol {
    fn word(self) -> &'static str {
        match self {
            Eol::Lf => "\n",
            Eol::CrLf => "\r\n",
            Eol::Cr => "\r",
        }
    }
}

/// The lines of `body` as the reader splits them: where each starts,
/// where its text ends, and its line end, none on the last line.
fn lines_of(body: &str) -> Vec<(usize, usize, Option<Eol>)> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < body.len() {
        let (end, eol) = match body[start..].find(['\n', '\r']) {
            None => (body.len(), None),
            Some(i) if body[start + i..].starts_with("\r\n") => (start + i, Some(Eol::CrLf)),
            Some(i) if body.as_bytes()[start + i] == b'\r' => (start + i, Some(Eol::Cr)),
            Some(i) => (start + i, Some(Eol::Lf)),
        };
        out.push((start, end, eol));
        start = end + eol.map_or(0, |e| e.word().len());
    }
    out
}

/// The words of a marker on its lines: a block's open line, its note
/// and its close line joined by the two line ends read, every other
/// marker its one line (the table's words, [`table_words`]).
fn words_on(m: &wit_site::Marker, inner: Option<(Eol, Eol)>) -> Option<String> {
    let words = table_words(m)?;
    match (m, inner) {
        (wit_site::Marker::LastAttempt(l), Some((open, close))) => {
            let (first, _) = words.split_once('\n')?;
            let (_, last) = words.rsplit_once('\n')?;
            Some(format!(
                "{first}{}{}{}{last}",
                open.word(),
                l.note,
                close.word()
            ))
        }
        (wit_site::Marker::LastAttempt(_), None) => None,
        _ => Some(words),
    }
}

/// A stored body parsed (decisions 1146, 1164 and 1170): its text as the
/// reader reads it, each marker typed with the bytes of the body it
/// stands on, and the body rendered again from its typed layout: each
/// line the item's own text or a marker rendered from its typed value,
/// each line end a typed word. Every marker stands alone on its lines,
/// the line before and after it text, blank or none, whatever their line
/// ends. `Refused(Invalid)`: a text that holds marker syntax (in a code
/// span, a quote, bare), a marker that does not read or is of another
/// item, a marker that shares its line with text, and a body the layout
/// does not render back to byte for byte.
struct Parsed {
    stored: String,
    slots: Vec<Slot>,
    rope: Composed,
}

/// A marker of a body being edited: the marker, the bytes it stands on,
/// and whether it is still there (markers.rs:484).
type Slot = (wit_site::Marker, Part, (usize, usize), bool);

fn parse(body: &str, item: u64) -> Did<Parsed> {
    let (stored, read) = crate::reads_rest::read_markers(body);
    if foreign_text(&stored) {
        return Err(invalid());
    }
    for m in &read {
        if render(m).is_none() || of_another(m, item) {
            return Err(invalid());
        }
    }
    let lines = lines_of(body);
    let mut marks = read.into_iter();
    let mut slots = Vec::new();
    let mut parts = Vec::new();
    let mut i = 0;
    while let Some(&(start, end, eol)) = lines.get(i) {
        let line = &body[start..end];
        if wrappers(line) == 0 {
            parts.push(Part::Site(line.to_string()));
            parts.extend(eol.map(|e| Part::Word(e.word())));
            i += 1;
            continue;
        }
        let m = marks.next().ok_or_else(invalid)?;
        // A block runs from its open line to its close line, the first
        // after it, its note between (src/reads_rest.rs:769-788).
        let (last, inner) = match &m {
            wit_site::Marker::LastAttempt(_) => {
                let close = table_words(&m)
                    .and_then(|w| w.rsplit_once('\n').map(|(_, c)| c.to_string()))
                    .ok_or_else(invalid)?;
                let j = (i + 2..lines.len())
                    .find(|j| body[lines[*j].0..lines[*j].1] == close)
                    .ok_or_else(invalid)?;
                let open = eol.ok_or_else(invalid)?;
                let shut = lines[j - 1].2.ok_or_else(invalid)?;
                (j, Some((open, shut)))
            }
            _ => (i, None),
        };
        let (_, stop, after) = lines[last];
        let words = words_on(&m, inner).ok_or_else(invalid)?;
        if body[start..stop] != words {
            return Err(invalid());
        }
        let next = stop + after.map_or(0, |e| e.word().len());
        let span = match inner {
            Some(_) => (start, next),
            None => (start, stop),
        };
        parts.push(Part::Site(words.clone()));
        parts.extend(after.map(|e| Part::Word(e.word())));
        slots.push((m, Part::Site(words), span, true));
        i = last + 1;
    }
    let rope = Composed(parts);
    if marks.next().is_some() || rope.bytes() != body {
        return Err(invalid());
    }
    Ok(Parsed {
        stored,
        slots,
        rope,
    })
}

/// [`edited`] over parts, past its guards: the factory's `markers::edit`
/// (markers.rs:315-479) over the parsed layout, step for step, so the
/// body it leaves is byte equal to in-tree's: the text replaced where it
/// stands once, a dropped marker taken out with its line, a set one in
/// place of its kind's or added where [`written`] puts its kind, the
/// line ends read kept and the line ends added a LF, as in-tree adds
/// them. The parts it leaves are the call's words, the code's words,
/// the item's own text and markers rendered from their typed values;
/// None when the body would not change.
fn edit_parts(
    body: &str,
    text: Option<&str>,
    edit: &wit_site::MarkerEdit,
    item: u64,
) -> Did<Option<Composed>> {
    let unsupported = || Outcome::Refused(Refusal::Unsupported);
    let Parsed {
        stored,
        mut slots,
        rope,
    } = parse(body, item)?;
    let mut cuts: Vec<(usize, usize, Vec<Part>)> = Vec::new();
    let mut lead: Option<Placed> = None;
    let mut tail: Vec<Placed> = Vec::new();
    match text {
        Some(t) if stored.is_empty() => {
            if !t.is_empty() {
                let at = match slots.first() {
                    Some((m, _, (0, e), _)) if leads(m) => {
                        body[*e..].find('\n').map_or(body.len(), |i| e + i + 1)
                    }
                    _ => 0,
                };
                let call = Part::Call(t.to_string());
                let insert = match at == body.len() {
                    true if !body.ends_with('\n') && !body.is_empty() => {
                        vec![Part::Word("\n"), call]
                    }
                    true => vec![call],
                    false => vec![call, Part::Word("\n\n")],
                };
                cuts.push((at, at, insert));
            }
        }
        Some(t) => {
            let s = once(body, &stored).ok_or_else(unsupported)?;
            let e = s + stored.len();
            if slots.iter().any(|(_, _, (a, b), _)| s < *b && *a < e) {
                return Err(unsupported());
            }
            cuts.push((s, e, vec![Part::Call(t.to_string())]));
        }
        None => {}
    }
    for (kind, key) in &edit.drop {
        for (m, _, span, live) in slots.iter_mut() {
            if *live && same_kind(m, kind) && key_of(m) == *key {
                cuts.push(take_out(body, *span));
                *live = false;
            }
        }
    }
    for set in &edit.set {
        let words = Part::Call(rendered(set)?);
        if of_another(set, item) {
            return Err(unsupported());
        }
        let old = slots.iter_mut().find(|(m, _, _, live)| {
            *live && kind_of(m) == kind_of(set) && key_of(m) == key_of(set)
        });
        match old {
            Some((m, _, _, _)) if table_words(m) == table_words(set) => {}
            Some((m, w, (s, e), _)) if !matches!(set, wit_site::Marker::LastAttempt(_)) => {
                cuts.push((*s, *e, vec![words.clone()]));
                *m = set.clone();
                *w = words;
            }
            old => {
                if let Some((_, _, span, live)) = old {
                    cuts.push(take_out(body, *span));
                    *live = false;
                }
                if leads(set) {
                    let led = slots.iter().any(|(m, _, _, live)| *live && leads(m));
                    if led || lead.is_some() {
                        return Err(unsupported());
                    }
                    lead = Some((set.clone(), words));
                } else {
                    tail.push((set.clone(), words));
                }
            }
        }
    }
    // The cuts from the end of the body back, none over another.
    cuts.sort_by_key(|c| std::cmp::Reverse(c.0));
    if cuts.windows(2).any(|w| w[1].1 > w[0].0) {
        return Err(unsupported());
    }
    let mut out = rope;
    for (s, e, with) in cuts {
        out.splice(s, e, with);
    }
    if text == Some("") {
        let (s, e) = kept_range(&out.bytes());
        out = out.slice(s, e);
    }
    if let Some((_, words)) = &lead {
        let mut led = vec![words.clone()];
        if !out.bytes().is_empty() {
            led.push(Part::Word("\n"));
        }
        out.splice(0, 0, led);
    }
    if !tail.is_empty() {
        let now = out.bytes();
        out = out.slice(0, now.trim_end().len());
        let now = out.bytes();
        let last = now.rsplit('\n').next().unwrap_or_default();
        let after_marker = !last.is_empty()
            && crate::reads_rest::read_markers(last).0.trim().is_empty()
            || last.trim_end_matches('\r') == CLOSE;
        let end = now.len();
        let mut added = Vec::new();
        match (now.is_empty(), after_marker) {
            (true, _) => {}
            (false, true) => added.push(Part::Word("\n")),
            (false, false) => added.push(Part::Word("\n\n")),
        }
        for (i, (_, words)) in tail.iter().enumerate() {
            if i > 0 {
                added.push(Part::Word("\n"));
            }
            added.push(words.clone());
        }
        out.splice(end, end, added);
    }
    let bytes = out.bytes();
    if bytes == body {
        return Ok(None);
    }
    let want: Vec<wit_site::Marker> = lead
        .iter()
        .map(|(m, _)| m.clone())
        .chain(
            slots
                .into_iter()
                .filter(|(.., live)| *live)
                .map(|(m, ..)| m),
        )
        .chain(tail.into_iter().map(|(m, _)| m))
        .collect();
    let (after_text, after) = crate::reads_rest::read_markers(&bytes);
    let wanted = match text {
        Some(t) if !after.is_empty() && kept(t) != t => return Err(invalid()),
        Some(t) => t.to_string(),
        None => stored,
    };
    let same = after.len() == want.len()
        && after
            .iter()
            .zip(&want)
            .all(|(b, m)| render(b).is_some() && table_words(b) == table_words(m));
    if !same || words_of(&after_text) != words_of(&wanted) {
        return Err(unsupported());
    }
    let blocks = want
        .iter()
        .filter(|m| matches!(m, wit_site::Marker::LastAttempt(_)))
        .count();
    if wrappers(&bytes) != want.len() + blocks {
        return Err(invalid());
    }
    Ok(Some(out))
}

/// The close line of a block, the one row of host/markers.tsv with a
/// close (markers.rs:433-435).
const CLOSE: &str = "<!-- /tehas:last-attempt -->";

/// Where `what` stands in `body`, when it stands there exactly once
/// (markers.rs:486-491).
fn once(body: &str, what: &str) -> Option<usize> {
    let mut at = body.match_indices(what).map(|(i, _)| i);
    let first = at.next()?;
    at.next().is_none().then_some(first)
}

/// The bytes to take out of `body` with the marker at `span`
/// (markers.rs:493-532): its line, with its line end, when it stands
/// alone on it, and one blank line more where taking it out would leave
/// two together; else its words and the one space beside them. The
/// lines here are split at a LF, as in-tree splits them.
fn take_out(body: &str, (s, e): (usize, usize)) -> (usize, usize, Vec<Part>) {
    let core = body[..e].strip_suffix('\n').unwrap_or(&body[..e]);
    let core = core.strip_suffix('\r').unwrap_or(core).len().max(s);
    let start = body[..s].rfind('\n').map_or(0, |i| i + 1);
    let end = body[core..].find('\n').map_or(body.len(), |i| core + i);
    let alone = body[start..s].trim().is_empty() && body[core..end].trim().is_empty();
    if !alone {
        let space = |b: u8| b == b' ' || b == b'\t';
        let before = s > 0 && space(body.as_bytes()[s - 1]);
        let after = body.as_bytes().get(core).copied().is_some_and(space);
        return match (before, after) {
            (_, true) => (s, core + 1, Vec::new()),
            (true, false) => (s - 1, core, Vec::new()),
            (false, false) => (s, core, Vec::new()),
        };
    }
    if end == body.len() {
        // The last line: the line end before it goes with it.
        let head = &body[..start];
        let head = head.strip_suffix('\n').unwrap_or(head);
        let head = head.strip_suffix('\r').unwrap_or(head);
        return (head.len(), end, Vec::new());
    }
    let mut end = end + 1;
    let blank_before =
        start == 0 || body[..start].ends_with("\n\n") || body[..start].ends_with("\n\r\n");
    let next = &body[end..];
    if blank_before {
        if next.starts_with("\r\n") {
            end += 2;
        } else if next.starts_with('\n') {
            end += 1;
        }
    }
    (start, end, Vec::new())
}

/// A text's words line by line, each run of spaces and tabs one space:
/// what an edit's text is held to read back as (markers.rs:459-472).
fn words_of(s: &str) -> String {
    kept(s)
        .lines()
        .map(|l| {
            l.split([' ', '\t'])
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words of a marker the table writes, `Refused(Invalid)` for one
/// it cannot and `Refused(Unsupported)` for a project's own marker
/// (markers.rs:237-247).
fn rendered(m: &wit_site::Marker) -> Did<String> {
    match m {
        wit_site::Marker::Project(_) => Err(Outcome::Refused(Refusal::Unsupported)),
        _ => render(m).ok_or_else(invalid),
    }
}

/// Whether a marker's kind goes on the first line (markers.rs:140-142).
fn leads(m: &wit_site::Marker) -> bool {
    matches!(
        m,
        wit_site::Marker::Millwright(_) | wit_site::Marker::Finish(_)
    )
}

/// Whether a marker names another blueprint than the item `item` in a
/// field of the rule `blueprint` (host/markers.tsv): such a marker is no
/// marker of this item.
fn of_another(m: &wit_site::Marker, item: u64) -> bool {
    let named = match m {
        wit_site::Marker::Question(q) => &q.blueprint,
        wit_site::Marker::Park(p) => &p.blueprint,
        wit_site::Marker::Finish(f) => &f.blueprint,
        wit_site::Marker::Millwright(w) => &w.blueprint,
        _ => return false,
    };
    named.parse::<u64>().ok() != Some(item)
}

/// A marker's kind as the table's word, None for a kind no row has.
fn kind_of(m: &wit_site::Marker) -> Option<&'static str> {
    Some(match m {
        wit_site::Marker::Question(_) => "question",
        wit_site::Marker::Blocked(_) => "blocked",
        wit_site::Marker::HoldCleared => "hold-cleared",
        wit_site::Marker::Park(_) => "park",
        wit_site::Marker::Finish(_) => "finish",
        wit_site::Marker::LastAttempt(_) => "last-attempt",
        wit_site::Marker::Millwright(_) => "millwright",
        wit_site::Marker::TicketOf(_) => "ticket-of",
        wit_site::Marker::Link(_) => "link",
        wit_site::Marker::Declined(_) => "declined",
        _ => return None,
    })
}

/// Whether a marker is of the kind `kind`: only a kind the table has a
/// row for is found.
fn same_kind(m: &wit_site::Marker, kind: &wit_out::MarkerKind) -> bool {
    let word = match kind {
        wit_out::MarkerKind::Question => "question",
        wit_out::MarkerKind::Blocked => "blocked",
        wit_out::MarkerKind::HoldCleared => "hold-cleared",
        wit_out::MarkerKind::Park => "park",
        wit_out::MarkerKind::Finish => "finish",
        wit_out::MarkerKind::LastAttempt => "last-attempt",
        wit_out::MarkerKind::Millwright => "millwright",
        wit_out::MarkerKind::TicketOf => "ticket-of",
        wit_out::MarkerKind::Link => "link",
        wit_out::MarkerKind::Declined => "declined",
        wit_out::MarkerKind::Project(_) | wit_out::MarkerKind::Unknown => return false,
    };
    kind_of(m) == Some(word)
}

/// What a marker is found by (the ports' `Marker::key`,
/// crates/tehas-ports/src/marker.rs:429-440): a question's blueprint and
/// turn, a park's blueprint, a declined note's question.
fn key_of(m: &wit_site::Marker) -> Option<String> {
    match m {
        wit_site::Marker::Question(q) => Some(format!("blueprint={}.turn={}", q.blueprint, q.turn)),
        wit_site::Marker::Park(p) => Some(format!("blueprint={}", p.blueprint)),
        wit_site::Marker::Declined(d) => Some(format!("question={}", d.question)),
        _ => None,
    }
}

/// A marker's text from its row of host/markers.tsv, unchecked
/// (table.rs:136-262): `{name}` is that field's value, an optional field
/// with no value left out with the space before it; a block is its open
/// line, its note and its close line. None for a kind no row writes.
fn table_words(m: &wit_site::Marker) -> Option<String> {
    Some(match m {
        wit_site::Marker::Question(q) => {
            let kind = match q.kind {
                wit_out::QuestionKind::Plan => "plan",
                wit_out::QuestionKind::Park => "park",
                wit_out::QuestionKind::Unknown => return None,
            };
            format!(
                "<!-- tehas:question kind={kind} issue={} turn={} -->",
                q.blueprint, q.turn
            )
        }
        wit_site::Marker::Blocked(b) => {
            let numbers = b
                .by
                .iter()
                .map(|t| match t {
                    wit_out::RefTicketKey::Here(wit_site::TicketKey::Number(n)) => Some(n.as_str()),
                    _ => None,
                })
                .collect::<Option<Vec<&str>>>()?;
            format!("<!-- tehas:blocked by={} -->", numbers.join(","))
        }
        wit_site::Marker::HoldCleared => "<!-- tehas:hold-cleared -->".to_string(),
        wit_site::Marker::Park(p) => format!(
            "<!-- tehas:park issue={} step={} kind={} provider={} sig={} -->",
            p.blueprint,
            p.step,
            p.kind,
            if p.provider { "1" } else { "0" },
            p.sig
        ),
        wit_site::Marker::Finish(f) => {
            let result = match f.result {
                wit_out::FinishResult::Opened => "opened",
                wit_out::FinishResult::Refused => "refused",
                wit_out::FinishResult::Stopped => "stopped",
            };
            let by = if f.by_poll { " by=poll" } else { "" };
            format!(
                "<!-- tehas:finish issue={} result={result}{by} -->",
                f.blueprint
            )
        }
        wit_site::Marker::LastAttempt(l) => {
            if foreign_text(&l.note) {
                return None;
            }
            format!(
                "<!-- tehas:last-attempt base={} -->\n{}\n<!-- /tehas:last-attempt -->",
                l.base, l.note
            )
        }
        wit_site::Marker::Millwright(w) => {
            let action = match w.action {
                wit_out::MillwrightAction::Retry => "retry",
                wit_out::MillwrightAction::Change => "change",
                wit_out::MillwrightAction::Answer => "answer",
                wit_out::MillwrightAction::Finish => "finish",
                wit_out::MillwrightAction::Person => "person",
                wit_out::MillwrightAction::Ask => "ask",
            };
            format!(
                "<!-- tehas:millwright issue={} action={action} -->",
                w.blueprint
            )
        }
        wit_site::Marker::TicketOf(wit_out::RefTicketKey::Here(key)) => {
            let key = match key {
                wit_site::TicketKey::Number(n) | wit_site::TicketKey::Key(n) => n,
            };
            format!("<!-- tehas:ticket-of ticket={key} -->")
        }
        wit_site::Marker::Link(l) => {
            let remove = if l.remove { " remove=1" } else { "" };
            format!("<!-- tehas:link blueprint={}{remove} -->", l.blueprint)
        }
        wit_site::Marker::Declined(d) => {
            format!("<!-- tehas:declined question={} -->", d.question)
        }
        _ => return None,
    })
}

/// How many of our wrappers, opening or closing, stand in `text`: each
/// `<!--` that white space and then `tehas:` or `/tehas:`, in any case,
/// follow (markers.rs:216-227).
fn wrappers(text: &str) -> usize {
    text.match_indices("<!--")
        .filter(|(at, _)| {
            let rest = text[at + 4..].trim_start_matches(char::is_whitespace);
            let rest = rest.strip_prefix('/').unwrap_or(rest);
            rest.get(..6)
                .is_some_and(|w| w.eq_ignore_ascii_case("tehas:"))
        })
        .count()
}

/// `text` as the reader leaves the text around a marker it took out:
/// without the white space at its end and the blank lines at its start
/// (markers.rs:684-692).
fn kept(text: &str) -> &str {
    let (s, e) = kept_range(text);
    &text[s..e]
}

/// Where [`kept`] stands in `text`.
fn kept_range(text: &str) -> (usize, usize) {
    let text = text.trim_end();
    let blank = text
        .split_inclusive('\n')
        .take_while(|l| l.trim().is_empty())
        .map(str::len)
        .sum::<usize>();
    (blank, text.len())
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
