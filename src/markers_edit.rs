//! The one marker render of the crate:
//! a typed marker's words, the check of a caller's text for marker
//! syntax, and the layout render of a body with markers, written or
//! edited. The tickets realm writes a note's body and edits a ticket's
//! by it, and the blueprints realm edits a comment by it; no other copy
//! of any of these is in the crate.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/markers.rs, `write`, `edit`, `render` and
//! `foreign_text`; console/github/src/table.rs, `marker_text`, over
//! host/markers.tsv). The marker reading is the crate's one reader,
//! `reads_rest`'s.
//!
//! A body edited is re-rendered, never copied: the stored body is parsed
//! into its typed layout, its text, each marker typed on its own lines
//! and each line end as the reader reads it, LF, CRLF or a lone CR; the
//! text and markers are changed as the call says, and the body is
//! rendered again from the layout, byte equal to in-tree's. The item's
//! own text and markers go back only as kept pieces
//! (`writes_rest::Piece::Kept`), which the writer lets through only into
//! the update of the item they were read from.

use tehas_ports::{Outcome, Refusal};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::writes_rest::{Did, Field, Piece};

// ------------------------------------------------------ marker words

/// The largest number a marker's field takes (tehas-ports marker.rs,
/// `NUMBER_MAX`): nine digits.
const NUMBER_MAX: u64 = 999_999_999;

/// The most tickets a `blocked` marker names (tehas-ports marker.rs,
/// `BLOCKED_MAX`).
const BLOCKED_MAX: usize = 20;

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

/// The one render of a marker: its row of host/markers.tsv with
/// `{name}` its field's value and an optional field with no value left
/// out with its space (the in-tree table.rs:136-262, `marker_text`),
/// held to read back through the crate's one reader
/// (`reads_rest::read_markers`) as exactly the one marker it was made
/// from, industry's three among them ([`project_words`]). None for a
/// marker that is not writable (tehas-ports marker.rs:461), one whose
/// words do not read back as itself, a block whose note holds marker
/// syntax, and a project's own marker of a name 1.0 wrote no form of.
pub fn render(m: &wit_site::Marker) -> Option<Rendered> {
    let words = words(m).ok()?;
    let (text, markers) = crate::reads_rest::read_markers(&words);
    let back = match markers.as_slice() {
        [one] => words_of_marker(one),
        _ => None,
    };
    (text.is_empty() && back.as_deref() == Some(words.as_str())).then_some(Rendered(words))
}

/// [`render`]'s words as a string: the render a call's typed markers give
/// their words by (`writes_rest::Render`).
pub fn render_words(m: &wit_site::Marker) -> Option<String> {
    render(m).map(|r| r.0)
}

/// A marker's table words when it is writable, unchecked against the
/// reader: the words [`render`] holds to read back.
fn words_of_marker(m: &wit_site::Marker) -> Option<String> {
    words(m).ok()
}

/// [`render`] with why not: `Invalid` for a marker that is not
/// writable and for a project marker the reader would not read back,
/// `Unsupported` for a project's own marker of a name 1.0 wrote no form
/// of (markers.rs:240-247).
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
                "<!-- tehas:last-attempt base={} -->\n{}\n{CLOSE}",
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
        M::Project(p) => return project_words(p),
        M::Unreadable(_) | M::Bare(_) | M::Unknown => return invalid,
    })
}

/// A project marker in the form 1.0 wrote its name in (v2.1.3
/// marker_write.rs:186-222): the hold as `<!-- industry:hold k=v ... -->`
/// with its fields in order, om's marker as `<!-- tehas-om
/// fingerprint=<16 lower hex> -->` for its one field, and the
/// millwright's own question as `<!-- tehas:millwright asked=<v> -->`
/// for its one field. A field name and value are held to [`plain`], as
/// 1.0 held them; a field the kind does not write, and a key that is
/// not the one its fields make, are `Refused(Invalid)` (marker_write.rs:
/// 181-183 and its doc: such a marker does not read back). A name 1.0
/// wrote no form of is `Refused(Unsupported)`, as before.
fn project_words(p: &wit_out::MarkerProject) -> Result<String, Refusal> {
    let ok = p
        .fields
        .iter()
        .all(|(k, v)| !k.is_empty() && !k.contains('=') && plain(k) && plain(v));
    if !ok {
        return Err(Refusal::Invalid);
    }
    match p.name.as_str() {
        crate::reads_rest::HOLD => {
            if p.key.is_some() {
                return Err(Refusal::Invalid);
            }
            let mut line = format!("<!-- {}", crate::reads_rest::HOLD);
            for (k, v) in &p.fields {
                line.push_str(&format!(" {k}={v}"));
            }
            Ok(format!("{line} -->"))
        }
        crate::reads_rest::OM => match (p.fields.as_slice(), p.key.as_deref()) {
            ([(k, v)], Some(key))
                if k == crate::reads_rest::OM_FINGERPRINT && key == format!("fingerprint={v}") =>
            {
                Ok(format!(
                    "<!-- {} {}={v} -->",
                    crate::reads_rest::OM_WORD,
                    crate::reads_rest::OM_FINGERPRINT
                ))
            }
            _ => Err(Refusal::Invalid),
        },
        crate::reads_rest::ASKED => match (p.fields.as_slice(), p.key.as_deref()) {
            ([(k, v)], Some(key))
                if k == crate::reads_rest::ASKED_FIELD && key == format!("asked={v}") =>
            {
                Ok(format!(
                    "<!-- tehas:millwright {}={v} -->",
                    crate::reads_rest::ASKED_FIELD
                ))
            }
            _ => Err(Refusal::Invalid),
        },
        _ => Err(Refusal::Unsupported),
    }
}

