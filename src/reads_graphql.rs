//! The typed readers of the served graphql reads (10.2): each decodes
//! a 2xx answer that names its persisted operation into the ports'
//! value. A well formed answer of the document (`{"data": ...}`) reads
//! as the value; any other answer reads as the ports' unread word for
//! why it is no value, which the funnel answers as is, never as a value
//! made up here: `Cut` where more pages follow than the one answer
//! holds, `Inconsistent` where its count disagrees with the nodes it
//! gives or it names one thing twice, and `Malformed` only for an
//! answer that does not parse as its document (one that does not
//! decode, whose `data` is null, or that carries `errors`). An answer
//! whose errors stand with no data at all is the site's refusal, decided
//! once by [`site_refused`] before any reader reads. A single
//! keyed read whose answer is the site's word that it holds nothing
//! under the key ([`holds_none`]) is the ports' `NotFound`, decided
//! before its reader reads. The words of the values (the folded logins, the peeled commits,
//! the newest run of each App and name) are the factory's, held in its
//! GitHub port; this module reads them the same way, for GitHub's
//! fields are known here and nowhere else (R1).
//!
//! Each reader decodes exactly the shape its document selects from the
//! corpus (`corpus`): Viewer, Branch, OneTag, Tags, BranchChecks and
//! Repository for the code host; IssueEvents, CommentsHistory,
//! IssueBlockersCounted, IssuePartsCounted, SearchIssues, SearchCount, ClosedSince,
//! IssueTypes, LabelsWithIds, IssueList, IssuesWithClosers, BodiesHistory
//! and BoardMoreFiles for the ticket realm, the blueprint edits and the
//! board's files; and OpenWorkCounted, ItemsWithState and BoardPulls for the
//! board. A list the one answer cannot vouch whole (a page that says
//! more follows, or a count that differs from the nodes it gives) is no
//! whole answer and reads its word: the reader has no second question
//! to ask, and the factory's long way belongs to the caller work
//! (tehas-factory#3325).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Pool, Refusal, Unread};

/// A reader's answer: the value, or the ports' unread word for why the
/// answer is no value (`Cut`, `Inconsistent`, or `Malformed` for an
/// answer that does not parse).
pub type Got<T> = Result<T, Unread>;

/// A reader's answer inside the module: None is an answer that does not
/// parse as its document, and `Some(Err(word))` one that parses and is
/// no value for the word's reason.
type Read<T> = Option<Got<T>>;

/// A keyed read's answer: the key of the item the site answered (its
/// number or its name) beside that item's own value or word. The outer
/// word is an answer that names no item; the inner word is the item's
/// own, read from its nodes, which the read hands on only once it has
/// held the item answered to the item asked.
pub type Held<K, V> = Got<(K, Got<V>)>;

/// A read keyed by a ref's name: the name of the ref the site answered
/// beside its own value or word, as [`Held`], or None where the site
/// holds no such ref.
pub type HeldRef<V> = Option<(String, Got<V>)>;

/// A branch's head and its checks.
pub type HeadChecks = (wit_site::CommitId, wit_site::Checks);

/// The answer of a read in the ports' words: what does not parse is
/// `Malformed`.
fn worded<T>(read: Read<T>) -> Got<T> {
    read.unwrap_or(Err(Unread::Malformed))
}

/// The value of an inner read, or the read's own word handed on: a part
/// of the answer that is no value makes the whole answer none for the
/// same reason. None (no parse) stays None.
macro_rules! take {
    ($read:expr) => {
        match $read? {
            Ok(value) => value,
            Err(word) => return Some(Err(word)),
        }
    };
}

/// A count beside the nodes one page of `first` gives: as many is the
/// whole list; a full page under a larger count is a list cut past the
/// page; any other difference is a count that disagrees. Where the page
/// size is the host's to fill from the call (`None`), a larger count is
/// the list cut past what the call took.
pub(crate) fn counted(total: u64, given: usize, first: Option<usize>) -> Got<()> {
    let full = first.is_none_or(|first| given >= first);
    if total == given as u64 {
        Ok(())
    } else if full && total > given as u64 {
        Err(Unread::Cut)
    } else {
        Err(Unread::Inconsistent)
    }
}

/// The nodes of one page of a connection its document asks `first` of:
/// more nodes than that is no answer the document can give, so it does
/// not parse as it, and every node must be a whole object.
pub(crate) fn nodes_of(conn: &Value, first: usize) -> Option<&Vec<Value>> {
    let nodes = conn.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > first || nodes.iter().any(|n| !n.is_object()) {
        return None;
    }
    Some(nodes)
}

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::ticket_closers::page_note;

/// Items a page: the `first` of most connections the documents ask. A
/// list this long may hold more than it gives, and an answer that gives
/// more than its connection's `first` is none its document can give.
pub(crate) const ONE_PAGE: usize = 100;

/// The `first` of the open work page (`OpenWorkCounted`'s issues).
const WORK_PAGE: usize = 25;

/// The `first` of the closed issues page (`ClosedSince`'s issues).
const CLOSED_PAGE: usize = 50;

/// The `first` of a change's closing references, in every document.
pub const CLOSING_PAGE: usize = 50;

/// The `first` of a ticket's closing changes, in every document.
const CLOSED_BY_PAGE: usize = 20;

/// The `first` of an open issue's assignees (`OpenWorkCounted`).
const ASSIGNEES_PAGE: usize = 10;

/// The `first` of a closed or targeted ticket's closers, in the board
/// closed and target documents.
const CLOSERS_PAGE: usize = 10;

/// The most runs and status contexts the ports take as whole.
fn all_max() -> usize {
    tehas_ports::ALL_MAX.get() as usize
}

/// How deep a tag of a tag is peeled, the factory's bound.
const PEEL_MAX: usize = 3;

/// The slug of GitHub Actions' App, the one App whose check suites are
/// workflow runs. The App is known by its slug, never by its id.
const ACTIONS: &str = "github-actions";

/// The prefix of a branch ref: only a ref under it is a branch. The
/// host asks a branch's ref by its name under it.
pub(crate) const HEADS: &str = "refs/heads/";

/// The prefix of a tag ref: the host asks a tag's ref by its name under
/// it.
pub(crate) const TAGS: &str = "refs/tags/";

/// The data of a whole answer: JSON that is an object, no `errors` that
/// says anything, and a `data` that is not null. None is the refusal.
/// `remove` lifts the subtree out of the answer by ownership, so the
/// peak holds the tree once and not twice.
pub(crate) fn data(body: &[u8]) -> Option<Value> {
    let mut whole: Value = serde_json::from_slice(body).ok()?;
    let answer = whole.as_object_mut()?;
    if answer
        .get("errors")
        .is_some_and(|e| e.as_array().is_none_or(|a| !a.is_empty()))
    {
        return None;
    }
    answer.remove("data").filter(|d| !d.is_null())
}

/// What an error lying under one issue of the walked queue page gives
/// that item alone: the forbidden word where the error says FORBIDDEN,
/// the inconsistent word for any other error (the factory's
/// `failed_by`, `port/board/work.rs`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IssueWord {
    /// The error says FORBIDDEN: the actor may not read this issue.
    Forbidden,
    /// Another error's word: the answer does not add up for this issue.
    Inconsistent,
}

/// The data of a walked queue page answer beside the errors it
/// carries, as the factory's `issue_page` takes them: every error
/// must lie under `repository.issues.nodes` at a numeric place, each
/// such error giving the item under it the word [`IssueWord`] holds
/// (the caller holds those words to places its nodes actually give).
/// An error outside the issue nodes, an error whose place the read
/// cannot name, an `errors` that is neither absent, null nor a list,
/// a `data` that is absent or null and a body that does not parse are
/// none whatever the errors say: the read whole is no answer, the
/// `Malformed` [`data`] gives today. The one place the shape of a
/// persisted answer's errors is known (R1); the plain readers keep
/// holding their answers by [`data`] and the keyed and aliased reads
/// by [`not_found_paths`], as they stand.
pub(crate) fn page_data(body: &[u8]) -> Option<(Value, Vec<(usize, IssueWord)>)> {
    let mut whole: Value = serde_json::from_slice(body).ok()?;
    let answer = whole.as_object_mut()?;
    let mut placed = Vec::new();
    if let Some(errors) = answer.get("errors").filter(|e| !e.is_null()) {
        for error in errors.as_array()? {
            let word = if text(error, "type") == Some("FORBIDDEN") {
                IssueWord::Forbidden
            } else {
                IssueWord::Inconsistent
            };
            let path = error.get("path").and_then(Value::as_array)?;
            match path.as_slice() {
                [root, issues, nodes, at, ..]
                    if root == "repository" && issues == "issues" && nodes == "nodes" =>
                {
                    placed.push((usize::try_from(at.as_u64()?).ok()?, word));
                }
                _ => return None,
            }
        }
    }
    let data = answer.remove("data").filter(|d| !d.is_null())?;
    Some((data, placed))
}

/// The error type GitHub gives an answer whose budget is spent, the
/// word the factory's graphql path matches on an answer's errors.
const RATE_LIMITED: &str = "RATE_LIMITED";

/// The outcome of a persisted answer whose body says the budget is
/// spent: the priced pool the document pays from, spent until the
/// reset the same answer gave, and the passing failure of a site that
/// says nothing of when when it gave none, never a made-up time (the
/// component holds no clock, and the hold of a far reset to the cap of
/// an hour is the host's). None is an answer that says no such word,
/// or one that is no object at all: it reads on by its reader, exactly
/// as it reads today. The reading of the answer's own errors is this
/// module's, the shape of a persisted answer being known here and
/// nowhere else (R1); the time and its hold are the status table's one
/// rule.
pub fn spent_budget(headers: &[(String, String)], body: &[u8]) -> Option<Outcome> {
    let answer: Value = serde_json::from_slice(body).ok()?;
    let errors = answer
        .as_object()?
        .get("errors")
        .and_then(Value::as_array)?;
    errors
        .iter()
        .any(|error| text(error, "type") == Some(RATE_LIMITED))
        .then(|| {
            crate::status::spent_or_passing(&crate::status::read_headers(headers), Pool::Priced)
        })
}

/// The error types GitHub gives a whole query it will not run for its
/// size: a page past its `first` limit, more nodes than one query may
/// ask, or a cost past the site's limits. Each says the question does
/// not keep the site's rule, the ports' `Refused(Invalid)`.
const PAST_LIMITS: [&str; 3] = [
    "EXCESSIVE_PAGINATION",
    "MAX_NODE_LIMIT_EXCEEDED",
    PAST_RESOURCES,
];

/// The error type of a question past the site's resource limits, which it
/// gives with a part of the data or with none.
const PAST_RESOURCES: &str = "RESOURCE_LIMITS_EXCEEDED";

/// Whether an answer says its question passed the site's resource limits:
/// one of its errors is of that type. A body that does not name the type is
/// not read.
pub fn past_resources(body: &[u8]) -> bool {
    let word = PAST_RESOURCES.as_bytes();
    if !body.windows(word.len()).any(|at| at == word) {
        return false;
    }
    let answer: Value = serde_json::from_slice(body).unwrap_or_default();
    let errors = answer.get("errors").and_then(Value::as_array);
    errors
        .into_iter()
        .flatten()
        .any(|error| text(error, "type") == Some(PAST_RESOURCES))
}

/// The longest error type told on the log: a plain word longer than
/// this is told as no named type.
const TYPE_MAX: usize = 64;

/// The site's refusal of a whole persisted answer: an answer of 2xx that
/// is an object, carries a non-empty list of `errors` at its top level
/// and no `data` (absent or null), and whose errors do not say the
/// spent-budget word, which [`spent_budget`] reads first. GitHub ran
/// nothing it could answer and said why, so the answer is no answer that
/// does not parse: it is the refusal beside the type of its first error,
/// `Invalid` for a type of [`PAST_LIMITS`] and `Unknown` for any other.
/// The type is handed on only where it is a plain word (letters, digits
/// and underscores, at most [`TYPE_MAX`] of them), else None; the
/// message is never read, for it may carry names. An answer with data
/// beside its errors is no such refusal and reads on by its reader. The
/// one place this answer is decided: the funnel asks it of every
/// persisted answer before any reader, so no graphql reader reads it.
pub fn site_refused(body: &[u8]) -> Option<(Refusal, Option<String>)> {
    let answer: Value = serde_json::from_slice(body).ok()?;
    let answer = answer.as_object()?;
    if answer.get("data").is_some_and(|data| !data.is_null()) {
        return None;
    }
    let errors = answer
        .get("errors")
        .and_then(Value::as_array)
        .filter(|errors| !errors.is_empty())?;
    if errors
        .iter()
        .any(|error| text(error, "type") == Some(RATE_LIMITED))
    {
        return None;
    }
    let kind = errors
        .first()
        .and_then(|error| text(error, "type"))
        .filter(|kind| plain_word(kind));
    let refusal = if kind.is_some_and(|kind| PAST_LIMITS.contains(&kind)) {
        Refusal::Invalid
    } else {
        Refusal::Unknown
    };
    Some((refusal, kind.map(str::to_string)))
}

/// Whether an error type is a plain word: one to [`TYPE_MAX`] letters,
/// digits or underscores, nothing else.
fn plain_word(kind: &str) -> bool {
    (1..=TYPE_MAX).contains(&kind.len())
        && kind.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A text field of a node, None when it is absent or null.
fn text<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get(key)?.as_str()
}

/// A link field of a node, held to the world's web link rule
/// (`crate::reads_rest::web_link`): None, so no value of the item, where
/// it is absent, null or no web link.
fn link_of<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    text(node, key).filter(|link| crate::reads_rest::web_link(link))
}

/// A time a node may carry: the site's silence where the field is absent
/// or null, and GitHub's strict shape where it stands. A time that is
/// neither is no answer.
fn may_read_time(node: &Value, key: &str) -> Option<Option<i64>> {
    match node.get(key) {
        None | Some(Value::Null) => Some(None),
        Some(value) => value.as_str().and_then(from_iso).map(Some),
    }
}

/// A text a node may carry: the site's silence where the field is absent
/// or null, and a word the site can spell where it stands. A text that
/// is neither, the empty one among them, is no answer.
fn may_read_text<'a>(node: &'a Value, key: &str) -> Option<Option<&'a str>> {
    match node.get(key) {
        None | Some(Value::Null) => Some(None),
        Some(value) => value.as_str().filter(|s| !s.is_empty()).map(Some),
    }
}

/// A link a node may carry: the site's silence where the field is absent
/// or null, and the world's web link where it stands, the same rule
/// `link_of` holds a link it reads. A link that is neither is no answer.
fn may_read_link<'a>(node: &'a Value, key: &str) -> Option<Option<&'a str>> {
    match node.get(key) {
        None | Some(Value::Null) => Some(None),
        Some(_) => link_of(node, key).map(Some),
    }
}

/// The repository a node may name: the node's silence where the block is
/// absent or null, and the block naming itself where it stands, the same
/// rule `repo_of` reads a block it needs: the database id when the answer
/// gives one, and the whole name. A block that is neither names nothing
/// and is no answer.
fn may_read_repository(node: &Value) -> Option<()> {
    match node.get("repository") {
        None | Some(Value::Null) => Some(()),
        Some(_) => repo_of(node).map(|_| ()),
    }
}

/// The folded login, as the factory folds it: one account's three
/// spellings (`gh`'s `app/<slug>`, REST's `<slug>[bot]` and GraphQL's
/// `<slug>`) become one, ASCII case folded, and a mark alone names
/// nobody and stays whole.
pub(crate) fn folded(login: &str) -> String {
    let bare = match login {
        "" | "[bot]" | "app/" => login,
        login => {
            let login = login.strip_prefix("app/").unwrap_or(login);
            login.strip_suffix("[bot]").unwrap_or(login)
        }
    };
    bare.to_ascii_lowercase()
}

/// The port's own rule for a commit id: hex, 7 to 64 characters.
fn commit_ok(s: &str) -> bool {
    (7..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Unix seconds of 2026-10-15T18:38:44Z, the one strict reading of the
/// form GitHub writes: every byte of the shape checked, every field
/// digits and no sign, and each value in range. None for any other.
pub(crate) fn from_iso(s: &str) -> Option<i64> {
    let [y, m, d, hh, mm, ss] = iso_fields(s)?;
    if !(1..=12).contains(&m) || !(1..=days_in_month(y, m)).contains(&d) {
        return None;
    }
    if hh > 23 || mm > 59 || ss > 59 {
        return None;
    }
    Some(days_from_civil(y, m, d) * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// Unix seconds of a `GitTimestamp`, the date git keeps in a tag: the
/// form of [`from_iso`], whose final `Z` may be the offset of the clock
/// the tag was made by, as in 2026-11-17T17:08:32+02:00. GitHub converts
/// every other time to UTC, and never this one. None for any other form.
fn from_git_iso(s: &str) -> Option<i64> {
    let (clock, offset) = match s.len() {
        25 => s.split_at_checked(19)?,
        _ => return from_iso(s),
    };
    let local = from_iso(&format!("{clock}Z"))?;
    let &[sign, h1, h2, b':', m1, m2] = offset.as_bytes() else {
        return None;
    };
    let two = |a: u8, b: u8| {
        (a.is_ascii_digit() && b.is_ascii_digit())
            .then(|| i64::from(a - b'0') * 10 + i64::from(b - b'0'))
    };
    let (hours, minutes) = (two(h1, h2)?, two(m1, m2)?);
    if hours > 23 || minutes > 59 {
        return None;
    }
    let ahead = hours * 3600 + minutes * 60;
    match sign {
        b'+' => Some(local - ahead),
        b'-' => Some(local + ahead),
        _ => None,
    }
}

/// Year, month, day, hour, minute and second of the 20-byte form, the
/// factory's own reading; ranges are the caller's.
fn iso_fields(s: &str) -> Option<[i64; 6]> {
    let b = s.as_bytes();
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
    let n = |r: std::ops::Range<usize>| {
        let v = s.get(r)?;
        v.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| v.parse().ok())?
    };
    Some([
        n(0..4)?,
        n(5..7)?,
        n(8..10)?,
        n(11..13)?,
        n(14..16)?,
        n(17..19)?,
    ])
}

/// Days since 1970-01-01 of a civil date, Hinnant's algorithm as the
/// factory's `time` module gives it.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// How many days the month `m` of year `y` has.
fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                29
            } else {
                28
            }
        }
    }
}

/// The repository node of a one-question answer, and the ref it holds:
/// `Some(Some(node))` is a ref the site holds, `Some(None)` is the honest
/// answer that the site holds no such ref (a null `ref`), and None is
/// the refusal: an answer whose required nodes are missing or null.
fn ref_of(answer: &Value) -> Option<Option<&Value>> {
    let repository = answer.get("repository").and_then(Value::as_object)?;
    match repository.get("ref") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(at) if at.is_object() => Some(Some(at)),
        Some(_) => None,
    }
}

/// The commit a ref's target names, through at most `PEEL_MAX` tags: a
/// target that is a tag peels to its target's commit, a commit target
/// names its own commit, and any other kind names no commit.
fn peel(target: &Value, depth: usize) -> Option<wit_site::CommitId> {
    match text(target, "__typename")? {
        "Commit" => Some(text(target, "oid").filter(|o| commit_ok(o))?.to_string()),
        "Tag" if depth < PEEL_MAX => {
            peel(target.get("target").filter(|t| !t.is_null())?, depth + 1)
        }
        _ => None,
    }
}

/// Whether a ref's target names no commit: it is a tree or a blob, or
/// tags that lead to one, or more than `PEEL_MAX` tags deep, where the
/// document asks no further.
fn no_commit(target: &Value, depth: usize) -> bool {
    match text(target, "__typename") {
        Some("Tree" | "Blob") => true,
        Some("Tag") if depth < PEEL_MAX => target
            .get("target")
            .is_some_and(|inner| no_commit(inner, depth + 1)),
        Some("Tag") => true,
        _ => false,
    }
}

/// One tag of a refs answer: its name, its peeled commit, the tag's own
/// date when it is an annotated tag and the site gives one (never its
/// commit's), and whether it is annotated. `Some(None)` is a tag that
/// names no commit: the ports' tag is of a commit, so the list leaves it
/// out. None does not read.
fn tag_of(node: &Value) -> Option<Option<wit_site::Tag>> {
    let name = text(node, "name").filter(|n| !n.is_empty())?;
    let target = node.get("target").filter(|t| !t.is_null())?;
    if no_commit(target, 0) {
        return Some(None);
    }
    let commit = peel(target, 0)?;
    let annotated = text(target, "__typename")? == "Tag";
    let at = match (
        annotated,
        target
            .get("tagger")
            .and_then(|t| t.get("date"))
            .filter(|d| !d.is_null()),
    ) {
        (true, Some(date)) => Some(from_git_iso(date.as_str()?)?),
        _ => None,
    };
    Some(Some(wit_site::Tag {
        name: name.to_string(),
        commit,
        at,
        annotated,
    }))
}

/// The tags of a page's nodes, in the list's order, the ones that name no
/// commit left out ([`tag_of`]); None where a node does not read.
fn tags_in(nodes: &[&Value]) -> Option<wit_site::WholeTag> {
    let read: Vec<Option<wit_site::Tag>> =
        nodes.iter().copied().map(tag_of).collect::<Option<_>>()?;
    Some(read.into_iter().flatten().collect())
}

/// The refs connection of a Tags answer: the count the site says it
/// holds, whether the page info says more follows and with what cursor,
/// and the page's nodes, each a whole object.
fn refs_of(answer: &Value) -> Option<(u64, bool, Option<&str>, Vec<&Value>)> {
    let refs = answer
        .get("repository")
        .and_then(|r| r.get("refs"))
        .filter(|r| !r.is_null())?;
    let total = refs.get("totalCount").and_then(Value::as_u64)?;
    let page = refs.get("pageInfo").filter(|p| !p.is_null())?;
    let has_next = page.get("hasNextPage").and_then(Value::as_bool)?;
    let end = page.get("endCursor").and_then(Value::as_str);
    let nodes = nodes_of(refs, ONE_PAGE)?;
    Some((total, has_next, end, nodes.iter().collect()))
}

/// When a check run started, as the site says it: no `startedAt`, or
/// null, is a run not yet started, and a start that is no time of the
/// form GitHub writes cannot be placed.
enum Started {
    /// At this time, in Unix seconds.
    At(i64),
    /// Not yet.
    Not,
    /// A `startedAt` that is not a time of the form GitHub writes.
    Bad,
}

