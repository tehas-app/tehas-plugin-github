//! The blueprints realm's writes (tehas-app/tehas-plugin-github#56): a
//! blueprint opened, a comment on it, and the blueprint or a comment
//! edited. Each method is one function here, called by the export with
//! a [`Writer`] that holds the call's words and the actor the handle
//! was opened by; every write leaves through it.
//!
//! The behaviour is the in-tree adapter's, the factory's
//! console/github/src/port/blueprint_writes.rs (cited below as `bw.rs`)
//! and console/github/src/markers.rs (`markers.rs`):
//!
//! - `open`, `edit` and `comment` carry no marker. Markers given are
//!   `Refused(Unsupported)`, a text that holds our marker syntax is
//!   `Refused(Invalid)`, and `edit` refuses every marker edit; each with
//!   nothing sent (bw.rs:30-36, 60-64, 126-129).
//! - `edit` and `comment` read the issue first, `edit_comment` the
//!   comment. A read that fails is its outcome with nothing sent; a pull
//!   request is `NotFound`; an answer of another issue, comment or
//!   repository is `Unread(Inconsistent)`.
//! - A write is sent once. `edit` and `edit_comment` settle a write that
//!   may have landed by one read (bw.rs:98-113, 216-230); `comment` by
//!   one read of its issue, which can only tell that nothing landed;
//!   `open` has no read and stays `sent: Maybe` (bw.rs, the law at the
//!   in-tree tests' :1023).
//! - `edit_comment` edits only the factory's own comment, through a
//!   handle of `ours`, known by its account id (bw.rs:189-197). The
//!   plugin cannot tell that id yet, so the frozen [`edit_comment`]
//!   edits no comment and asks nothing, `Refused(Unsupported)`;
//!   [`edit_comment_as`] holds the in-tree path for a handle given the
//!   id.
//!
//! The comment edit's body (decision 1146): the comment as read is
//! parsed into typed markers, the item's text and line ends; a body that
//! does not parse so is `Refused(Invalid)`. The new body is the in-tree
//! `markers::edit` (markers.rs:315-480) over those typed parts, and is
//! sent as pieces: the call's text whole, line ends of the code's own,
//! and each marker re-rendered by [`render`] from its typed value. No
//! byte read from the site is carried: the item's old text is in none
//! of the pieces.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::reads_rest::read_markers;
use crate::routes::Call;
use crate::transport::Transport;
use crate::writes_rest::{self, Did, Field, Settled, Write, Writer};

// ------------------------------------------------------ marker words

/// The largest number a marker's field takes (tehas-ports marker.rs,
/// `NUMBER_MAX`): nine digits.
const NUMBER_MAX: u64 = 999_999_999;

/// The most tickets a `blocked` marker names (tehas-ports marker.rs,
/// `BLOCKED_MAX`).
const BLOCKED_MAX: usize = 20;

/// The close line of the one block of the table (host/markers.tsv,
/// `LastAttempt`).
const LAST_ATTEMPT_CLOSE: &str = "<!-- /tehas:last-attempt -->";

/// A marker's words as the table writes them: made only by [`render`],
/// from a typed marker, so a body piece of this type is no byte read
/// from the site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered(String);