/// A project marker's field name or value as it may be written: no white
/// space, no comment opening or close, nothing of ours (v2.1.3
/// marker_write.rs:149-154, `plain`). The close is looked for as `-->`
/// alone, as 1.0 looked for it: white space is refused before it, so a
/// space before it could never stand, and a value like `a-->b` would
/// close the comment early.
fn plain(s: &str) -> bool {
    !s.contains(char::is_whitespace)
        && !s.contains("-->")
        && !s.contains("<!--")
        && !foreign_text(s)
}

/// A decimal of at most `digits` digits, no leading zero, never 0.
pub(crate) fn number(v: &str, digits: usize) -> bool {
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
/// The prefixes after a comment's opening that make the comment ours:
/// tehas's, the prefix of industry's own markers' names, and om's 1.0
/// word (v2.1.3 marker_write.rs:89-99, `prefixes`).
const WRAPPER_PREFIXES: [&str; 3] = ["tehas:", "industry:", "tehas-om"];

/// Where each of our wrappers, opening or closing, stands in `text`:
/// each `<!--` that white space and then `tehas:`, `industry:` or
/// `tehas-om`, each maybe `/`ed, in any case, follows
/// (markers.rs:216-227; v2.1.3 marker_write.rs:104-124, `wrappers_at`).
fn wrapper_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.match_indices("<!--")
        .filter(|(at, _)| {
            let rest = text[at + 4..].trim_start_matches(char::is_whitespace);
            let rest = rest.strip_prefix('/').unwrap_or(rest);
            WRAPPER_PREFIXES.iter().any(|p| {
                rest.get(..p.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(p))
            })
        })
        .map(|(at, _)| at)
}

/// How many of our wrappers stand in `text`, in code too.
fn wrappers(text: &str) -> usize {
    wrapper_starts(text).count()
}

/// Where each of our wrappers stands in `text` outside code: a wrapper
/// in fenced or indented code, or in a code span on one line, is the
/// text's words, as the plugin's own cite of a marker quotes them
/// (`web_words::cite`), and the reader reads no marker there
/// ([`crate::reads_rest::code_of`]; tehas-app/tehas-plugin-github#339).
/// A wrapper in a quote, or in what may be code but is not for sure,
/// counts.
fn live_starts(text: &str) -> Vec<usize> {
    let code = crate::reads_rest::code_of(text);
    wrapper_starts(text)
        .filter(|at| !code.iter().any(|(s, e)| (*s..*e).contains(at)))
        .collect()
}

/// How many of our wrappers stand in `text` outside code ([`live_starts`]).
fn live_wrappers(text: &str) -> usize {
    live_starts(text).len()
}

/// Whether a text a caller gives may not go into a body: it holds our
/// wrapper, opening or closing, outside code, in a quote too, or
/// anything the reader reports as a marker, bare too
/// (markers.rs:249-256, `tehas_core::text::has_marker` within). A
/// wrapper in code is the text's words: a cite of a marker, its words
/// quoted as code, is no marker (tehas-app/tehas-plugin-github#339).
/// The one check of the crate: the tickets, blueprints and change realms
/// call it.
pub fn foreign_text(text: &str) -> bool {
    live_wrappers(text) > 0 || !crate::reads_rest::read_markers(text).1.is_empty()
}

/// Whether `new` and `now` are the same bytes once every CRLF has been
/// made an LF: the site's own line ends are its keeping, so an edit
/// that differs only in them is no change and is not sent; a carriage
/// return that stands alone in the body is a byte of the text, so an
/// edit that adds or sheds one is a change and must go.
pub fn kept_after_crlf(new: &str, now: &str) -> bool {
    new.replace("\r\n", "\n") == now.replace("\r\n", "\n")
}

/// Whether the body `again` a site read back is the body `sent` as the
/// site kept it, and no longer the body `before` that stood before the
/// edit: the bytes sent, their lone carriage returns kept, turned into
/// line feeds, or shed — a line end the site does not hold is the
/// site's to keep, and a body whose bytes the call sent, no longer the
/// old ones, says the edit landed. A body equal to `before` is no such
/// answer: nothing there changed.
pub fn kept_as_sent(again: &str, sent: &str, before: &str) -> bool {
    again != before
        && (kept_after_crlf(again, sent)
            || again.replace("\r\n", "\n").replace('\r', "\n")
                == sent.replace("\r\n", "\n").replace('\r', "\n")
            || again.replace("\r\n", "\n") == sent.replace("\r\n", "\n").replace('\r', ""))
}

// ------------------------------------------------- the text and layout

/// The body of `text` and `markers` written on the item `item`, as the
/// factory's `markers::write` makes it (markers.rs:166-186): a leading
/// marker alone on the first line, the text on the next; the rest after
/// the text and a blank line, each alone on its line in the order given.
/// A text with no marker is kept as it is. `Refused(Invalid)`: a text
/// that holds marker syntax, a marker that cannot be written or is of
/// another item, a text the reader would trim beside a marker, a whole
/// that would not read back as given. `Refused(Unsupported)`: a
/// project's own marker of a name 1.0 wrote no form of, two markers
/// that would each be the first line.
pub fn written(text: &str, markers: &[wit_site::Marker], item: u64) -> Did<String> {
    compose_checked(Part::Call(text.to_string()), &called(markers), item).map(|c| c.bytes())
}

/// [`written`] with the field that sends it: its bytes, for the settle's
/// compare, and its field of the call's text, the code's words and each
/// marker as [`render`] made it.
pub fn written_field(text: &str, markers: &[wit_site::Marker], item: u64) -> Did<(String, Field)> {
    compose_checked(Part::Call(text.to_string()), &called(markers), item)
        .map(|c| (c.bytes(), c.field()))
}

