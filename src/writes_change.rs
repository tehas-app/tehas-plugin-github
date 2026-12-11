//! The code host realm's change writes (tehas-app/tehas-plugin-github#56):
//! a change opened, and a comment on it. Each method is one function
//! here, called by the export with a [`Writer`] that holds the call's
//! words; every write leaves through it.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/port/code_host_writes/open.rs, the whole file, and
//! console/github/src/port/code_host_writes.rs, `comment_change` and
//! `pull_before`):
//!
//! - An open reads the repository (`repos.get`), for the owner its head
//!   is named under and the name every pull request is held to; then the
//!   open pull requests of the head, once (`pulls.by_head`, the in-tree
//!   query `state=open&head=<owner>:<head>&per_page=100`). One there is
//!   `Refused(Exists)` with nothing sent. Then one `POST` of the title,
//!   head, base, body and draft (`pulls.create`), never sent again.
//! - The body is the call's body, then one line `Fixes #<n>.` per
//!   blueprint the change closes, each once, after a blank line; a line
//!   GitHub reads that is exactly that line, with or without its dot, is
//!   not doubled ([`with_closes`]).
//! - A 422 is told apart by one read of the head: an open pull request
//!   of the head there now is `Refused(Exists)`, any other answer
//!   `Refused(Invalid)`. A `POST` that may have landed is settled by one
//!   read of the head: one open pull request of the head, `ours` by the
//!   in-tree rule, is the one opened; anything else stays `sent: Maybe`.
//!   The component knows no user id of the factory's bot, so none is
//!   ours yet, as the in-tree adapter answers with no bot id.
//! - Every pull request an answer holds is held: its head the call's, in
//!   this repository, its number and its link apart and agreeing. One
//!   that is not is `Unread(Inconsistent)`, never ignored.
//! - A comment with markers is `Refused(Unsupported)`, and a body that
//!   holds marker syntax `Refused(Invalid)`, before any request. The pull
//!   request is read (`pulls.get`), then one `POST` of the body
//!   (`issues.comment`); the answer is the REST id and the pull
//!   request's link with `#issuecomment-<id>`. A comment that may have
//!   landed is settled by one read of the change's comments at the place
//!   the read before counted (`tickets.notes`), as the tickets realm
//!   settles a note; anything else stays `sent: Maybe`.

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::routes::{self, Call};
use crate::transport::Transport;
use crate::writes_rest::{self, Did, Field, Piece, Settled, Settler, Write, Writer};

/// The read of the repository, before an open.
const REPOSITORY: &str = "repos.get";
/// The read of a head's open pull requests: before an open, after its
/// 422, and its settle.
const PULLS_OF_HEAD: &str = "pulls.by_head";
/// The read of one pull request, before a comment.
const PULL: &str = "pulls.get";
/// The write of a pull request.
const OPEN: &str = "pulls.create";
/// The write of a comment on a pull request's conversation.
const COMMENT: &str = "issues.comment";
/// The read of a pull request's comments, the settle of a comment.
const NOTES: &str = "tickets.notes";
/// The pull requests, and the comments, one read asks at once.
const PAGE: u64 = 100;
/// Where every page of this site is.
const SITE: &str = "https://github.com/";

// ------------------------------------------------------------- the writes

/// `code_host_writes.open-change`: the change `new` opened.
pub fn open_change<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewChange,
) -> Did<wit_site::PostedChangeNo> {
    // The component is given no user id of the factory's bot.
    open_with(w, new, None)
}

/// `code_host_writes.comment-change`: a comment of `body` with `markers`
/// on the change `no` (code_host_writes.rs:102-123). Markers are
/// `Refused(Unsupported)` and marker syntax in the body
/// `Refused(Invalid)`, before any request; then the pull request read,
/// then one `POST`.
pub fn comment_change<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    body: &str,
    markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    if !markers.is_empty() {
        return writes_rest::unsupported();
    }
    if foreign_text(body) {
        return Err(invalid());
    }
    let number = number_of(no)?;
    let pull = pull_before(w, &number)?;
    let write = Write {
        operation: COMMENT,
        arguments: arguments(&number),
        body: Some(vec![("body", Field::Given(body.to_string()))]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        comment_of(&v, &pull.link)
    };
    let settle = |s: &mut Settler<'_, T>| settle_comment(s, &number, &pull, body);
    w.send_settled(&write, read, settle)
}

// ------------------------------------------------------------- the open

/// What the `POST` of an open answered: the pull request, or GitHub's
/// 422, which one read of the head tells apart.
enum Opened {
    Posted(wit_site::PostedChangeNo),
    Unprocessable,
}