/// What names a check run: its id, the App that made it, whether that
/// App is GitHub Actions, its check suite and when it started.
struct Run {
    id: u64,
    app: u64,
    actions: bool,
    suite: u64,
    started: Started,
}

/// What a check run is folded by: a run of GitHub Actions whose suite
/// the answer gives a workflow run for is held by its App, workflow,
/// event and name, so a newer run of the same workflow and event
/// supersedes; any other by its App, suite and name (Decided 129, as
/// amended 2026-11-25).
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Fold {
    Workflow {
        app: u64,
        workflow: u64,
        event: String,
        name: String,
    },
    Suite {
        app: u64,
        suite: u64,
        name: String,
    },
}

/// The nodes of a list the answer gave whole, one page of `first`: as
/// many as the count says, each node a whole object. A list that holds
/// more is cut, a count that disagrees is inconsistent, more nodes than
/// `first` does not parse, and this reader has no second question to
/// ask.
fn whole_nodes(conn: &Value, first: usize) -> Read<Vec<&Value>> {
    let total = conn.get("totalCount").and_then(Value::as_u64)?;
    let nodes = nodes_of(conn, first)?;
    Some(counted(total, nodes.len(), Some(first)).map(|()| nodes.iter().collect()))
}

/// A check run's status and conclusion, in the site's words, as the
/// port's: `success` and `neutral` pass, `skipped` is a skip,
/// `failure`, `timed_out` and `startup_failure` fail, `cancelled` is
/// cancelled, and any other word, or a finished run that names none, is
/// no known end and never a pass. A status that is not `in_progress` or
/// `completed` is queued.
fn run_status(status: &str, conclusion: Option<&str>) -> wit::CheckStatus {
    use wit::{CheckStatus, Conclusion};
    match status {
        "completed" => CheckStatus::Done(match conclusion {
            Some("success" | "neutral") => Conclusion::Passed,
            Some("skipped") => Conclusion::Skipped,
            Some("failure" | "timed_out" | "startup_failure") => Conclusion::Failed,
            Some("cancelled") => Conclusion::Cancelled,
            _ => Conclusion::Unknown,
        }),
        "in_progress" => CheckStatus::Running,
        _ => CheckStatus::Queued,
    }
}

/// A status context's state, in the site's words, as a run's:
/// `success` passes, `failure` and `error` fail, `pending` is running,
/// and any other word is a finished run of no known end, never a pass.
fn status_state(state: &str) -> wit::CheckStatus {
    use wit::{CheckStatus, Conclusion};
    match state {
        "success" => CheckStatus::Done(Conclusion::Passed),
        "failure" | "error" => CheckStatus::Done(Conclusion::Failed),
        "pending" => CheckStatus::Running,
        _ => CheckStatus::Done(Conclusion::Unknown),
    }
}

/// What the runs add up to, the ports' `Overall::of`: none is `None`, a
/// failed one is `Fail`, every one passed or skipped is `Pass`, every
/// one done otherwise is `Unknown`, and a run still open is `Pending`.
fn overall(runs: &[wit::Check]) -> wit::Overall {
    use wit::{CheckStatus, Conclusion, Overall};
    if runs.is_empty() {
        return Overall::None;
    }
    let done = |c: &wit::Check| match c.status {
        CheckStatus::Done(k) => Some(k),
        CheckStatus::Queued | CheckStatus::Running => None,
    };
    if runs.iter().any(|c| done(c) == Some(Conclusion::Failed)) {
        Overall::Fail
    } else if runs
        .iter()
        .all(|c| matches!(done(c), Some(Conclusion::Passed | Conclusion::Skipped)))
    {
        Overall::Pass
    } else if runs.iter().all(|c| done(c).is_some()) {
        Overall::Unknown
    } else {
        Overall::Pending
    }
}

/// The newest run of each fold, in the order the site listed the first
/// of each: a run of GitHub Actions whose suite the answer gives a
/// workflow run for is the newest by its start, then its id, a run not
/// yet started newest of all; any other is the newest by its id. A run
/// whose start is no time cannot be placed, and no value is made of it.
fn newest_of_each(
    runs: Vec<(Run, wit::Check)>,
    workflows: &BTreeMap<u64, (u64, String)>,
) -> Option<Vec<wit::Check>> {
    let mut at: BTreeMap<Fold, usize> = BTreeMap::new();
    let mut kept: Vec<((i64, u64), wit::Check)> = Vec::new();
    for (run, check) in runs {
        let name = check.name.clone();
        let (fold, newness) = match workflows.get(&run.suite).filter(|_| run.actions) {
            Some((workflow, event)) => {
                let started = match run.started {
                    Started::At(t) => t,
                    Started::Not => i64::MAX,
                    Started::Bad => return None,
                };
                (
                    Fold::Workflow {
                        app: run.app,
                        workflow: *workflow,
                        event: event.clone(),
                        name,
                    },
                    (started, run.id),
                )
            }
            None => (
                Fold::Suite {
                    app: run.app,
                    suite: run.suite,
                    name,
                },
                (0, run.id),
            ),
        };
        match at.get(&fold) {
            Some(&i) if kept[i].0 < newness => kept[i] = (newness, check),
            Some(_) => {}
            None => {
                at.insert(fold, kept.len());
                kept.push((newness, check));
            }
        }
    }
    Some(kept.into_iter().map(|(_, c)| c).collect())
}

/// The check suites of one head a read takes at most: a head the site
/// counts more of is `Unread(Cut)`, by the count alone.
pub const SUITES_MAX: u64 = 1000;

/// One page of the check suites of a branch's head, as BranchChecks and
/// BranchChecksPage give it: the site's count of all the suites, the
/// suites of the page and their runs of the name asked, and the head's
/// status contexts, which every page gives whole. No word on the checks
/// is read from one page of several: the pages are put together first
/// ([`head_checks`]).
pub struct HeadPage {
    /// The commit the branch names.
    pub head: wit_site::CommitId,
    /// The site's count of the head's check suites.
    pub total: u64,
    /// The ids of the page's suites.
    pub suites: Vec<u64>,
    /// Whether the site says a further page follows, where the document
    /// asks it.
    pub more: Option<bool>,
    /// The mark the page names to read on from.
    pub next: Option<String>,
    workflows: BTreeMap<u64, (u64, String)>,
    runs: Vec<(Run, wit::Check)>,
    statuses: Vec<wit::Check>,
}

/// One page of a branch's checks beside the name of the branch answered,
/// or None where the site holds no such branch.
pub fn head_page(body: &[u8]) -> Got<HeldRef<HeadPage>> {
    read_head_page(body).ok_or(Unread::Malformed)
}

/// The answer of [`head_page`], None where no ref's name reads.
fn read_head_page(body: &[u8]) -> Option<HeldRef<HeadPage>> {
    let answer = data(body)?;
    let at = match ref_of(&answer)? {
        None => return Some(None),
        Some(at) => at,
    };
    let name = text(at, "name").filter(|n| !n.is_empty())?.to_string();
    Some(Some((name, worded(head_page_of(at)))))
}

/// The page of the one ref a BranchChecks answer names.
fn head_page_of(at: &Value) -> Read<HeadPage> {
    if text(at, "prefix")? != HEADS {
        return None;
    }
    let target = at.get("target").filter(|t| !t.is_null())?;
    if text(target, "__typename")? != "Commit" {
        return None;
    }
    let head = text(target, "oid").filter(|o| commit_ok(o))?.to_string();
    let conn = target.get("checkSuites").filter(|c| !c.is_null())?;
    let total = conn.get("totalCount").and_then(Value::as_u64)?;
    if total > SUITES_MAX {
        return Some(Err(Unread::Cut));
    }
    let info = conn.get("pageInfo");
    let mut suites: Vec<u64> = Vec::new();
    let mut workflows: BTreeMap<u64, (u64, String)> = BTreeMap::new();
    let mut runs: Vec<(Run, wit::Check)> = Vec::new();
    for suite in nodes_of(conn, ONE_PAGE)? {
        let suite_id = suite.get("databaseId").and_then(Value::as_u64)?;
        suites.push(suite_id);
        // A suite whose App no longer exists answers `"app": null`, as a
        // run of the REST list does (`reads_checks::read_runs`): it is no
        // suite of GitHub Actions, and its runs fold by suite under App
        // id zero, which GitHub gives no App, apart from every App that
        // stands. The one odd suite never takes the checks beside it
        // (tehas-app/tehas-plugin-github#314). An `app` key that is
        // absent, or an object that names no id, is no answer, as ever.
        let (app_id, actions) = match suite.get("app") {
            Some(Value::Null) => (0, false),
            Some(app) => (
                app.get("databaseId").and_then(Value::as_u64)?,
                app.get("slug").and_then(Value::as_str) == Some(ACTIONS),
            ),
            None => return None,
        };
        if let Some(ran) = suite.get("workflowRun").filter(|r| !r.is_null()) {
            let event = text(ran, "event").filter(|e| !e.is_empty())?.to_string();
            let workflow = ran
                .get("workflow")
                .and_then(|w| w.get("databaseId"))
                .and_then(Value::as_u64)?;
            workflows.insert(suite_id, (workflow, event));
        }
        for node in take!(whole_nodes(
            suite.get("checkRuns").filter(|c| !c.is_null())?,
            ONE_PAGE
        )) {
            let name = text(node, "name")?.to_string();
            let status_word = text(node, "status")?.to_ascii_lowercase();
            let conclusion = text(node, "conclusion").map(|c| c.to_ascii_lowercase());
            let status = run_status(&status_word, conclusion.as_deref());
            let started = match node.get("startedAt") {
                None | Some(Value::Null) => Started::Not,
                Some(t) => t
                    .as_str()
                    .and_then(from_iso)
                    .map_or(Started::Bad, Started::At),
            };
            runs.push((
                Run {
                    id: node.get("databaseId").and_then(Value::as_u64)?,
                    app: app_id,
                    actions,
                    suite: suite_id,
                    started,
                },
                wit::Check { name, status },
            ));
        }
    }
    let mut statuses: Vec<wit::Check> = Vec::new();
    if let Some(combined) = target.get("status").filter(|s| !s.is_null()) {
        let contexts = combined.get("contexts").and_then(Value::as_array)?;
        if contexts.len() >= ONE_PAGE {
            return Some(Err(Unread::Cut));
        }
        for c in contexts {
            if !c.is_object() {
                return None;
            }
            let state = text(c, "state")?.to_ascii_lowercase();
            statuses.push(wit::Check {
                name: text(c, "context")?.to_string(),
                status: status_state(&state),
            });
        }
    }
    Some(Ok(HeadPage {
        head,
        total,
        suites,
        more: info.and_then(|i| i.get("hasNextPage")?.as_bool()),
        next: info
            .and_then(|i| i.get("endCursor")?.as_str())
            .map(str::to_string),
        workflows,
        runs,
        statuses,
    }))
}

/// The head and its checks from `first` and the pages after it, together
/// every suite the site counts: the runs of all the pages are folded as
/// one list, since a newer run of a workflow can stand on another page
/// than the older one, and the status contexts are the first page's. The
/// count is the last page's: suites can come while the pages are read.
/// Fewer suites than the count are a list cut past the page.
pub fn head_checks(first: HeadPage, rest: Vec<HeadPage>) -> Got<HeadChecks> {
    let given = first.suites.len() + rest.iter().map(|page| page.suites.len()).sum::<usize>();
    let total = rest.last().map_or(first.total, |last| last.total);
    counted(total, given, Some(ONE_PAGE))?;
    let (mut runs, mut workflows) = (first.runs, first.workflows);
    for page in rest {
        runs.extend(page.runs);
        workflows.extend(page.workflows);
    }
    if runs.len() + first.statuses.len() > all_max() {
        return Err(Unread::Cut);
    }
    let mut runs = newest_of_each(runs, &workflows).ok_or(Unread::Malformed)?;
    runs.extend(first.statuses);
    let overall = overall(&runs);
    Ok((first.head, wit_site::Checks { runs, overall }))
}

/// The viewer read (`Viewer`): the port's account of the credential's
/// own login. The account is the code host's, its login folded as the
/// factory folds it, and its id the database id the answer gives. The
/// document selects no word of what kind of account it is, so the kind
/// is the site's silence: `Unknown`. A null viewer, a login GitHub
/// gives empty, or a missing or null database id answers None.
pub fn viewer(body: &[u8]) -> Got<wit_site::Account> {
    viewer_of(body).ok_or(Unread::Malformed)
}

/// The viewer answer read, None where it does not parse.
fn viewer_of(body: &[u8]) -> Option<wit_site::Account> {
    let answer = data(body)?;
    let viewer = answer.get("viewer")?;
    let login = text(viewer, "login").filter(|l| !l.is_empty())?;
    let database = viewer
        .get("databaseId")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)?;
    Some(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: folded(login),
        id: Some(database.to_string()),
        kind: wit::AccountKind::Unknown,
    })
}

/// The branch read (`Branch`): the commit a branch names, None when the
/// site holds no such branch. Only a ref under `refs/heads/` whose
/// target is a commit is a branch's head; a ref under another prefix, a
/// target that is no commit, and an oid the port cannot carry answer
/// None. The reader is given no asking, so it reads the answer's own
/// name out ([`branch_named`]) and the read holds it to the branch
/// asked.
pub fn branch(body: &[u8]) -> Got<Option<wit_site::CommitId>> {
    branch_named(body)?.map(|(_, commit)| commit).transpose()
}

/// The branch read (`Branch`), as [`branch`], the name of the branch
/// the site answered beside its commit or its own word, so the read
/// holds the name first.
pub fn branch_named(body: &[u8]) -> Got<HeldRef<wit_site::CommitId>> {
    branch_of(body).ok_or(Unread::Malformed)
}

/// The branch answer read, None where no ref's name reads.
fn branch_of(body: &[u8]) -> Option<HeldRef<wit_site::CommitId>> {
    let answer = data(body)?;
    let at = match ref_of(&answer)? {
        None => return Some(None),
        Some(at) => at,
    };
    let name = text(at, "name").filter(|n| !n.is_empty())?.to_string();
    Some(Some((name, head_of(at).ok_or(Unread::Malformed))))
}

/// The commit the one ref of a Branch answer names: only a ref under
/// `refs/heads/` whose target is a commit.
fn head_of(at: &Value) -> Option<wit_site::CommitId> {
    if text(at, "prefix")? != HEADS {
        return None;
    }
    let target = at.get("target").filter(|t| !t.is_null())?;
    if text(target, "__typename")? != "Commit" {
        return None;
    }
    Some(text(target, "oid").filter(|o| commit_ok(o))?.to_string())
}

/// The one tag read (`OneTag`): the peeled commit a tag names. A target
/// that is a tag peels to its target's commit, through at most three
/// tags; a target that names no commit answers None, as does a ref the
/// site holds not.
pub fn one_tag(body: &[u8]) -> Got<wit_site::CommitId> {
    one_tag_named(body)?.1
}

/// The one tag read (`OneTag`), as [`one_tag`], the name of the ref the
/// site answered beside its peeled commit or its own word, so the read
/// holds the name to the tag asked first.
pub fn one_tag_named(body: &[u8]) -> Held<String, wit_site::CommitId> {
    one_tag_of(body).ok_or(Unread::Malformed)
}

/// The one tag answer read, None where no ref's name reads.
fn one_tag_of(body: &[u8]) -> Option<(String, Got<wit_site::CommitId>)> {
    let answer = data(body)?;
    let Some(Some(at)) = ref_of(&answer) else {
        return None;
    };
    let name = text(at, "name").filter(|n| !n.is_empty())?.to_string();
    let commit = at
        .get("target")
        .filter(|t| !t.is_null())
        .and_then(|target| peel(target, 0))
        .ok_or(Unread::Malformed);
    Some((name, commit))
}

/// The tags read (`Tags`): the project's tags, as GitHub lists refs,
/// whole. The page must be the list: a page info saying more follows is
/// cut, and a count that does not say as many as the nodes give is
/// inconsistent.
pub fn tags(body: &[u8]) -> Got<wit_site::WholeTag> {
    worded(tags_of(body))
}

/// The tags answer read.
fn tags_of(body: &[u8]) -> Read<wit_site::WholeTag> {
    let answer = data(body)?;
    let (total, has_next, _end, nodes) = refs_of(&answer)?;
    let tags = tags_in(&nodes)?;
    if has_next {
        return Some(Err(Unread::Cut));
    }
    if total != nodes.len() as u64 {
        return Some(Err(Unread::Inconsistent));
    }
    Some(Ok(tags))
}

/// The recent tags read (`Tags`): the first tags of the list, with
/// whether the site holds more, which is the page info's word. A page
/// that says more follows must give the cursor to read on from, and a
/// last page must give the count its nodes.
pub fn recent_tags(body: &[u8]) -> Got<wit_site::TookTag> {
    worded(recent_tags_of(body))
}

/// The recent tags answer read.
fn recent_tags_of(body: &[u8]) -> Read<wit_site::TookTag> {
    let answer = data(body)?;
    let (total, has_next, end, nodes) = refs_of(&answer)?;
    let items = tags_in(&nodes)?;
    if has_next {
        end?;
    } else if total != nodes.len() as u64 {
        return Some(Err(Unread::Inconsistent));
    }
    Some(Ok(wit_site::TookTag {
        items,
        more: has_next,
    }))
}

/// One page of the tags walk: the count the site says the list holds,
/// whether the page info says more follows and with what cursor to read
/// on from, how many tags the page listed, and the ones of a commit, in
/// the list's own order. The walk owns
/// the rules between the pages; a page of its own that says more with
/// no cursor to read on from is no page, `Unread(Malformed)`.
pub struct TagsPage {
    pub total: u64,
    pub more: bool,
    pub cursor: Option<String>,
    pub listed: usize,
    pub tags: wit_site::WholeTag,
}

/// The tags page read (`Tags`): one page of the walked list, the
/// walk's own per-page read beside the standing whole read above.
pub fn tags_page(body: &[u8]) -> Got<TagsPage> {
    worded(tags_page_of(body))
}

/// The tags page answer read.
fn tags_page_of(body: &[u8]) -> Read<TagsPage> {
    let answer = data(body)?;
    let (total, has_next, end, nodes) = refs_of(&answer)?;
    let tags = tags_in(&nodes)?;
    if has_next {
        end?;
    }
    Some(Ok(TagsPage {
        total,
        more: has_next,
        cursor: end.map(str::to_string),
        listed: nodes.len(),
        tags,
    }))
}

/// The checks read (`BranchChecks`): the newest run of each App and
/// name beside the status contexts, and what they add up to. None when
/// the site holds no such ref. Runs of different Apps of one name are
/// both held, and a status context is never collapsed with a run of its
/// name. A list the answer cannot vouch whole answers None.
pub fn checks(body: &[u8]) -> Got<wit_site::Checks> {
    let (_, read) = branch_checks_named(body)?.ok_or(Unread::Malformed)?;
    read.map(|(_, checks)| checks)
}

/// The branch's head and its checks (`BranchChecks`): the commit the
/// branch names and its checks, None when the site holds no such branch.
pub fn branch_checks(body: &[u8]) -> Got<Option<(wit_site::CommitId, wit_site::Checks)>> {
    branch_checks_named(body)?.map(|(_, read)| read).transpose()
}

/// The branch's head and its checks (`BranchChecks`), as
/// [`branch_checks`], the name of the branch the site answered beside
/// its head and checks or its own word, so the read can hold the name
/// to the branch asked first.
pub fn branch_checks_named(body: &[u8]) -> Got<HeldRef<HeadChecks>> {
    let page = head_page(body)?;
    Ok(page.map(|(name, page)| (name, page.and_then(|page| head_checks(page, Vec::new())))))
}

/// The facts read (`Repository`): what the site says of the project.
/// The document selects the id and the name alone, so those two are
/// read (the name folded as the world asks) and the rest of the record
/// stands as the site did not say it: `public`, `tracker-on` and
/// `archived` false and no default branch. The caller work
/// (tehas-factory#3325) names the gap; nothing here is made up of what
/// the document does not select.
pub fn facts(body: &[u8]) -> Got<wit_site::Facts> {
    facts_of(body).ok_or(Unread::Malformed)
}

/// The facts answer read, None where it does not parse.
fn facts_of(body: &[u8]) -> Option<wit_site::Facts> {
    let answer = data(body)?;
    let repository = answer.get("repository")?;
    let database = repository
        .get("databaseId")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)?;
    let name = text(repository, "nameWithOwner").filter(|n| !n.is_empty())?;
    Some(wit_site::Facts {
        id: Some(database.to_string()),
        name: name.to_ascii_lowercase(),
        public: false,
        tracker_on: false,
        archived: false,
        default_branch: String::new(),
    })
}

// The ticket realm's readers, the blueprint edits and the board's files.
// The words of the values (the folded logins, the marks of the closed
// set, the kinds, the revisions, the merge states) are the factory's,
// held in its GitHub port; these readers read them the same way (R1).

/// The account a node names, as the factory names one: the code host's,
/// its login folded, its kind from the type the site gives (a Person, a
/// Bot, and anything else the site's silence), and its id the database
/// id when the answer gives one. A node that names nobody (no login, or
/// an empty one) names no account: None.
fn account_of(node: &Value) -> Option<wit_site::Account> {
    let login = text(node, "login").filter(|l| !l.is_empty())?;
    let kind = match text(node, "__typename") {
        Some("User") => wit::AccountKind::Person,
        Some("Bot") => wit::AccountKind::Bot,
        _ => wit::AccountKind::Unknown,
    };
    Some(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: folded(login),
        id: node
            .get("databaseId")
            .and_then(Value::as_u64)
            .map(|d| d.to_string()),
        kind,
    })
}

/// The account a deleted editor leaves behind: the site's ghost, of no
/// id and no known kind.
pub(crate) fn ghost() -> wit_site::Account {
    wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: "ghost".to_string(),
        id: None,
        kind: wit::AccountKind::Unknown,
    }
}

/// Who made an event: the actor's account, None where the site names
/// nobody (a null actor, a deleted account, a node that names nobody).
pub(crate) fn actor_of(node: &Value) -> Option<wit_site::Account> {
    node.get("actor")
        .filter(|a| a.is_object())
        .and_then(account_of)
}

/// The number a node names, as the port carries it: a decimal word of
/// a positive number.
pub(crate) fn number_of(node: &Value) -> Option<String> {
    Some(positive_number(node)?.to_string())
}

/// The number of a node as the site gives it: a whole number above zero.
fn positive_number(node: &Value) -> Option<u64> {
    node.get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
}

/// A count of a node, held to the ports' width.
fn u32_of(node: &Value, key: &str) -> Option<u32> {
    u32::try_from(node.get(key)?.as_u64()?).ok()
}