/// The body an edit leaves, byte equal
/// to the factory's `markers::edit` for the same inputs: `body` parsed
/// into its typed layout (its text, each marker typed on its own lines,
/// each line end LF, CRLF or a lone CR as the reader reads it), the text
/// and markers changed as `text` and `edit` say (markers.rs:315-479), and
/// the body rendered again from the layout. The line ends read are kept;
/// a line end the edit adds is a LF, as in-tree adds it. None when the
/// body would not change. A text with a line end at its end or a blank
/// line at its start goes as the call gave it, and is held to read back
/// as the read trims it (tehas-app/tehas-plugin-github#328). An
/// unreadable marker of the item, alone on its line, is kept as the
/// site's bytes where it stood, as no call names it
/// (tehas-app/tehas-plugin-github#344). Where markers of the item stand
/// amid the text, the text the read gave does not stand in the body in
/// one piece: each marker stays where it stood and the new text goes
/// around it in slices cut at its line ends ([`amid`];
/// tehas-app/tehas-plugin-github#353), a departure from the factory's
/// `markers::edit`, which refuses that body.
/// `Refused(Invalid)`: a body that does not parse
/// (a marker sharing its line with text, a marker of no kind the table
/// has or of another item, marker syntax in the text outside code), what
/// [`guard_edit`] refuses, and a result with more of our wrappers than its
/// markers; `Refused(Unsupported)`: a marker set of another item, a
/// second marker that would be the first line, a marker set in place
/// amid a text that goes in slices, a result that does not read back as
/// asked.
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

/// The other items' markers `text` holds whole, read as a text of the
/// item `item` ([`crate::reads_rest::others_of`]), and the pieces of
/// `text` beside them. A wrapper of another item left open, with no
/// close, stays in a piece.
fn others_split(text: &str, item: u64) -> (Vec<&str>, Vec<&str>) {
    let mut others = Vec::new();
    let mut pieces = Vec::new();
    let mut from = 0;
    for (s, e) in crate::reads_rest::others_of(text, item) {
        let words = &text[s..e];
        if !words.ends_with("-->") || wrappers(words) != 1 {
            continue;
        }
        pieces.push(&text[from..s]);
        others.push(words);
        from = e;
    }
    pieces.push(&text[from..]);
    (others, pieces)
}

/// The guard of a blueprint's new body before any request: no marker
/// syntax but other items' markers, each whole. The port's
/// `Blueprint.body` is "without our markers: they are in `markers`",
/// and the reader of the item keeps another item's marker in the text
/// (the factory's `markers::read(body, Some(item))`): it is no marker of
/// this blueprint, so it is the blueprint's text, and the edit takes it
/// back as the read gave it. Every other wrapper of ours, a marker of
/// this item, a bare one or one in a quote or in what may be code but
/// is not for sure, is `Refused(Invalid)` as before ([`foreign_text`]);
/// a wrapper in code, as a cite of a marker quotes it, is the text's
/// words (tehas-app/tehas-plugin-github#339). Whether the stored
/// body holds each other item's marker is for [`edit_text`].
pub fn guard_text_of(text: &str, item: u64) -> Did<()> {
    let (_, pieces) = others_split(text, item);
    if pieces.iter().any(|p| foreign_text(p))
        || !crate::reads_rest::read_markers_of(text, Some(item))
            .1
            .is_empty()
    {
        return Err(invalid());
    }
    Ok(())
}