impl Rendered {
    /// The words.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One piece of a body an edit leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// The call's text, whole.
    Given(String),
    /// A line end of the code's own.
    Word(&'static str),
    /// A marker's words, rendered from its typed value.
    Marker(Rendered),
}

/// The bytes of `pieces`, joined.
pub fn joined(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .map(|p| match p {
            Piece::Given(t) => t.as_str(),
            Piece::Word(w) => w,
            Piece::Marker(r) => r.as_str(),
        })
        .collect()
}

/// A marker's words, its row of host/markers.tsv with `{name}` its
/// field's value and an optional field with no value left out with its
/// space (the in-tree table.rs:136-163, `marker_text`). None for a
/// marker that is not writable (tehas-ports marker.rs:461) and for a
/// project's own marker, whose words the table does not hold.
pub fn render(m: &wit_site::Marker) -> Option<Rendered> {
    words(m).ok().map(Rendered)
}

/// [`render`] with why not: `Invalid` for a marker that is not
/// writable, `Unsupported` for a project's own (markers.rs:240-247).
fn words(m: &wit_site::Marker) -> Result<String, Refusal> {
    use wit_site::Marker as M;
    let invalid = Err(Refusal::Invalid);
    Ok(match m {
        M::Question(q) => {
            let kind = match q.kind {
                wit_out::QuestionKind::Plan => "plan",
                wit_out::QuestionKind::Park => "park",
                wit_out::QuestionKind::Unknown => return invalid,
            };
            if !fits(&q.blueprint) || q.turn == 0 || u64::from(q.turn) > NUMBER_MAX {
                return invalid;
            }
            format!(
                "<!-- tehas:question kind={kind} issue={} turn={} -->",
                q.blueprint, q.turn
            )
        }
        M::Blocked(b) => {
            if !(1..=BLOCKED_MAX).contains(&b.by.len()) {
                return invalid;
            }
            let mut by = Vec::new();
            for t in &b.by {
                match t {
                    wit_out::RefTicketKey::Here(wit_out::TicketKey::Number(n)) if fits(n) => {
                        by.push(n.as_str())
                    }
                    _ => return invalid,
                }
            }
            format!("<!-- tehas:blocked by={} -->", by.join(","))
        }
        M::HoldCleared => "<!-- tehas:hold-cleared -->".to_string(),
        M::Park(p) => {
            if !fits(&p.blueprint) || !word(&p.step) || !word(&p.kind) || !hex64(&p.sig) {
                return invalid;
            }
            format!(
                "<!-- tehas:park issue={} step={} kind={} provider={} sig={} -->",
                p.blueprint,
                p.step,
                p.kind,
                if p.provider { "1" } else { "0" },
                p.sig
            )
        }
        M::Finish(f) => {
            if !fits(&f.blueprint) {
                return invalid;
            }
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
        M::LastAttempt(l) => {
            if !hex64(&l.base) || foreign_text(&l.note) {
                return invalid;
            }
            format!(
                "<!-- tehas:last-attempt base={} -->\n{}\n{LAST_ATTEMPT_CLOSE}",
                l.base, l.note
            )
        }
        M::Millwright(w) => {
            if !fits(&w.blueprint) {
                return invalid;
            }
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
        M::TicketOf(t) => {
            let key = match t {
                wit_out::RefTicketKey::Here(wit_out::TicketKey::Number(n)) if number(n, 20) => n,
                wit_out::RefTicketKey::Here(wit_out::TicketKey::Key(k)) if key_text(k) => k,
                _ => return invalid,
            };
            format!("<!-- tehas:ticket-of ticket={key} -->")
        }
        M::Link(l) => {
            if !fits(&l.blueprint) {
                return invalid;
            }
            let remove = if l.remove { " remove=1" } else { "" };
            format!("<!-- tehas:link blueprint={}{remove} -->", l.blueprint)
        }
        M::Declined(d) => {
            let q = d.question.as_str();
            let digits = (1..=19).contains(&q.len()) && q.bytes().all(|b| b.is_ascii_digit());
            if !digits || (q != "0" && q.starts_with('0')) {
                return invalid;
            }
            format!("<!-- tehas:declined question={q} -->")
        }
        M::Project(_) => return Err(Refusal::Unsupported),
        M::Unreadable(_) | M::Bare(_) | M::Unknown => return invalid,
    })
}

/// A decimal of at most `digits` digits, no leading zero, never 0.
fn number(v: &str, digits: usize) -> bool {
    (1..=digits).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit()) && !v.starts_with('0')
}

/// A number a marker's field writes: at most nine digits, never 0.
fn fits(v: &str) -> bool {
    number(v, 9) && v.parse::<u64>().is_ok_and(|n| n <= NUMBER_MAX)
}

/// A marker word: at most 40 of `a-z`, `0-9` and `-`, maybe none.
fn word(v: &str) -> bool {
    v.len() <= 40
        && v.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Exactly 64 lower-case hex digits.
fn hex64(v: &str) -> bool {
    v.len() == 64
        && v.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A ticket's key the table writes: 1 to 128 of its set, and not a
/// number, which reads back as a number (host/markers.tsv, `key(128)`).
fn key_text(v: &str) -> bool {
    (1..=128).contains(&v.len())
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'/' | b'-'))
        && !v.bytes().all(|b| b.is_ascii_digit())
}

/// Each `<!--` that white space and then `tehas:` or `/tehas:`, in any
/// case, follow: our wrapper, opening or closing (markers.rs:219-227).
fn wrappers(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.match_indices("<!--").filter_map(move |(at, _)| {
        let rest = text[at + 4..].trim_start_matches(char::is_whitespace);
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        rest.get(..6)
            .is_some_and(|w| w.eq_ignore_ascii_case("tehas:"))
            .then_some(at)
    })
}

/// Whether a text a caller gives may not go into a body: it holds our
/// wrapper anywhere, opening or closing, or anything the marker reading
/// reports as a marker, bare ones too (markers.rs:254-256,
/// `foreign_text`).
pub fn foreign_text(text: &str) -> bool {
    wrappers(text).next().is_some() || !read_markers(text).1.is_empty()
}

/// The kinds of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Question,
    Blocked,
    HoldCleared,
    Park,
    Finish,
    LastAttempt,
    Millwright,
    TicketOf,
    Link,
    Declined,
}

/// A writable marker's kind; None for any other.
fn kind_of(m: &wit_site::Marker) -> Option<Kind> {
    use wit_site::Marker as M;
    Some(match m {
        M::Question(_) => Kind::Question,
        M::Blocked(_) => Kind::Blocked,
        M::HoldCleared => Kind::HoldCleared,
        M::Park(_) => Kind::Park,
        M::Finish(_) => Kind::Finish,
        M::LastAttempt(_) => Kind::LastAttempt,
        M::Millwright(_) => Kind::Millwright,
        M::TicketOf(_) => Kind::TicketOf,
        M::Link(_) => Kind::Link,
        M::Declined(_) => Kind::Declined,
        M::Project(_) | M::Unreadable(_) | M::Bare(_) | M::Unknown => return None,
    })
}

/// A marker kind of the world as the table's; None for a project's own
/// and the unknown one.
fn kind_word(k: &wit_out::MarkerKind) -> Option<Kind> {
    use wit_out::MarkerKind as K;
    Some(match k {
        K::Question => Kind::Question,
        K::Blocked => Kind::Blocked,
        K::HoldCleared => Kind::HoldCleared,
        K::Park => Kind::Park,
        K::Finish => Kind::Finish,
        K::LastAttempt => Kind::LastAttempt,
        K::Millwright => Kind::Millwright,
        K::TicketOf => Kind::TicketOf,
        K::Link => Kind::Link,
        K::Declined => Kind::Declined,
        K::Project(_) | K::Unknown => return None,
    })
}

/// What a marker is found by (tehas-ports marker.rs, `Marker::key`).
fn key_of(m: &wit_site::Marker) -> Option<String> {
    match m {
        wit_site::Marker::Question(q) => Some(format!("blueprint={}.turn={}", q.blueprint, q.turn)),
        wit_site::Marker::Park(p) => Some(format!("blueprint={}", p.blueprint)),
        wit_site::Marker::Declined(d) => Some(format!("question={}", d.question)),
        _ => None,
    }
}

/// The blueprint a marker's `blueprint` field names (host/markers.tsv,
/// the fields of type `blueprint`), None for a marker with none.
fn names(m: &wit_site::Marker) -> Option<&str> {
    match m {
        wit_site::Marker::Question(q) => Some(&q.blueprint),
        wit_site::Marker::Park(p) => Some(&p.blueprint),
        wit_site::Marker::Finish(f) => Some(&f.blueprint),
        wit_site::Marker::Millwright(w) => Some(&w.blueprint),
        _ => None,
    }
}

/// Whether a marker of this kind is a comment's first line, its text on
/// the next (markers.rs:140-142, `leads`).
fn leads(kind: Kind) -> bool {
    matches!(kind, Kind::Millwright | Kind::Finish)
}

// --------------------------------------------------- the comment edit

/// One marker of a parsed body: its words, its kind and key, where it
/// stands in the rebuilt body, and whether it is still there.
struct Slot {
    words: Rendered,
    kind: Kind,
    key: Option<String>,
    span: (usize, usize),
    live: bool,
}

/// One marker an edit sets: its words, kind and key, and the blueprint
/// it names.
#[derive(Clone)]
struct Set {
    words: Rendered,
    kind: Kind,
    key: Option<String>,
    names: Option<String>,
}

/// The body `raw` rebuilt from typed parts, and its markers' slots: each
/// marker alone on its line as [`render`] writes it, the item's text `text`
/// at a line's start, once, and line ends (LF or CRLF) between and around
/// them, and nothing else. None for a body that is not so, or that holds
/// a marker that is not writable or that names another blueprint than
/// `item`.
fn parse(
    raw: &str,
    text: &str,
    markers: &[wit_site::Marker],
    item: &str,
) -> Option<(String, Vec<Slot>)> {
    let mut parts: Vec<(Kind, Option<String>, Rendered)> = Vec::new();
    for m in markers {
        if names(m).is_some_and(|n| n != item) {
            return None;
        }
        parts.push((kind_of(m)?, key_of(m), render(m)?));
    }
    let mut body = String::new();
    let mut slots = Vec::new();
    let (mut at, mut next, mut text_done, mut line_start) = (0, 0, text.is_empty(), true);
    while at < raw.len() {
        let rest = &raw[at..];
        if rest.starts_with("\r\n") {
            body.push_str("\r\n");
            (at, line_start) = (at + 2, true);
            continue;
        }
        if rest.starts_with('\n') {
            body.push('\n');
            (at, line_start) = (at + 1, true);
            continue;
        }
        if !line_start {
            return None;
        }
        if let Some((kind, key, words)) = parts.get(next).filter(|p| rest.starts_with(p.2.as_str()))
        {
            let start = body.len();
            body.push_str(words.as_str());
            slots.push(Slot {
                words: words.clone(),
                kind: *kind,
                key: key.clone(),
                span: (start, body.len()),
                live: true,
            });
            (at, next, line_start) = (at + words.as_str().len(), next + 1, false);
            continue;
        }
        if !text_done && rest.starts_with(text) {
            body.push_str(text);
            (at, text_done, line_start) = (at + text.len(), true, false);
            continue;
        }
        return None;
    }
    (next == parts.len() && text_done && body == raw).then_some((body, slots))
}

/// Where `what` stands in `body`, when it stands there exactly once
/// (markers.rs:487-491).
fn once(body: &str, what: &str) -> Option<usize> {
    let mut at = body.match_indices(what).map(|(i, _)| i);
    let first = at.next()?;
    at.next().is_none().then_some(first)
}

/// The bytes to take out of `body` with the marker at `span`
/// (markers.rs:497-532, `take_out`).
fn take_out(body: &str, (s, e): (usize, usize)) -> (usize, usize, String) {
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
            (_, true) => (s, core + 1, String::new()),
            (true, false) => (s - 1, core, String::new()),
            (false, false) => (s, core, String::new()),
        };
    }
    if end == body.len() {
        let head = &body[..start];
        let head = head.strip_suffix('\n').unwrap_or(head);
        let head = head.strip_suffix('\r').unwrap_or(head);
        return (head.len(), end, String::new());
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
    (start, end, String::new())
}