/// The repository a node points at: its id, when the answer gives one,
/// and its name as the site spells it.
fn repo_of(node: &Value) -> Option<(Option<u64>, &str)> {
    let repository = node.get("repository").filter(|r| !r.is_null())?;
    let id = match repository.get("databaseId") {
        None | Some(Value::Null) => None,
        Some(id) => Some(id.as_u64()?),
    };
    Some((
        id,
        text(repository, "nameWithOwner").filter(|n| !n.is_empty())?,
    ))
}

/// Open, or closed and why: the site's uppercase words, the two of not
/// done read as the ports' not-planned and every other closing word as
/// done. A state word the port does not know is no state.
fn state_of(node: &Value) -> Option<wit::TicketState> {
    match text(node, "state")? {
        "OPEN" => Some(wit::TicketState::Open),
        "CLOSED" => Some(wit::TicketState::Closed(reason_of(text(
            node,
            "stateReason",
        )))),
        _ => None,
    }
}

/// Why the ticket closed: NOT_PLANNED and DUPLICATE are the site's
/// words of not done, every other word its word of done.
fn reason_of(word: Option<&str>) -> wit::CloseReason {
    match word {
        Some("NOT_PLANNED" | "DUPLICATE") => wit::CloseReason::NotPlanned,
        _ => wit::CloseReason::Done,
    }
}

/// Whether the item is open, the site's word read whole; any other word
/// is no state and the node reads as none.
fn open_of(state: &str) -> Option<bool> {
    match state {
        "OPEN" => Some(true),
        "CLOSED" => Some(false),
        _ => None,
    }
}

/// The mark a label spells: a word of the closed set, or the project's
/// own name when it keeps the rule; a name that is no word and keeps no
/// rule names no mark.
pub(crate) fn mark_of(label: &str) -> Option<wit_site::Mark> {
    crate::table::word(label).or_else(|| {
        crate::table::is_mark_name(label).then(|| wit_site::Mark::Project(label.to_string()))
    })
}

/// The site's type of ticket: the four it spells, another type by the
/// site's name when that keeps the rule, and the site's silence when it
/// carries no mark.
pub(crate) fn kind_of(name: &str) -> wit_site::Kind {
    match name {
        "Feature" => wit_site::Kind::Feature,
        "Bug" => wit_site::Kind::Bug,
        "Task" => wit_site::Kind::Task,
        "Epic" => wit_site::Kind::Epic,
        name if crate::table::is_mark_name(name) => wit_site::Kind::Other(name.to_string()),
        _ => wit_site::Kind::Unknown,
    }
}

/// The milestone a node names, in the ports' target words: its number
/// is the id, its title the site's, and the document says nothing of
/// open or due, so the read does not say them either.
fn target_of(milestone: &Value) -> Option<wit::TargetName> {
    Some(wit::TargetName {
        id: milestone
            .get("number")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)?
            .to_string(),
        title: text(milestone, "title")?.to_string(),
        open: None,
        due: None,
    })
}

/// The labels a connection gives, whole: its count its nodes.
fn labels_of(conn: &Value) -> Read<Vec<(&str, Option<&str>)>> {
    let (out, whole) = labels_given(conn)?;
    Some(whole.map(|()| out))
}

/// Labels, each by its name and its id.
type Labels<'a> = Vec<(&'a str, Option<&'a str>)>;

/// The labels the page of a connection gives, each node a name and, where
/// the document selects one, an id, beside whether they are all. An empty
/// id names nothing and reads as none.
fn labels_given(conn: &Value) -> Option<(Labels<'_>, Got<()>)> {
    let total = conn.get("totalCount").and_then(Value::as_u64)?;
    let nodes = nodes_of(conn, ONE_PAGE)?;
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        if !node.is_object() {
            return None;
        }
        let name = text(node, "name")?;
        let id = match node.get("id") {
            None | Some(Value::Null) => None,
            Some(id) => Some(id.as_str().filter(|s| !s.is_empty())?),
        };
        out.push((name, id));
    }
    let whole = counted(total, out.len(), Some(ONE_PAGE));
    Some((out, whole))
}

/// The revision of a title and a body: the two sums joined by a colon,
/// the title's with carriage returns and newlines dropped and the
/// body's with carriage returns dropped (the factory's `text_revision`).
pub(crate) fn revision_of(title: &str, body: &str) -> String {
    let title = title.replace(['\r', '\n'], "");
    let body = body.replace('\r', "");
    format!(
        "{}:{}",
        tehas_core::sum::sha256_hex(title.as_bytes()),
        tehas_core::sum::sha256_hex(body.as_bytes())
    )
}

/// The ticket a node is, read whole: the number, the title and the body,
/// the state, the link, the two times, the author, the type, the
/// milestone, the labels beside the marks they spell, and the parent.
/// `here` is the id of the project the ticket is of: the parent of that
/// id is named here, any other as the site names it there; None is an
/// answer that names no project, where every parent is named where it
/// is. The
/// parent key must be given: its absence is no answer. The marks held
/// carry the ids the document selects; a label given without an id keeps
/// the mark in the list of marks and holds none, the board's own second
/// look being the caller work's (tehas-factory#3325).
fn digest_of(node: &Value, here: Option<u64>) -> Read<wit_site::TicketDigest> {
    let key = wit_site::TicketKey::Number(number_of(node)?);
    let title = text(node, "title")?;
    let body = text(node, "body")?;
    let state = state_of(node)?;
    let url = link_of(node, "url")?;
    let created = from_iso(text(node, "createdAt")?)?;
    let updated = from_iso(text(node, "updatedAt")?)?;
    let author = match node.get("author") {
        None | Some(Value::Null) => None,
        Some(a) => Some(account_of(a)?),
    };
    let author_relation = text(node, "authorAssociation").map(relation_of);
    let kind = match node.get("issueType") {
        None | Some(Value::Null) => None,
        Some(t) => Some(kind_of(text(t, "name")?)),
    };
    let target = match node.get("milestone") {
        None | Some(Value::Null) => None,
        Some(m) => Some(target_of(m)?),
    };
    let mut marks = Vec::new();
    let mut labels = Vec::new();
    let mut marks_held = Vec::new();
    for (name, id) in take!(labels_of(node.get("labels").filter(|l| !l.is_null())?)) {
        labels.push(name.to_string());
        if let Some(mark) = mark_of(name) {
            if let Some(id) = id {
                marks_held.push(wit_site::MarkHeld {
                    mark: mark.clone(),
                    id: id.to_string(),
                    // The making time is the site's to keep; the read
                    // does not ask for it and never holds one.
                    created: None,
                });
            }
            marks.push(mark);
        }
    }
    let parent = match node.get("parent") {
        None => return None,
        Some(Value::Null) => None,
        Some(p) => Some(ref_ticket_of(p, here)?),
    };
    Some(Ok(wit_site::TicketDigest {
        key,
        title: title.to_string(),
        state,
        kind,
        priority: wit::Priority::Normal,
        marks,
        labels,
        marks_held,
        target,
        author,
        author_relation,
        parent,
        stable_id: None,
        url: Some(url.to_string()),
        parent_stable_id: None,
        created,
        updated,
        revision: revision_of(title, body),
        link: url.to_string(),
    }))
}

/// The ticket key a node names: here when the answered project holds it,
/// elsewhere as the site names it there.
pub(crate) fn ref_ticket_of(node: &Value, here: Option<u64>) -> Option<wit::RefTicketKey> {
    let number = number_of(node)?;
    let (id, name) = repo_of(node)?;
    Some(if here.is_some() && id == here {
        wit::RefTicketKey::Here(wit_site::TicketKey::Number(number))
    } else {
        wit::RefTicketKey::Elsewhere(wit::RefTicketKeyElsewhere {
            project: name.to_string(),
            item: number,
        })
    })
}

/// The item a node names: a ticket of this project, or one named where
/// the site names it.
fn ref_item_of(node: &Value, here: Option<u64>) -> Option<wit::RefItem> {
    let key = match ref_ticket_of(node, here)? {
        wit::RefTicketKey::Here(key) => wit::RefItem::Here(wit_site::Item::Ticket(key)),
        wit::RefTicketKey::Elsewhere(whereabouts) => {
            wit::RefItem::Elsewhere(wit::RefItemElsewhere {
                project: whereabouts.project,
                item: whereabouts.item,
            })
        }
    };
    Some(key)
}

/// What closed a ticket, from the site's closing event: a closer the
/// event does not name is the hand of its actor; a PullRequest of this
/// project names its change, one elsewhere names itself there with its
/// link; a Commit names its commit, held to the port's rule. A closer of
/// a kind the port does not know (a board, a ProjectV2, whose close the
/// document answers with its bare type name) is still a close: the
/// ticket is closed, its closer the ports' `Unknown`, and the entry
/// stands. Only an answer with no closer key at all, or a closer of no
/// object shape, is no answer.
fn closer_of(
    event: &Value,
    actor: Option<wit_site::Account>,
    here: Option<u64>,
) -> Option<Option<wit::Closer>> {
    match event.get("closer") {
        None => None,
        Some(Value::Null) => Some(actor.map(wit::Closer::Account)),
        Some(closer) if closer.is_object() => {
            let closed = match text(closer, "__typename")? {
                "PullRequest" => {
                    let number = number_of(closer)?;
                    let (id, name) = repo_of(closer)?;
                    if here.is_some() && id == here {
                        wit::Closer::Change(wit::CloserChange {
                            no: number,
                            merged: closer.get("merged").and_then(Value::as_bool)?,
                        })
                    } else {
                        wit::Closer::ChangeElsewhere(wit::CloserChangeElsewhere {
                            project: name.to_string(),
                            item: number,
                            link: link_of(closer, "url")?.to_string(),
                        })
                    }
                }
                "Commit" => {
                    wit::Closer::Commit(text(closer, "oid").filter(|o| commit_ok(o))?.to_string())
                }
                // A board close, and every other kind the port has no
                // word for: a close, its closer the ports' `Unknown`,
                // "a closer this copy does not know". The document asks
                // these kinds nothing beside their type name, so this
                // is all the site gives, and the entry stands.
                _ => return Some(Some(wit::Closer::Unknown)),
            };
            Some(Some(closed))
        }
        Some(_) => None,
    }
}

/// What closed a ticket, from the one closing event the document keeps:
/// an open ticket was closed by no one and answers None for its closer
/// without refusing; a closed ticket must have the closes connection,
/// and its last node, a ClosedEvent, names the closer.
fn closes_closer(node: &Value, here: Option<u64>) -> Option<Option<wit::Closer>> {
    if open_of(text(node, "state")?)? {
        return Some(None);
    }
    let closes = node.get("closes").filter(|c| !c.is_null())?;
    let nodes = closes.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > 1 {
        return None;
    }
    match nodes.last() {
        None => Some(None),
        Some(event) if event.is_object() => {
            if text(event, "__typename")? != "ClosedEvent" {
                return None;
            }
            closer_of(event, actor_of(event), here)
        }
        Some(_) => None,
    }
}

/// The newest run of the two readings of an edit: the answer's own last
/// edit beside its editor, and the last title rename beside its actor,
/// the newer of the two; neither, when the site says the text was never
/// edited. An edit or a rename whose account the site no longer names is
/// its ghost's.
fn edited_of(node: &Value) -> Option<(Option<i64>, Option<wit_site::Account>)> {
    let edited = match node.get("lastEditedAt") {
        None | Some(Value::Null) => None,
        Some(at) => Some(from_iso(at.as_str()?)?),
    };
    let editor = match node.get("editor") {
        None | Some(Value::Null) => edited.map(|_| ghost()),
        Some(editor) => Some(account_of(editor)?),
    };
    let mut newest = (edited, editor);
    if let Some(renames) = node.get("renames").filter(|r| !r.is_null()) {
        let nodes = renames.get("nodes").and_then(Value::as_array)?;
        if let Some(last) = nodes.last() {
            if !last.is_object() {
                return None;
            }
            let at = from_iso(text(last, "createdAt")?)?;
            let by = match last.get("actor") {
                None | Some(Value::Null) => ghost(),
                Some(actor) => account_of(actor)?,
            };
            if newest.0.is_none_or(|seen| at > seen) {
                newest = (Some(at), Some(by));
            }
        }
    }
    Some(newest)
}

/// Whether a change can merge now, the site's two words read as the
/// ports' one: a conflict before every other reason, the site's not
/// worked it out as the unknown, and the rest of the standing table
/// beside it.
fn merge_state_of(mergeable: Option<&str>, status: Option<&str>) -> wit::Mergeable {
    use wit::{Mergeable, NotMergeable};
    match mergeable {
        Some("CONFLICTING") => Mergeable::No(NotMergeable::Conflict),
        Some("MERGEABLE") => match status {
            Some("CLEAN" | "HAS_HOOKS" | "UNSTABLE") => Mergeable::Yes,
            Some("BEHIND") => Mergeable::No(NotMergeable::Behind),
            Some("BLOCKED") => Mergeable::No(NotMergeable::Blocked),
            Some("DRAFT") => Mergeable::No(NotMergeable::Draft),
            Some("UNKNOWN") | None => Mergeable::Unknown,
            _ => Mergeable::No(NotMergeable::Unknown),
        },
        _ => Mergeable::Unknown,
    }
}

/// How an author stands to the project, from the relation word the site
/// records with an item (GraphQL's `authorAssociation`, REST's
/// `author_association`), as the factory reads it
/// (`port/code_host/change.rs`, `relation`). The one reader of the word
/// for every read that carries it: the issue read, the pull read and
/// the change and ticket digests (tehas-app/tehas-plugin-github#345).
/// A contributor, a first-time contributor, a first timer, none and a
/// mannequin are outside; a word this copy does not know is unknown,
/// which counts as none of these. No word at all is no relation, which
/// the callers keep apart: they read a word only where the site gives one.
pub(crate) fn relation_of(word: &str) -> wit::Relation {
    match word {
        "OWNER" => wit::Relation::Owner,
        "MEMBER" => wit::Relation::Member,
        "COLLABORATOR" => wit::Relation::Collaborator,
        "CONTRIBUTOR" | "FIRST_TIME_CONTRIBUTOR" | "FIRST_TIMER" | "NONE" | "MANNEQUIN" => {
            wit::Relation::Outside
        }
        _ => wit::Relation::Unknown,
    }
}

/// A change, read whole from the fields the pull documents select: its
/// number, title and link, its state with its merge or close time, its
/// head and base with their commits held to the port's rule, its author
/// and their relation, the fork and draft words, the merge state, its
/// marks, the blueprints it says it closes, its size and the newest of
/// its edits. `here` names the answered project, as in the digests.
pub(crate) fn pull_of(node: &Value, here: Option<u64>) -> Read<wit_site::ChangeDigest> {
    pull_with(node, here, false)
}

/// A change of a Bodies document (`PullsListBodies`, `PullsByNumberBodies`
/// and their viewer twins), read as [`pull_of`] reads it and its body
/// beside it, without the change's own markers, as the factory reads a
/// change's body (`markers::read` of the text as a text of the change).
/// The document selects the body and the site's type of it is a string
/// that is never null: a node without one is no answer of the document.
pub(crate) fn pull_with_body(node: &Value, here: Option<u64>) -> Read<wit_site::ChangeDigest> {
    pull_with(node, here, true)
}

/// An issue a change closes, as its blueprint: of the answered project by
/// its number, of another one by that project's name beside it.
pub(crate) fn closes_of(reference: &Value, here: Option<u64>) -> Option<wit::RefBlueprintNo> {
    let number = number_of(reference)?;
    let (id, name) = repo_of(reference)?;
    Some(if here.is_some() && id == here {
        wit::RefBlueprintNo::Here(number)
    } else {
        wit::RefBlueprintNo::Elsewhere(wit::RefBlueprintNoElsewhere {
            project: name.to_string(),
            item: number,
        })
    })
}

/// Whether a page is all of its list: a list cut past its page is not,
/// and a count that disagrees is no answer.
fn all_of(whole: Got<()>) -> Got<bool> {
    match whole {
        Ok(()) => Ok(true),
        Err(Unread::Cut) => Ok(false),
        Err(word) => Err(word),
    }
}

/// [`pull_of`] and [`pull_with_body`]: `bodies` says the document selects
/// the body. A change of links its page does not give, or of more labels
/// than the page holds, is read with those of the page and noted as not whole
/// ([`crate::change_links::noted`]).
fn pull_with(node: &Value, here: Option<u64>, bodies: bool) -> Read<wit_site::ChangeDigest> {
    let no = number_of(node)?;
    let title = text(node, "title")?.to_string();
    let link = link_of(node, "url")?.to_string();
    let state = match text(node, "state")? {
        "OPEN" => wit::ChangeState::Open,
        "MERGED" => wit::ChangeState::Merged(wit::ChangeStateMerged {
            at: from_iso(text(node, "mergedAt")?)?,
            by: match node.get("mergedBy") {
                None | Some(Value::Null) => None,
                Some(by) => Some(account_of(by)?),
            },
            commit: match node.get("mergeCommit") {
                None => return None,
                Some(Value::Null) => None,
                Some(commit) => Some(text(commit, "oid").filter(|o| commit_ok(o))?.to_string()),
            },
        }),
        "CLOSED" => wit::ChangeState::Closed(wit::ChangeStateClosed {
            at: from_iso(text(node, "closedAt")?)?,
        }),
        _ => return None,
    };
    let author = match node.get("author") {
        None | Some(Value::Null) => None,
        Some(a) => Some(account_of(a)?),
    };
    let author_relation = text(node, "authorAssociation").map(relation_of);
    let (labels, whole) = labels_given(node.get("labels").filter(|l| !l.is_null())?)?;
    let all_labels = take!(Some(all_of(whole)));
    let marks = labels
        .into_iter()
        .filter_map(|(name, _)| mark_of(name))
        .collect();
    let links = node
        .get("closingIssuesReferences")
        .filter(|c| !c.is_null())?;
    let total = links.get("totalCount").and_then(Value::as_u64)?;
    let mut closes = Vec::new();
    let nodes = links.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > CLOSING_PAGE {
        return None;
    }
    // More links than the site counts is no answer. One it gives as null, or
    // counts and does not give, is one this page is short of.
    if nodes.len() as u64 > total {
        return Some(Err(Unread::Inconsistent));
    }
    for reference in nodes.iter().filter(|node| !node.is_null()) {
        closes.push(closes_of(reference, here)?);
    }
    let all_links = closes.len() as u64 == total;
    crate::change_links::noted(
        &mut closes,
        (!all_links).then_some(total),
        !all_labels,
        here,
    );
    let size = match (
        u32_of(node, "changedFiles"),
        u32_of(node, "additions"),
        u32_of(node, "deletions"),
    ) {
        (Some(files), Some(added), Some(deleted)) => Some(wit::Size {
            files,
            added,
            deleted,
        }),
        _ => None,
    };
    let (edited, editor) = edited_of(node)?;
    // The body, without this change's own markers, and the blueprints it
    // says it closes, read from that text as the factory reads them
    // (port/code_host.rs:686-690, change.rs:112-114). Without bodies,
    // neither: no text was read.
    let (body, says_closes) = match bodies {
        false => (None, Vec::new()),
        true => {
            let raw = text(node, "body")?;
            let item = no.parse::<u64>().ok();
            let read = crate::reads_rest::read_markers_of(raw, item).0;
            let says = crate::closing::says_closes(&read)
                .into_iter()
                .map(|n| wit::RefBlueprintNo::Here(n.to_string()))
                .collect();
            (Some(read), says)
        }
    };
    Some(Ok(wit_site::ChangeDigest {
        no,
        title,
        state,
        head: text(node, "headRefName")?.to_string(),
        head_commit: text(node, "headRefOid")
            .filter(|o| commit_ok(o))?
            .to_string(),
        base: text(node, "baseRefName")?.to_string(),
        base_commit: text(node, "baseRefOid")
            .filter(|o| commit_ok(o))?
            .to_string(),
        author,
        author_relation,
        from_fork: node.get("isCrossRepository").and_then(Value::as_bool)?,
        draft: node.get("isDraft").and_then(Value::as_bool)?,
        merge_state: merge_state_of(
            node.get("mergeable").and_then(Value::as_str),
            node.get("mergeStateStatus").and_then(Value::as_str),
        ),
        marks,
        closes,
        says_closes,
        size,
        body,
        created: from_iso(text(node, "createdAt")?)?,
        updated: from_iso(text(node, "updatedAt")?)?,
        edited,
        editor,
        link,
    }))
}

/// The changes that closed a ticket: the merged changes of the answered
/// project the site lists, each read whole, held once by its number; a
/// change of another project is named there by its board, not here. A
/// connection of more changes than its page gives has the note of it behind
/// them ([`page_note`]).
fn merged_of(conn: &Value, here: Option<u64>) -> Read<Vec<wit_site::ChangeDigest>> {
    let mut kept = Vec::new();
    let mut seen: BTreeSet<u64> = BTreeSet::new();
    let note = take!(page_note(conn, here, CLOSED_BY_PAGE, "baseRepository"));
    for node in nodes_of(conn, CLOSED_BY_PAGE)? {
        if text(node, "state")? != "MERGED" {
            continue;
        }
        let base = node.get("baseRepository").filter(|b| b.is_object())?;
        if base.get("databaseId").and_then(Value::as_u64) != here {
            continue;
        }
        let number = node
            .get("number")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)?;
        if !seen.insert(number) {
            continue;
        }
        kept.push(take!(pull_of(node, here)));
    }
    kept.extend(note);
    Some(Ok(kept))
}

/// The changes that closed a ticket, of every state: the closers of the
/// answered project its board's closed and target documents answer with
/// (`closedByPullRequestsReferences`, closed pulls included), each read
/// whole as [`pull_of`] reads a change, in the order of their numbers
/// and never the same number twice. A closer of another project is no
/// closer this board lists and is left out. A connection the answer
/// cannot vouch whole is no answer: a count its nodes do not reach is
/// `Unread(Inconsistent)`, more changes than the connection's ten have the
/// note of it behind them ([`page_note`]), and a closer that does not read
/// whole is the item's own word.
fn closers_of(conn: &Value, here: Option<u64>) -> Read<Vec<wit_site::ChangeDigest>> {
    let nodes = nodes_of(conn, CLOSERS_PAGE)?;
    let note = take!(page_note(conn, here, CLOSERS_PAGE, "baseRepository"));
    let mut kept = Vec::new();
    let mut seen: BTreeSet<u64> = BTreeSet::new();
    for node in nodes {
        let base = node.get("baseRepository").filter(|b| b.is_object())?;
        if base.get("databaseId").and_then(Value::as_u64) != here {
            continue;
        }
        let number = node
            .get("number")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)?;
        if !seen.insert(number) {
            // The list named this change twice: the answer does not add
            // up, whatever the second copy says.
            return Some(Err(Unread::Inconsistent));
        }
        kept.push(take!(pull_of(node, here)));
    }
    kept.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
    kept.extend(note);
    Some(Ok(kept))
}