/// The factory's bot as the site's `Ours` rule reads an author: its
/// GitHub user id; its type must be `Bot` (the factory's
/// console/github/src/tickets.rs:340-347).
#[derive(Clone, Copy, Debug)]
struct Bot {
    id: u64,
}

/// [`open_change`], with the bot the settle takes as ours, if any
/// (open.rs:56-102).
fn open_with<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewChange,
    bot: Option<Bot>,
) -> Did<wit_site::PostedChangeNo> {
    let wit_out::Body::Text(body) = &new.body else {
        return Err(invalid());
    };
    if foreign_text(&new.title) || foreign_text(body) {
        return Err(invalid());
    }
    if routes::check_value("ref", &new.head).is_err()
        || routes::check_value("ref", &new.base).is_err()
    {
        return Err(invalid());
    }
    let closes = new
        .closes
        .iter()
        .map(|b| canonical(b).ok_or_else(invalid))
        .collect::<Did<Vec<&str>>>()?;
    let text = with_closes(body, &closes);
    let here = repository(w)?;
    let head = new.head.as_str();
    let before = pulls_of(w, &here, head).map_err(unsent)?;
    if !before.is_empty() {
        return Err(Outcome::Refused(Refusal::Exists));
    }
    let write = Write {
        operation: OPEN,
        arguments: Vec::new(),
        body: Some(vec![
            ("title", Field::Given(new.title.clone())),
            ("head", Field::Given(new.head.clone())),
            ("base", Field::Given(new.base.clone())),
            ("body", Field::Text(text)),
            ("draft", Field::Flag(new.draft)),
        ]),
        trigger: None,
        taken: Some(422),
    };
    let read = |status: u16, _: &[(String, String)], b: &[u8]| {
        if status == 422 {
            return Ok(Opened::Unprocessable);
        }
        read_opened(b, &here, head, new.draft).map(Opened::Posted)
    };
    let settle =
        |s: &mut Settler<'_, T>| match s.read(PULLS_OF_HEAD, &head_call(&here, head), |_, _, b| {
            pulls_in(b, &here, head)
        }) {
            Ok(there) if there.len() == 1 && ours(&there[0].1, new, bot) => {
                Settled::Done(Opened::Posted(there[0].0.clone()))
            }
            _ => Settled::Unknown,
        };
    match w.send_settled(&write, read, settle)? {
        Opened::Posted(posted) => Ok(posted),
        Opened::Unprocessable => match pulls_of(w, &here, head) {
            Ok(there) if !there.is_empty() => Err(Outcome::Refused(Refusal::Exists)),
            _ => Err(invalid()),
        },
    }
}

/// The repository the host fills in: its owner, which names the head in
/// the head's read, and its whole name, which every pull request is held
/// to.
struct Here {
    owner: String,
    name: String,
}

/// The one read of the repository before an open. The in-tree adapter
/// knows its configured name and confirms it by one read of the
/// repository before a write (console/github/src/forge.rs:384-444); the
/// component is never told the instance's name, so this read gives it.
/// A failure is its outcome with nothing sent.
fn repository<T: Transport>(w: &mut Writer<'_, T>) -> Did<Here> {
    w.read(REPOSITORY, &plain_call(Vec::new()), |_, _, b| here_of(b))
        .map_err(unsent)
}