/// `text` without the white space at its end and the blank lines at its
/// start (markers.rs:684-692, `kept`).
fn kept(text: &str) -> &str {
    let text = text.trim_end();
    let blank = text
        .split_inclusive('\n')
        .take_while(|l| l.trim().is_empty())
        .map(str::len)
        .sum::<usize>();
    &text[blank..]
}

/// The pieces `out` is made of: the markers `want` in order, the call's
/// `text` once, and line ends. None when `out` holds any other byte.
fn pieces(out: &str, want: &[Rendered], text: &str) -> Option<Vec<Piece>> {
    let mut v = Vec::new();
    let (mut at, mut next, mut text_done) = (0, 0, text.is_empty());
    while at < out.len() {
        let rest = &out[at..];
        if let Some(r) = want.get(next).filter(|r| rest.starts_with(r.as_str())) {
            v.push(Piece::Marker(r.clone()));
            (at, next) = (at + r.as_str().len(), next + 1);
        } else if !text_done && rest.starts_with(text) {
            v.push(Piece::Given(text.to_string()));
            (at, text_done) = (at + text.len(), true);
        } else if rest.starts_with("\r\n") {
            v.push(Piece::Word("\r\n"));
            at += 2;
        } else if rest.starts_with('\n') {
            v.push(Piece::Word("\n"));
            at += 1;
        } else {
            return None;
        }
    }
    (next == want.len() && text_done).then_some(v)
}