/// A ticket that closed, read whole: its digest (which may not be open),
/// its closing time, its closer, its count of parts and the merged
/// changes that closed it.
fn closed_ticket_of(node: &Value, here: Option<u64>) -> Read<wit_site::ClosedTicket> {
    let digest = take!(digest_of(node, here));
    if matches!(digest.state, wit::TicketState::Open) {
        return None;
    }
    let closed = from_iso(text(node, "closedAt")?)?;
    let closer = closes_closer(node, here)?;
    let part_count = u32_of(
        node.get("subIssues").filter(|s| !s.is_null())?,
        "totalCount",
    )?;
    let merged = take!(merged_of(
        node.get("closedByPullRequestsReferences")
            .filter(|r| !r.is_null())?,
        here,
    ));
    Some(Ok(wit_site::ClosedTicket {
        digest,
        closed,
        closer,
        part_count,
        merged,
    }))
}

/// The versions a userContentEdits connection gives, whole: the count
/// its nodes, none deleted, each with its time, its diff and its editor
/// (the site's ghost where it names nobody), and the text after each
/// read with the one marker rule. Oldest first, as the history is read.
fn versions_of(conn: &Value) -> Read<Vec<wit_site::Edit>> {
    let total = conn.get("totalCount").and_then(Value::as_u64)?;
    let nodes = conn.get("nodes").and_then(Value::as_array)?;
    if nodes.iter().any(|n| !n.is_object()) {
        return None;
    }
    // The page size is the host's, filled from the call's bound: a
    // larger count is the history cut past what the call took.
    if let Err(word) = counted(total, nodes.len(), None) {
        return Some(Err(word));
    }
    let mut edits = Vec::new();
    for node in nodes {
        if node.get("deletedAt").is_some_and(|d| !d.is_null()) {
            return None;
        }
        let diff = text(node, "diff")?;
        let at = from_iso(text(node, "editedAt")?)?;
        let by = match node.get("editor") {
            None | Some(Value::Null) => Some(ghost()),
            Some(editor) if editor.is_object() => Some(account_of(editor)?),
            Some(_) => return None,
        };
        let (after, markers) = crate::reads_rest::read_markers(diff);
        edits.push(wit_site::Edit {
            by,
            at,
            after,
            markers,
        });
    }
    edits.reverse();
    Some(Ok(edits))
}

/// Whether a comment node is the answered repository's own: the node
/// names its repository, and that repository's id is `here`, the id of
/// the answered repository. A global id names no repository, so a node
/// that names none, or another, is no comment of this project.
fn comment_is_here(node: &Value, here: &str) -> bool {
    node.get("repository")
        .and_then(|r| text(r, "id"))
        .is_some_and(|id| !id.is_empty() && id == here)
}

/// The comment node of a CommentsHistory answer, and its versions: an
/// IssueComment of the answered repository (`here`) with its id, its
/// history whole.
fn comment_of(node: &Value, here: &str) -> Read<(String, Vec<wit_site::Edit>)> {
    if !node.is_object() || text(node, "__typename")? != "IssueComment" {
        return None;
    }
    if !comment_is_here(node, here) {
        return None;
    }
    let id = text(node, "id").filter(|s| !s.is_empty())?.to_string();
    let edits = take!(versions_of(
        node.get("userContentEdits").filter(|c| !c.is_null())?
    ));
    Some(Ok((id, edits)))
}

/// The issue node of a BodiesHistory answer, and its versions: the
/// number it names, its creation stamp, and its history whole.
fn issue_of(node: &Value) -> Read<(String, Vec<wit_site::Edit>)> {
    let number = number_of(node)?;
    from_iso(text(node, "createdAt")?)?;
    let edits = take!(versions_of(
        node.get("userContentEdits").filter(|c| !c.is_null())?
    ));
    Some(Ok((number, edits)))
}

/// The ten aliased questions of a BodiesHistory answer, in the site's
/// order: an alias the answer leaves out was not asked; an alias the
/// site holds not cannot be named and is no answer for the whole read;
/// a node that reads whole gives Some and one that does not, None.
fn aliased_edits(answer: &Value) -> Option<Vec<(String, Got<wit_site::WholeEdit>)>> {
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let mut out = Vec::new();
    for digit in 0..10 {
        match repository.get(format!("s{digit}")) {
            None => {}
            Some(Value::Null) => return None,
            Some(node) if node.is_object() => {
                let number = number_of(node)?;
                out.push((number, worded(issue_of(node)).map(|(_, edits)| edits)));
            }
            Some(_) => return None,
        }
    }
    Some(out)
}

/// The last page of a list the document asks whole, `first` at a time:
/// the page info's word that nothing follows, and the nodes, each a whole
/// object, no more than `first`. A page that says more follows is cut.
pub(crate) fn last_page(conn: &Value, first: usize) -> Read<Vec<&Value>> {
    let page = conn.get("pageInfo").filter(|p| !p.is_null())?;
    let more = page.get("hasNextPage").and_then(Value::as_bool)?;
    let nodes = nodes_of(conn, first)?;
    if more {
        return Some(Err(Unread::Cut));
    }
    Some(Ok(nodes.iter().collect()))
}

/// One event of a history, read as the ports' happening, or dropped:
/// an event whose label no mark can have is dropped, never refused (a
/// name outside the rule is no label of ours); every other unreadable
/// word is the refusal. The twelve kinds the document selects, each with
/// its actor, its time and, where the document selects one, its ids.
pub(crate) fn event_of(
    node: &Value,
    milestone: Option<(u64, &str)>,
    here: Option<u64>,
) -> Option<Option<wit_site::TicketEvent>> {
    let by = actor_of(node);
    let at = match node.get("createdAt") {
        None | Some(Value::Null) => None,
        Some(at) => Some(from_iso(at.as_str()?)?),
    };
    let event_id = text(node, "id")
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut mark_id = None;
    let what = match text(node, "__typename")? {
        kind @ ("LabeledEvent" | "UnlabeledEvent") => {
            let label = node.get("label").filter(|l| l.is_object())?;
            let name = text(label, "name")?;
            mark_id = match label.get("id") {
                None | Some(Value::Null) => None,
                Some(id) => Some(id.as_str().filter(|s| !s.is_empty())?.to_string()),
            };
            let Some(mark) = mark_of(name) else {
                // An event whose label no mark can have is dropped,
                // never refused: a name outside the rule is no label of
                // ours, and the factory drops it with the same hand.
                return Some(None);
            };
            if kind == "LabeledEvent" {
                wit::Happened::Marked(mark)
            } else {
                wit::Happened::Unmarked(mark)
            }
        }
        kind @ ("AssignedEvent" | "UnassignedEvent") => {
            let assigned = match node.get("assignee").filter(|a| a.is_object()) {
                Some(a) if matches!(text(a, "__typename"), Some("User") | Some("Bot")) => {
                    account_of(a)
                }
                _ => None,
            };
            match (assigned, kind) {
                (Some(account), "AssignedEvent") => wit::Happened::Assigned(account),
                (Some(account), _) => wit::Happened::Unassigned(account),
                _ => wit::Happened::Unknown,
            }
        }
        "MilestonedEvent" => {
            let title = text(node, "milestoneTitle")?;
            match milestone.filter(|(_, held)| *held == title) {
                Some((number, _)) => wit::Happened::Targeted(Some(number.to_string())),
                None => wit::Happened::Unknown,
            }
        }
        "DemilestonedEvent" => {
            text(node, "milestoneTitle")?;
            wit::Happened::Targeted(None)
        }
        "RenamedTitleEvent" => wit::Happened::Retitled(wit::HappenedRetitled {
            from: text(node, "previousTitle")?.to_string(),
            to: text(node, "currentTitle")?.to_string(),
        }),
        "ClosedEvent" => {
            let reason = reason_of(text(node, "stateReason"));
            let closer = closer_of(node, actor_of(node), here)?;
            wit::Happened::Closed(wit::HappenedClosed { reason, closer })
        }
        "ReopenedEvent" => wit::Happened::Reopened,
        kind @ ("IssueTypeAddedEvent" | "IssueTypeChangedEvent") => {
            let _ = kind;
            let kind = match node.get("issueType") {
                None | Some(Value::Null) => wit_site::Kind::Unknown,
                Some(t) => kind_of(text(t, "name")?),
            };
            wit::Happened::Kind(Some(kind))
        }
        "IssueTypeRemovedEvent" => wit::Happened::Kind(None),
        kind @ ("BlockedByAddedEvent" | "BlockedByRemovedEvent") => {
            let blocking = match node.get("blockingIssue").filter(|b| !b.is_null()) {
                None => None,
                Some(b) if b.is_object() => Some(ref_item_of(b, here)?),
                Some(_) => return None,
            };
            match (blocking, kind) {
                (Some(on), "BlockedByAddedEvent") => wit::Happened::BlockerAdded(on),
                (Some(on), _) => wit::Happened::BlockerRemoved(on),
                _ => wit::Happened::Unknown,
            }
        }
        _ => wit::Happened::Unknown,
    };
    Some(Some(wit_site::TicketEvent {
        what,
        by,
        at,
        mark_id,
        event_id,
    }))
}

/// A removal after its addition: an unmarking, an unassignment and a
/// blocker removed stand after the events that did the same thing, in
/// one second, the removal second (the order the site's own list gives).
pub(crate) fn is_removal(what: &wit::Happened) -> bool {
    matches!(
        what,
        wit::Happened::Unmarked(_)
            | wit::Happened::Unassigned(_)
            | wit::Happened::BlockerRemoved(_)
    )
}

/// The item types of the history document's `$types`, each with the
/// kind of happening it gives, in the order the factory's GitHub port
/// lists them. The host fills `$types` from the call's `only` with the
/// same table; this copy refuses what no item type gives and keeps the
/// events of the kinds asked. The priority has no item type on GitHub,
/// and the unknown is one alone, a ticket's move into this project, which
/// the documents of a bare history do not select. An item of a listed type
/// the site leaves part of out (an account that is no user or bot, no
/// blocker, a milestone not the issue's now) reads as unknown too, and is
/// none of that kind ([`of_the_kinds`]).
const HISTORY_TYPES: [(wit_site::HappenedKind, &str); 15] = [
    (wit_site::HappenedKind::Marked, "LABELED_EVENT"),
    (wit_site::HappenedKind::Unmarked, "UNLABELED_EVENT"),
    (wit_site::HappenedKind::Assigned, "ASSIGNED_EVENT"),
    (wit_site::HappenedKind::Unassigned, "UNASSIGNED_EVENT"),
    (wit_site::HappenedKind::Targeted, "MILESTONED_EVENT"),
    (wit_site::HappenedKind::Targeted, "DEMILESTONED_EVENT"),
    (wit_site::HappenedKind::Retitled, "RENAMED_TITLE_EVENT"),
    (wit_site::HappenedKind::Closed, "CLOSED_EVENT"),
    (wit_site::HappenedKind::Reopened, "REOPENED_EVENT"),
    (wit_site::HappenedKind::Kind, "ISSUE_TYPE_ADDED_EVENT"),
    (wit_site::HappenedKind::Kind, "ISSUE_TYPE_CHANGED_EVENT"),
    (wit_site::HappenedKind::Kind, "ISSUE_TYPE_REMOVED_EVENT"),
    (
        wit_site::HappenedKind::BlockerAdded,
        "BLOCKED_BY_ADDED_EVENT",
    ),
    (
        wit_site::HappenedKind::BlockerRemoved,
        "BLOCKED_BY_REMOVED_EVENT",
    ),
    (wit_site::HappenedKind::Unknown, "TRANSFERRED_EVENT"),
];

/// The `__typename` of a ticket's move into this project.
const MOVED: &str = "TransferredEvent";

/// Whether the kinds asked name a ticket's move, which the documents
/// whose names end in `Moved` select beside the other item types.
pub fn asks_moves(mut kinds: impl Iterator<Item = wit_site::HappenedKind>) -> bool {
    kinds.any(|kind| kind == wit_site::HappenedKind::Unknown)
}

/// Whether an event of item type `typename` can be of a kind asked by
/// name: one read as unknown is, only where it is a ticket's move.
pub(crate) fn of_the_kinds(typename: &str, what: &wit::Happened) -> bool {
    typename == MOVED || !matches!(what, wit::Happened::Unknown)
}

/// The item types a history of the kinds in `only` asks, for None every
/// type a bare history selects, which a move is not. None where the
/// document cannot ask what `only` names: a kind no item type gives (the
/// priority), or no kind at all, which `$types` cannot say apart from
/// every type.
pub fn history_item_types(only: Option<&[wit_site::HappenedKind]>) -> Option<Vec<&'static str>> {
    let Some(only) = only else {
        return Some(
            HISTORY_TYPES
                .iter()
                .filter(|(kind, _)| *kind != wit_site::HappenedKind::Unknown)
                .map(|(_, item)| *item)
                .collect(),
        );
    };
    if only.is_empty()
        || !only
            .iter()
            .all(|kind| HISTORY_TYPES.iter().any(|(k, _)| k == kind))
    {
        return None;
    }
    Some(
        HISTORY_TYPES
            .iter()
            .filter(|(kind, _)| only.contains(kind))
            .map(|(_, item)| *item)
            .collect(),
    )
}

/// The kind of a happening as read: each happening is the kind of its
/// own name, and the unknown is the unknown kind.
pub fn kind_of_happening(what: &wit::Happened) -> wit_site::HappenedKind {
    use wit_site::HappenedKind as K;
    match what {
        wit::Happened::Marked(_) => K::Marked,
        wit::Happened::Unmarked(_) => K::Unmarked,
        wit::Happened::Kind(_) => K::Kind,
        wit::Happened::Priority(_) => K::Priority,
        wit::Happened::BlockerAdded(_) => K::BlockerAdded,
        wit::Happened::BlockerRemoved(_) => K::BlockerRemoved,
        wit::Happened::Assigned(_) => K::Assigned,
        wit::Happened::Unassigned(_) => K::Unassigned,
        wit::Happened::Targeted(_) => K::Targeted,
        wit::Happened::Retitled(_) => K::Retitled,
        wit::Happened::Closed(_) => K::Closed,
        wit::Happened::Reopened => K::Reopened,
        wit::Happened::Unknown => K::Unknown,
    }
}

/// The `__typename` of the nodes of an item type: `CLOSED_EVENT` is
/// `ClosedEvent`, each word capitalised and joined.
pub fn typename_of(item: &str) -> String {
    item.split('_')
        .map(|word| {
            let mut letters = word.chars();
            match letters.next() {
                Some(first) => first
                    .to_uppercase()
                    .chain(letters.flat_map(char::to_lowercase))
                    .collect::<String>(),
                None => String::new(),
            }
        })
        .collect()
}

/// A history page read with the `__typename` of each event's node beside
/// it, so a read with `only` can keep the events of the item types and
/// the kinds it asked alone, and with the number of the issue the site
/// answered, so the read can hold it to the number asked.
pub struct TypedHistory {
    /// The number of the issue the page is of.
    pub number: u64,
    /// Each event, with the item type's `__typename` it was read from.
    pub events: Vec<(String, wit_site::TicketEvent)>,
    /// The cursor to read on from, where the page says more follows.
    pub next: Option<String>,
}

/// The history read (`IssueEvents`) with each event's `__typename`, as
/// [`history`] reads it.
pub fn history_typed(body: &[u8]) -> Got<TypedHistory> {
    history_numbered(body)?.1
}

/// The history read (`IssueEvents`) as [`history_typed`] reads it, the
/// number of the issue the site answered beside its page or its own
/// word.
pub fn history_numbered(body: &[u8]) -> Held<u64, TypedHistory> {
    history_of(body).ok_or(Unread::Malformed)
}

/// The history read (`IssueEvents`): the ticket's events, oldest first
/// as the site lists them, the three of one second put additions first,
/// an event whose label no mark can have dropped, and a node the site
/// holds not skipped. A page that says more follows must give the cursor
/// to read on from (the recent tags' precedent); a last page is the
/// whole of what the one answer saw.
pub fn history(body: &[u8]) -> Got<wit_site::TookTicketEvent> {
    let typed = history_typed(body)?;
    Ok(wit_site::TookTicketEvent {
        items: typed.events.into_iter().map(|(_, event)| event).collect(),
        more: typed.next.is_some(),
    })
}

/// The history answer read, the issue's number first; None where no
/// issue's number reads.
fn history_of(body: &[u8]) -> Option<(u64, Got<TypedHistory>)> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issue = repository.get("issue").filter(|i| i.is_object())?;
    let number = positive_number(issue)?;
    let page = events_of(issue, number, here).ok_or(Unread::Malformed);
    Some((number, page))
}

/// The cursor a page read forward names to read on from, None where it
/// says nothing follows: a page that says more follows and names none is
/// no answer.
fn next_of(page: &Value) -> Option<Option<String>> {
    if !page.get("hasNextPage").and_then(Value::as_bool)? {
        return Some(None);
    }
    Some(Some(page.get("endCursor")?.as_str()?.to_string()))
}

/// The events of the one issue of a history answer, numbered `number`.
fn events_of(issue: &Value, number: u64, here: Option<u64>) -> Option<TypedHistory> {
    let milestone = match issue.get("milestone") {
        None | Some(Value::Null) => None,
        Some(m) => Some((
            m.get("number").and_then(Value::as_u64).filter(|n| *n > 0)?,
            text(m, "title")?,
        )),
    };
    let events = issue.get("events").filter(|e| !e.is_null())?;
    let page = events.get("pageInfo").filter(|p| !p.is_null())?;
    let next = next_of(page)?;
    let nodes = events.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > ONE_PAGE {
        return None;
    }
    let mut items = Vec::new();
    for node in nodes {
        if node.is_null() {
            continue;
        }
        if !node.is_object() {
            return None;
        }
        match event_of(node, milestone, here) {
            Some(Some(event)) => items.push((text(node, "__typename")?.to_string(), event)),
            Some(None) => {}
            None => return None,
        }
    }
    items.sort_by(|(_, a), (_, b)| {
        a.at.cmp(&b.at)
            .then_with(|| is_removal(&a.what).cmp(&is_removal(&b.what)))
    });
    Some(TypedHistory {
        number,
        events: items,
        next,
    })
}

/// The nodes answer of the CommentsHistory document: the data node's
/// nodes array, with every null vouched by its own errors entry naming
/// that index (the shape of a deliberate `nodes: [.., null]` with a
/// `NOT_FOUND` per missing id). A body whose errors name anything other
/// than a null node is no answer at all: only a missing node may carry
/// an error, and an erroring non-null node is the whole read refused.
fn nodes_answer(body: &[u8]) -> Option<(String, Vec<Value>)> {
    let mut whole: Value = serde_json::from_slice(body).ok()?;
    let answer = whole.as_object_mut()?;
    let data = answer.get_mut("data").filter(|d| !d.is_null())?;
    let repository = data.get("repository").filter(|r| r.is_object())?;
    let here = text(repository, "id")
        .filter(|i| !i.is_empty())?
        .to_string();
    // The nodes leave the tree by ownership: the vendored serde_json
    // holds no into_array, so the object arm lifts the array out.
    let nodes = match data.as_object_mut()?.remove("nodes") {
        Some(Value::Array(nodes)) => nodes,
        _ => return None,
    };
    let errors = match answer.get("errors") {
        None | Some(Value::Null) => Vec::new(),
        Some(errors) => errors.as_array()?.to_vec(),
    };
    for (index, node) in nodes.iter().enumerate() {
        if node.is_null() {
            let named = errors.iter().any(|error| {
                error
                    .get("path")
                    .and_then(Value::as_array)
                    .is_some_and(|path| {
                        path.len() == 2
                            && path[0].as_str() == Some("nodes")
                            && path[1].as_u64() == Some(index as u64)
                    })
            });
            if !named {
                return None;
            }
        }
    }
    let named_all = errors.iter().all(|error| {
        error
            .get("path")
            .and_then(Value::as_array)
            .is_some_and(|path| {
                path.len() == 2
                    && path[0].as_str() == Some("nodes")
                    && path[1]
                        .as_u64()
                        .is_some_and(|i| (i as usize) < nodes.len() && nodes[i as usize].is_null())
            })
    });
    if !named_all {
        return None;
    }
    Some((here, nodes))
}

/// The note edits read (`CommentsHistory`): the whole edit history of the
/// one comment the site answered, oldest first. The nodes must be the one
/// comment the read asked for; a history that may hold more, a deleted
/// version, a node that is no comment and a comment of another
/// repository are no answer.
pub fn note_edits(body: &[u8]) -> Got<wit_site::WholeEdit> {
    worded(note_edits_of(body))
}

/// The note edits answer read.
fn note_edits_of(body: &[u8]) -> Read<wit_site::WholeEdit> {
    let (here, nodes) = nodes_answer(body)?;
    let mut read: Option<wit_site::WholeEdit> = None;
    for node in nodes {
        match node {
            Value::Null => {}
            comment => {
                if read.is_some() {
                    return None;
                }
                read = Some(take!(comment_of(&comment, &here)).1);
            }
        }
    }
    read.map(Ok)
}

// --------------------------------- the by-number comment edits document

/// What one page of the by-number comment edits document
/// (`IssueCommentEdits`) says of the one comment it holds: its database
/// id, its last editor with the stamp of the last edit (neither where
/// the site says it was never edited), and its versions connection as
/// the answer gives it.
pub struct EditsNode {
    /// The comment's database id; a node that names none is no answer.
    pub id: u64,
    /// Who last edited it, None where the site says it was never
    /// edited, and the site's ghost where the editor deleted their
    /// account (the answer names the last edit and withholds the
    /// editor: the editor gone, not an answer at odds with itself).
    pub editor: Option<wit_site::Account>,
    /// The stamp of the last edit, None where the site says it was
    /// never edited.
    pub last_edited: Option<wit_site::At>,
    /// The comment's `userContentEdits` connection, as the answer gives
    /// it: read whole only where a read asks this comment's history.
    pub versions: Value,
}

/// One page of the by-number comment edits document: the nodes the page
/// holds and the page marks the walk carries.
pub struct EditsPage {
    /// The comments of the page, in the site's order.
    pub nodes: Vec<EditsNode>,
    /// Whether the site says more comments follow this page.
    pub more: bool,
    /// The mark of the next page, None where the site gives none.
    pub next: Option<String>,
}