/// The body a blueprint's edit of its text alone leaves, no marker
/// named (`BlueprintWrites::edit`: "Markers not named in `markers` are
/// kept"): `text` in place of the text the read gave, every marker of
/// the item the stored `body` holds kept where it stood, as the site
/// holds it. None when the body would not change.
///
/// - A stored body whose read text holds marker syntax
///   [`guard_text_of`] would not take back given again, one in a quote
///   or in what may be code but is not for sure, another item's wrapper
///   left open, is
///   `Refused(Unsupported)`: the edit could not keep it.
/// - A body with no marker of the item is `text` itself, as given.
/// - A body and a text with no other item's marker go by [`edit_body`],
///   the one edit of a marked body, byte equal to the factory's
///   `markers::edit`.
/// - Where other items' markers stand, each one `text` holds is one the
///   stored body holds, as often, or the text forges it:
///   `Refused(Invalid)`. The text the read gave is replaced where it
///   stands once in the body, the rest kept as the site's bytes; where
///   the item's own markers stand amid it, each stays where it stood and
///   the new text goes around them in slices cut at its line ends
///   ([`amid`], tehas-app/tehas-plugin-github#353); the
///   whole must read back as `text`, trimmed as the read trims it, and
///   the same markers, or it is `Refused(Unsupported)`.
pub fn edit_text(body: &str, text: &str, item: u64) -> Did<Option<(String, Field)>> {
    guard_text_of(text, item)?;
    let unsupported = || Outcome::Refused(Refusal::Unsupported);
    let (stored, own) = crate::reads_rest::read_markers_of(body, Some(item));
    // The stored body's marker syntax the read leaves in the text and
    // the guard would not take back (one in a quote or what may be code
    // but is not for sure, another item's wrapper left open, one the
    // reader does not count): the edit could not give it back, and
    // would take it out.
    if guard_text_of(&stored, item).is_err() {
        return Err(unsupported());
    }
    let (held, _) = others_split(body, item);
    let (given, _) = others_split(text, item);
    let forged = given.iter().any(|w| {
        given.iter().filter(|g| *g == w).count() > held.iter().filter(|h| *h == w).count()
    });
    if forged {
        return Err(invalid());
    }
    if own.is_empty() {
        return Ok(Some((text.to_string(), Field::Given(text.to_string()))));
    }
    if held.is_empty() && given.is_empty() {
        let none = wit_site::MarkerEdit {
            set: Vec::new(),
            drop: Vec::new(),
        };
        return edit_body(body, Some(text), &none, item);
    }
    // The text as the read trims it: a text the same as the read gave
    // but for white space at its end or blank lines at its start is no
    // change. The text itself goes as the call gave it, and the read
    // back below holds it to read as `kept(text)`.
    if kept(text) == stored {
        return Ok(None);
    }
    let (s, e, middle) = match once(body, &stored) {
        Some(s) => (s, s + stored.len(), vec![Part::Call(text.to_string())]),
        None => {
            // The item's own markers stand amid the text: each stays
            // where it stood, the new text around them ([`amid`]).
            let units = own_units(body, item).ok_or_else(unsupported)?;
            let lines: Vec<(usize, usize)> = units.iter().map(|(s, _, n, _)| (*s, *n)).collect();
            let (s, e, laid) = amid(body, &stored, &lines, text).ok_or_else(unsupported)?;
            let unit = |k: usize| match units.get(k) {
                Some((start, end, _, eol)) => {
                    let mut parts = vec![Part::Site(body[*start..*end].to_string())];
                    parts.extend(eol.map(|e| Part::Word(e.word())));
                    parts
                }
                None => Vec::new(),
            };
            (s, e, lay(text, &laid, unit)?)
        }
    };
    let mut parts = vec![Part::Site(body[..s].to_string())];
    parts.extend(middle);
    parts.push(Part::Site(body[e..].to_string()));
    let out = Composed(parts);
    let bytes = out.bytes();
    if bytes == body {
        return Ok(None);
    }
    let (after_text, after) = crate::reads_rest::read_markers_of(&bytes, Some(item));
    let same = after.len() == own.len() && after.iter().zip(&own).all(|(b, m)| same_marker(b, m));
    if !same || words_of(&after_text) != words_of(text) {
        return Err(unsupported());
    }
    if wrappers(&bytes) + wrappers(&stored) != wrappers(body) + wrappers(text) {
        return Err(invalid());
    }
    Ok(Some((bytes, out.field())))
}