/// The markers an edit sets, each checked: `Invalid` for one that is not
/// writable before `Unsupported` for a project's own (markers.rs:323-326).
fn sets(edit: &wit_out::MarkerEdit) -> Did<Vec<Set>> {
    let mut out = Vec::new();
    let mut unsupported = false;
    for m in &edit.set {
        match (words(m), kind_of(m)) {
            (Ok(w), Some(kind)) => out.push(Set {
                words: Rendered(w),
                kind,
                key: key_of(m),
                names: names(m).map(str::to_string),
            }),
            (Err(Refusal::Unsupported), _) => unsupported = true,
            _ => return Err(Outcome::Refused(Refusal::Invalid)),
        }
    }
    if unsupported {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    Ok(out)
}

/// The body an edit of the comment on blueprint `item`, read as `raw`,
/// leaves: its text replaced by the call's `text`, its markers changed
/// as `edit` says, the rest where it stood: in-tree
/// `markers::edit(raw, Some(text), edit, item)` (markers.rs:315-480),
/// over the body parsed into typed parts. None when the body would not
/// change. The pieces are the call's text, line ends and rendered
/// markers alone.
///
/// `Refused(Invalid)`: a text that holds our marker syntax, a marker set
/// that is not writable, a body that does not parse into typed parts
/// (decision 1146), a text beside a marker that is not as [`kept`] gives
/// it, and a result with more of our wrappers than its markers.
/// `Refused(Unsupported)`: a project's own marker set, a text that does
/// not stand in the body once, a second marker that would be the first
/// line, cuts that overlap, and a result that does not read back as
/// asked or is not made of those pieces.
pub fn edit_body(
    raw: &str,
    item: &str,
    text: &str,
    edit: &wit_out::MarkerEdit,
) -> Did<Option<Vec<Piece>>> {
    let invalid = Outcome::Refused(Refusal::Invalid);
    let unsupported = Outcome::Refused(Refusal::Unsupported);
    let set = sets(edit)?;
    if foreign_text(text) {
        return Err(invalid);
    }
    let (before_text, markers) = read_markers(raw);
    let (body, mut slots) = parse(raw, &before_text, &markers, item).ok_or(invalid.clone())?;
    let mut cuts: Vec<(usize, usize, String)> = Vec::new();
    let mut lead: Option<Set> = None;
    let mut tail: Vec<Set> = Vec::new();
    if before_text.is_empty() {
        if !text.is_empty() {
            let first = slots.first().filter(|s| leads(s.kind) && s.span.0 == 0);
            let at = match first {
                Some(s) => body[s.span.1..]
                    .find('\n')
                    .map_or(body.len(), |i| s.span.1 + i + 1),
                None => 0,
            };
            let insert = match (at, at == body.len()) {
                (_, true) if !body.ends_with('\n') && !body.is_empty() => format!("\n{text}"),
                (_, true) => text.to_string(),
                _ => format!("{text}\n\n"),
            };
            cuts.push((at, at, insert));
        }
    } else {
        let s = once(&body, &before_text).ok_or(unsupported.clone())?;
        let e = s + before_text.len();
        if slots.iter().any(|sl| s < sl.span.1 && sl.span.0 < e) {
            return Err(unsupported);
        }
        cuts.push((s, e, text.to_string()));
    }
    for (kind, key) in &edit.drop {
        let Some(kind) = kind_word(kind) else {
            continue;
        };
        for slot in slots.iter_mut() {
            if slot.live && slot.kind == kind && slot.key == *key {
                cuts.push(take_out(&body, slot.span));
                slot.live = false;
            }
        }
    }
    for s in &set {
        let old = slots
            .iter()
            .position(|sl| sl.live && sl.kind == s.kind && sl.key == s.key);
        match old {
            Some(i) if slots[i].words == s.words => {}
            Some(i) if s.kind != Kind::LastAttempt => {
                cuts.push((slots[i].span.0, slots[i].span.1, s.words.0.clone()));
                slots[i].words = s.words.clone();
            }
            old => {
                if let Some(i) = old {
                    cuts.push(take_out(&body, slots[i].span));
                    slots[i].live = false;
                }
                if leads(s.kind) {
                    let led = slots.iter().any(|sl| sl.live && leads(sl.kind));
                    if led || lead.is_some() {
                        return Err(unsupported);
                    }
                    lead = Some(s.clone());
                } else {
                    tail.push(s.clone());
                }
            }
        }
    }
    cuts.sort_by_key(|c| std::cmp::Reverse(c.0));
    if cuts.windows(2).any(|w| w[1].1 > w[0].0) {
        return Err(unsupported);
    }
    let mut out = body.clone();
    for (s, e, with) in &cuts {
        out.replace_range(*s..*e, with);
    }
    if text.is_empty() {
        out = kept(&out).to_string();
    }
    if let Some(l) = &lead {
        out = match out.is_empty() {
            true => l.words.0.clone(),
            false => format!("{}\n{out}", l.words.0),
        };
    }
    if !tail.is_empty() {
        let end = out.trim_end().len();
        out.truncate(end);
        let last = out.rsplit('\n').next().unwrap_or_default();
        let after_marker = !last.is_empty() && read_markers(last).0.trim().is_empty()
            || last.trim_end_matches('\r') == LAST_ATTEMPT_CLOSE;
        out.push_str(match (out.is_empty(), after_marker) {
            (true, _) => "",
            (false, true) => "\n",
            (false, false) => "\n\n",
        });
        let lines: Vec<&str> = tail.iter().map(|s| s.words.as_str()).collect();
        out.push_str(&lines.join("\n"));
    }
    if out == body {
        return Ok(None);
    }
    let want: Vec<Rendered> = lead
        .iter()
        .map(|s| s.words.clone())
        .chain(slots.iter().filter(|s| s.live).map(|s| s.words.clone()))
        .chain(tail.iter().map(|s| s.words.clone()))
        .collect();
    let (after_text, after) = read_markers(&out);
    if !after.is_empty() && kept(text) != text {
        return Err(invalid);
    }
    let one = |s: &str| {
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
    };
    let read_back: Vec<Option<Rendered>> = after.iter().map(render).collect();
    let as_asked = read_back.len() == want.len()
        && read_back
            .iter()
            .zip(&want)
            .all(|(r, w)| r.as_ref() == Some(w))
        && set
            .iter()
            .all(|s| s.names.as_deref().is_none_or(|n| n == item));
    if !as_asked || one(&after_text) != one(text) {
        return Err(unsupported);
    }
    let held: usize = want.iter().map(|w| wrappers(w.as_str()).count()).sum();
    if wrappers(&out).count() > held {
        return Err(invalid);
    }
    pieces(&out, &want, text).map(Some).ok_or(unsupported)
}

// ------------------------------------------------------ the answers

/// The ports' outcome of a read before a write: what it was, a write
/// that may have gone said as not sent, since a read sends nothing
/// (the in-tree port/mod.rs:55-63, `unsent`).
fn unsent(o: Outcome) -> Outcome {
    match o {
        Outcome::Unavailable { why, .. } => Outcome::Unavailable {
            why,
            sent: Sent::No,
        },
        other => other,
    }
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

fn inconsistent() -> Outcome {
    Outcome::Unread(Unread::Inconsistent)
}

/// An owner or a repository's name as GitHub's links carry it: no
/// slash, no dot segment, nothing empty.
fn segment(v: &str) -> bool {
    !v.is_empty()
        && v != "."
        && v != ".."
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// The web page of the repository an answer's `repository_url` names,
/// `https://github.com/{owner}/{repo}`; None for anything else.
fn web_of(api: &str) -> Option<String> {
    let rest = api.strip_prefix("https://api.github.com/repos/")?;
    let (owner, repo) = rest.split_once('/')?;
    (segment(owner) && segment(repo)).then(|| format!("https://github.com/{owner}/{repo}"))
}

/// An issue as a read or a write answers it (bw.rs:322-374).
struct Issue {
    no: u64,
    title: Option<String>,
    body: String,
    link: String,
    updated: Option<String>,
    comments: Option<u64>,
}

impl Issue {
    /// The revision of its title and body, None for an answer with no
    /// title (bw.rs:295-303).
    fn revision(&self) -> Option<String> {
        self.title.as_deref().map(|t| revision_of(t, &self.body))
    }
}

/// The revision of a title and a body: the two sums joined by a colon,
/// the title's with carriage returns and newlines dropped and the body's
/// with carriage returns dropped, as the plugin's read gives it
/// (src/reads_graphql.rs `revision_of`, the factory's `text_revision`).
fn revision_of(title: &str, body: &str) -> String {
    let title = title.replace(['\r', '\n'], "");
    let body = body.replace('\r', "");
    format!(
        "{}:{}",
        tehas_core::sum::sha256_hex(title.as_bytes()),
        tehas_core::sum::sha256_hex(body.as_bytes())
    )
}

/// The issue of an answer (bw.rs:337-374, `read_issue`). An answer
/// that does not parse or lacks a field every issue has is
/// `Unread(Malformed)`; a pull request is `NotFound`; a link that is
/// not its own repository's issue of that number is
/// `Unread(Inconsistent)`.
fn read_issue(body: &[u8]) -> Did<Issue> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let no = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let text = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(malformed()),
    };
    let title = v.get("title").and_then(Value::as_str).map(str::to_string);
    if v.get("pull_request").is_some_and(|p| !p.is_null()) {
        return Err(Outcome::NotFound);
    }
    let web = v
        .get("repository_url")
        .and_then(Value::as_str)
        .and_then(web_of)
        .ok_or_else(inconsistent)?;
    if url != format!("{web}/issues/{no}") {
        return Err(inconsistent());
    }
    if !crate::reads_rest::web_link(url) {
        return Err(malformed());
    }
    Ok(Issue {
        no,
        title,
        body: text,
        link: url.to_string(),
        updated: v
            .get("updated_at")
            .and_then(Value::as_str)
            .map(str::to_string),
        comments: v.get("comments").and_then(Value::as_u64),
    })
}

/// The comment of a write's answer on the issue at `issue_link`: its id,
/// and its link, which must be the comment's on that issue
/// (bw.rs:378-396, `read_comment`).
fn read_comment(body: &[u8], issue_link: &str) -> Did<(u64, String)> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let id = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if url != format!("{issue_link}#issuecomment-{id}") {
        return Err(inconsistent());
    }
    if !crate::reads_rest::web_link(url) {
        return Err(malformed());
    }
    Ok((id, url.to_string()))
}