/// One page of the by-number comment edits document: the comments
/// connection of the issue or change the number names, each node read
/// as [`EditsNode`] reads it. None is the site holding no issue or
/// change of that number; a connection that does not read as the
/// document gives it is `Unread(Malformed)`. Every node is held to
/// its words together; the marked search's own walk holds only the one
/// node it asks, by `edits_page_of_note`.
pub fn edits_page(body: &[u8]) -> Got<Option<EditsPage>> {
    worded(edits_page_of(body, Judge::All))
}

/// One page of the by-number comment edits document judged for the
/// one comment a marked search is about (tehas-app/tehas-plugin-github#196,
/// the ruling that a stranger's edit may not stop the search): the
/// node of `ours` alone is held to its words together, so an answer
/// that gives an edit time and withholds the editor on any other node
/// (a deleted account's note) means nothing, while the same on the
/// node asked is `Unread(Inconsistent)` and the caller refuses.
pub(crate) fn edits_page_of_note(body: &[u8], ours: u64) -> Got<Option<EditsPage>> {
    worded(edits_page_of(body, Judge::Note(ours)))
}

/// One page of the by-number comment edits document read by the
/// touched walk for the comments it asked (tehas-app/tehas-plugin-github#133):
/// the nodes of `asked` alone are held
/// to their words together, so a ghost editor on a comment the read
/// did not ask — a deleted account's note on the same page — means
/// nothing. An asked node that names an edit time and withholds the
/// editor stands readable: it is that comment's own word, and the
/// walk's caller tells it as made by the site's account for nobody.
pub(crate) fn edits_page_walk(body: &[u8], asked: &[u64]) -> Got<Option<EditsPage>> {
    worded(edits_page_of(body, Judge::Asked(asked)))
}

/// Who a page of the by-number document holds to its words together:
/// every node, the one node of a marked search, or the nodes the
/// touched walk asked, the last lenient for the asked node that names
/// an edit time and withholds the editor, which the walk itself turns
/// into the site's ghost (tehas-app/tehas-plugin-github#133).
enum Judge<'a> {
    All,
    Note(u64),
    Asked(&'a [u64]),
}

/// The by-number page answer read, None where it does not read as the
/// document gives it. `judge` says whose words must stand together.
fn edits_page_of(body: &[u8], judge: Judge<'_>) -> Read<Option<EditsPage>> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let item = match repository.get("issueOrPullRequest") {
        None | Some(Value::Null) => return Some(Ok(None)),
        Some(item) if item.is_object() => item,
        Some(_) => return None,
    };
    let conn = item.get("comments").filter(|c| !c.is_null())?;
    let nodes = nodes_of(conn, ONE_PAGE)?;
    let page = conn.get("pageInfo").filter(|p| p.is_object())?;
    let more = page.get("hasNextPage").and_then(Value::as_bool)?;
    let next = match page.get("endCursor") {
        None | Some(Value::Null) => None,
        Some(cursor) => Some(cursor.as_str().filter(|c| !c.is_empty())?.to_string()),
    };
    let mut read = Vec::with_capacity(nodes.len());
    for node in nodes {
        let id = node.get("databaseId").and_then(Value::as_u64)?;
        let last_edited = match node.get("lastEditedAt") {
            None | Some(Value::Null) => None,
            Some(at) => Some(from_iso(at.as_str()?)?),
        };
        let mut editor = match node.get("editor") {
            None | Some(Value::Null) => None,
            Some(editor) if editor.is_object() => Some(account_of(editor)?),
            Some(_) => return None,
        };
        // The site says a comment was edited by its editor and its last
        // edit together: an answer that gives one and withholds the
        // other disagrees with itself. The marked search judges only
        // the node it asks (tehas-app/tehas-plugin-github#196), the
        // touched walk only the nodes it asked
        // (tehas-app/tehas-plugin-github#133), so a stranger's note
        // edited by a deleted account means nothing to them; every
        // other reader of this page holds every node to its words.
        // The walk takes an asked node's edit time with no editor as
        // that comment's own word: the walk tells it as the site's ghost.
        // A judged node with the same shape is a deleted account too,
        // and reads as the site's ghost, the same word the histories
        // give it: an edit time the editor cannot vouch for is the
        // editor gone, not an answer that disagrees with itself. The
        // reverse shape — an editor with no edit time — stays the
        // disagreement it always was.
        let judged = match &judge {
            Judge::All => true,
            Judge::Note(ours) => id == *ours,
            Judge::Asked(ids) => ids.contains(&id),
        };
        if last_edited.is_some() != editor.is_some() && judged {
            if last_edited.is_some() {
                if !matches!(judge, Judge::Asked(_)) {
                    editor = Some(ghost());
                }
            } else {
                return Some(Err(Unread::Inconsistent));
            }
        }
        let versions = node
            .get("userContentEdits")
            .filter(|c| !c.is_null())?
            .clone();
        read.push(EditsNode {
            id,
            editor,
            last_edited,
            versions,
        });
    }
    Some(Ok(Some(EditsPage {
        nodes: read,
        more,
        next,
    })))
}

/// How the versions of a comment's edit history answer for its last
/// edit (tehas-app/tehas-plugin-github#133). `Held` is a version
/// stamped at the last edit carrying the page's own words; `Suspect`
/// is words that disagree, judged once more by the read together with
/// the page; `Refuse` is a shape that answers no editor: no version
/// stands stamped at the last edit, or the only such version is
/// deleted, or names no body.
pub(crate) enum Hold {
    Held,
    Suspect,
    Refuse,
}

/// One version of a comment's edit history as the hold reads it: the
/// raw text the site wrote (markers and all, for the markers are the
/// very thing a program trusts), whether it stands deleted, and the
/// account it names, the site's ghost where it names nobody.
struct StampVer<'a> {
    diff: Option<&'a str>,
    deleted: bool,
    editor: Option<wit_site::Account>,
}

/// Whether every version that stands of a last second names the account the
/// comment's own edit names: all stand, and all say the same (the
/// shapes where they do not answer no single editor;
/// tehas-app/tehas-plugin-github#133).
fn same_editor(vers: &[&StampVer<'_>], editor: &wit_site::Account) -> bool {
    vers.iter().all(|v| {
        v.editor
            .as_ref()
            .is_some_and(|e| e.login == editor.login && e.id == editor.id && e.kind == editor.kind)
    })
}

/// Whether a `userContentEdits` connection holds no version at all.
pub(crate) fn versions_holds_none(conn: &Value) -> bool {
    let nodes = conn.get("nodes").and_then(Value::as_array);
    nodes.is_none_or(|nodes| nodes.is_empty())
}

/// The hold of the touched walk, over the versions of a comment's
/// `userContentEdits` connection (tehas-app/tehas-plugin-github#133).
/// The newest version is the one whose `editedAt` IS the comment's
/// last edit `last`, never a place in the list: the site lists the
/// newest version FIRST (`versions_of` reverses the answer to give
/// oldest first) and within one second the order is all there is. The
/// hold is the whole text of that version as the site wrote it, our
/// markers and all, against the raw body the page gave before it was
/// read, carriage returns dropped on both sides: a page holding one
/// marker more than the newest version is words that disagree with
/// themselves, and the text with the markers taken out would call the
/// two the same. No version stands stamped at the last edit, or the
/// only such version is deleted or names no body: the shapes that
/// answer no editor, refused. A version that names nobody is held to the
/// site's ghost, as `versions_of` names it; a deleted version answers
/// no editor and no text. The one version stamped there must name
/// the account the comment's own edit names, as in the shapes of more:
/// a version naming another account is words that disagree with
/// themselves, suspect whatever text they carry. More than one stands
/// stamped there, as two edits of one second leave: the editor counts
/// only where all that stand name the account the comment's edit names,
/// and the page's words are the words of one of them; else the answer
/// is suspect. So is a connection that holds more versions than it gives
/// where every one it gives is of the last second.
pub(crate) fn newest_holds(
    conn: &Value,
    last: i64,
    editor: &wit_site::Account,
    page_raw: Option<&str>,
) -> Hold {
    let Some(page) = page_raw.map(|r| r.replace('\r', "")) else {
        return Hold::Refuse;
    };
    let Some(nodes) = conn.get("nodes").and_then(Value::as_array) else {
        return Hold::Refuse;
    };
    let mut stamped: Vec<StampVer<'_>> = Vec::new();
    for node in nodes {
        let Some(at) = node
            .get("editedAt")
            .and_then(Value::as_str)
            .and_then(from_iso)
        else {
            continue;
        };
        if at != last {
            continue;
        }
        stamped.push(StampVer {
            diff: text(node, "diff").filter(|d| !d.is_empty()),
            deleted: node.get("deletedAt").is_some_and(|d| !d.is_null()),
            editor: match node.get("editor") {
                None | Some(Value::Null) => Some(ghost()),
                Some(account) if account.is_object() => account_of(account),
                Some(_) => return Hold::Suspect,
            },
        });
    }
    if stamped.is_empty() {
        return Hold::Refuse;
    }
    // An answer that holds the newest versions alone, all of the last
    // second: an older one of that second may stand past them, unseen.
    let total = conn.get("totalCount").and_then(Value::as_u64);
    if stamped.len() == nodes.len() && total.is_some_and(|total| total > nodes.len() as u64) {
        return Hold::Suspect;
    }
    let live: Vec<&StampVer<'_>> = stamped
        .iter()
        .filter(|v| !v.deleted && v.diff.is_some())
        .collect();
    if live.is_empty() {
        return Hold::Refuse;
    }
    if stamped.len() == 1 {
        return match live[0].diff {
            Some(diff) if diff.replace('\r', "") == page && same_editor(&live, editor) => {
                Hold::Held
            }
            _ => Hold::Suspect,
        };
    }
    if !same_editor(&live, editor) {
        return Hold::Suspect;
    }
    if live
        .iter()
        .any(|v| v.diff.is_some_and(|d| d.replace('\r', "") == page))
    {
        Hold::Held
    } else {
        Hold::Suspect
    }
}

/// The note edits read's answer of one page: the comment's whole
/// history, oldest first, where this page answers the comment `asked`;
/// None where the page holds it not. The page's own words hold the
/// history to the comment: the newest version stands stamped at the
/// last edit, an answer that says never edited holds no versions, and
/// an answer that says edited holds none is no answer; a history past
/// the hundred the document holds is the ports' cut, and the page's
/// own versions word is the read's own.
pub fn note_edits_history(page: &EditsPage, asked: u64) -> Option<Got<wit_site::WholeEdit>> {
    let node = page.nodes.iter().find(|n| n.id == asked)?;
    let edits = worded(versions_of(&node.versions));
    Some(match edits {
        Err(word) => Err(word),
        Ok(edits) => match (&node.last_edited, edits.last()) {
            (None, None) => Ok(edits),
            (Some(at), Some(newest)) if newest.at == *at => Ok(edits),
            _ => Err(Unread::Inconsistent),
        },
    })
}

/// The body edits read (`BodiesHistory`): the whole edit history of the
/// one blueprint the read asked for, oldest first. The answer must hold
/// exactly one of the ten aliases: none is no answer, and two name no
/// single asked blueprint.
pub fn body_edits(body: &[u8]) -> Got<wit_site::WholeEdit> {
    body_edits_numbered(body)?.1
}

/// The body edits read (`BodiesHistory`) as [`body_edits`] reads it,
/// the number of the one blueprint the site answered beside its history
/// or its own word.
pub fn body_edits_numbered(body: &[u8]) -> Held<u64, wit_site::WholeEdit> {
    let mut asked = data(body)
        .as_ref()
        .and_then(aliased_edits)
        .ok_or(Unread::Malformed)?;
    if asked.len() != 1 {
        return Err(Unread::Malformed);
    }
    let (number, edits) = asked.pop().ok_or(Unread::Malformed)?;
    let number = number.parse::<u64>().map_err(|_| Unread::Malformed)?;
    Ok((number, edits))
}

/// The batch body edits read (`BodiesHistory`): each alias's slot, the
/// node's number and its history as the single read gives it; a node
/// whose history does not read whole carries its word, alone.
pub fn body_edits_of(body: &[u8]) -> Got<Vec<Slot<wit_site::WholeEdit>>> {
    aliased(body, |node, _| {
        issue_of(node).map(|read| read.map(|(_, edits)| edits))
    })
}

/// The blockers read (`IssueBlockersCounted`): what the ticket waits on, whole:
/// the count its nodes, each a change or ticket named here or there,
/// with its state, the site's word for a merged change held as merged.
pub fn blockers(body: &[u8]) -> Got<wit_site::WholeBlocker> {
    blockers_numbered(body)?.1
}

/// The blockers read (`IssueBlockersCounted`) as [`blockers`] reads it, the
/// number of the issue the site answered beside its blockers or its own
/// word.
pub fn blockers_numbered(body: &[u8]) -> Held<u64, wit_site::WholeBlocker> {
    blockers_answer(body).ok_or(Unread::Malformed)
}

/// The blockers answer read, the issue's number first.
fn blockers_answer(body: &[u8]) -> Option<(u64, Got<wit_site::WholeBlocker>)> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issue = repository.get("issue").filter(|i| i.is_object())?;
    let number = positive_number(issue)?;
    Some((number, worded(blocked_by_of(issue, here))))
}

/// What the one issue of a blockers answer waits on, whole, and what of it
/// the answer names not ([`with_unseen_blockers`]).
fn blocked_by_of(issue: &Value, here: Option<u64>) -> Read<wit_site::WholeBlocker> {
    let mut out = Vec::new();
    for node in take!(whole_nodes(
        issue.get("blockedBy").filter(|b| !b.is_null())?,
        ONE_PAGE
    )) {
        let on = ref_item_of(node, here)?;
        let state = match text(node, "state")? {
            "OPEN" => wit::BlockerState::Open,
            "CLOSED" => wit::BlockerState::Closed,
            "MERGED" => wit::BlockerState::Merged,
            _ => return None,
        };
        out.push(wit_site::Blocker { on, state });
    }
    Some(with_unseen_blockers(out, take!(open_blockers(issue))))
}

/// The parts read (`IssuePartsCounted`): the ticket's parts, whole: the count
/// its nodes, the page info saying nothing follows, each part named here
/// or there with its open word.
pub fn parts(body: &[u8]) -> Got<wit_site::WholePart> {
    parts_numbered(body)?.1
}

/// The parts read (`IssuePartsCounted`) as [`parts`] reads it, the number of
/// the issue the site answered beside its parts or its own word.
pub fn parts_numbered(body: &[u8]) -> Held<u64, wit_site::WholePart> {
    parts_answer(body).ok_or(Unread::Malformed)
}

/// The parts answer read, the issue's number first.
fn parts_answer(body: &[u8]) -> Option<(u64, Got<wit_site::WholePart>)> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issue = repository.get("issue").filter(|i| i.is_object())?;
    let number = positive_number(issue)?;
    Some((number, worded(parts_of(issue, here))))
}

/// One page of a ticket's walked connection, the parts today, and the
/// walk would take any other connection of a ticket that speaks the
/// same page words: the number of the issue the answer answers, the
/// count, page word and cursor of the walked connection, and each
/// node's value beside the word that holds it to once across the
/// pages: the project the node names and its own number.
#[derive(Debug)]
pub struct TicketPage<V> {
    /// The number of the issue the answer answers.
    pub number: u64,
    /// The count, page word and cursor of the walked connection.
    pub page: PageWord,
    /// Each node: its holding word, and the value, or the word for
    /// why the node is no value.
    pub items: Vec<(String, Got<V>)>,
    /// How many open ones the summary beside the connection counts, of the
    /// whole list and not of this page.
    pub open: u64,
}

/// One page of a ticket's walked connection: the field of the answered
/// issue the document walks, the reader of the summary beside it and the
/// node reader the caller gives.
fn ticket_page<V>(
    body: &[u8],
    field: &str,
    summary: fn(&Value) -> Read<u64>,
    node: fn(&Value, Option<u64>) -> Read<V>,
) -> Read<TicketPage<V>> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = repository.get("databaseId").and_then(Value::as_u64)?;
    let issue = repository.get("issue").filter(|i| i.is_object())?;
    let number = positive_number(issue)?;
    let conn = issue.get(field).filter(|c| !c.is_null())?;
    let page = page_words(conn)?;
    let mut items = Vec::new();
    for item in nodes_of(conn, ONE_PAGE)? {
        let word = format!(
            "{}/{}",
            item.get("repository")
                .and_then(|r| r.get("nameWithOwner"))
                .and_then(Value::as_str)
                .unwrap_or_default(),
            item.get("number")
                .and_then(Value::as_u64)
                .unwrap_or_default(),
        );
        match node(item, Some(here)) {
            Some(read) => items.push((word, read)),
            None => return Some(Err(Unread::Malformed)),
        }
    }
    let open = take!(summary(issue));
    Some(Ok(TicketPage {
        number,
        page,
        items,
        open,
    }))
}

/// One page of the parts read (`IssuePartsCounted`).
pub fn parts_page(body: &[u8]) -> Got<TicketPage<wit_site::Part>> {
    worded(ticket_page(body, "subIssues", open_parts, part_node))
}

/// The nodes of a search answer, with how many raw nodes it gave: more
/// raw nodes than a page of the search holds is no answer the document
/// gives, counted before anything is dropped; then items that are no
/// issue (they carry no number, the site spreading only over Issues) are
/// skipped, a null item is the site's absence and is skipped, and any
/// other node must read, and a kept node that names a project must name
/// it whole (the document selects the block; the digest carries no word
/// for it, so it is read for its shape alone). The raw count is held to
/// the call's own `first` by the handle.
fn search_nodes(answer: &Value) -> Option<(Vec<&Value>, bool, usize)> {
    let search = answer.get("search").filter(|s| !s.is_null())?;
    let page = search.get("pageInfo").filter(|p| !p.is_null())?;
    let more = page.get("hasNextPage").and_then(Value::as_bool)?;
    let nodes = search.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > ONE_PAGE {
        return None;
    }
    let mut kept = Vec::new();
    for node in nodes {
        if node.is_null() {
            continue;
        }
        if !node.is_object() {
            return None;
        }
        if node.get("number").is_some() {
            may_read_repository(node)?;
            kept.push(node);
        }
    }
    Some((kept, more, nodes.len()))
}

/// The recent and the search reads (`SearchIssues`): the first digests of
/// the search, with whether the site holds more, which is the page
/// info's word. A node of another kind is no item of this read and is
/// skipped; a digest that cannot be read whole is no answer.
pub fn recent(body: &[u8]) -> Got<wit_site::TookTicketDigest> {
    recent_given(body).map(|(took, _)| took)
}

/// The recent and the search reads beside how many raw nodes the search
/// gave, which the handle holds to the call's `first`.
pub fn recent_given(body: &[u8]) -> Got<(wit_site::TookTicketDigest, usize)> {
    worded(recent_answer(body))
}

/// The search answer read.
fn recent_answer(body: &[u8]) -> Read<(wit_site::TookTicketDigest, usize)> {
    let answer = data(body)?;
    let (nodes, more, given) = search_nodes(&answer)?;
    let mut items = Vec::with_capacity(nodes.len());
    for node in nodes {
        // A search names no one project of its own: each hit names the one
        // it is of, and a parent in that one is no other project's.
        let here = repo_of(node).and_then(|(id, _)| id);
        items.push(take!(digest_of(node, here)));
    }
    Some(Ok((wit_site::TookTicketDigest { items, more }, given)))
}

/// The blueprint search read (`SearchIssues`): the first hits of the
/// search, each its number, its title and its open word.
pub fn blueprint_hits(body: &[u8]) -> Got<wit_site::TookBlueprintHit> {
    blueprint_hits_given(body).map(|(took, _)| took)
}

/// The blueprint search read beside how many raw nodes the search gave,
/// which the handle holds to the call's `first`.
pub fn blueprint_hits_given(body: &[u8]) -> Got<(wit_site::TookBlueprintHit, usize)> {
    blueprint_hits_of(body).ok_or(Unread::Malformed)
}

/// The blueprint hits answer read, None where it does not parse.
fn blueprint_hits_of(body: &[u8]) -> Option<(wit_site::TookBlueprintHit, usize)> {
    let answer = data(body)?;
    let (nodes, more, given) = search_nodes(&answer)?;
    let items = nodes
        .iter()
        .map(|node| {
            Some(wit_site::BlueprintHit {
                no: number_of(node)?,
                title: text(node, "title")?.to_string(),
                open: open_of(text(node, "state")?)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((wit_site::TookBlueprintHit { items, more }, given))
}

/// The closed-since read (`ClosedSince`): the tickets closed since the
/// time the host filled, whole: the page info saying nothing follows,
/// each one closed, its closing time, its closer, its count of parts and
/// the merged changes that closed it.
pub fn closed_since(body: &[u8]) -> Got<wit_site::WholeClosedTicket> {
    worded(closed_since_answer(body))
}

/// The closed-since answer read.
fn closed_since_answer(body: &[u8]) -> Read<wit_site::WholeClosedTicket> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let mut out = Vec::new();
    for node in take!(last_page(issues, CLOSED_PAGE)) {
        out.push(take!(closed_ticket_of(node, here)));
    }
    Some(Ok(out))
}

/// The kinds read (`IssueTypes`): the types of ticket the site holds,
/// whole and in its order: a type the ports carry not is dropped, and a
/// type named twice is no answer.
pub fn kinds(body: &[u8]) -> Got<wit_site::WholeKind> {
    worded(kinds_answer(body))
}

/// The kinds answer read.
fn kinds_answer(body: &[u8]) -> Read<wit_site::WholeKind> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let nodes = take!(last_page(
        repository.get("issueTypes").filter(|t| !t.is_null())?,
        ONE_PAGE
    ));
    let mut names: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for node in nodes {
        let name = text(node, "name")?;
        if !names.insert(name) {
            return Some(Err(Unread::Inconsistent));
        }
        let kind = kind_of(name);
        if !matches!(kind, wit_site::Kind::Unknown) {
            out.push(kind);
        }
    }
    Some(Ok(out))
}

/// The mark one node of a labels connection holds: the word that it
/// holds none of ours where its name no mark can have, the held mark
/// where the node stands whole, and the word for why it is no value:
/// the id it keeps through a rename, the name as the site spells it,
/// and the time it was made where the site gives one, in the site's own
/// shape (both documents of the marks select it).
fn mark_held_of(node: &Value) -> Read<Option<wit_site::MarkHeld>> {
    let id = text(node, "id").filter(|s| !s.is_empty())?;
    let Some(mark) = mark_of(text(node, "name")?) else {
        return Some(Ok(None));
    };
    Some(Ok(Some(wit_site::MarkHeld {
        mark,
        id: id.to_string(),
        created: may_read_time(node, "createdAt")?,
    })))
}

/// One page of the walked marks (`LabelsWithIds`, and its twin
/// `LabelsHeld` beside the same connection): the held marks the page
/// gives beside the count, page word and cursor of the walked
/// connection. A label without an id, a name the site spells in no
/// word at all, and a page giving more nodes than the document's own
/// hundred are no answer the page can give.
#[derive(Debug)]
pub struct MarksPage {
    /// The count, page word and cursor of the walked connection.
    pub page: PageWord,
    /// Each node's held mark; a node whose name no mark can have holds
    /// none of ours and stands as none. The connection's count counts
    /// every node, so the walk counts these.
    pub nodes: Vec<Option<wit_site::MarkHeld>>,
}

/// One page of the marks walk (`LabelsWithIds`).
pub fn marks_page(body: &[u8]) -> Got<MarksPage> {
    worded(marks_page_answer(body))
}

/// The marks page read, None where it does not parse.
fn marks_page_answer(body: &[u8]) -> Read<MarksPage> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let labels = repository.get("labels").filter(|l| !l.is_null())?;
    let page = page_words(labels)?;
    let nodes = nodes_of(labels, ONE_PAGE)?;
    let mut held = Vec::new();
    for node in nodes {
        held.push(take!(mark_held_of(node)));
    }
    Some(Ok(MarksPage { page, nodes: held }))
}

/// The list read (`IssueList`): the filter's tickets, whole: the page
/// info saying nothing follows, and every digest read whole beside its
/// marks, its labels and its parent.
pub fn list(body: &[u8]) -> Got<wit_site::WholeTicketDigest> {
    worded(list_answer(body))
}

/// The list answer read.
fn list_answer(body: &[u8]) -> Read<wit_site::WholeTicketDigest> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let mut out = Vec::new();
    for node in take!(last_page(issues, ONE_PAGE)) {
        out.push(take!(digest_of(node, here)));
    }
    Some(Ok(out))
}