/// The repository of GitHub's answer `body`: a field it always has that
/// does not read is `Unread(Malformed)`; a name that is not its owner's
/// and its name, an owner that is no login, or a page that is not that
/// name's, is `Unread(Inconsistent)`.
fn here_of(body: &[u8]) -> Did<Here> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).ok_or_else(malformed);
    let full = text("full_name")?;
    let name = text("name")?;
    let link = text("html_url")?;
    let owner = v
        .get("owner")
        .and_then(|o| o.get("login"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if routes::check_value("login", owner).is_err()
        || full != format!("{owner}/{name}")
        || link != format!("{SITE}{full}")
        || !crate::reads_rest::web_link(link)
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(Here {
        owner: owner.to_string(),
        name: full.to_string(),
    })
}

/// The read of the open pull requests of `head` in this repository
/// (open.rs:118-134).
fn head_call(here: &Here, head: &str) -> Call {
    Call {
        arguments: Vec::new(),
        query: vec![
            ("state".to_string(), "open".to_string()),
            ("head".to_string(), format!("{}:{head}", here.owner)),
            ("per_page".to_string(), PAGE.to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The open pull requests of `head` in this repository, each held
/// (open.rs:115-134). A failure of the read is its outcome.
fn pulls_of<T: Transport>(
    w: &mut Writer<'_, T>,
    here: &Here,
    head: &str,
) -> Did<Vec<(wit_site::PostedChangeNo, Shape)>> {
    w.read(PULLS_OF_HEAD, &head_call(here, head), |_, _, b| {
        pulls_in(b, here, head)
    })
}

/// The pull requests of a head's read: an answer that is no list is
/// `Unread(Malformed)`; each pull request in it is held as
/// [`read_pull`] holds it, so one of another head, another repository or
/// another state is `Unread(Inconsistent)`, never left out.
fn pulls_in(body: &[u8], here: &Here, head: &str) -> Did<Vec<(wit_site::PostedChangeNo, Shape)>> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let list = v.as_array().ok_or_else(malformed)?;
    list.iter().map(|p| read_pull(p, here, head)).collect()
}

/// What a settle compares with what was sent (open.rs:212-226).
struct Shape {
    base: String,
    title: String,
    draft: Option<bool>,
    author_id: Option<u64>,
    author_kind: Option<String>,
}

/// The pull request `shape` is the one `new` asked for, its base, title
/// and draft, opened by the factory's bot: GitHub's user id of its
/// author is the bot's, and its type `Bot`. With no bot, none is
/// (open.rs:104-113, 221-226).
fn ours(shape: &Shape, new: &wit_site::NewChange, bot: Option<Bot>) -> bool {
    shape.base == new.base
        && shape.title == new.title
        && shape.draft == Some(new.draft)
        && bot.is_some_and(|b| {
            shape.author_id == Some(b.id) && shape.author_kind.as_deref() == Some("Bot")
        })
}

/// The pull request a `POST` answered: this repository's, of `head`, a
/// draft when one was asked (open.rs:228-238).
fn read_opened(body: &[u8], here: &Here, head: &str, draft: bool) -> Did<wit_site::PostedChangeNo> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if !v.is_object() {
        return Err(malformed());
    }
    let (posted, shape) = read_pull(&v, here, head)?;
    let is_draft = shape.draft.ok_or_else(malformed)?;
    if draft && !is_draft {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(posted)
}

/// One pull request of a REST answer, its number and link
/// (open.rs:175-210, 240-264): a field every pull request has that does
/// not read is `Unread(Malformed)`. Its link must be this repository's
/// pull request of its number, its head `head` in this repository, and
/// its state, where it gives one, open: `Unread(Inconsistent)` otherwise.
/// The name is compared without case, as GitHub's are.
fn read_pull(v: &Value, here: &Here, head: &str) -> Did<(wit_site::PostedChangeNo, Shape)> {
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let text = |at: &[&str]| {
        at.iter()
            .try_fold(v, |v, k| v.get(*k))
            .and_then(Value::as_str)
            .ok_or_else(malformed)
    };
    let link = text(&["html_url"])?;
    let title = text(&["title"])?;
    let head_ref = text(&["head", "ref"])?;
    let base = text(&["base", "ref"])?;
    let head_repo = match v.get("head").and_then(|h| h.get("repo")) {
        None | Some(Value::Null) => None,
        Some(r) => Some(
            r.get("full_name")
                .and_then(Value::as_str)
                .ok_or_else(malformed)?,
        ),
    };
    let draft = match v.get("draft") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err(malformed()),
    };
    let open = match v.get("state") {
        None => true,
        Some(Value::String(s)) => s == "open",
        Some(_) => return Err(malformed()),
    };
    let (author_id, author_kind) = match v.get("user") {
        None | Some(Value::Null) => (None, None),
        Some(u) => (
            u.get("id").and_then(Value::as_u64),
            u.get("type").and_then(Value::as_str).map(str::to_string),
        ),
    };
    let here_link = format!("{SITE}{}/pull/{number}", here.name);
    let held = link.eq_ignore_ascii_case(&here_link)
        && link.starts_with(SITE)
        && head_ref == head
        && head_repo.is_some_and(|r| r.eq_ignore_ascii_case(&here.name))
        && open;
    if !held {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    if !crate::reads_rest::web_link(link) {
        return Err(malformed());
    }
    let shape = Shape {
        base: base.to_string(),
        title: title.to_string(),
        draft,
        author_id,
        author_kind,
    };
    let posted = wit_site::PostedChangeNo {
        id: number.to_string(),
        link: link.to_string(),
    };
    Ok((posted, shape))
}

// ---------------------------------------------------- what a change closes

/// `body`, then one closing line per blueprint `closes` names, each once,
/// after a blank line, as the factory's `with_closes` writes it
/// (open.rs:139-163): the call's body whole, the code's own words, and
/// each blueprint's number as the call gave it. A line GitHub reads
/// ([`live_text`]), trimmed, that is exactly `Fixes #<n>.` or
/// `Fixes #<n>` is not doubled; every other form gets the line.
fn with_closes(body: &str, closes: &[&str]) -> Vec<Piece> {
    let live = live_text(body);
    let mut text = Vec::new();
    if !body.is_empty() {
        text.push(Piece::Given(body.to_string()));
    }
    let mut said: Vec<&str> = Vec::new();
    for b in closes {
        if said.contains(b) || closing_line(&live, b) {
            continue;
        }
        if said.is_empty() && !body.is_empty() {
            if !body.ends_with('\n') {
                text.push(Piece::Word("\n"));
            }
            text.push(Piece::Word("\n"));
        }
        text.push(Piece::Word("Fixes #"));
        text.push(Piece::Given((*b).to_string()));
        text.push(Piece::Word(".\n"));
        said.push(b);
    }
    text
}

/// Whether a line of `live` (a body as [`live_text`] leaves it), trimmed,
/// is exactly `Fixes #<n>.` or `Fixes #<n>` (open.rs:165-173).
fn closing_line(live: &str, n: &str) -> bool {
    let line = format!("Fixes #{n}");
    live.lines().any(|l| {
        let l = l.trim();
        l == line || l.strip_suffix('.') == Some(line.as_str())
    })
}

/// A blueprint's number as the `Fixes #<n>` line writes it: a decimal of
/// the mapping's `number` type, no leading zero, never 0 (a
/// `BlueprintNo` of the factory, written by its `get`). Anything else is
/// no number the line can carry.
fn canonical(b: &str) -> Option<&str> {
    (routes::check_value("number", b).is_ok() && !b.starts_with('0')).then_some(b)
}

/// `body` with every line GitHub may not read as said blanked to spaces,
/// line ends kept: the factory's `markers::live_text`
/// (console/github/src/markers.rs:533-569), ported as a rule that blanks
/// at least what it blanks. Blanking more only adds a closing line, which
/// is harmless (open.rs:139-144); blanking less could drop one.
///
/// The factory's reading blanks quotes, fenced and indented code, code
/// spans, HTML blocks and comments, by its block parser and its older
/// line rules (markers.rs:571-620; the reference of
/// console/github/tests/live_text_union.rs:12-83). Each of those needs,
/// in the line's own paragraph or before it, one of the characters this
/// rule takes as a sign, so a line is left only where none can reach it.
/// A line is blanked when:
///
/// - its indent holds a tab or is four spaces or more (indented code,
///   or a list item's code);
/// - its paragraph, the run of lines that are not blank about it, holds
///   any of `` ` ``, `~`, `<`, `>`, `|`, `[`, `\`, a tab or a carriage
///   return (a code span, a fence, HTML, a quote, a table, a link or an
///   escape may hold it);
/// - a paragraph before it holds any of `` ` ``, `~`, `<` or `>` (a
///   fence, an HTML block or a nested quote may run on past a blank
///   line).
fn live_text(body: &str) -> String {
    let lines = lf_lines(body);
    let blank = |l: &(usize, usize, usize)| body[l.0..l.1].trim().is_empty();
    let mut gone: Vec<(usize, usize)> = Vec::new();
    let mut carried = false;
    let mut i = 0;
    while i < lines.len() {
        if blank(&lines[i]) {
            // A blank line says nothing: its white space goes too.
            gone.push((lines[i].0, lines[i].2));
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && !blank(&lines[j]) {
            j += 1;
        }
        let para = &body[lines[i].0..lines[j - 1].2];
        let signed = para.contains(['`', '~', '<', '>', '|', '[', '\\', '\t', '\r']);
        for l in &lines[i..j] {
            let raw = &body[l.0..l.1];
            let lead = &raw[..raw.len() - raw.trim_start().len()];
            if carried || signed || lead.contains('\t') || lead.len() >= 4 {
                gone.push((l.0, l.2));
            }
        }
        carried = carried || para.contains(['`', '~', '<', '>']);
        i = j;
    }
    body.char_indices()
        .map(|(at, c)| {
            if c != '\n' && gone.iter().any(|(s, e)| (*s..*e).contains(&at)) {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// The lines of `body` split at LF alone: where each starts, where its
/// text ends without the LF and a CR before it, and where the next
/// starts (markers.rs:621-640).
fn lf_lines(body: &str) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < body.len() {
        let next = body[start..]
            .find('\n')
            .map_or(body.len(), |i| start + i + 1);
        let text = body[start..next].trim_end_matches('\n');
        let text = text.strip_suffix('\r').unwrap_or(text);
        out.push((start, start + text.len(), next));
        start = next;
    }
    out
}

/// Whether a text a caller gives may not go into a body: it holds our
/// wrapper anywhere, opening or closing, or anything the crate's one
/// reader reports as a marker (the factory's `markers::foreign_text`,
/// console/github/src/markers.rs:249-256, with `has_marker` of
/// console/core/src/text.rs:95-109, which the wrappers hold).
fn foreign_text(text: &str) -> bool {
    wrappers(text) > 0 || !crate::reads_rest::read_markers(text).1.is_empty()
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

// ------------------------------------------------------------ the comment

/// A pull request of this repository as its read before a comment
/// answers it: its link, and how many comments its conversation holds.
struct Pull {
    link: String,
    comments: Option<u64>,
}

/// The pull request `number`, read before a comment
/// (code_host_writes.rs:190-199). A failure of the read is its outcome
/// with nothing sent; an issue's number answers 404, `NotFound`.
fn pull_before<T: Transport>(w: &mut Writer<'_, T>, number: &str) -> Did<Pull> {
    let call = plain_call(arguments(number));
    w.read(PULL, &call, |_, _, b| pull_of(b, number))
        .map_err(unsent)
}

/// The pull request of GitHub's answer `body`, held to be the pull
/// request `number` (code_host_writes.rs:235-267): an answer that does
/// not parse or lacks a field every pull request has is
/// `Unread(Malformed)`; one of another number, or whose link is not its
/// own repository's pull request of that number, is
/// `Unread(Inconsistent)`.
fn pull_of(body: &[u8], number: &str) -> Did<Pull> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    match v.get("state").and_then(Value::as_str) {
        Some("open" | "closed") => {}
        _ => return Err(malformed()),
    }
    let labels = v
        .get("labels")
        .and_then(Value::as_array)
        .ok_or_else(malformed)?;
    if !labels
        .iter()
        .all(|l| l.get("name").and_then(Value::as_str).is_some())
    {
        return Err(malformed());
    }
    let repo = v
        .get("base")
        .and_then(|b| b.get("repo"))
        .and_then(|r| r.get("full_name"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if got.to_string() != number
        || !link.eq_ignore_ascii_case(&format!("{SITE}{repo}/pull/{number}"))
        || !link.starts_with(SITE)
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    if !crate::reads_rest::web_link(link) {
        return Err(malformed());
    }
    Ok(Pull {
        link: link.to_string(),
        comments: v.get("comments").and_then(Value::as_u64),
    })
}

/// The comment of GitHub's answer `v`: its REST id, and its link, which
/// must be the comment's on the pull request whose link is `pull`. The
/// link answered is the pull request's read link with
/// `#issuecomment-<id>` (code_host_writes.rs:269-289).
fn comment_of(v: &Value, pull: &str) -> Did<wit_site::PostedCommentId> {
    let id = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let want = format!("{pull}#issuecomment-{id}");
    if !link.eq_ignore_ascii_case(&want) {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(wit_site::PostedCommentId {
        id: id.to_string(),
        link: want,
    })
}

/// The settle of a comment that may have landed: one read of the pull
/// request's comments at the place the read before counted. The comment
/// there with the bytes sent, held to the pull request, is done;
/// anything else stays `sent: Maybe`, never `sent: No`, as the tickets
/// realm settles a note.
fn settle_comment<T: Transport>(
    s: &mut Settler<'_, T>,
    number: &str,
    pull: &Pull,
    body: &str,
) -> Settled<wit_site::PostedCommentId> {
    let Some(count) = pull.comments else {
        return Settled::Unknown;
    };
    let call = Call {
        arguments: arguments(number),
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
            Some(c) if c.get("body").and_then(Value::as_str) == Some(body) => {
                comment_of(c, &pull.link).map(Some)
            }
            _ => Ok(None),
        }
    });
    match found {
        Ok(Some(posted)) => Settled::Done(posted),
        _ => Settled::Unknown,
    }
}

// ------------------------------------------------------------ the words

/// The number of a change the routes take: a decimal of the mapping's
/// `number` type, no leading zero, never 0. `Refused(Invalid)` with
/// nothing sent.
fn number_of(no: &str) -> Did<String> {
    canonical(no).map(str::to_string).ok_or_else(invalid)
}

fn arguments(number: &str) -> Vec<(String, String)> {
    vec![("number".to_string(), number.to_string())]
}

fn plain_call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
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

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
    use crate::transport::{Answer, Error, Outbound};
    use tehas_ports::Passing;

    // ------------------------------------------------------- live_text

    /// The factory's older `live_text`, whole, which its block parser
    /// blanks at least as much as (console/github/tests/live_text_union.rs
    /// 12-131): lines split at LF; a fence's lines, a line starting `>`
    /// past spaces and a code span paired on one line; every indented
    /// line at the text's start or after a blank line; every HTML comment.
    fn reference(body: &str) -> String {
        let lines = lf_lines(body);
        let mut gone = Vec::new();
        let mut fence: Option<(u8, usize)> = None;
        for &(s, e, n) in &lines {
            let raw = &body[s..e];
            let indent = raw.len() - raw.trim_start_matches(' ').len();
            let text = (indent <= 3).then(|| &raw[indent..]);
            match fence {
                Some((c, len)) => {
                    gone.push((s, n));
                    let closes = text.is_some_and(|t| {
                        let run = t.bytes().take_while(|b| *b == c).count();
                        run >= len && t[run..].bytes().all(|b| b == b' ' || b == b'\t')
                    });
                    if closes {
                        fence = None;
                    }
                }
                None => match text.and_then(opens) {
                    Some(open) => {
                        gone.push((s, n));
                        fence = Some(open);
                    }
                    None if raw.trim_start().starts_with('>') => gone.push((s, n)),
                    None => spans(raw, s, &mut gone),
                },
            }
        }
        let mut code_may_open = true;
        for &(s, e, n) in &lines {
            let raw = &body[s..e];
            if raw.trim().is_empty() {
                code_may_open = true;
                continue;
            }
            if (raw.starts_with("    ") || raw.starts_with('\t')) && code_may_open {
                gone.push((s, n));
            } else {
                code_may_open = false;
            }
        }
        let mut from = 0;
        while let Some(open) = body[from..].find("<!--") {
            let start = from + open;
            let end = body[start + 4..]
                .find("-->")
                .map_or(body.len(), |e| start + 4 + e + 3);
            gone.push((start, end));
            from = end;
        }
        body.char_indices()
            .map(|(i, c)| {
                let blank = gone.iter().any(|(s, e)| (*s..*e).contains(&i));
                if c != '\n' && blank {
                    ' '
                } else {
                    c
                }
            })
            .collect()
    }

    fn opens(text: &str) -> Option<(u8, usize)> {
        let c = *text
            .as_bytes()
            .first()
            .filter(|c| **c == b'`' || **c == b'~')?;
        let n = text.bytes().take_while(|b| *b == c).count();
        (n >= 3 && (c == b'~' || !text[n..].contains('`'))).then_some((c, n))
    }

    fn spans(line: &str, at: usize, out: &mut Vec<(usize, usize)>) {
        let bytes = line.as_bytes();
        let run = |from: usize| bytes[from..].iter().take_while(|b| **b == b'`').count();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'`' {
                i += 1;
                continue;
            }
            let slashes = bytes[..i].iter().rev().take_while(|b| **b == b'\\').count();
            if slashes % 2 == 1 {
                i += 1;
                continue;
            }
            let n = run(i);
            let mut j = i + n;
            let mut close = None;
            while j < bytes.len() {
                if bytes[j] == b'`' {
                    let m = run(j);
                    if m == n {
                        close = Some(j + m);
                        break;
                    }
                    j += m;
                } else {
                    j += 1;
                }
            }
            match close {
                Some(end) => {
                    out.push((at + i, at + end));
                    i = end;
                }
                None => i += n,
            }
        }
    }

    /// The fragments the factory's union law draws bodies from
    /// (live_text_union.rs:144-191).
    const FRAGMENTS: &[&str] = &[
        "Fixes #7.",
        "Fixes #7",
        "> ",
        ">",
        "- ",
        "* ",
        "1. ",
        "\t",
        "    ",
        "  ",
        "```",
        "~~~",
        "<pre>",
        "</pre>",
        "<div>",
        "</div>",
        "<!--",
        "-->",
        "`",
        "``",
        "\\`",
        "| a | b |",
        "|---|---|",
        "a|b",
        "-|-",
        "p",
        "x",
        "[x](",
        "<http://a>",
        "\n",
        "\n",
        "\n",
        "\n\n",
        "\r\n",
        "\r",
        "# ",
        "---",
        "<script>",
        "</script>",
        "[l]: ",
        "\"t\"",
        "\u{feff}",
        "\\",
        "](",
        ")",
    ];

    /// The port blanks at least every character the factory's older
    /// reading blanks, so it never takes a closing line for said where
    /// the factory's reading does not (live_text_union.rs:196-223).
    #[test]
    fn live_text_blanks_all_the_factorys_older_reading_blanked() {
        let mut losses = Vec::new();
        for seed in [0x9e37_79b9_7f4a_7c15_u64, 1, 2, 3] {
            let mut state = seed;
            let mut next = move || {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                usize::try_from(state % 1_000_003).unwrap_or(0)
            };
            for _ in 0..25_000 {
                let k = 2 + next() % 20;
                let body: String = (0..k)
                    .map(|_| FRAGMENTS[next() % FRAGMENTS.len()])
                    .collect();
                let (old, new) = (reference(&body), live_text(&body));
                let lost = body
                    .chars()
                    .zip(old.chars().zip(new.chars()))
                    .any(|(c, (o, n))| o != c && n == c);
                if lost {
                    losses.push(format!("{body:?}"));
                }
            }
        }
        assert!(
            losses.is_empty(),
            "{} bodies lose blanked text:\n{}",
            losses.len(),
            losses[..losses.len().min(20)].join("\n")
        );
    }

    /// A closing line a container may hold is blanked, where the
    /// factory's block parser blanks it (live_text_union.rs:225-239, and
    /// a list item's fence and quote).
    #[test]
    fn a_closing_line_a_container_may_hold_is_blanked() {
        for body in [
            "<div>\n> Fixes #7.",
            "<pre>\n\nFixes #7.\n\n</pre>",
            "- ```\n\n  Fixes #7\n\n  ```",
            "> a\nFixes #7",
            "- a\n\n      Fixes #7",
            "x `a\nFixes #7\nb` y",
        ] {
            let live = live_text(body);
            assert!(!closing_line(&live, "7"), "{body:?}: {live:?}");
        }
        for body in ["Fixes #7", "Work.\n\n  Fixes #7.  \n", "a\nFixes #7\nb"] {
            assert!(closing_line(&live_text(body), "7"), "{body:?}");
        }
    }

    // ----------------------------------------------------- the settle

    /// A fake host: the answers of each operation's path, in turn, the
    /// last again; every request kept.
    /// The answers of one method and path template, in turn.
    type Queue = (&'static str, &'static str, Vec<Result<Answer, Error>>);

    struct Host {
        answers: Vec<Queue>,
        asked: Vec<Outbound>,
    }

    impl Transport for Host {
        fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
            self.asked.push(request.clone());
            let found = self
                .answers
                .iter_mut()
                .find(|(m, p, _)| *m == request.method && *p == request.path);
            match found {
                Some((_, _, list)) if list.len() > 1 => list.remove(0),
                Some((_, _, list)) if !list.is_empty() => list[0].clone(),
                _ => Err(Error::Refused(crate::transport::Rule::Route)),
            }
        }
    }

    /// The recorded answer `name` of `tests/recorded/writes_change`, as
    /// the build took it in; a name it does not hold is no answer.
    fn recorded(name: &str) -> String {
        let text = match name {
            "pulls-of-head-41-by-a-person.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-41-by-a-person.json")
            }
            "pulls-of-head-41.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-41.json")
            }
            "pulls-of-head-41-other-title.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-41-other-title.json")
            }
            "pulls-of-head-none.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-none.json")
            }
            "pulls-of-head-other-head.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-other-head.json")
            }
            "pulls-of-head-two.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-two.json")
            }
            "repos-get-widget.json" => {
                include_str!("../tests/recorded/writes_change/repos-get-widget.json")
            }
            _ => "",
        };
        assert!(!text.is_empty(), "no recording {name}");
        text.to_string()
    }

    fn ok(body: String) -> Result<Answer, Error> {
        Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: body.into_bytes(),
        })
    }

    /// The committed mapping with the routes an open sends, as the
    /// table's builder writes them (rc6-routes-frozen.md).
    fn mapping() -> routes::Mapping {
        let mut m = routes::load(include_str!("routes.json")).expect("the committed mapping");
        let frozen: Vec<routes::Route> = serde_json::from_str(
            r#"[
  {"operation": "repos.get", "kind": "rest", "method": "GET",
   "path": "/repos/{owner}/{repo}", "origin": "api", "pools": ["calls"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"}]},
  {"operation": "pulls.by_head", "kind": "rest", "method": "GET",
   "path": "/repos/{owner}/{repo}/pulls", "origin": "api",
   "keys": [["head", "text(295)"], ["state", "text(32)"], ["per_page", "number"]],
   "pools": ["calls"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"}]},
  {"operation": "pulls.create", "kind": "rest", "method": "POST",
   "path": "/repos/{owner}/{repo}/pulls", "origin": "api", "pools": ["writes"],
   "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"}]}
]"#,
        )
        .expect("the frozen routes");
        for route in frozen {
            if m.route(&route.operation).is_none() {
                m.routes.push(route);
            }
        }
        m
    }

    fn change() -> wit_site::NewChange {
        wit_site::NewChange {
            head: "tehas/finish-7".to_string(),
            base: "main".to_string(),
            title: "Finish issue #7 from a stopped cycle".to_string(),
            body: wit_out::Body::Text("B".to_string()),
            draft: true,
            closes: Vec::new(),
        }
    }

    /// The open over a host that finds the repository and no pull request
    /// of the head, times out on the `POST`, then answers the settle with
    /// `found`, the settle taking `bot` as ours.
    fn settled(found: String, bot: Option<Bot>) -> (Did<wit_site::PostedChangeNo>, Vec<Outbound>) {
        let m = mapping();
        let mut host = Host {
            answers: vec![
                (
                    "GET",
                    "/repos/{owner}/{repo}",
                    vec![ok(recorded("repos-get-widget.json"))],
                ),
                (
                    "GET",
                    "/repos/{owner}/{repo}/pulls",
                    vec![ok(recorded("pulls-of-head-none.json")), ok(found)],
                ),
                (
                    "POST",
                    "/repos/{owner}/{repo}/pulls",
                    vec![Err(Error::Timeout(WorldSent::Maybe))],
                ),
            ],
            asked: Vec::new(),
        };
        let new = change();
        let given = vec![
            "B".to_string(),
            new.head.clone(),
            new.base.clone(),
            new.title.clone(),
        ];
        let got = {
            let mut w = Writer::new(&mut host, Some(&m), None, given);
            open_with(&mut w, &new, bot)
        };
        (got, host.asked)
    }

    const BOT: Bot = Bot { id: 100_001 };

    /// A `POST` that may have landed is done by one read of the head that
    /// finds one open pull request of it with the base, title and draft
    /// sent, opened by the factory's bot by its user id and type
    /// (open.rs:92-99, 104-113; open_change.rs:570-584, 625-672). A
    /// person's, a user's with the bot's id who is no bot, another
    /// title's, two, or none, stays `sent: Maybe`; with no bot, nothing
    /// is ours. Each sends one `POST` and makes one settle read.
    #[test]
    fn the_settle_takes_only_the_one_pull_request_the_bot_opened() {
        let (got, asked) = settled(recorded("pulls-of-head-41.json"), Some(BOT));
        let posted = got.expect("settled as done");
        assert_eq!(posted.id, "41");
        assert_eq!(posted.link, "https://github.com/acme/widget/pull/41");
        assert_eq!(asked.len(), 4);
        assert_eq!(asked.iter().filter(|r| r.method == "POST").count(), 1);
        let maybe = Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::Maybe,
        };
        for (name, found, bot) in [
            ("no bot", recorded("pulls-of-head-41.json"), None),
            (
                "a person's",
                recorded("pulls-of-head-41-by-a-person.json"),
                Some(BOT),
            ),
            (
                "a user with the bot's id",
                recorded("pulls-of-head-41.json").replace("\"type\":\"Bot\"", "\"type\":\"User\""),
                Some(BOT),
            ),
            (
                "another title",
                recorded("pulls-of-head-41-other-title.json"),
                Some(BOT),
            ),
            (
                "another base",
                recorded("pulls-of-head-41.json").replace("\"ref\":\"main\"", "\"ref\":\"next\""),
                Some(BOT),
            ),
            (
                "ready",
                recorded("pulls-of-head-41.json").replace("\"draft\":true", "\"draft\":false"),
                Some(BOT),
            ),
            ("two", recorded("pulls-of-head-two.json"), Some(BOT)),
            ("none", recorded("pulls-of-head-none.json"), Some(BOT)),
            (
                "another head",
                recorded("pulls-of-head-other-head.json"),
                Some(BOT),
            ),
        ] {
            let (got, asked) = settled(found, bot);
            assert_eq!(got.err(), Some(maybe.clone()), "{name}");
            assert_eq!(asked.len(), 4, "{name}");
            assert_eq!(
                asked.iter().filter(|r| r.method == "POST").count(),
                1,
                "{name}"
            );
        }
    }
}