/// A comment as its read answers it (bw.rs:412-421).
struct Held {
    /// The issue it is on.
    no: u64,
    /// That issue's link.
    issue_link: String,
    /// Its author's account id and type.
    author: (Option<u64>, Option<String>),
    body: String,
    link: String,
    /// Its update time, the revision the plugin's comment read gives.
    revision: String,
}

/// The comment `n` of an answer (bw.rs:427-484, `held` and
/// `comment_issue`). An answer that does not parse is
/// `Unread(Malformed)`; another comment, or one whose links name another
/// repository, `Unread(Inconsistent)`; one on a pull request `NotFound`.
fn held(body: &[u8], n: u64) -> Did<Held> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if v.get("id").and_then(Value::as_u64) != Some(n) {
        return Err(match v.get("id") {
            Some(Value::Number(_)) => inconsistent(),
            _ => malformed(),
        });
    }
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let text = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(malformed()),
    };
    let head = url
        .strip_suffix(&format!("#issuecomment-{n}"))
        .ok_or_else(inconsistent)?;
    let (at, no) = head.rsplit_once('/').ok_or_else(inconsistent)?;
    let no = no
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0 && number(&n.to_string(), 20))
        .ok_or_else(inconsistent)?;
    let repo = at
        .strip_suffix("/pull")
        .or_else(|| at.strip_suffix("/issues"))
        .ok_or_else(inconsistent)?;
    let (owner, name) = repo
        .strip_prefix("https://github.com/")
        .and_then(|r| r.split_once('/'))
        .filter(|(o, r)| segment(o) && segment(r))
        .ok_or_else(inconsistent)?;
    if let Some(api) = v.get("url") {
        let want = format!("https://api.github.com/repos/{owner}/{name}/issues/comments/{n}");
        if api.as_str() != Some(want.as_str()) {
            return Err(inconsistent());
        }
    }
    if at.ends_with("/pull") {
        return Err(Outcome::NotFound);
    }
    if !crate::reads_rest::web_link(url) {
        return Err(malformed());
    }
    let user = v.get("user");
    Ok(Held {
        no,
        issue_link: head.to_string(),
        author: (
            user.and_then(|u| u.get("id")).and_then(Value::as_u64),
            user.and_then(|u| u.get("type"))
                .and_then(Value::as_str)
                .map(str::to_string),
        ),
        body: text,
        link: url.to_string(),
        revision: v
            .get("updated_at")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    })
}