/// The count read (`SearchCount`): how many the search finds, the
/// site's own number as a plain decimal word; a count the answer does
/// not give as a whole number of zero or more is no answer.
pub fn count(body: &[u8]) -> Got<String> {
    count_of(body).ok_or(Unread::Malformed)
}

/// The count answer read, None where it does not parse.
fn count_of(body: &[u8]) -> Option<String> {
    let answer = data(body)?;
    let search = answer.get("search").filter(|s| !s.is_null())?;
    Some(
        search
            .get("issueCount")
            .and_then(Value::as_u64)?
            .to_string(),
    )
}

/// One page of a walked connection: its own count where the widened
/// text gives one, the page info's words, and the mark to continue
/// from. The walks of `reads_lists` hold the count page to page.
#[derive(Debug)]
pub struct PageWord {
    /// The count the connection stands by, where its text gives one.
    pub total: Option<u64>,
    /// Whether the page says more follows.
    pub more: bool,
    /// The cursor the page names to continue from, where it names one.
    pub cursor: Option<String>,
}

/// The count and page words of one connection: `totalCount` where the
/// text selects it (its absence is no count, never no answer), the
/// page info whole, and its end cursor. A page info that is no page
/// info, a count that is no number, and a node that is no object are
/// no answer the document gives.
pub(crate) fn page_words(conn: &Value) -> Option<PageWord> {
    let total = match conn.get("totalCount") {
        None | Some(Value::Null) => None,
        Some(count) => Some(count.as_u64()?),
    };
    let page = conn.get("pageInfo").filter(|p| !p.is_null())?;
    let more = page.get("hasNextPage").and_then(Value::as_bool)?;
    let cursor = page
        .get("endCursor")
        .and_then(Value::as_str)
        .map(str::to_string);
    conn.get("nodes").and_then(Value::as_array)?;
    Some(PageWord {
        total,
        more,
        cursor,
    })
}

/// One page of the narrowed list (`IssueList`): the digests of the
/// page beside the project the answer answers and the count, page
/// word and cursor the walked connection gives. The walks keep what
/// the filter takes; the parse keeps what the document gives.
#[derive(Debug)]
pub struct IssuePage {
    /// The project the answer answers, by its stable id.
    pub here: u64,
    /// The count, page word and cursor of the walked connection.
    pub page: PageWord,
    /// Each node's digest, or the word for why the node is no value.
    pub nodes: Vec<Got<wit_site::TicketDigest>>,
}

/// One page of the narrowed list read (`IssueList`).
pub fn issue_page(body: &[u8]) -> Got<IssuePage> {
    worded(issue_page_answer(body))
}

/// The narrowed list page read, None where it does not parse.
fn issue_page_answer(body: &[u8]) -> Read<IssuePage> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = repository.get("databaseId").and_then(Value::as_u64)?;
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let page = page_words(issues)?;
    let mut nodes = Vec::new();
    for node in nodes_of(issues, ONE_PAGE)? {
        match digest_of(node, Some(here)) {
            Some(read) => nodes.push(read),
            None => return Some(Err(Unread::Malformed)),
        }
    }
    Some(Ok(IssuePage { here, page, nodes }))
}

/// One page of the closed list (`ClosedSince`): the closed tickets of
/// the page beside the project and the walked connection's words.
#[derive(Debug)]
pub struct ClosedPage {
    /// The project the answer answers, by its stable id.
    pub here: u64,
    /// The count, page word and cursor of the walked connection.
    pub page: PageWord,
    /// Each node's closed ticket, or the word for why it is no value.
    pub tickets: Vec<Got<wit_site::ClosedTicket>>,
}

/// One page of the closed-since read (`ClosedSince`).
pub fn closed_page(body: &[u8]) -> Got<ClosedPage> {
    worded(closed_page_answer(body))
}

/// The closed-since page read, None where it does not parse.
fn closed_page_answer(body: &[u8]) -> Read<ClosedPage> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = repository.get("databaseId").and_then(Value::as_u64)?;
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let page = page_words(issues)?;
    let mut tickets = Vec::new();
    for node in nodes_of(issues, CLOSED_PAGE)? {
        match closed_ticket_of(node, Some(here)) {
            Some(read) => tickets.push(read),
            None => return Some(Err(Unread::Malformed)),
        }
    }
    Some(Ok(ClosedPage {
        here,
        page,
        tickets,
    }))
}

/// One hit of a walked search page: its number and last update, the
/// project whose issue it is where the hit names one, and its digest
/// held to that project (a parent of the hit's own project reads
/// here, another reads where the site names it).
#[derive(Debug)]
pub struct SearchHit {
    /// The number the site names the hit by.
    pub number: String,
    /// The second the hit was last updated at.
    pub updated: i64,
    /// The project of the hit: its stable id and whole name.
    pub project: (Option<u64>, String),
    /// The digest, or the word for why the hit is no value.
    pub digest: Got<wit_site::TicketDigest>,
}

/// One page of the walked search (`SearchIssuesPage`): the hits in the
/// site's order beside the walked connection's own words.
#[derive(Debug)]
pub struct SearchPage {
    /// The count, page word and cursor of the walked connection.
    pub page: PageWord,
    /// How many raw nodes the page gave, held to the document's own
    /// page by the walk.
    pub given: usize,
    /// The hits, in the site's order; a node of another kind is no hit.
    pub hits: Vec<SearchHit>,
}

/// One page of the walked search read (`SearchIssuesPage`).
pub fn search_page(body: &[u8]) -> Got<SearchPage> {
    worded(search_page_answer(body))
}

/// The walked search page read, None where it does not parse.
fn search_page_answer(body: &[u8]) -> Read<SearchPage> {
    let answer = data(body)?;
    let search = answer.get("search").filter(|s| !s.is_null())?;
    // A search counts its hits by its own word, never `totalCount`, and
    // the document asks it: an answer without it is no answer.
    let page = PageWord {
        total: Some(search.get("issueCount").and_then(Value::as_u64)?),
        ..page_words(search)?
    };
    let nodes = search.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > ONE_PAGE || nodes.iter().any(|n| !n.is_object() && !n.is_null()) {
        return None;
    }
    let mut hits = Vec::new();
    for node in nodes {
        if node.is_null() || node.get("number").is_none() {
            continue;
        }
        let number = number_of(node)?;
        let updated = from_iso(text(node, "updatedAt")?)?;
        let (id, name) = repo_of(node)?;
        let digest = match digest_of(node, id) {
            Some(read) => read,
            None => return Some(Err(Unread::Malformed)),
        };
        hits.push(SearchHit {
            number,
            updated,
            project: (id, name.to_string()),
            digest,
        });
    }
    Some(Ok(SearchPage {
        page,
        given: nodes.len(),
        hits,
    }))
}

/// What one alias of a batch answer holds.
#[derive(Debug)]
pub enum Slot<V> {
    /// The answer holds no such alias: no key was asked of it.
    Absent,
    /// The site holds nothing at the alias: a null that the site's own
    /// NOT_FOUND error, scoped to the alias's path, vouches for.
    NotFound,
    /// A node: the number the site names, and its value or the word for
    /// why the node is no value, alone.
    Node(String, Got<V>),
}

/// The aliases a batch document holds, `s0` to `s9`.
pub const ALIASES: usize = 10;

/// The paths the errors of an answer name, where every error is the
/// site's NOT_FOUND with a path of words: the one error an answer may
/// carry and still be read, for it names where the site holds nothing.
/// None where any error is of another type or names no such path; no
/// errors (none given, or null) is the empty list. The aliased reads
/// and the single reads hold an answer's errors by this one rule.
fn not_found_paths(answer: &serde_json::Map<String, Value>) -> Option<Vec<Vec<&str>>> {
    match answer.get("errors") {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(errors) => errors
            .as_array()?
            .iter()
            .map(|error| {
                if text(error, "type")? != "NOT_FOUND" {
                    return None;
                }
                error
                    .get("path")
                    .and_then(Value::as_array)?
                    .iter()
                    .map(Value::as_str)
                    .collect()
            })
            .collect(),
    }
}

/// Where a single keyed read asks its one item, and how the site says it
/// holds none there.
#[derive(Clone, Copy, Debug)]
pub enum Asked {
    /// A null at this path that a NOT_FOUND error scoped to the same path
    /// vouches for: the rule the aliased reads hold for one alias, for
    /// the one keyed field of a single read (an issue, a change, an
    /// alias asked alone).
    Vouched(&'static [&'static str]),
    /// A null at this path, the site's own answer for a ref it holds not,
    /// which it gives with no error; a NOT_FOUND scoped to the path is the
    /// same word.
    Null(&'static [&'static str]),
}

/// Whether a single read's answer is the site's word that it holds
/// nothing at the asked path: the data whole down to the path, a null
/// there, and every error a NOT_FOUND scoped to that same path, at least
/// one of them where the rule asks a vouch. A null above the asked path
/// (`data.repository` null: no such project) is the same word where at
/// least one NOT_FOUND scoped to that null's own path vouches for it and
/// no other error stands beside it: nothing is held under it. Another
/// error, a NOT_FOUND scoped elsewhere, a null no error vouches for where
/// one is asked, and a value at the path are not that word, and the
/// answer is read on by its reader, where what does not parse is
/// `Malformed`.
pub fn holds_none(body: &[u8], asked: Asked) -> bool {
    let (path, vouched) = match asked {
        Asked::Vouched(path) => (path, true),
        Asked::Null(path) => (path, false),
    };
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let Some(answer) = value.as_object() else {
        return false;
    };
    let Some(mut at) = answer.get("data").filter(|d| d.is_object()) else {
        return false;
    };
    // The null the walk meets: at the asked path, or above it, where the
    // site holds nothing that the path could be under (no project at all).
    let mut held = path.len();
    for (depth, key) in path.iter().enumerate() {
        if !at.is_object() {
            return false;
        }
        let Some(next) = at.get(*key) else {
            return false;
        };
        at = next;
        if at.is_null() {
            held = depth + 1;
            break;
        }
    }
    if !at.is_null() {
        return false;
    }
    let Some(paths) = not_found_paths(answer) else {
        return false;
    };
    // A null above the asked path is the site's word only where its own
    // NOT_FOUND names it; the ref's bare null holds at its own path alone.
    let vouched = vouched || held < path.len();
    let null_at = &path[..held];
    paths.iter().all(|named| named.as_slice() == null_at) && (!vouched || !paths.is_empty())
}

/// The index of an alias word, `s0` to `s9`.
fn alias_index(alias: &str) -> Option<usize> {
    let digit = alias.strip_prefix('s')?;
    let index: usize = digit.parse().ok()?;
    (digit.len() == 1 && index < ALIASES).then_some(index)
}

/// The aliased answer of a batch document, one slot per alias in order,
/// each node read by `read` with the answered project's id. An error is
/// taken only where it is NOT_FOUND, scoped to an alias's own path, and
/// that alias is null: the site's word that it holds nothing there.
/// Every other error, and a null no such error vouches for, is an
/// answer that does not parse as the document, `Malformed`, for the
/// whole read.
fn aliased<V>(body: &[u8], read: impl Fn(&Value, Option<u64>) -> Read<V>) -> Got<Vec<Slot<V>>> {
    aliased_of(body, read, false).ok_or(Unread::Malformed)
}

/// [`aliased`] for the documents that select the project's id beside
/// their aliases (the closers document `IssuesWithClosers`, and its
/// parents twin `IssueParents`): an answer that names no project is no
/// answer of them, `Malformed`, never closers whose merged check could
/// compare two missing ids as equal. The shared-number-space and bodies
/// documents select no id, and read through [`aliased`] as they did.
fn aliased_holding_id<V>(
    body: &[u8],
    read: impl Fn(&Value, Option<u64>) -> Read<V>,
) -> Got<Vec<Slot<V>>> {
    aliased_of(body, read, true).ok_or(Unread::Malformed)
}

/// The aliased answer read, None where it does not parse. `selects_id`
/// says the document selects the project's id: an answer without it is
/// then no answer of it.
fn aliased_of<V>(
    body: &[u8],
    read: impl Fn(&Value, Option<u64>) -> Read<V>,
    selects_id: bool,
) -> Option<Vec<Slot<V>>> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let answer = value.as_object()?;
    let data = answer.get("data").filter(|d| !d.is_null())?;
    let repository = data.get("repository").filter(|r| r.is_object())?;
    let here = repository.get("databaseId").and_then(Value::as_u64);
    if selects_id && here.is_none() {
        return None;
    }
    let mut not_found: BTreeSet<usize> = BTreeSet::new();
    for path in not_found_paths(answer)? {
        let [root, alias] = path.as_slice() else {
            return None;
        };
        if *root != "repository" || !repository.get(*alias)?.is_null() {
            return None;
        }
        not_found.insert(alias_index(alias)?);
    }
    let mut slots = Vec::with_capacity(ALIASES);
    for index in 0..ALIASES {
        slots.push(match repository.get(format!("s{index}")) {
            None => Slot::Absent,
            Some(Value::Null) if not_found.contains(&index) => Slot::NotFound,
            Some(node) if node.is_object() => {
                Slot::Node(number_of(node)?, worded(read(node, here)))
            }
            Some(_) => return None,
        });
    }
    Some(slots)
}

/// One node of the closers document read whole: its digest, its closer
/// and the merged changes of this project that closed it.
fn with_closer_of(node: &Value, here: Option<u64>) -> Read<wit_site::WithCloser> {
    let digest = take!(digest_of(node, here));
    let closer = closes_closer(node, here)?;
    let merged = match node.get("closedByPullRequestsReferences") {
        None => return None,
        Some(Value::Null) => Vec::new(),
        Some(conn) => take!(merged_of(conn, here)),
    };
    Some(Ok(wit_site::WithCloser {
        digest,
        closer,
        merged,
    }))
}

/// The several-with-closers read (`IssuesWithClosers`): each alias's
/// slot, a node with its digest, its closer and its merged changes. The
/// component pairs the slots with the keys it was asked; a node that does
/// not read whole carries its word, alone.
pub fn several_with_closers(body: &[u8]) -> Got<Vec<Slot<wit_site::WithCloser>>> {
    aliased_holding_id(body, with_closer_of)
}

/// The slots of a closers-shaped aliased document, each node read by
/// `read`: the batch's reader, open beside it to the one reader of the
/// work item read, which asks the document for its own ticket.
pub(crate) fn closers_slots<V>(
    body: &[u8],
    read: impl Fn(&Value, Option<u64>) -> Option<Got<V>>,
) -> Got<Vec<Slot<V>>> {
    aliased_holding_id(body, read)
}

/// The several read (`IssuesWithClosers`): each alias's slot, a node with
/// its digest whole, the marks of the site kept beside it. The read asks
/// nothing of the closers or the merged changes, so a node that carries
/// neither still answers: it is the digest the batch was asked for.
pub fn several(body: &[u8]) -> Got<Vec<Slot<wit_site::TicketDigest>>> {
    aliased_holding_id(body, digest_of)
}

// The board's readers: the queue page, the aliased blockers and the open
// changes. The words of the values are the factory's, held in its GitHub
// port; these readers read them the same way (R1).

/// The parts of a work item, whole in the one answer: the page info saying
/// nothing follows, the count its nodes, each part named here or there
/// with its open word, its title and its link where the site gives them
/// (the document selects them; the world's part carries no word for
/// them, so they are read for their shape alone). A page the single
/// answer cannot vouch whole is no answer for the item: the reader has
/// no second question to ask. After them stand the open parts the answer
/// names not ([`with_unseen_parts`]).
fn parts_of(issue: &Value, here: Option<u64>) -> Read<Vec<wit_site::Part>> {
    let sub_issues = issue.get("subIssues").filter(|s| !s.is_null())?;
    let total = sub_issues.get("totalCount").and_then(Value::as_u64)?;
    let nodes = take!(last_page(sub_issues, ONE_PAGE));
    let mut parts = Vec::with_capacity(nodes.len());
    for node in &nodes {
        parts.push(take!(part_node(node, here)));
    }
    if let Err(word) = counted(total, parts.len(), Some(ONE_PAGE)) {
        return Some(Err(word));
    }
    Some(with_unseen_parts(parts, take!(open_parts(issue))))
}

/// The project and the item a blocker or a part is named by where the site
/// tells that there is one and not which. No project of the site has this
/// name and no item is this number, so a cite of it leads nowhere. The words
/// stand here alone.
pub const UNSEEN_PROJECT: &str = "unknown/unknown";
/// The item of [`UNSEEN_PROJECT`].
pub const UNSEEN_ITEM: &str = "unknown";

/// The open issues the site counts among what `issue` waits on, those of a
/// repository the token may not see too: `blockedBy` of the summary counts
/// open ones alone. A summary that is missing, or whose count is no number,
/// is no answer of the document.
fn open_blockers(issue: &Value) -> Read<u64> {
    let summary = issue.get("issueDependenciesSummary")?;
    Some(Ok(summary.get("blockedBy")?.as_u64()?))
}

/// The open ones the site counts among the parts of `issue`, those of a
/// repository the token may not see too: all but the completed. More
/// completed than there are is a count that lags behind the other, as one
/// behind its list is ([`unseen`]): it tells of no open one and is no
/// failure.
fn open_parts(issue: &Value) -> Read<u64> {
    let summary = issue.get("subIssuesSummary")?;
    let total = summary.get("total")?.as_u64()?;
    let completed = summary.get("completed")?.as_u64()?;
    Some(Ok(total.saturating_sub(completed)))
}

/// How many open ones a whole list leaves out: those the summary counts past
/// the `listed` open ones. GitHub leaves an item of a repository the token
/// may not see out of the list and out of the list's `totalCount`, without a
/// word, and only the summary counts it. Open ones are held against open
/// ones, never a total against a total: a hidden one that is closed holds
/// nothing back. A summary that counts fewer than the list shows leaves out
/// none and is no failure: the list and the count are not read in one
/// instant, and the count may lag behind it, so an item just opened stands
/// in the list first. More than a page of them is no number the site lets a
/// ticket have, and is cut.
fn unseen(open: u64, listed: usize) -> Got<usize> {
    match usize::try_from(open.saturating_sub(listed as u64)) {
        Ok(left) if left <= ONE_PAGE => Ok(left),
        _ => Err(Unread::Cut),
    }
}

/// A whole list of blockers with one open entry after it for each open one
/// the summary counts and the list names not ([`unseen`]). Each stands for
/// itself, though all have the same name.
fn with_unseen_blockers(
    mut blockers: Vec<wit_site::Blocker>,
    open: u64,
) -> Got<Vec<wit_site::Blocker>> {
    let listed = blockers
        .iter()
        .filter(|b| b.state == wit::BlockerState::Open)
        .count();
    for _ in 0..unseen(open, listed)? {
        blockers.push(wit_site::Blocker {
            on: wit::RefItem::Elsewhere(wit::RefItemElsewhere {
                project: UNSEEN_PROJECT.to_string(),
                item: UNSEEN_ITEM.to_string(),
            }),
            state: wit::BlockerState::Open,
        });
    }
    Ok(blockers)
}

/// A whole list of parts with one open entry after it, of no title and no
/// link, for each open one the summary counts and the list names not
/// ([`unseen`]). A list walked over several pages comes here once, when it is
/// whole: a page of it alone says nothing about what is left out.
pub fn with_unseen_parts(mut parts: Vec<wit_site::Part>, open: u64) -> Got<Vec<wit_site::Part>> {
    let listed = parts.iter().filter(|p| p.open).count();
    for _ in 0..unseen(open, listed)? {
        parts.push(wit_site::Part {
            key: wit::RefTicketKey::Elsewhere(wit::RefTicketKeyElsewhere {
                project: UNSEEN_PROJECT.to_string(),
                item: UNSEEN_ITEM.to_string(),
            }),
            open: true,
            title: None,
            link: None,
        });
    }
    Ok(parts)
}

/// One part node: named here or there with its open word, and its title
/// and its link where the answer gives them. A part the reader may not
/// see, as one of another project, has neither.
fn part_node(node: &Value, here: Option<u64>) -> Read<wit_site::Part> {
    Some(Ok(wit_site::Part {
        key: ref_ticket_of(node, here)?,
        open: open_of(text(node, "state")?)?,
        title: may_read_text(node, "title")?.map(str::to_string),
        link: may_read_link(node, "url")?.map(str::to_string),
    }))
}