/// The guards of an edit before any request (writes.rs:217-220): each
/// marker set writable, the text free of marker syntax.
pub(crate) fn guard_edit(text: Option<&str>, edit: &wit_site::MarkerEdit) -> Did<()> {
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
    /// A slice of the call's text, cut at a line end, that goes with
    /// the other slices of that text around kept bytes
    /// (`writes_rest::Piece::Cut`).
    Cut(String),
    Site(String),
    Word(&'static str),
}

impl Part {
    fn text(&self) -> &str {
        match self {
            Part::Call(s) | Part::Cut(s) | Part::Site(s) => s,
            Part::Word(w) => w,
        }
    }

    /// The bytes `a..b` of this part, from where it came from.
    fn cut(&self, a: usize, b: usize) -> Part {
        match self {
            Part::Call(s) => Part::Call(s[a..b].to_string()),
            Part::Cut(s) => Part::Cut(s[a..b].to_string()),
            Part::Site(s) => Part::Site(s[a..b].to_string()),
            Part::Word(w) => {
                let w: &'static str = w;
                Part::Word(&w[a..b])
            }
        }
    }

    /// The piece the writer takes this part as: the call's words, the
    /// code's, or bytes kept from the item's own stored body, which the
    /// writer lets through only into the update of the item it read.
    fn piece(&self) -> Piece {
        match self {
            Part::Call(s) => Piece::Given(s.clone()),
            Part::Cut(s) => Piece::Cut(s.clone()),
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
        .map(|m| (m.clone(), render_words(m).map(Part::Call)))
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
            .all(|(b, (m, _))| render(b).is_some() && words_of_marker(b) == words_of_marker(m));
    let blocks = want
        .iter()
        .filter(|(m, _)| matches!(m, wit_site::Marker::LastAttempt(_)))
        .count();
    if back_text != text.text() || !same || live_wrappers(&body) != want.len() + blocks {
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
    let words = words_of_marker(m)?;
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

/// A stored body parsed: its text as the
/// reader reads it, each marker typed with the bytes of the body it
/// stands on, and the body rendered again from its typed layout: each
/// line the item's own text or a marker rendered from its typed value,
/// an unreadable marker its own line's bytes as the site holds them,
/// each line end a typed word. Every marker stands alone on its lines,
/// the line before and after it text, blank or none, whatever their line
/// ends. `Refused(Invalid)`: a text that holds marker syntax (in a code
/// span, a quote, bare), a marker of no kind the table has, a marker of
/// another item, a marker that shares its line with text, and a body
/// the layout does not render back to byte for byte.
struct Parsed {
    stored: String,
    slots: Vec<Slot>,
    /// For each slot, the lines it stands on: from where its first line
    /// starts to where the line after its last starts, and the line end
    /// of its last line.
    units: Vec<Unit>,
    rope: Composed,
}

/// The lines a marker stands on in a body: where the first starts,
/// where the line after the last starts, and the last one's line end.
type Unit = (usize, usize, Option<Eol>);

/// A marker of a body being edited: the marker, the bytes it stands on,
/// and whether it is still there (markers.rs:484).
type Slot = (wit_site::Marker, Part, (usize, usize), bool);

fn parse(body: &str, item: u64) -> Did<Parsed> {
    let (stored, read) = crate::reads_rest::read_markers(body);
    if foreign_text(&stored) {
        return Err(invalid());
    }
    for m in &read {
        if (render(m).is_none() && !unreadable(m)) || of_another(m, item) {
            return Err(invalid());
        }
    }
    let lines = lines_of(body);
    // A line of the text holds no wrapper of ours outside code: a cite
    // of a marker in code is the text's words.
    let live = live_starts(body);
    let mut marks = read.into_iter();
    let mut slots = Vec::new();
    let mut units = Vec::new();
    let mut parts = Vec::new();
    let mut i = 0;
    while let Some(&(start, end, eol)) = lines.get(i) {
        let line = &body[start..end];
        if !live.iter().any(|at| (start..end).contains(at)) {
            parts.push(Part::Site(line.to_string()));
            parts.extend(eol.map(|e| Part::Word(e.word())));
            i += 1;
            continue;
        }
        let m = marks.next().ok_or_else(invalid)?;
        // An unreadable marker has no words of the table to render: it
        // is kept as the site's own bytes, where it stands, when its
        // line is its wrapper alone and reads alone as it
        // (tehas-app/tehas-plugin-github#344).
        if unreadable(&m) {
            let words = &body[start..end];
            let (rest, alone) = crate::reads_rest::read_markers(words);
            let one = matches!(alone.as_slice(), [only] if same_marker(only, &m));
            if !rest.is_empty() || !one || wrappers(words) != 1 {
                return Err(invalid());
            }
            parts.push(Part::Site(words.to_string()));
            parts.extend(eol.map(|e| Part::Word(e.word())));
            slots.push((m, Part::Site(words.to_string()), (start, end), true));
            units.push((start, end + eol.map_or(0, |e| e.word().len()), eol));
            i += 1;
            continue;
        }
        // A block runs from its open line to its close line, the first
        // after it, its note between (src/reads_rest.rs:769-788).
        let (last, inner) = match &m {
            wit_site::Marker::LastAttempt(_) => {
                let close = words_of_marker(&m)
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
        units.push((start, next, after));
        i = last + 1;
    }
    let rope = Composed(parts);
    if marks.next().is_some() || rope.bytes() != body {
        return Err(invalid());
    }
    Ok(Parsed {
        stored,
        slots,
        units,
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
/// None when the body would not change. One departure, counted: where
/// the item's markers stand amid the text, which `markers::edit`
/// refuses, each stays where it stood and the new text goes around them
/// in slices cut at its line ends ([`amid`];
/// tehas-app/tehas-plugin-github#353); a marker dropped there goes with
/// its own lines alone, and the result is held to read back as asked
/// like any other.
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
        units,
        rope,
    } = parse(body, item)?;
    let mut cuts: Vec<(usize, usize, Vec<Part>)> = Vec::new();
    // Where the text the read gave does not stand whole in the body, the
    // markers amid it stay and the new text goes around them
    // ([`amid`]): the bytes it takes, and how it lays them out.
    let mut around: Option<(usize, usize, Vec<Amid>)> = None;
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
            let whole = once(body, &stored)
                .map(|s| (s, s + stored.len()))
                .filter(|(s, e)| !slots.iter().any(|(_, _, (a, b), _)| s < b && a < e));
            match whole {
                Some((s, e)) => cuts.push((s, e, vec![Part::Call(t.to_string())])),
                None => {
                    let lines: Vec<(usize, usize)> =
                        units.iter().map(|(s, n, _)| (*s, *n)).collect();
                    around = Some(amid(body, &stored, &lines, t).ok_or_else(unsupported)?);
                }
            }
        }
        None => {}
    }
    // The slots that stand amid the text the new text goes around: they
    // are laid out with it, not cut on their own.
    let inner: Vec<bool> = (0..slots.len())
        .map(|k| {
            around.as_ref().is_some_and(|(_, _, laid)| {
                laid.iter().any(|a| matches!(a, Amid::Unit(u) if *u == k))
            })
        })
        .collect();
    for (kind, key) in &edit.drop {
        for (k, (m, _, span, live)) in slots.iter_mut().enumerate() {
            if *live && same_kind(m, kind) && key_of(m) == *key {
                if !inner[k] {
                    cuts.push(take_out(body, *span));
                }
                *live = false;
            }
        }
    }
    for set in &edit.set {
        let words = Part::Call(rendered(set)?.0);
        if of_another(set, item) {
            return Err(unsupported());
        }
        let old = slots.iter_mut().enumerate().find(|(_, (m, _, _, live))| {
            *live && kind_of(m) == kind_of(set) && key_of(m) == key_of(set)
        });
        match old {
            Some((_, (m, _, _, _))) if words_of_marker(m) == words_of_marker(set) => {}
            Some((k, (m, w, (s, e), _))) if !matches!(set, wit_site::Marker::LastAttempt(_)) => {
                if !inner[k] {
                    cuts.push((*s, *e, vec![words.clone()]));
                }
                *m = set.clone();
                *w = words;
            }
            old => {
                if let Some((k, (_, _, span, live))) = old {
                    if !inner[k] {
                        cuts.push(take_out(body, *span));
                    }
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
    if let Some((s, e, laid)) = around {
        let unit = |k: usize| match (slots.get(k), units.get(k)) {
            (Some((_, words, _, true)), Some((_, _, eol))) => {
                let mut parts = vec![words.clone()];
                parts.extend(eol.map(|e| Part::Word(e.word())));
                parts
            }
            _ => Vec::new(),
        };
        cuts.push((s, e, lay(text.unwrap_or_default(), &laid, unit)?));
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
    // A line end at the text's end or a blank line at its start is no
    // marker and changes no marker: the text goes as the call gave it,
    // and reads back as the read trims it ([`words_of`]), as the edit of
    // a body with another item's marker takes it ([`edit_text`];
    // tehas-app/tehas-plugin-github#328).
    let wanted = match text {
        Some(t) => t.to_string(),
        None => stored,
    };
    let same = after.len() == want.len() && after.iter().zip(&want).all(|(b, m)| same_marker(b, m));
    if !same || words_of(&after_text) != words_of(&wanted) {
        return Err(unsupported());
    }
    let blocks = want
        .iter()
        .filter(|m| matches!(m, wit_site::Marker::LastAttempt(_)))
        .count();
    if live_wrappers(&bytes) != want.len() + blocks {
        return Err(invalid());
    }
    Ok(Some(out))
}

/// One step of a new text laid out around the markers that stood amid
/// the old one: a slice of the new text, its bytes `a..b`, a marker's
/// lines, by its index, or a line end of the code's own where a marker
/// follows a last line that has none.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Amid {
    Text(usize, usize),
    Unit(usize),
    End,
}

/// The new text `t` laid out around the markers that stand amid the
/// text `stored` the read of `body` gave (tehas-app/tehas-plugin-github#353):
/// the bytes `s..e` of the body it takes, and its steps.
///
/// `units` are the lines each marker of the item stands on, in order,
/// from where its first line starts to where the line after its last
/// starts; the read drops them and keeps every other byte, so the body
/// without them, trimmed as the read trims, is `stored`. Each marker is
/// anchored at the line of `stored` it was dropped before. The lines of
/// `stored` and of `t` are compared by their words, the line end aside:
/// a marker anchored in the unchanged leading lines stays at its line, one
/// in the unchanged trailing lines moves with them, and the markers
/// anchored inside the changed lines go, in their order, to the start of
/// the change. The markers before the text and after it are not taken.
/// So `t` goes in slices cut only at its line ends, each marker exactly
/// once, in the order it stood. None where the units do not give
/// `stored` back, or an anchor stands on no line start of it: the caller
/// refuses.
fn amid(
    body: &str,
    stored: &str,
    units: &[(usize, usize)],
    t: &str,
) -> Option<(usize, usize, Vec<Amid>)> {
    // The text of the body: every byte outside the units, each with
    // where it stands in the body, and where each unit stood in it.
    let mut text = String::new();
    let mut at: Vec<usize> = Vec::new();
    let mut anchors = Vec::new();
    let mut from = 0;
    for &(s, e) in units {
        if s < from || e < s || e > body.len() {
            return None;
        }
        text.push_str(body.get(from..s)?);
        at.extend(from..s);
        anchors.push(text.len());
        from = e;
    }
    text.push_str(body.get(from..)?);
    at.extend(from..body.len());
    if kept(&text) != stored {
        return None;
    }
    let (a, b) = kept_range(&text);
    let (s, e) = (*at.get(a)?, at.get(b.checked_sub(1)?)? + 1);
    let old = lines_of(stored);
    let new = lines_of(t);
    let (n, m) = (old.len(), new.len());
    let same = |i: usize, j: usize| stored[old[i].0..old[i].1] == t[new[j].0..new[j].1];
    let mut p = 0;
    while p < n.min(m) && same(p, p) {
        p += 1;
    }
    let mut q = 0;
    while q < n.min(m) - p && same(n - 1 - q, m - 1 - q) {
        q += 1;
    }
    let next = |j: usize| match j {
        0 => 0,
        j => new[j - 1].1 + new[j - 1].2.map_or(0, |e| e.word().len()),
    };
    let mut laid = Vec::new();
    let mut run = 0;
    let mut ended = false;
    for (k, x) in anchors.into_iter().enumerate() {
        if x <= a || x >= b {
            continue;
        }
        let g = old.iter().position(|l| a + l.0 == x)?;
        let to = match g {
            g if g <= p => g,
            g if g >= n - q => g + m - n,
            _ => p,
        };
        let cut = next(to);
        if cut > run {
            laid.push(Amid::Text(run, cut));
            run = cut;
        }
        if cut > 0 && cut == t.len() && !t.ends_with(['\n', '\r']) && !ended {
            laid.push(Amid::End);
            ended = true;
        }
        laid.push(Amid::Unit(k));
    }
    if run < t.len() {
        laid.push(Amid::Text(run, t.len()));
    }
    Some((s, e, laid))
}

/// The parts of the steps `laid` of the new text `t` ([`amid`]): the
/// text whole where it goes in one slice, else each slice a cut of it;
/// each marker's parts as `unit` gives them, none for one dropped; a
/// line end of the code's own. A word of the call between two cuts, a
/// marker set in place amid the text, is `Refused(Unsupported)`: the
/// writer takes only kept bytes and the code's words between the cuts.
fn lay(t: &str, laid: &[Amid], unit: impl Fn(usize) -> Vec<Part>) -> Did<Vec<Part>> {
    let slices = laid.iter().filter(|a| matches!(a, Amid::Text(..))).count();
    let mut parts = Vec::new();
    for step in laid {
        match step {
            Amid::Text(a, b) if slices == 1 && (*a, *b) == (0, t.len()) => {
                parts.push(Part::Call(t.to_string()))
            }
            Amid::Text(a, b) => parts.push(Part::Cut(t[*a..*b].to_string())),
            Amid::Unit(k) => parts.extend(unit(*k)),
            Amid::End => parts.push(Part::Word("\n")),
        }
    }
    let cuts: Vec<usize> = (0..parts.len())
        .filter(|i| matches!(parts[*i], Part::Cut(_)))
        .collect();
    if let (Some(&first), Some(&last)) = (cuts.first(), cuts.last()) {
        if parts[first..last]
            .iter()
            .any(|p| matches!(p, Part::Call(_)))
        {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
    }
    Ok(parts)
}

/// The lines a marker the read drops stands on: where its first line
/// starts, where its words end on its last, where the line after starts,
/// and its last line's line end.
type OwnUnit = (usize, usize, usize, Option<Eol>);

/// The lines each marker of the item `item` stands on in `body`, as the
/// read takes it out of the text ([`crate::reads_rest::spans_of`]): where
/// its first line starts, where its words end on its last, where the line
/// after starts, and its last line's line end. None where a marker shares
/// a line with text, which the read keeps, not drops.
fn own_units(body: &str, item: u64) -> Option<Vec<OwnUnit>> {
    let lines = lines_of(body);
    let next = |(_, end, eol): (usize, usize, Option<Eol>)| end + eol.map_or(0, |e| e.word().len());
    let mut units: Vec<OwnUnit> = Vec::new();
    for (s, e) in crate::reads_rest::spans_of(body, Some(item)) {
        let first = *lines.iter().find(|l| l.0 <= s && s < next(**l))?;
        let last = *lines
            .iter()
            .find(|l| l.0 < e.max(s + 1) && e.max(s + 1) <= next(**l))?;
        let before = body.get(first.0..s)?;
        let after = body.get(e.min(last.1)..last.1)?;
        if !before.trim().is_empty() || !after.trim().is_empty() {
            return None;
        }
        match units.last_mut() {
            Some(u) if u.0 == first.0 => {
                (u.1, u.2, u.3) = (last.1, next(last), last.2);
            }
            Some(u) if u.2 > first.0 => return None,
            _ => units.push((first.0, last.1, next(last), last.2)),
        }
    }
    Some(units)
}

/// Whether a marker is one the reader found and could not read: its
/// wrapper names a kind of the table, its words do not read as one.
/// The port's read gives it, so an edit that names it not keeps it
/// (tehas-app/tehas-plugin-github#344); no call writes one ([`words`]).
fn unreadable(m: &wit_site::Marker) -> bool {
    matches!(m, wit_site::Marker::Unreadable(_))
}

/// Whether the marker `b` read back is the marker `m` the edit meant to
/// leave: a marker the table writes by the same words, or an unreadable
/// marker of the same kind, whose bytes the edit kept as the site's.
fn same_marker(b: &wit_site::Marker, m: &wit_site::Marker) -> bool {
    match (b, m) {
        (wit_site::Marker::Unreadable(x), wit_site::Marker::Unreadable(y)) => {
            answers_kind(&x.kind, &y.kind)
        }
        _ => render(b).is_some() && render(m).is_some() && words_of_marker(b) == words_of_marker(m),
    }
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

/// A text's words line by line, each run of spaces and tabs one space
/// and each run of blank lines one blank line: what an edit's text is
/// held to read back as (markers.rs:459-479). Where a marker shared a
/// line, the space beside it went with it; where a marker stood alone
/// between blank lines, [`take_out`] took one of them with it
/// (tehas-app/tehas-factory#5597, tehas-app/tehas-plugin-github#332).
fn words_of(s: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for l in kept(s).lines() {
        let words = l
            .split([' ', '\t'])
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if words.is_empty() && lines.last().is_some_and(|p| p.is_empty()) {
            continue;
        }
        lines.push(words);
    }
    lines.join("\n")
}

/// The words of a marker the table writes, `Refused(Invalid)` for one
/// it cannot write or would not read back and `Refused(Unsupported)`
/// for a project's own marker of a name 1.0 wrote no form of
/// (markers.rs:237-247).
fn rendered(m: &wit_site::Marker) -> Did<Rendered> {
    match words(m) {
        Ok(_) => render(m).ok_or_else(invalid),
        Err(Refusal::Unsupported) => Err(Outcome::Refused(Refusal::Unsupported)),
        Err(_) => Err(invalid()),
    }
}

/// Whether a marker's kind goes on the first line (markers.rs:140-142;
/// v2.1.3 marker_write.rs:58-64, `place`: industry's hold leads too,
/// 1.0's hold reader takes it from the first line alone).
fn leads(m: &wit_site::Marker) -> bool {
    match m {
        wit_site::Marker::Millwright(_) | wit_site::Marker::Finish(_) => true,
        wit_site::Marker::Project(p) => p.name == crate::reads_rest::HOLD,
        _ => false,
    }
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

// ------------------------------------------------------- marker asking

/// Whether a marker is of the kind `kind`, as the ports' `Marker::kind`
/// says it (crates/tehas-ports/src/marker.rs:405-424): a project marker
/// answers its own name, and an unreadable or bare form the kind it
/// names. The read side of [`same_kind`]'s table: a realm asking what
/// kind a marker it was handed is asks this, never a copy of the table.
fn kind_matches(m: &wit_site::Marker, kind: &wit_out::MarkerKind) -> bool {
    match m {
        wit_site::Marker::Project(p) => {
            matches!(kind, wit_out::MarkerKind::Project(name) if *name == p.name)
        }
        wit_site::Marker::Unreadable(u) => answers_kind(&u.kind, kind),
        wit_site::Marker::Bare(b) => answers_kind(&b.kind, kind),
        wit_site::Marker::Unknown => matches!(kind, wit_out::MarkerKind::Unknown),
        _ => same_kind(m, kind),
    }
}

/// Whether the kind `asked` is the kind `named`: two of the world's
/// kinds held to the table's words, and a project's to its name (the
/// world's kinds carry no equality of their own).
fn answers_kind(named: &wit_out::MarkerKind, asked: &wit_out::MarkerKind) -> bool {
    use wit_out::MarkerKind as K;
    match (named, asked) {
        (K::Question, K::Question)
        | (K::Blocked, K::Blocked)
        | (K::HoldCleared, K::HoldCleared)
        | (K::Park, K::Park)
        | (K::Finish, K::Finish)
        | (K::LastAttempt, K::LastAttempt)
        | (K::Millwright, K::Millwright)
        | (K::TicketOf, K::TicketOf)
        | (K::Link, K::Link)
        | (K::Declined, K::Declined)
        | (K::Unknown, K::Unknown) => true,
        (K::Project(a), K::Project(b)) => a == b,
        _ => false,
    }
}

/// Whether a marker is found by the key `key`, as the ports'
/// `Marker::key` gives it (crates/tehas-ports/src/marker.rs:426-440): a
/// project marker's own key is among them; what names no key, an
/// unreadable or bare form included, is found by none.
fn key_matches(m: &wit_site::Marker, key: &wit_out::MarkerKey) -> bool {
    match m {
        wit_site::Marker::Project(p) => p.key.as_ref() == Some(key),
        _ => key_of(m).as_ref() == Some(key),
    }
}

/// Whether the marker `m` is the one the caller asks: of kind `kind`
/// and found by key `key`, each asked as the ports ask them
/// ([`kind_matches`], [`key_matches`]). The one read-side marker check
/// of the crate: a realm that finds tickets by a marker asks this and
/// copies no kind table and no key form.
pub(crate) fn marks(
    m: &wit_site::Marker,
    kind: &wit_out::MarkerKind,
    key: &wit_out::MarkerKey,
) -> bool {
    kind_matches(m, kind) && key_matches(m, key)
}

/// Whether any marker of `markers` is the one asked ([`marks]).
pub(crate) fn holds(
    markers: &[wit_site::Marker],
    kind: &wit_out::MarkerKind,
    key: &wit_out::MarkerKey,
) -> bool {
    markers.iter().any(|m| marks(m, kind, key))
}

/// Whether a marker of `kind` and `key` cannot stand in a text of the item
/// `item`: the key names a blueprint by its number ([`key_of`]) and it is
/// another one, whose marker no reading of `item`'s texts takes
/// ([`crate::reads_rest::read_markers_of`]).
pub(crate) fn names_other(kind: &wit_out::MarkerKind, key: &wit_out::MarkerKey, item: u64) -> bool {
    use wit_out::MarkerKind as K;
    matches!(kind, K::Question | K::Park)
        && key
            .strip_prefix("blueprint=")
            .and_then(|rest| rest.split('.').next())
            .and_then(|no| no.parse::<u64>().ok())
            .is_some_and(|no| no != item)
}

/// Whether `word` can name a marker key (the ports' `marker_key_ok`,
/// crates/tehas-ports/src/marker.rs:74-79): one to one hundred
/// twenty-eight of letters, digits, `-`, `=` and `.`. The realm checks
/// a caller's asked key by this before any call, and copies no form.
pub(crate) fn key_ok(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= 128
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'=' | b'.'))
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

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

#[cfg(test)]
mod laws {
    use super::*;

    /// A project marker is matched by its own key: the name of the kind
    /// and the key it carries, both asked of the ports' rule, find it;
    /// another name, another key, or no key of its own does not.
    #[test]
    fn a_project_marker_is_matched_by_its_own_key() {
        let named = |name: &str, key: Option<&str>| {
            wit_site::Marker::Project(wit_out::MarkerProject {
                name: name.to_string(),
                key: key.map(str::to_string),
                fields: Vec::new(),
            })
        };
        let kind = |name: &str| wit_out::MarkerKind::Project(name.to_string());
        let key = |word: &str| word.to_string();
        assert!(
            holds(
                &[named("riphub", Some("gate-7"))],
                &kind("riphub"),
                &key("gate-7")
            ),
            "the name and the key the marker carries find it"
        );
        assert!(
            !holds(
                &[named("riphub", Some("gate-7"))],
                &kind("riphub"),
                &key("gate-8")
            ),
            "another key does not find it"
        );
        assert!(
            !holds(
                &[named("riphub", Some("gate-7"))],
                &kind("factory"),
                &key("gate-7")
            ),
            "another name does not find it"
        );
        assert!(
            !holds(&[named("riphub", None)], &kind("riphub"), &key("gate-7")),
            "a marker that carries no key is found by none"
        );
    }

    /// An unreadable form answers the kind it names: its payload does
    /// not read, so no key finds it, yet its kind is the kind its
    /// wrapper names, and the realm asking by that kind is told so.
    #[test]
    fn an_unreadable_form_answers_the_kind_it_names() {
        let unreadable = |kind: wit_out::MarkerKind| {
            wit_site::Marker::Unreadable(wit_out::MarkerUnreadable { kind })
        };
        let park = wit_out::MarkerKind::Park;
        assert!(
            kind_matches(&unreadable(park.clone()), &park),
            "an unreadable park answers park"
        );
        assert!(
            !kind_matches(&unreadable(park.clone()), &wit_out::MarkerKind::Question),
            "and no other kind"
        );
        assert!(
            !holds(
                &[unreadable(wit_out::MarkerKind::Project(
                    "riphub".to_string()
                ))],
                &wit_out::MarkerKind::Project("riphub".to_string()),
                &"gate-7".to_string()
            ),
            "what does not read carries no key: none finds it"
        );
        let bare = wit_site::Marker::Bare(wit_out::MarkerBare {
            kind: park.clone(),
            read: None,
        });
        assert!(
            kind_matches(&bare, &park),
            "a bare form answers the kind it names likewise"
        );
        assert!(
            kind_matches(&wit_site::Marker::Unknown, &wit_out::MarkerKind::Unknown),
            "and the kind this copy does not know answers its own word"
        );
    }
}