/// A call of one read with the caller's words `arguments`.
fn call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// A blueprint's number as the route takes it, or `Refused(Invalid)`
/// with nothing sent.
fn number_of(no: &str) -> Did<u64> {
    if !number(no, 10) {
        return Err(Outcome::Refused(Refusal::Invalid));
    }
    no.parse().map_err(|_| Outcome::Refused(Refusal::Invalid))
}

/// `Refused(Invalid)` when a text holds our marker syntax (bw.rs:314-320,
/// `unmarked`).
fn unmarked(texts: &[&str]) -> Did<()> {
    if texts.iter().any(|t| foreign_text(t)) {
        Err(Outcome::Refused(Refusal::Invalid))
    } else {
        Ok(())
    }
}

/// The issue `no` read before a write, with its revision
/// (bw.rs:262-272, `read_before`): a failure of the read is its outcome
/// with nothing sent; an answer of another issue is
/// `Unread(Inconsistent)`; one with no title `Unread(Malformed)`.
fn read_before<T: Transport>(w: &mut Writer<'_, T>, no: u64) -> Did<(Issue, String)> {
    let issue = w
        .read(
            "issues.get",
            &call(vec![("number".into(), no.to_string())]),
            |_, _, b: &[u8]| read_issue(b),
        )
        .map_err(unsent)?;
    if issue.no != no {
        return Err(inconsistent());
    }
    let at = issue.revision().ok_or_else(malformed)?;
    Ok((issue, at))
}