/// What an open issue waits on, whole: the count its nodes, each named
/// here or there with its open or closed word, and what the answer names
/// not ([`with_unseen_blockers`]). Only an issue stands in
/// `blockedBy`, so the merged word is none of these.
fn blockers_of(issue: &Value, here: Option<u64>) -> Read<Vec<wit_site::Blocker>> {
    let blocked_by = issue.get("blockedBy").filter(|b| !b.is_null())?;
    let mut out = Vec::new();
    for node in take!(whole_nodes(blocked_by, ONE_PAGE)) {
        let on = ref_item_of(node, here)?;
        let state = match text(node, "state")? {
            "OPEN" => wit::BlockerState::Open,
            "CLOSED" => wit::BlockerState::Closed,
            _ => return None,
        };
        out.push(wit_site::Blocker { on, state });
    }
    Some(with_unseen_blockers(out, take!(open_blockers(issue))))
}

/// The changes that name an open issue, from their one page, each once in
/// the site's order: a source that is no pull request names no change and
/// is passed over, and a count the nodes do not reach is no answer for the
/// item.
fn mentions_of(mentions: &Value, here: Option<u64>) -> Read<Vec<wit::RefChangeNo>> {
    let total = mentions.get("totalCount").and_then(Value::as_u64)?;
    let nodes = mentions.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > ONE_PAGE {
        return None;
    }
    if let Err(word) = counted(total, nodes.len(), Some(ONE_PAGE)) {
        return Some(Err(word));
    }
    let mut out: Vec<wit::RefChangeNo> = Vec::new();
    let mut seen: BTreeSet<(Option<String>, String)> = BTreeSet::new();
    for node in nodes {
        if node.is_null() {
            continue;
        }
        if !node.is_object() {
            return None;
        }
        let Some(source) = node.get("source").filter(|s| s.is_object()) else {
            continue;
        };
        if text(source, "__typename")? != "PullRequest" {
            continue;
        }
        let number = number_of(source)?;
        let (id, name) = repo_of(source)?;
        let key = if here.is_some() && id == here {
            (None, number.clone())
        } else {
            (Some(name.to_string()), number.clone())
        };
        if !seen.insert(key.clone()) {
            continue;
        }
        out.push(match key {
            (None, item) => wit::RefChangeNo::Here(item),
            (Some(project), item) => {
                wit::RefChangeNo::Elsewhere(wit::RefChangeNoElsewhere { project, item })
            }
        });
    }
    Some(Ok(out))
}

/// One open issue of the queue page as its work item, None when the item
/// cannot be vouched whole; it then fails alone, not the page. The issue
/// is its own blueprint; its text is kept cut as the queue asks and whole
/// beside it, its history and closing changes are what the plain
/// document does not ask, so they stand as lists not read: empty, with the
/// word for more, the factory's own `not_read`. Its notes are its
/// blueprint's comments, empty with the comments count for more, and the
/// item's own notes stay empty ([`ticket_comments`]). The board reads
/// the label ids, so a label the marks read cannot hold fails the item (#4049).
/// The state a reader of the whole-work-item documents asks its rows to
/// stand in: the open state (the open work queue and the ticket reads),
/// the closed state (`BoardClosedCounted`), or every state (`BoardTargetCounted`). A
/// row in a state the read does not ask is no answer of the read, never
/// a made-up answer: the read of the row gives none.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemState {
    Open,
    Closed,
    Every,
}

/// What a whole-work-item document selects of the changes beside each
/// ticket.
#[derive(Clone, Copy)]
pub(crate) struct Selects {
    /// The changes that closed it, under `closers`.
    pub closers: bool,
    /// The changes that name it, under `mentions`; where it selects none
    /// the list stands empty.
    pub mentions: bool,
}

impl ItemState {
    /// Whether an answered state of a row stands in this ask: open rows
    /// for the open ask, closed rows for the closed ask, both alike for
    /// every state.
    fn admits(self, state: &wit::TicketState) -> bool {
        matches!(
            (self, state),
            (ItemState::Open, wit::TicketState::Open)
                | (ItemState::Closed, wit::TicketState::Closed(_))
                | (ItemState::Every, _)
        )
    }
}

/// The comments a ticket's notes are held in, as the ports' contract
/// reads them (`WorkItem::ticket_comments`): where the ticket and its
/// blueprint are one item, the blueprint of the ticket's own number, its
/// comments; else the item's notes. An issue is always one item with its
/// blueprint, so its note window goes there and the notes stay empty.
pub(crate) fn ticket_comments(work: &mut wit_site::WorkItem) -> &mut wit_site::TookComment {
    let wit_site::TicketKey::Number(no) = &work.ticket.digest.key else {
        return &mut work.notes;
    };
    match work.blueprints.iter_mut().find(|b| &b.no == no) {
        Some(same) => &mut same.comments,
        None => &mut work.notes,
    }
}

/// The open work item [`work_item_in`] reads, asked open with no
/// closers beside it: the standing documents that answer open rows only.
/// The board's closed and target lists ask [`work_item_in`] directly,
/// with the state they ask and the closers their documents select.
pub(crate) fn work_item_of(node: &Value, here: Option<u64>) -> Read<wit_site::WorkItem> {
    let selects = Selects {
        closers: false,
        mentions: true,
    };
    work_item_in(node, here, ItemState::Open, selects)
}

/// A work item of a whole-work-item document, read whole for the state
/// `ask`: a row of another state is no answer of the read, the ports'
/// word for it belonging to the reader that asked. A closed row answers
/// with the time the site gave it under `closedAt`, and a row that says
/// it closed at a time that does not read is no answer either; the open
/// ask gives no closed time, the site giving none. `selects.closers` says the
/// document selects the changes that closed the ticket, of every state:
/// they are read from the document's own `closers` connection, this
/// project's alone, and stand in the item's changes; a document that
/// selects none leaves that list not read.
pub(crate) fn work_item_in(
    node: &Value,
    here: Option<u64>,
    ask: ItemState,
    selects: Selects,
) -> Read<wit_site::WorkItem> {
    let Selects { closers, mentions } = selects;
    let digest = take!(digest_of(node, here));
    if !ask.admits(&digest.state) {
        return None;
    }
    let labels = node.get("labels").filter(|l| l.is_object())?;
    for label in labels.get("nodes").and_then(Value::as_array)? {
        text(label, "id").filter(|s| !s.is_empty())?;
    }
    let body = text(node, "body")?.to_string();
    let (text, markers) = crate::reads_rest::read_markers(&body);
    let parts = take!(parts_of(node, here));
    let blockers = take!(blockers_of(node, here));
    let assignees = node.get("assignees").filter(|a| !a.is_null())?;
    let total = assignees.get("totalCount").and_then(Value::as_u64)?;
    let nodes = nodes_of(assignees, ASSIGNEES_PAGE)?;
    if let Err(word) = counted(total, nodes.len(), Some(ASSIGNEES_PAGE)) {
        return Some(Err(word));
    }
    let mut assigned = Vec::with_capacity(nodes.len());
    for who in nodes {
        assigned.push(account_of(who)?);
    }
    let mentioned_by = match mentions {
        false => Vec::new(),
        true => take!(mentions_of(
            node.get("mentions").filter(|m| !m.is_null())?,
            here
        )),
    };
    // The changes that closed the ticket, of every state, where the
    // document selected them; a document that did not leaves the list
    // not read, empty with the word for more.
    let closed_changes = match closers {
        false => Vec::new(),
        true => take!(closers_of(
            node.get("closers").filter(|c| !c.is_null())?,
            here
        )),
    };
    let (edited, editor) = edited_of(node)?;
    let comments = node.get("comments").filter(|c| !c.is_null())?;
    let count = comments.get("totalCount").and_then(Value::as_u64)?;
    let blueprint = wit_site::Blueprint {
        no: match &digest.key {
            wit_site::TicketKey::Number(number) => number.clone(),
            wit_site::TicketKey::Key(key) => key.clone(),
        },
        title: digest.title.clone(),
        body: text.clone(),
        raw: Some(body.clone()),
        // The blueprint of the row stands open while the row does, as
        // the ticket read holds it: the ask says which rows answer, the
        // answer says which of them are open.
        open: matches!(digest.state, wit::TicketState::Open),
        author: digest.author.clone(),
        author_relation: None,
        editor: editor.clone(),
        created: digest.created,
        edited,
        revision: digest.revision.clone(),
        markers: markers.clone(),
        comments: wit_site::TookComment {
            items: Vec::new(),
            more: count > 0,
        },
        link: digest.link.clone(),
    };
    let ticket = wit_site::Ticket {
        digest,
        text: text.chars().take(CUT_TEXT).collect(),
        raw: Some(body),
        // A closed row answers with the time the site gave it under
        // `closedAt`; the open ask admits no closed row, so there the
        // site gives no time to read. A row that says it closed at a
        // time that does not read is no answer of the read either.
        closed: match ask {
            ItemState::Open => None,
            ItemState::Closed | ItemState::Every => {
                match node.get("closedAt").and_then(Value::as_str) {
                    None => None,
                    Some(at) => Some(from_iso(at)?),
                }
            }
        },
        closer: None,
        parts,
        blockers,
        assignees: assigned,
        markers,
        mentioned_by,
        history: wit_site::TookTicketEvent {
            items: Vec::new(),
            more: true,
        },
    };
    Some(Ok(wit_site::WorkItem {
        ticket,
        // The issue and its blueprint are one item: its notes are the
        // blueprint's comments ([`ticket_comments`]), and these stay empty.
        notes: wit_site::TookComment {
            items: Vec::new(),
            more: false,
        },
        blueprints: vec![blueprint],
        changes: wit::TookChangeDigest {
            items: closed_changes,
            more: !closers,
        },
    }))
}

/// The cut of a queue page's own text, the factory's `CUT_TEXT`.
pub(crate) const CUT_TEXT: usize = 200;

/// The open work read (`OpenWorkCounted`): the open issues of the one page, each
/// its own answer, in the site's order. The page must be the list: no
/// page info saying more follows, and the count saying as many as the
/// nodes give. A null node has no number to fail and fails the read, as
/// does a number given twice; an issue that does not read whole fails its
/// entry alone. The control is none: no host asks it, so a component
/// answers none.
pub fn open_work(body: &[u8]) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    worded(open_work_answer(body))
}

/// The open work answer read.
fn open_work_answer(body: &[u8]) -> Read<Vec<(String, Got<wit_site::WorkItem>)>> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let total = issues.get("totalCount").and_then(Value::as_u64)?;
    let nodes = take!(last_page(issues, WORK_PAGE));
    let mut out = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for node in &nodes {
        let number = number_of(node)?;
        if !seen.insert(number.clone()) {
            return Some(Err(Unread::Inconsistent));
        }
        out.push((number, worded(work_item_of(node, here))));
    }
    if let Err(word) = counted(total, nodes.len(), Some(WORK_PAGE)) {
        return Some(Err(word));
    }
    Some(Ok(out))
}

/// One aliased node of the blockers question as a blocker, None when the
/// item is no item of this read: a type the ports carry not, and a state
/// the kind does not give, each fails its entry alone.
fn blocker_of(node: &Value, number: &str) -> Option<wit_site::Blocker> {
    // The states of the two kinds are two types, which one answer may not
    // hold under one name: the document gives the change's its own.
    let (on, change, said) = match text(node, "__typename")? {
        "Issue" => (
            wit_site::Item::Ticket(wit_site::TicketKey::Number(number.to_string())),
            false,
            "state",
        ),
        "PullRequest" => (
            wit_site::Item::Change(number.to_string()),
            true,
            "pullState",
        ),
        _ => return None,
    };
    let state = match text(node, said)? {
        "OPEN" => wit::BlockerState::Open,
        "CLOSED" => wit::BlockerState::Closed,
        "MERGED" if change => wit::BlockerState::Merged,
        _ => return None,
    };
    Some(wit_site::Blocker {
        on: wit::RefItem::Here(on),
        state,
    })
}

/// The as-blockers read (`ItemsWithState`): each alias's slot, a node
/// with its state as a blocker. A node of another type, or of a state its
/// kind does not give, carries its word for that number alone.
pub fn as_blockers(body: &[u8]) -> Got<Vec<Slot<wit_site::Blocker>>> {
    aliased(body, |node, _| {
        let number = number_of(node)?;
        Some(blocker_of(node, &number).ok_or(Unread::Malformed))
    })
}

/// What an aliased node of the shared number space names: the ticket or
/// the change its number stands for, by the type the site gives it. None
/// when the node names a type the ports carry not, which is no item of
/// this read and fails its entry alone.
fn what_of(node: &Value, number: &str) -> Option<wit_site::Item> {
    match text(node, "__typename")? {
        "Issue" => Some(wit_site::Item::Ticket(wit_site::TicketKey::Number(
            number.to_string(),
        ))),
        "PullRequest" => Some(wit_site::Item::Change(number.to_string())),
        _ => None,
    }
}

/// The what read (`Items`): each alias's slot, a node read as the item
/// its number names: a ticket or a change. A node of a type the ports
/// carry not carries its word for that number alone; the batch holds each
/// node to the number asked at its alias.
pub fn what(body: &[u8]) -> Got<Vec<Slot<wit_site::Item>>> {
    aliased(body, |node, _| {
        let number = number_of(node)?;
        Some(what_of(node, &number).ok_or(Unread::Inconsistent))
    })
}

// The code host realm's readers: the changes page and the change's
// timeline. The words of the values are the factory's, held in its
// GitHub port; these readers read them the same way (R1).

/// The changes read (`PullsList`): the changes the filter took, whole:
/// the page info saying nothing follows, the count saying as many as the
/// nodes give, each digest read whole beside its marks, the blueprints
/// it closes and its newest edit, and no number named twice. Files,
/// reviews, comments and a body are what this document does not ask:
/// none is made up. A change that cannot be read whole is no answer,
/// fail closed.
pub fn changes(body: &[u8]) -> Got<wit_site::WholeChangeDigest> {
    worded(changes_answer(body, pull_of))
}

/// The changes read of a Bodies document (`PullsListBodies`): as
/// [`changes`], each change with its body ([`pull_with_body`]); a node
/// without its body is `Unread(Malformed)`.
pub fn changes_bodies(body: &[u8]) -> Got<wit_site::WholeChangeDigest> {
    worded(changes_answer(body, pull_with_body))
}

/// One change of a pulls answer, read by the document's own reader.
type PullReader = fn(&Value, Option<u64>) -> Read<wit_site::ChangeDigest>;

/// The changes answer read.
fn changes_answer(body: &[u8], pull: PullReader) -> Read<wit_site::WholeChangeDigest> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let pulls = repository.get("pullRequests").filter(|p| !p.is_null())?;
    let page = pulls.get("pageInfo").filter(|p| !p.is_null())?;
    if page.get("hasNextPage").and_then(Value::as_bool)? {
        return Some(Err(Unread::Cut));
    }
    let nodes = take!(whole_nodes(pulls, ONE_PAGE));
    let mut out = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for node in nodes {
        let digest = take!(pull(node, here));
        if !seen.insert(digest.no.clone()) {
            return Some(Err(Unread::Inconsistent));
        }
        out.push(digest);
    }
    Some(Ok(out))
}

/// A page of a pulls document (`PullsList`, `PullsListViewer`) read for
/// a filter the component applies itself: the database id of the
/// account asking where the document asks it, whether the site says
/// more pages follow, and the page's changes, each read whole. A page
/// that says more follows holds no change: the component cannot ask the
/// next page (its cursor is no word the host fills), so it never filters
/// a part of the list.
pub struct PullsPage {
    /// The database id of the account asking, where the document asks it.
    pub viewer: Option<u64>,
    /// Whether the site says more pages follow.
    pub more: bool,
    /// The changes of the page, whole; none where more pages follow.
    pub changes: Vec<wit_site::ChangeDigest>,
}

/// The pulls page read: see [`PullsPage`]. The count must give as many as
/// the nodes, each change must read whole and no number may be named
/// twice, as the changes read holds them.
pub fn pulls_page(body: &[u8]) -> Got<PullsPage> {
    worded(pulls_page_answer(body, pull_of))
}

/// The pulls page read of a Bodies document (`PullsListBodies`,
/// `PullsListViewerBodies`): as [`pulls_page`], each change with its
/// body ([`pull_with_body`]); a node without its body is
/// `Unread(Malformed)`.
pub fn pulls_page_bodies(body: &[u8]) -> Got<PullsPage> {
    worded(pulls_page_answer(body, pull_with_body))
}

/// The database id of the account asking: None where the document asks
/// no viewer, and an answer that names a viewer with no id does not
/// parse.
fn viewer_id(answer: &Value) -> Option<Option<u64>> {
    match answer.get("viewer") {
        None => Some(None),
        Some(viewer) => viewer.get("databaseId").and_then(Value::as_u64).map(Some),
    }
}

/// The pulls page answer read.
fn pulls_page_answer(body: &[u8], pull: PullReader) -> Read<PullsPage> {
    let answer = data(body)?;
    let viewer = viewer_id(&answer)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let pulls = repository.get("pullRequests").filter(|p| !p.is_null())?;
    let page = pulls.get("pageInfo").filter(|p| !p.is_null())?;
    if page.get("hasNextPage").and_then(Value::as_bool)? {
        return Some(Ok(PullsPage {
            viewer,
            more: true,
            changes: Vec::new(),
        }));
    }
    let nodes = take!(whole_nodes(pulls, ONE_PAGE));
    let mut changes = Vec::with_capacity(nodes.len());
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for node in nodes {
        let digest = take!(pull(node, here));
        if !seen.insert(digest.no.clone()) {
            return Some(Err(Unread::Inconsistent));
        }
        changes.push(digest);
    }
    Some(Ok(PullsPage {
        viewer,
        more: false,
        changes,
    }))
}

/// The changes by number read (`PullsByNumber`, `PullsByNumberViewer`):
/// the database id of the account asking where the document asks it,
/// beside one slot per alias, each change read whole by itself. The
/// answer's errors are held as the aliased reads hold them: a NOT_FOUND
/// scoped to an alias whose node is null is that number's word that the
/// site holds no change there; any other error fails the read.
pub fn pulls_by_number(body: &[u8]) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    pulls_by_number_with(body, pull_of)
}

/// The changes by number read of a Bodies document (`PullsByNumberBodies`,
/// `PullsByNumberViewerBodies`): as [`pulls_by_number`], each change with
/// its body ([`pull_with_body`]); a node without its body is that alias's
/// `Unread(Malformed)`.
pub fn pulls_by_number_bodies(
    body: &[u8],
) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    pulls_by_number_with(body, pull_with_body)
}

/// [`pulls_by_number`] and [`pulls_by_number_bodies`], each alias read by
/// `pull`.
fn pulls_by_number_with(
    body: &[u8],
    pull: PullReader,
) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    let answer: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let data = answer.get("data").filter(|d| !d.is_null());
    let viewer = data.and_then(viewer_id).ok_or(Unread::Malformed)?;
    // The document selects the repository's id, and each change reads
    // which project a blueprint it closes is of by it: an answer
    // without it is no answer.
    data.and_then(|d| d.get("repository"))
        .and_then(|r| r.get("databaseId"))
        .and_then(Value::as_u64)
        .ok_or(Unread::Malformed)?;
    Ok((viewer, aliased(body, pull)?))
}

/// The first page of a change's files the board's files document
/// (`BoardPullsFiles`) gives beside it, or a page of the files document
/// (`BoardMoreFiles`): the site's count, whether more pages follow, the
/// mark it names to read on under, and the files of the page.
pub struct FilesPage {
    /// The site's count of the change's files.
    pub total: u64,
    /// Whether the site says more pages of files follow.
    pub more: bool,
    /// The mark the page names to read on from, where it says more.
    pub cursor: Option<String>,
    /// The files of the page.
    pub files: Vec<wit_site::ChangedFile>,
}

/// A page of the board's open changes read by the walk
/// ([`crate::adapter_export::board`]): the site's count of the list,
/// whether more pages follow, the mark it names to read on under, and
/// each change of the page beside its first page of files where the
/// document asks them. Every page gives its changes, the last alone not
/// excepted: the walk counts them against the list's own count.
pub struct BoardPage {
    /// The site's count of the whole list.
    pub total: u64,
    /// Whether the site says more pages follow.
    pub more: bool,
    /// The mark the page names to read on from, where it says more.
    pub cursor: Option<String>,
    /// The changes in the order of their numbers, each with its files
    /// where the document asks them.
    pub items: Vec<(wit_site::ChangeDigest, Option<FilesPage>)>,
}

/// The board page read: see [`BoardPage`]. Each change reads whole, no
/// number is named twice on the page, and a page of files whose count
/// disagrees with its nodes while no page follows is inconsistent.
pub fn board_page(body: &[u8]) -> Got<BoardPage> {
    worded(board_page_answer(body))
}

/// A page of a change's files read on the files document
/// (`BoardMoreFiles`): see [`FilesPage`]. None where the change itself
/// is gone from the site.
pub fn board_more_files(body: &[u8]) -> Got<Option<FilesPage>> {
    worded(board_more_files_answer(body))
}

/// A change read on the one-change document (`BoardOnePull`): see
/// [`pull_of`]. None where the site knows no such change.
pub fn board_one_pull(body: &[u8]) -> Got<Option<wit_site::ChangeDigest>> {
    worded(board_one_pull_answer(body))
}

/// One file of a change, as the files connection names it.
fn changed_file_of(node: &Value) -> Option<wit_site::ChangedFile> {
    Some(wit_site::ChangedFile {
        path: text(node, "path").filter(|p| !p.is_empty())?.to_string(),
        added: u32_of(node, "additions")?,
        deleted: u32_of(node, "deletions")?,
    })
}

/// The mark a page names to read on under: its `endCursor` word, None
/// where the answer gives none.
fn end_cursor(connection: &Value) -> Option<String> {
    Some(
        connection
            .get("pageInfo")?
            .get("endCursor")?
            .as_str()?
            .to_string(),
    )
}

/// A change's page of files, read from its files connection, None where
/// the node asks none: the count, the word on whether more pages follow,
/// the mark it names to read on under, and the files. `whole` says the
/// page stands for the whole list, the reader's alone: a page that says
/// no page follows while its count names more files than it gives is
/// then inconsistent. A later page of a walked list is read by the walk
/// itself, which pins the count and sums the pages: there the count of
/// one page answers beside the pages before it, and this law is no law
/// of it.
fn files_page_of(node: &Value, whole: bool) -> Read<Option<FilesPage>> {
    let Some(files) = node.get("files") else {
        return Some(Ok(None));
    };
    let files = files.as_object()?;
    let total = files.get("totalCount").and_then(Value::as_u64)?;
    let more = files
        .get("pageInfo")
        .and_then(|p| p.get("hasNextPage"))
        .and_then(Value::as_bool)?;
    let cursor = files
        .get("pageInfo")
        .and_then(|p| p.get("endCursor"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let nodes = files.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > ONE_PAGE {
        return None;
    }
    let files = nodes
        .iter()
        .map(changed_file_of)
        .collect::<Option<Vec<_>>>()?;
    if whole && !more && total != files.len() as u64 {
        return Some(Err(Unread::Inconsistent));
    }
    Some(Ok(Some(FilesPage {
        total,
        more,
        cursor,
        files,
    })))
}

/// The board page answer read: the list's own count, the word on whether
/// more pages follow, the mark it names to read on under, and every
/// change of the page: the walk counts the changes of each page against
/// the count, so a page that says more follows gives its changes too and
/// is no answer without them.
fn board_page_answer(body: &[u8]) -> Read<BoardPage> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let pulls = repository.get("pullRequests").filter(|p| !p.is_null())?;
    let total = pulls.get("totalCount").and_then(Value::as_u64)?;
    let page = pulls.get("pageInfo").filter(|p| !p.is_null())?;
    let more = page.get("hasNextPage").and_then(Value::as_bool)?;
    let cursor = end_cursor(pulls);
    // The walk keeps the count, not this reader: a page of a walked
    // list gives its part of the count and says more follows, and the
    // walk pins the count and sums the pages. Here the nodes must only
    // stand within the page the document asks for, each a whole object.
    let nodes = nodes_of(pulls, ONE_PAGE)?;
    let mut items = Vec::with_capacity(nodes.len());
    for node in nodes {
        let change = take!(pull_of(node, here));
        let files = take!(files_page_of(node, true));
        items.push((change, files));
    }
    // `number_of` vouched each number a decimal, so each parses.
    items.sort_by_key(|(change, _)| change.no.parse::<u64>().unwrap_or(u64::MAX));
    if items.windows(2).any(|w| w[0].0.no == w[1].0.no) {
        return Some(Err(Unread::Inconsistent));
    }
    Some(Ok(BoardPage {
        total,
        more,
        cursor,
        items,
    }))
}

/// The page of the files document (`BoardMoreFiles`) answer read: the
/// change's files connection read as [`files_page_of`] reads one, None
/// where the change itself is gone: the site answers a pull request that
/// is gone with a null of its own.
fn board_more_files_answer(body: &[u8]) -> Read<Option<FilesPage>> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let pull = repository.get("pullRequest")?;
    if pull.is_null() {
        return Some(Ok(None));
    }
    // A page of a walked list: the walk of the board read pins the
    // count and sums the pages itself, so this page answers beside the
    // pages before it and the one-page count law is none of the reader's.
    files_page_of(pull, false)
}

/// The one-change document (`BoardOnePull`) answer read: the change read
/// as [`pull_of`] reads one, None where the site knows no such change.
fn board_one_pull_answer(body: &[u8]) -> Read<Option<wit_site::ChangeDigest>> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let pull = repository.get("pullRequest")?;
    if pull.is_null() {
        return Some(Ok(None));
    }
    pull_of(pull, here).map(|change| change.map(Some))
}

/// One timeline node of the PullEvents document as a change event,
/// `Some(None)` when the ports leave it out themselves: a label no mark
/// can have, dropped with the factory's own hand, and a review the site
/// holds not yet submitted, which is not listed. A node the read cannot
/// time is None, fail closed: the document asks the timeline for the
/// kinds it selects the time of and for no other, so a node without its
/// time is no answer of the question, never a silent skip.
fn change_event_of(node: &Value) -> Option<Option<wit_site::ChangeEvent>> {
    let kind = text(node, "__typename")?;
    let by = match node.get("actor").or_else(|| node.get("author")) {
        None | Some(Value::Null) => None,
        Some(account) => Some(account_of(account)?),
    };
    let at_of = |key: &str| node.get(key).and_then(Value::as_str).and_then(from_iso);
    let (what, at, committed) = match kind {
        "PullRequestCommit" => {
            let commit = node.get("commit").filter(|c| c.is_object())?;
            let at = from_iso(text(commit, "committedDate")?)?;
            (wit::ChangeHappened::Pushed, at, Some(at))
        }
        "HeadRefForcePushedEvent" => {
            let at = at_of("createdAt")?;
            let committed = match node.get("afterCommit") {
                None | Some(Value::Null) => None,
                Some(commit) => Some(from_iso(text(commit, "committedDate")?)?),
            };
            (wit::ChangeHappened::Pushed, at, committed)
        }
        "IssueComment" => (wit::ChangeHappened::Commented, at_of("createdAt")?, None),
        "PullRequestReview" => {
            if text(node, "state")? == "PENDING" {
                return Some(None);
            }
            (wit::ChangeHappened::Reviewed, at_of("submittedAt")?, None)
        }
        kind @ ("LabeledEvent" | "UnlabeledEvent") => {
            let label = node.get("label").filter(|l| l.is_object())?;
            let Some(mark) = mark_of(text(label, "name")?) else {
                return Some(None);
            };
            let what = if kind == "LabeledEvent" {
                wit::ChangeHappened::Marked(mark)
            } else {
                wit::ChangeHappened::Unmarked(mark)
            };
            (what, at_of("createdAt")?, None)
        }
        "MergedEvent" => (wit::ChangeHappened::Merged, at_of("createdAt")?, None),
        "ClosedEvent" => (wit::ChangeHappened::Closed, at_of("createdAt")?, None),
        "ReopenedEvent" => (wit::ChangeHappened::Reopened, at_of("createdAt")?, None),
        _ => (wit::ChangeHappened::Unknown, at_of("createdAt")?, None),
    };
    Some(Some(wit_site::ChangeEvent {
        what,
        by,
        at,
        committed,
    }))
}

/// The activity read (`PullEvents`): the change's events in the site's
/// order, which is the order (Decided 126): every kind the copy knows
/// kept, an unknown kind kept as unknown when its node carries its time,
/// a review not yet submitted not listed, a label no mark can have
/// dropped, and the page info's word on whether the site holds more. A
/// page that says more follows must give the cursor to read on from
/// (the history's precedent); the times never reorder the list.
pub fn activity(body: &[u8]) -> Got<wit_site::TookChangeEvent> {
    let (events, next) = activity_numbered(body)?.1?;
    Ok(wit_site::TookChangeEvent {
        items: events,
        more: next.is_some(),
    })
}

/// One page of a change's activity read forward: its events in the
/// site's order, and the cursor to read on from where more follows.
pub type ActivityPage = (Vec<wit_site::ChangeEvent>, Option<String>);

/// The activity read (`PullEvents`) as [`activity`] reads it, the
/// number of the pull request the site answered beside its page or its
/// own word.
pub fn activity_numbered(body: &[u8]) -> Held<u64, ActivityPage> {
    activity_of(body).ok_or(Unread::Malformed)
}

/// The activity answer read, the pull request's number first; None
/// where no pull request's number reads.
fn activity_of(body: &[u8]) -> Option<(u64, Got<ActivityPage>)> {
    let answer = data(body)?;
    let pull = answer
        .get("repository")
        .and_then(|r| r.get("pullRequest"))
        .filter(|p| !p.is_null())?;
    let number = positive_number(pull)?;
    Some((number, change_events_of(pull).ok_or(Unread::Malformed)))
}

/// The events of the one pull request of an activity answer.
fn change_events_of(pull: &Value) -> Option<ActivityPage> {
    let events = pull.get("events").filter(|e| !e.is_null())?;
    let page = events.get("pageInfo").filter(|p| !p.is_null())?;
    let next = next_of(page)?;
    let mut items = Vec::new();
    for node in nodes_of(events, ONE_PAGE)? {
        match change_event_of(node) {
            Some(Some(event)) => items.push(event),
            Some(None) => {}
            None => return None,
        }
    }
    Some((items, next))
}

// The ticket and blueprint reads over the issue's REST read: what stands
// beside a ticket (`IssueFirstCounted`) and its text with the last
// edit (`IssueText`),
// the two questions the factory asks beside the REST read
// (`ticket.rs`, `GitHub::ticket`; `port/blueprints.rs`, `edit_of`).

/// What stands beside a ticket in the `IssueFirstCounted` answer, each part
/// whole: the ticket it is a part of, the closer its newest close names,
/// what it waits on, its parts and the changes that name it.
pub struct Beside {
    /// The ticket it is a part of; None when it is a part of none.
    pub parent: Option<wit::RefTicketKey>,
    /// What the newest close names, read as for a closed ticket; None
    /// where the answer holds no close or the close names nothing.
    pub closer: Option<wit::Closer>,
    /// What it waits on, whole.
    pub blockers: wit_site::WholeBlocker,
    /// Its parts, whole.
    pub parts: wit_site::WholePart,
    /// The changes that name it in their text, each once, in the site's
    /// order.
    pub mentioned_by: Vec<wit::RefChangeNo>,
}

/// The `IssueFirstCounted` read: the number of the issue the site answered
/// beside what stands beside it, or its own word. One page of each list
/// is all the document holds: a list the page info or the count says
/// runs past it is `Unread(Cut)`, a count that disagrees with the nodes
/// `Unread(Inconsistent)`, and the parent key must be given.
pub fn issue_first(body: &[u8]) -> Held<u64, Beside> {
    issue_first_answer(body).ok_or(Unread::Malformed)
}

/// The `IssueFirstCounted` answer read, the issue's number first.
fn issue_first_answer(body: &[u8]) -> Option<(u64, Got<Beside>)> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issue = repository.get("issue").filter(|i| i.is_object())?;
    let number = positive_number(issue)?;
    Some((number, worded(beside_of(issue, here))))
}

/// What closed an issue, by the newest of its closing events, which the
/// document asks alone under `closes`; None where it shows none.
pub(crate) fn closed_by(issue: &Value, here: Option<u64>) -> Option<Option<wit::Closer>> {
    let closes = issue.get("closes").filter(|c| !c.is_null())?;
    let nodes = closes.get("nodes").and_then(Value::as_array)?;
    match nodes.as_slice() {
        [] => Some(None),
        [event] if event.is_object() => {
            if text(event, "__typename")? != "ClosedEvent" {
                return None;
            }
            closer_of(event, actor_of(event), here)
        }
        _ => None,
    }
}

/// What stands beside the one issue of an `IssueFirstCounted` answer.
fn beside_of(issue: &Value, here: Option<u64>) -> Read<Beside> {
    let parent = match issue.get("parent") {
        None => return None,
        Some(Value::Null) => None,
        Some(p) => Some(ref_ticket_of(p, here)?),
    };
    let closer = closed_by(issue, here)?;
    let blockers = take!(blocked_by_of(issue, here));
    let parts = take!(parts_of(issue, here));
    let mentioned_by = take!(issue_mentions_of(
        issue.get("mentions").filter(|m| !m.is_null())?,
        here
    ));
    Some(Ok(Beside {
        parent,
        closer,
        blockers,
        parts,
        mentioned_by,
    }))
}

/// The changes a page of cross references names, as the factory reads
/// them (`ticket.rs`, `mentions_from`): each source that is a pull
/// request, here by its number or elsewhere by its names, once, in the
/// order first met; a source of another kind is no change and is passed
/// over. A page the info says more follows is `Unread(Cut)`, for the
/// document asks one page; a count, where given, fewer than the nodes is
/// `Unread(Inconsistent)`, more is `Unread(Cut)`.
fn issue_mentions_of(conn: &Value, here: Option<u64>) -> Read<Vec<wit::RefChangeNo>> {
    let nodes = take!(last_page(conn, ONE_PAGE));
    let mut out: Vec<wit::RefChangeNo> = Vec::new();
    let mut seen: BTreeSet<(Option<String>, String)> = BTreeSet::new();
    for node in &nodes {
        if text(node, "__typename")? != "CrossReferencedEvent" {
            return None;
        }
        let source = node.get("source").filter(|s| s.is_object())?;
        if text(source, "__typename")? != "PullRequest" {
            continue;
        }
        let number = number_of(source)?;
        let (id, name) = repo_of(source)?;
        let key = match here.is_some() && id == here {
            true => (None, number),
            false => (Some(name.to_string()), number),
        };
        if !seen.insert(key.clone()) {
            continue;
        }
        out.push(match key {
            (None, item) => wit::RefChangeNo::Here(item),
            (Some(project), item) => {
                wit::RefChangeNo::Elsewhere(wit::RefChangeNoElsewhere { project, item })
            }
        });
    }
    match conn.get("totalCount") {
        None | Some(Value::Null) => {}
        Some(total) => {
            let total = total.as_u64()?;
            let given = nodes.len() as u64;
            if given < total {
                return Some(Err(Unread::Cut));
            }
            if given > total {
                return Some(Err(Unread::Inconsistent));
            }
        }
    }
    Some(Ok(out))
}

/// An issue's text and its last edit, as the one `IssueText` answer gives
/// them.
pub struct IssueText {
    /// The issue's number.
    pub number: u64,
    /// Its title.
    pub title: String,
    /// Its body as the site holds it, markers in.
    pub raw: String,
    /// When its body was last edited; None when it never was.
    pub edited: Option<i64>,
    /// The account of that edit; None when it never was.
    pub editor: Option<wit_site::Account>,
}

/// The `IssueText` read: an issue's title and body, when the body was last
/// edited and by whom, both None when it never was. An editor the site no
/// longer names is its ghost, as the factory reads it
/// (`port/blueprints.rs`, `Edited::read`).
pub fn issue_text(body: &[u8]) -> Got<IssueText> {
    issue_text_answer(body).ok_or(Unread::Malformed)
}

/// The `IssueText` answer read.
fn issue_text_answer(body: &[u8]) -> Option<IssueText> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    let issue = repository.get("issue").filter(|i| i.is_object())?;
    let edited = match issue.get("lastEditedAt")? {
        Value::Null => None,
        at => Some(from_iso(at.as_str()?)?),
    };
    let editor = match (edited, issue.get("editor")?) {
        (None, _) => None,
        (Some(_), Value::Null) => Some(ghost()),
        (Some(_), editor) => Some(account_of(editor)?),
    };
    Some(IssueText {
        number: positive_number(issue)?,
        title: text(issue, "title")?.to_string(),
        raw: text(issue, "body")?.to_string(),
        edited,
        editor,
    })
}

/// Where the issue documents of one issue (`IssueText`, `IssueFirstCounted`) ask
/// it: a null there that a NOT_FOUND scoped to it vouches for is the
/// site's word that it holds no such issue.
pub const ASKED_ISSUE: Asked = Asked::Vouched(&["repository", "issue"]);

// The change read's one question, and its files page.

/// What the question beside a change read gives, which the pull
/// request's rest read does not: its head and time again, whether its
/// head is another project's, whether it can merge, the blueprints it
/// says it closes, and the last edit of its title or body.
pub(crate) struct ChangeGives {
    /// The number the answer is of.
    pub no: u64,
    /// The commit at its head, as this answer gives it.
    pub head: String,
    /// When the site last saw it change, as this answer gives it.
    pub updated: i64,
    /// Its head is in another project.
    pub from_fork: bool,
    /// Whether it can merge now.
    pub merge_state: wit::Mergeable,
    /// The blueprints it says it closes, as the site records it.
    pub closes: Vec<wit::RefBlueprintNo>,
    /// When its title or body was last edited; None when unedited.
    pub edited: Option<i64>,
    /// The last account to edit them; None when unedited, or where the
    /// site names nobody.
    pub editor: Option<wit_site::Account>,
}

/// The answer of the change read's last question (`ChangeEdits`), as
/// the factory reads it (`port/code_host/change.rs`, `ask_change`,
/// `RepoNode::read`): the answer's pull request must be the one asked;
/// its closing references must be whole on their one page, past which
/// the read is `Unread(Cut)`; a closing reference of the answer's own
/// repository is this project's, another's names its project; an
/// edited pull request whose editor the site no longer names is the
/// site's ghost, so an edited text never reads as unedited.
pub(crate) fn change_edits(body: &[u8]) -> Got<ChangeGives> {
    worded(change_edits_answer(body))
}

/// The question's answer read; see [`change_edits`].
fn change_edits_answer(body: &[u8]) -> Read<ChangeGives> {
    let answer = data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the repository by its id: an answer without
    // it is no answer, and it is the pin that tells a closing reference
    // of this project from one of another.
    let here = repository.get("databaseId").and_then(Value::as_u64)?;
    let pull = repository.get("pullRequest").filter(|p| !p.is_null())?;
    let no = pull.get("number").and_then(Value::as_u64)?;
    let head = text(pull, "headRefOid")
        .filter(|o| commit_ok(o))?
        .to_string();
    let updated = from_iso(text(pull, "updatedAt")?)?;
    let from_fork = pull.get("isCrossRepository").and_then(Value::as_bool)?;
    let merge_state = merge_state_of(
        pull.get("mergeable").and_then(Value::as_str),
        pull.get("mergeStateStatus").and_then(Value::as_str),
    );
    // The blueprints it says it closes, whole on their one page: past
    // the page the read is cut, and a count that disagrees with the
    // nodes while none follows is the one inconsistent word.
    let closing = pull
        .get("closingIssuesReferences")
        .filter(|c| !c.is_null())?;
    let nodes = take!(whole_nodes(closing, ONE_PAGE));
    let closes = nodes
        .iter()
        .map(|node| {
            let number = positive_number(node)?;
            let other = node.get("repository").filter(|r| r.is_object())?;
            Some(
                if other.get("databaseId").and_then(Value::as_u64) == Some(here) {
                    wit::RefBlueprintNo::Here(number.to_string())
                } else {
                    wit::RefBlueprintNo::Elsewhere(wit::RefBlueprintNoElsewhere {
                        project: text(other, "nameWithOwner")?.to_string(),
                        item: number.to_string(),
                    })
                },
            )
        })
        .collect::<Option<Vec<_>>>()?;
    let edited = match pull.get("lastEditedAt") {
        None | Some(Value::Null) => None,
        Some(at) => Some(from_iso(at.as_str()?)?),
    };
    let editor = match pull.get("editor") {
        None | Some(Value::Null) => None,
        Some(editor) if editor.is_object() => Some(account_of(editor)?),
        Some(_) => return None,
    };
    // A pull the site says was edited whose editor the site no longer
    // names is the site's ghost: an edited text never reads as unedited.
    let editor = match (edited, editor) {
        (Some(_), None) => Some(ghost()),
        (_, editor) => editor,
    };
    Some(Ok(ChangeGives {
        no,
        head,
        updated,
        from_fork,
        merge_state,
        closes,
        edited,
        editor,
    }))
}

// The delta pages. The three deltas (crate::reads_delta) ask the issues
// connection and the pull requests connection page by page; each answer
// names the cursor of the next page beside the page, which is what the
// delta carries in its cursor while it reads on.

/// One issue of the deltas' issues question: the digest as [`digest_of`]
/// reads it, its text as it stands (the delta strips its markers), the
/// time it closed where it did, and the time the site last saw it
/// change, which the delta's cursor marks by.
#[derive(Clone)]
pub struct DeltaIssue {
    /// The number the node names, as the delta's cursor holds it.
    pub number: u64,
    /// The ticket, read whole but for its notes and history.
    pub digest: wit_site::TicketDigest,
    /// Its text as it stands, markers and all.
    pub body: String,
    /// When it closed, None while it stands open.
    pub closed: Option<i64>,
    /// When the site last saw it change.
    pub updated: i64,
    /// Its parts, whole, or the word for why they cannot be read.
    pub parts: Got<wit_site::WholePart>,
}

/// One page of the deltas' issues question: the issues it gives and the
/// cursor of the next page, None where the list ends with this page.
pub fn delta_issues(body: &[u8]) -> Got<(Vec<DeltaIssue>, Option<String>)> {
    worded(delta_issues_read(body))
}

/// [`delta_issues`]: None is an answer that does not parse.
fn delta_issues_read(body: &[u8]) -> Read<(Vec<DeltaIssue>, Option<String>)> {
    let data = data(body)?;
    let repository = data.get("repository").filter(|r| !r.is_null())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issues = repository.get("issues").filter(|i| i.is_object())?;
    let (nodes, next) = take!(delta_page(issues));
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        let digest = take!(digest_of(node, here));
        // An issue without its parts or their count is no answer of the
        // document; one whose parts do not read whole has the word for it.
        for asked in ["subIssues", "subIssuesSummary"] {
            node.get(asked).filter(|s| !s.is_null())?;
        }
        let parts = worded(parts_of(node, here));
        let number = positive_number(node)?;
        let body = text(node, "body")?.to_string();
        let closed = match node.get("closedAt") {
            None | Some(Value::Null) => None,
            Some(at) => Some(from_iso(at.as_str()?)?),
        };
        let updated = from_iso(text(node, "updatedAt")?)?;
        out.push(DeltaIssue {
            number,
            digest,
            body,
            closed,
            updated,
            parts,
        });
    }
    Some(Ok((out, next)))
}

/// One page of the deltas' pull requests question: the digests and the
/// cursor of the next page, None where the list ends with this page.
/// Each digest is as [`pull_with_body`] reads it, with its body and
/// against the answered project's id.
pub fn delta_changes(body: &[u8]) -> Got<(Vec<wit_site::ChangeDigest>, Option<String>)> {
    worded(delta_changes_read(body))
}

/// [`delta_changes`]: None is an answer that does not parse.
fn delta_changes_read(body: &[u8]) -> Read<(Vec<wit_site::ChangeDigest>, Option<String>)> {
    let data = data(body)?;
    let repository = data.get("repository").filter(|r| !r.is_null())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let pulls = repository.get("pullRequests").filter(|p| p.is_object())?;
    let (nodes, next) = take!(delta_page(pulls));
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        out.push(take!(pull_with_body(node, here)));
    }
    Some(Ok((out, next)))
}

/// One connection page of a delta question: its nodes, held to the one
/// page the document asks, and the cursor the answer names for the next
/// page. A page that says more follows and names no cursor is no answer
/// the document can give.
fn delta_page(conn: &Value) -> Read<(Vec<&Value>, Option<String>)> {
    let info = conn.get("pageInfo").filter(|p| p.is_object())?;
    let more = info.get("hasNextPage").and_then(Value::as_bool)?;
    let nodes = nodes_of(conn, ONE_PAGE)?;
    let end = match info.get("endCursor") {
        None | Some(Value::Null) => None,
        Some(c) => Some(c.as_str().filter(|s| !s.is_empty())?.to_string()),
    };
    if more && end.is_none() {
        return None;
    }
    Some(Ok((nodes.iter().collect(), end)))
}