// ------------------------------------------------------- the writes

/// `blueprint_writes.open-blueprint`: the blueprint `new` opened, one
/// POST of its title and body (bw.rs:28-42). A body given as its sum is
/// `Refused(Invalid)`, markers `Refused(Unsupported)`, and a marked title
/// or body `Refused(Invalid)`, each with nothing sent. The answer is
/// held to its own repository: a link of another is
/// `Unread(Inconsistent)`. One that may have landed stays `sent: Maybe`:
/// no read of this method can find it.
pub fn open_blueprint<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewBlueprint,
) -> Did<wit_site::PostedBlueprintNo> {
    let wit_out::Body::Text(body) = &new.body else {
        return Err(Outcome::Refused(Refusal::Invalid));
    };
    if !new.markers.is_empty() {
        return writes_rest::unsupported();
    }
    unmarked(&[&new.title, body])?;
    let write = Write {
        operation: "issues.create",
        arguments: Vec::new(),
        body: Some(vec![
            ("title", Field::Given(new.title.clone())),
            ("body", Field::Given(body.clone())),
        ]),
        trigger: None,
        taken: None,
    };
    let issue = w.send(&write, |_, _, b: &[u8]| read_issue(b))?;
    Ok(wit_site::PostedBlueprintNo {
        id: issue.no.to_string(),
        link: issue.link,
    })
}

/// `blueprint_writes.comment`: a comment of `body` on the blueprint
/// `no` (bw.rs:120-135): the issue read first, then one POST of the
/// body. Markers are `Refused(Unsupported)` and a marked body
/// `Refused(Invalid)`, with nothing sent. One that may have landed is
/// settled by one read of the issue: still as the first read found it,
/// its update time and its count of comments, it was not sent; else it
/// stays `sent: Maybe`.
pub fn comment<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::BlueprintNo,
    body: &str,
    markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    if !markers.is_empty() {
        return writes_rest::unsupported();
    }
    unmarked(&[body])?;
    let n = number_of(no)?;
    let (now, _) = read_before(w, n)?;
    let write = Write {
        operation: "issues.comment",
        arguments: vec![("number".into(), n.to_string())],
        body: Some(vec![("body", Field::Given(body.to_string()))]),
        trigger: None,
        taken: None,
    };
    let link = now.link.clone();
    let stood = (now.updated.clone(), now.comments);
    let (id, link) = w.send_settled(
        &write,
        |_, _, b: &[u8]| read_comment(b, &link),
        |s| {
            let again = s.read(
                "issues.get",
                &call(vec![("number".into(), n.to_string())]),
                |_, _, b: &[u8]| read_issue(b),
            );
            match again {
                Ok(i)
                    if i.no == n
                        && stood.0.is_some()
                        && i.updated == stood.0
                        && i.comments == stood.1 =>
                {
                    Settled::NotSent
                }
                _ => Settled::Unknown,
            }
        },
    )?;
    Ok(wit_site::PostedCommentId {
        id: id.to_string(),
        link,
    })
}

/// `blueprint_writes.edit`: the blueprint `no`'s title and body edited
/// where it still stands at `since` (bw.rs:52-114). Every marker edit is
/// `Refused(Unsupported)` and a marked text `Refused(Invalid)`, with
/// nothing sent. The issue is read; at another revision it is
/// `Conflict(Changed)` with no PATCH; a new body over a body that holds
/// a marker is `Refused(Unsupported)`, since it would drop it; nothing
/// given sends nothing. One PATCH of what is given; one that may have
/// landed is settled by one read: at the revision sent it is done, still
/// at `since` it was not sent, else `sent: Maybe`.
pub fn edit<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::BlueprintNo,
    title: Option<&str>,
    body: Option<&str>,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    if !markers.set.is_empty() || !markers.drop.is_empty() {
        return writes_rest::unsupported();
    }
    let given: Vec<&str> = title.into_iter().chain(body).collect();
    unmarked(&given)?;
    let n = number_of(no)?;
    let (now, at) = read_before(w, n)?;
    if at != *since {
        return Err(Outcome::Conflict(Lost::Changed));
    }
    if body.is_some() && foreign_text(&now.body) {
        return writes_rest::unsupported();
    }
    let mut fields = Vec::new();
    if let Some(t) = title {
        fields.push(("title", Field::Given(t.to_string())));
    }
    if let Some(b) = body {
        fields.push(("body", Field::Given(b.to_string())));
    }
    if fields.is_empty() {
        return Ok(now.link);
    }
    let write = Write {
        operation: "issues.update",
        arguments: vec![("number".into(), n.to_string())],
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    let sent = revision_of(
        title.unwrap_or(now.title.as_deref().unwrap_or_default()),
        body.unwrap_or(&now.body),
    );
    w.send_settled(
        &write,
        |_, _, b: &[u8]| {
            let edited = read_issue(b)?;
            if edited.no != n || edited.link != now.link {
                return Err(inconsistent());
            }
            Ok(edited.link)
        },
        |s| {
            let again = s.read(
                "issues.get",
                &call(vec![("number".into(), n.to_string())]),
                |_, _, b: &[u8]| read_issue(b),
            );
            match again {
                Ok(i) if i.no == n && i.revision().as_ref() == Some(&sent) => Settled::Done(i.link),
                Ok(i) if i.no == n && i.revision().as_ref() == Some(&at) => Settled::NotSent,
                _ => Settled::Unknown,
            }
        },
    )
}

/// `blueprint_writes.edit-comment`: the comment `id`'s body edited, its
/// markers set and dropped by `markers`, where it still stands at
/// `since`. The world's `edit-comment` says a handle that cannot tell
/// the factory's account id edits no comment, and the plugin cannot
/// tell it yet: nothing gives it the id. So this answers
/// `Refused(Unsupported)` and asks nothing, until the id is wired to
/// [`edit_comment_as`], which holds the in-tree path whole.
pub fn edit_comment<T: Transport>(
    _w: &mut Writer<'_, T>,
    _id: &wit_site::CommentId,
    _body: &str,
    _markers: &wit_site::MarkerEdit,
    _since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    writes_rest::unsupported()
}

/// [`edit_comment`] through a handle that knows the factory's account
/// id `ours` (bw.rs:178-231):
///
/// - a marker set that cannot be written, or a body that holds our
///   marker syntax, is `Refused(Invalid)`; a handle of any actor but
///   `ours` is `Forbidden`; an id that is no comment's number is
///   `NotFound`; each with no request;
/// - the comment is read: one another account wrote, or whose author is
///   missing, is `Forbidden`; one no longer at `since` is
///   `Conflict(Changed)`; one that would not change is its link; each
///   with no PATCH;
/// - one PATCH of the body [`edit_body`] makes; a comment gone by then is
///   `Conflict(Gone)`; one that may have landed is settled by one read:
///   the body sent read back is done, the comment still at `since` was
///   not sent, else `sent: Maybe`.
pub fn edit_comment_as<T: Transport>(
    w: &mut Writer<'_, T>,
    ours: Option<u64>,
    id: &wit_site::CommentId,
    body: &str,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    if markers
        .set
        .iter()
        .any(|m| matches!(words(m), Err(Refusal::Invalid)))
        || foreign_text(body)
    {
        return Err(Outcome::Refused(Refusal::Invalid));
    }
    if !matches!(w.by(), Some(wit_site::Actor::Ours(_))) {
        return Err(Outcome::Forbidden);
    }
    let n: u64 = match number(id, 20) {
        true => id.parse().map_err(|_| Outcome::NotFound)?,
        false => return Err(Outcome::NotFound),
    };
    let ask = || call(vec![("id".into(), n.to_string())]);
    let now = w
        .read("comments.get", &ask(), |_, _, b: &[u8]| held(b, n))
        .map_err(unsent)?;
    let is_ours =
        ours.is_some_and(|o| now.author.0 == Some(o)) && now.author.1.as_deref() == Some("Bot");
    if !is_ours {
        return Err(Outcome::Forbidden);
    }
    if now.revision != *since {
        return Err(Outcome::Conflict(Lost::Changed));
    }
    let Some(new) = edit_body(&now.body, &now.no.to_string(), body, markers)? else {
        return Ok(now.link);
    };
    let sent = joined(&new);
    let write = Write {
        operation: "comments.update",
        arguments: vec![("id".into(), n.to_string())],
        body: Some(vec![(
            "body",
            Field::Text(new.into_iter().map(wired).collect()),
        )]),
        trigger: None,
        taken: None,
    };
    let issue_link = now.issue_link.clone();
    let got = w.send_settled(
        &write,
        |_, _, b: &[u8]| {
            let (edited, link) = read_comment(b, &issue_link)?;
            if edited != n {
                return Err(inconsistent());
            }
            Ok(link)
        },
        |s| match s.read("comments.get", &ask(), |_, _, b: &[u8]| held(b, n)) {
            Ok(again) if again.body == sent => Settled::Done(again.link),
            Ok(again) if again.revision == *since => Settled::NotSent,
            _ => Settled::Unknown,
        },
    );
    match got {
        Err(Outcome::NotFound) => Err(Outcome::Conflict(Lost::Gone)),
        other => other,
    }
}

/// A body piece as the sending path takes it. The call's text and the
/// line ends go as they are. A rendered marker needs the sending path's
/// own piece for it (the shared patch of this work); until it has one,
/// its words go as a word of the call, which they are not, so the
/// sending path refuses the write before the send, `Refused(Invalid)`.
fn wired(piece: Piece) -> writes_rest::Piece {
    match piece {
        Piece::Given(t) => writes_rest::Piece::Given(t),
        Piece::Word(w) => writes_rest::Piece::Word(w),
        Piece::Marker(r) => writes_rest::Piece::Given(r.0),
    }
}
