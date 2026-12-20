//! The three deltas: the cursor, the place it names, and the reads that
//! move it (tickets, blueprints, changes). The reference is the industry
//! port's `ports/deltas.rs`, ported as it stands with the three holds
//! tehas-factory#5006 asks for, each kept where its rule stands:
//!
//! - The comments list names a comment's item by its issue link and
//!   carries no pull request link, so a comment is matched to its item by
//!   the number that issue link names, held to the items this pass read:
//!   a comment of a change the changes read saw is that change's
//!   comment, a comment of another project is passed over, and a comment
//!   of an item the read has not reached stands (the read stops there
//!   and the list is re-read whole next pass; only items already taken
//!   in it are skipped).
//! - The two reads of the changes delta cannot let a change made between
//!   them, with a newer comment behind it, move the cursor past it: the
//!   standing comment above is what holds the cursor back, and the page
//!   it resumes at is reset so the next pass reads the items list from
//!   its start and finds the change with its comment.
//! - A read with no cursor, or far behind, applies the page cap before
//!   it reads every page: past [`PAGES_MAX`] pages of a list it answers
//!   what it has, with more. The delta never answers the cut outcome.
//!
//! The cursor text is this module's own `v1` text: the version, which
//! list, the second each of the two lists got to with the items already
//! taken in it, and for changes the page it resumes at. A cursor text
//! this module did not write is `Refused(Invalid)`; no older text reaches
//! it. A cursor marks the second a list got to and the items already
//! taken in that second: the second a list got to is read again whole
//! next pass, and only items already taken in it are skipped.
//!
//! Pure apart from the [`Ask`] seam: no request is built here beyond the
//! calls handed to the seam, and no effect of the host is touched (R13).
//! The values are the world's own records (`TicketDelta` and its kin),
//! as the plugin's other readers answer; the ports' shared delta types
//! join with the caller work (tehas-factory#3325).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::reads_graphql::{self, DeltaIssue};
use crate::reads_rest::{
    epoch,
    issue::{Ask, ISSUES_GET, PULLS_GET},
    read_markers_of, rest_account, segment, text_sum, web_link,
};
use crate::routes::Call;
use crate::web_words::Instance;

/// The one cursor text this module writes and reads. Other texts are
/// refused: no older text reaches this module.
const VERSION: &str = "v1";

/// The pages of one list one pass reads at most. Past them the pass
/// answers what it has, with more: a read with no cursor, or far behind,
/// never reads every page before it answers (tehas-factory#5006).
const PAGES_MAX: usize = 12;

/// The `per_page` of the comments list, the site's own page size.
const REST_PAGE: usize = 100;

/// The issues connection of the deltas: `since` the item mark, read on
/// by its cursor.
pub const DELTA_ISSUES: &str = "deltas.issues";

/// The repository's issue comments list: `sort`ed by update, ascending,
/// `since` the comment mark, read on by time and by the header's page.
pub const DELTA_COMMENTS: &str = "deltas.comments";

/// The pull requests connection of the changes delta: read on by its
/// `after`, the page the cursor resumes at.
pub const DELTA_CHANGES: &str = "deltas.changes";

/// Which list a place is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// The tickets.
    Tickets,
    /// The blueprints.
    Blueprints,
    /// The changes.
    Changes,
}

impl Of {
    /// The word the cursor text names the list by.
    pub fn word(self) -> &'static str {
        match self {
            Of::Tickets => "tickets",
            Of::Blueprints => "blueprints",
            Of::Changes => "changes",
        }
    }
}

/// How far one list of a place got: the second it reached and the items
/// already taken in it. The second is read again whole next pass, and
/// only the items named here are skipped in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The second the list got to.
    pub at: i64,
    /// The items already taken at that second.
    pub seen: Vec<u64>,
}

/// Where the lists of one delta stand: the second each got to with its
/// taken items, and for the changes the page it resumes at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Which list.
    pub of: Of,
    /// How far the items list got.
    pub items: Option<Mark>,
    /// How far the comments list got.
    pub comments: Option<Mark>,
    /// The page the changes list resumes at, of the changes place only.
    pub page: Option<String>,
}

impl Place {
    /// The place a cursor names, refusing any text this module did not
    /// write: no ask has happened yet when this is called, so a cursor
    /// that is none sends nothing.
    pub fn parse(of: Of, from: Option<&str>) -> Result<Self, Outcome> {
        let refused = || Outcome::Refused(Refusal::Invalid);
        let Some(text) = from else {
            return Ok(Self {
                of,
                items: None,
                comments: None,
                page: None,
            });
        };
        let parts: Vec<&str> = text.split(' ').collect();
        if parts.len() != 5 || parts[0] != VERSION || parts[1] != of.word() {
            return Err(refused());
        }
        let (items, comments, page) = match (
            parts[2].strip_prefix("i="),
            parts[3].strip_prefix("c="),
            parts[4].strip_prefix("p="),
        ) {
            (Some(i), Some(c), Some(p)) => (i, c, p),
            _ => return Err(refused()),
        };
        let items = mark_of(items).ok_or_else(refused)?;
        let comments = mark_of(comments).ok_or_else(refused)?;
        let page = if page == "-" {
            None
        } else {
            if of != Of::Changes || !page_ok(page) {
                return Err(refused());
            }
            Some(page.to_string())
        };
        Ok(Self {
            of,
            items,
            comments,
            page,
        })
    }

    /// The cursor text of this place.
    pub fn cursor(&self) -> String {
        format!(
            "{VERSION} {} i={} c={} p={}",
            self.of.word(),
            mark_text(self.items.as_ref()),
            mark_text(self.comments.as_ref()),
            self.page.as_deref().unwrap_or("-"),
        )
    }
}

/// The cursor of a reader that starts at a second it has read up to:
/// each mark names the second with nothing taken in it, so the next pass
/// reads that second again and answers only what it has not taken.
pub fn resume_cursor(of: Of, items: Option<i64>, comments: Option<i64>) -> String {
    let place = Place {
        of,
        items: items.map(|at| Mark {
            at,
            seen: Vec::new(),
        }),
        comments: comments.map(|at| Mark {
            at,
            seen: Vec::new(),
        }),
        page: None,
    };
    place.cursor()
}

/// The mark a cursor word names: `-` for none, else the second, a colon,
/// and the items taken in it, each a plain decimal and none of them
/// twice. The outer None is a word that names no mark.
fn mark_of(word: &str) -> Option<Option<Mark>> {
    if word == "-" {
        return Some(None);
    }
    let (at, seen) = word.split_once(':')?;
    let at: i64 = decimal(at)?.parse().ok()?;
    let mut taken = Vec::new();
    if !seen.is_empty() {
        for part in seen.split(',') {
            let id: u64 = decimal(part)?.parse().ok()?;
            if taken.contains(&id) {
                return None;
            }
            taken.push(id);
        }
    }
    Some(Some(Mark { at, seen: taken }))
}

/// The cursor word of a mark: none is `-`, a mark its second, a colon,
/// and its taken items joined by commas.
fn mark_text(mark: Option<&Mark>) -> String {
    match mark {
        None => "-".to_string(),
        Some(mark) => format!(
            "{}:{}",
            mark.at,
            mark.seen
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<String>>()
                .join(",")
        ),
    }
}

/// A plain decimal word: digits alone, no sign, no leading zero.
fn decimal(word: &str) -> Option<&str> {
    if word.is_empty()
        || !word.bytes().all(|b| b.is_ascii_digit())
        || (word.len() > 1 && word.starts_with('0'))
    {
        return None;
    }
    Some(word)
}

/// A page cursor the resume word may carry: the site's own run, kept
/// whole and short.
fn page_ok(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= 256
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'_' | b'-'))
}

/// Whether an item of a second is still to be taken: past the second the
/// list got to, or in it and not among the items already taken.
fn fresh(mark: Option<&Mark>, at: i64, id: u64) -> bool {
    match mark {
        None => true,
        Some(mark) => at > mark.at || (at == mark.at && !mark.seen.contains(&id)),
    }
}

/// The mark a list moves to when it takes an item: to its second with
/// only it taken, or into the second it stands at with it added.
fn advance(mark: &mut Option<Mark>, at: i64, id: u64) {
    match mark {
        Some(mark) if at > mark.at => {
            mark.at = at;
            mark.seen = vec![id];
        }
        Some(mark) if at == mark.at => {
            if !mark.seen.contains(&id) {
                mark.seen.push(id);
            }
        }
        Some(_) => {}
        None => *mark = Some(Mark { at, seen: vec![id] }),
    }
}

/// The `since` word of a mark: the second it stands at, as the site
/// writes it. The second is asked inclusive: the read re-reads it whole.
fn since(mark: Option<&Mark>) -> Option<String> {
    mark.map(|mark| stamp(mark.at))
}

/// The site's word of a second: UTC, the strict shape it reads back.
fn stamp(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        (rest / 60) % 60,
        rest % 60
    )
}

/// The civil date of a day count, Hinnant's algorithm as the inverse of
/// the `reads_graphql` reading of the same shape.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// One entry of a list the read gave: the second it stands at, the item
/// it is, the value it gives (None for an item passed over, which moves
/// the mark and is told to no one), and the page of the list it was read
/// from, which the changes cursor resumes at.
struct Entry<T> {
    at: i64,
    id: u64,
    value: Option<T>,
    page: Option<String>,
}

/// The entries of a read, oldest first: the site gives its lists so,
/// and the sort keeps it so whatever the answer says.
fn oldest_first<T>(mut entries: Vec<Entry<T>>) -> Vec<Entry<T>> {
    entries.sort_by(|a, b| a.at.cmp(&b.at).then(a.id.cmp(&b.id)));
    entries
}

/// What one pass takes: the items and comments it gives, whether more
/// wait past them, and the page the items list resumes at where the
/// bound cut it before its entries ran out.
struct Took<A, B> {
    items: Vec<(u64, A)>,
    comments: Vec<(u64, B)>,
    more: bool,
    past: Option<Option<String>>,
}

/// The take of the two lists: oldest first, an item of a second before a
/// comment of the same one, the marks moved as each entry is taken or
/// passed over, and the bound held to the entries that give. An entry
/// the bound stops is not taken and its mark does not move: the read
/// comes back to it.
fn take<A: Clone, B: Clone>(
    place: &mut Place,
    items: Vec<Entry<A>>,
    comments: Vec<Entry<B>>,
    bound: usize,
) -> Took<A, B> {
    let items = oldest_first(items);
    let comments = oldest_first(comments);
    let mut took_items = Vec::new();
    let mut took_comments = Vec::new();
    let mut more = false;
    let mut i = 0usize;
    let mut j = 0usize;
    loop {
        let from_items = match (items.get(i), comments.get(j)) {
            (None, None) => break,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (Some(item), Some(comment)) => item.at <= comment.at,
        };
        let full = took_items.len() + took_comments.len() >= bound;
        if from_items {
            let entry = &items[i];
            if entry.value.is_some() && full {
                more = true;
                break;
            }
            advance(&mut place.items, entry.at, entry.id);
            if let Some(value) = entry.value.clone() {
                took_items.push((entry.id, value));
            }
            i += 1;
        } else {
            let entry = &comments[j];
            if entry.value.is_some() && full {
                more = true;
                break;
            }
            advance(&mut place.comments, entry.at, entry.id);
            if let Some(value) = entry.value.clone() {
                took_comments.push((entry.id, value));
            }
            j += 1;
        }
    }
    let past = if i < items.len() {
        Some(items[i].page.clone())
    } else {
        None
    };
    Took {
        items: took_items,
        comments: took_comments,
        more,
        past,
    }
}

/// What one read of an items list gave: its entries and every number
/// its pages carried (taken or not, which is what a comment is matched
/// to), and whether the list ended.
struct ItemsRead<T> {
    entries: Vec<Entry<T>>,
    seen: BTreeSet<u64>,
    ended: bool,
}

/// The call of a persisted question with the caller's argument words.
fn call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The call of a rest read with the caller's query pairs.
fn query_call(query: Vec<(String, String)>) -> Call {
    Call {
        arguments: Vec::new(),
        query,
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The issues connection page by page: `since` the mark, read on by its
/// cursor, capped at [`PAGES_MAX`] pages. Every number a page carried is
/// noted for the comments to match to; only fresh items become entries.
fn issues_since<A: Ask>(
    host: &mut A,
    mark: Option<&Mark>,
    enough: usize,
) -> Result<ItemsRead<DeltaIssue>, Outcome> {
    let mut read = ItemsRead {
        entries: Vec::new(),
        seen: BTreeSet::new(),
        ended: false,
    };
    let mut cursor: Option<String> = None;
    for _page in 0..PAGES_MAX {
        let mut arguments = Vec::new();
        if let Some(word) = since(mark) {
            arguments.push(("since".to_string(), word));
        }
        if let Some(word) = &cursor {
            arguments.push(("cursor".to_string(), word.clone()));
        }
        let answer = host.ask(DELTA_ISSUES, call(arguments))?;
        let (issues, next) = reads_graphql::delta_issues(&answer.body).map_err(Outcome::Unread)?;
        for issue in issues {
            // A number a page has already carried is no second entry of
            // it: the seen set holds every number the pages gave, and
            // only the page that first carried it makes an entry.
            if !read.seen.insert(issue.number) {
                continue;
            }
            if fresh(mark, issue.updated, issue.number) {
                read.entries.push(Entry {
                    at: issue.updated,
                    id: issue.number,
                    value: Some(issue),
                    page: None,
                });
            }
        }
        if read.entries.len() > enough {
            return Ok(read);
        }
        match next {
            Some(next_cursor) => cursor = Some(next_cursor),
            None => {
                read.ended = true;
                return Ok(read);
            }
        }
    }
    Ok(read)
}

/// What one read of the pull requests list gave, beside the entries:
/// the page the next pass starts at where the entries run out.
struct ChangesRead {
    inner: ItemsRead<wit_site::ChangeDigest>,
    resume: Option<String>,
}

/// The pull requests connection page by page: read on by its `after`,
/// the page the cursor resumes at, capped at [`PAGES_MAX`] pages. Each
/// fresh digest becomes an entry carrying the page it was read from, so
/// the cursor can resume at the page of the first entry the bound left.
fn changes_from<A: Ask>(
    host: &mut A,
    place: &Place,
    enough: usize,
) -> Result<ChangesRead, Outcome> {
    let mark = place.items.clone();
    let mut read = ChangesRead {
        inner: ItemsRead {
            entries: Vec::new(),
            seen: BTreeSet::new(),
            ended: false,
        },
        resume: place.page.clone(),
    };
    let mut after = place.page.clone();
    for _page in 0..PAGES_MAX {
        let mut arguments = Vec::new();
        if let Some(word) = &after {
            arguments.push(("after".to_string(), word.clone()));
        }
        let answer = host.ask(DELTA_CHANGES, call(arguments))?;
        let (changes, next) =
            reads_graphql::delta_changes(&answer.body).map_err(Outcome::Unread)?;
        for change in changes {
            let Some(number) = change.no.parse::<u64>().ok().filter(|number| *number > 0) else {
                return Err(Outcome::Unread(Unread::Malformed));
            };
            if !read.inner.seen.insert(number) {
                continue;
            }
            if fresh(mark.as_ref(), change.updated, number) {
                read.inner.entries.push(Entry {
                    at: change.updated,
                    id: number,
                    value: Some(change),
                    page: after.clone(),
                });
            }
        }
        if read.inner.entries.len() > enough {
            return Ok(read);
        }
        match next {
            Some(next_after) => after = Some(next_after),
            None => {
                read.inner.ended = true;
                read.resume = after;
                return Ok(read);
            }
        }
    }
    read.resume = after;
    Ok(read)
}

/// Which half of the site a comments read reads for: which probe names
/// an unknown number, and whether a kept comment's markers are read as
/// a blueprint's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Half {
    Blueprints,
    Changes,
}

/// What one read of the comments list gave: its entries (a comment of
/// an item this pass read is given, one passed over moves the mark and
/// is told to no one), whether the list ended, and whether the read
/// stood at a comment of an item it should have read and did not.
struct CommentsRead {
    entries: Vec<Entry<(u64, wit_site::Comment)>>,
    ended: bool,
    stalled: bool,
}

/// The comments list page by page: `sort`ed by update ascending,
/// `since` the mark, capped at [`PAGES_MAX`] pages. A full page reads on
/// from the second its last comment stood at, so a comment edited
/// meanwhile is not lost; a page all of one second reads on by the
/// header's next page. A comment is kept when its issue link names an
/// item this pass read (fault one, tehas-factory#5006: the list carries
/// the issue link and no pull request link, so that link is what names
/// the item); a comment of another project, or of an item the site does
/// not hold at all for this half, is passed over, its mark moved and its
/// story told once; and a comment whose item the site holds and whose
/// own time stands at or past the second the items list started from, so
/// this pass should have read that item and did not, stops the read and
/// stands (fault two): the comment mark does not move past it, and the
/// changes cursor resets so the next pass re-reads the items list whole
/// and takes the change with the comment on it.
fn comments_since<A: Ask>(
    host: &mut A,
    instance: &Instance,
    mark: Option<&Mark>,
    enough: usize,
    half: Half,
    seen: &BTreeSet<u64>,
    items_from: Option<i64>,
) -> Result<CommentsRead, Outcome> {
    let (owner, name) = instance.words();
    let malformed = || Outcome::Unread(Unread::Malformed);
    let mut read = CommentsRead {
        entries: Vec::new(),
        ended: false,
        stalled: false,
    };
    let mut ids: BTreeSet<u64> = BTreeSet::new();
    let mut probes: BTreeMap<u64, Option<i64>> = BTreeMap::new();
    let mut gave = 0usize;
    let mut from: Option<i64> = mark.map(|mark| mark.at);
    for _page in 0..PAGES_MAX {
        let mut query = vec![
            ("sort".to_string(), "updated".to_string()),
            ("direction".to_string(), "asc".to_string()),
            ("per_page".to_string(), REST_PAGE.to_string()),
        ];
        if let Some(at) = from {
            query.push(("since".to_string(), stamp(at)));
        }
        let answer = host.ask(DELTA_COMMENTS, query_call(query))?;
        let rows: Vec<Value> = serde_json::from_slice(&answer.body).map_err(|_| malformed())?;
        let mut times = Vec::with_capacity(rows.len());
        for row in &rows {
            times.push(comment_times(row).ok_or_else(malformed)?);
        }
        let full = rows.len() >= REST_PAGE;
        let first = times.first().map(|(_, _, at)| *at);
        let last = times.last().map(|(_, _, at)| *at);
        let mut stopped = false;
        for (row, (id, created, updated)) in rows.iter().zip(times) {
            if !ids.insert(id) {
                continue;
            }
            if !fresh(mark, updated, id) {
                continue;
            }
            let target = comment_target(row, owner, name).ok_or_else(malformed)?;
            let value = match target {
                Target::Foreign => None,
                Target::Number(number) => {
                    if seen.contains(&number) {
                        Some((number, comment(row, id, created, updated, half, number)?))
                    } else {
                        match probe(host, &mut probes, half, number)? {
                            None => None,
                            Some(parent) if items_from.is_none_or(|from| parent >= from) => {
                                read.stalled = true;
                                stopped = true;
                                break;
                            }
                            Some(_) => {
                                Some((number, comment(row, id, created, updated, half, number)?))
                            }
                        }
                    }
                }
            };
            if value.is_some() {
                gave += 1;
            }
            read.entries.push(Entry {
                at: updated,
                id,
                value,
                page: None,
            });
            if gave > enough {
                return Ok(read);
            }
        }
        if stopped {
            return Ok(read);
        }
        if !full {
            read.ended = true;
            return Ok(read);
        }
        // Read on by time so a comment edited meanwhile is not lost, and
        // by the header's next page when the page stands all of one
        // second.
        if last.is_some_and(|at| Some(at) != first && Some(at) != from) {
            from = last;
        } else {
            match next_since(&answer.headers) {
                Some(word) => from = Some(epoch(&word).ok_or_else(malformed)?),
                None => {
                    read.ended = true;
                    return Ok(read);
                }
            }
        }
    }
    Ok(read)
}

/// Whether a comment's issue link names an item of this repository (the
/// number it names) or of another one, and None where the link is no
/// comment address at all.
enum Target {
    Number(u64),
    Foreign,
}

/// The item a comment's issue link names: `api.github.com`'s issue
/// address of this repository and the number it names, held to the
/// instance's two words, case folded as the site folds them; another
/// project's is a comment of no item of this delta.
fn comment_target(row: &Value, owner: &str, name: &str) -> Option<Target> {
    let url = row.get("issue_url")?.as_str()?;
    let rest = url.strip_prefix("https://api.github.com/repos/")?;
    let parts: Vec<&str> = rest.split('/').collect();
    match parts.as_slice() {
        [o, r, "issues", word] if segment(o) && segment(r) && decimal(word).is_some() => {
            let number = word.parse::<u64>().ok().filter(|number| *number > 0)?;
            if o.eq_ignore_ascii_case(owner) && r.eq_ignore_ascii_case(name) {
                Some(Target::Number(number))
            } else {
                Some(Target::Foreign)
            }
        }
        _ => None,
    }
}

/// The number, the writing time and the touching time of one comment
/// row, None where a field every comment has does not read.
fn comment_times(row: &Value) -> Option<(u64, i64, i64)> {
    let id = row.get("id").and_then(Value::as_u64).filter(|id| *id > 0)?;
    let created = epoch(row.get("created_at")?.as_str()?)?;
    let updated = epoch(row.get("updated_at")?.as_str()?)?;
    Some((id, created, updated))
}

/// One comment row as the world's comment: its author as the rest reads
/// it, its text without the markers this realm counts, its revision the
/// sum of the text as it stands. Who edited a touched comment is no word
/// of this answer, so none is told, as the blueprint's comments read
/// holds it too.
fn comment(
    row: &Value,
    id: u64,
    created: i64,
    updated: i64,
    half: Half,
    number: u64,
) -> Result<wit_site::Comment, Outcome> {
    let malformed = || Outcome::Unread(Unread::Malformed);
    let link = row
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !web_link(link) || !link.ends_with(&format!("#issuecomment-{id}")) {
        return Err(malformed());
    }
    let author = match row.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => rest_account(user).ok_or_else(malformed)?,
    };
    let raw = match row.get("body") {
        None | Some(Value::Null) => "",
        Some(body) => body.as_str().ok_or_else(malformed)?,
    };
    let item = match half {
        Half::Blueprints => Some(number),
        Half::Changes => None,
    };
    let (body, markers) = read_markers_of(raw, item);
    Ok(wit_site::Comment {
        id: id.to_string(),
        author,
        editor: None,
        created,
        edited: (updated > created).then_some(updated),
        body,
        markers,
        revision: text_sum(raw),
        raw: Some(raw.to_string()),
        link: link.to_string(),
    })
}

/// Whether the site holds the number as an item of this half's kind,
/// with the second it last stood at: the pull request read answers a
/// change, the issue read an issue whose answer names no pull request.
/// None is a number the site holds by no such name, whose comment is
/// passed over; each number is asked once a pass.
fn probe<A: Ask>(
    host: &mut A,
    cache: &mut BTreeMap<u64, Option<i64>>,
    half: Half,
    number: u64,
) -> Result<Option<i64>, Outcome> {
    if let Some(known) = cache.get(&number) {
        return Ok(*known);
    }
    let (operation, as_issue) = match half {
        Half::Blueprints => (ISSUES_GET, true),
        Half::Changes => (PULLS_GET, false),
    };
    let present = match host.ask(
        operation,
        call(vec![("number".to_string(), number.to_string())]),
    ) {
        Ok(answer) => {
            let v: Value = serde_json::from_slice(&answer.body)
                .map_err(|_| Outcome::Unread(Unread::Malformed))?;
            let pull = v.get("pull_request").is_some_and(|pull| !pull.is_null());
            match (as_issue, pull) {
                // An issue number the site holds as a pull request is no
                // blueprint's item; a pull request answer, which names no
                // pull request of its own, is a change.
                (true, true) => None,
                _ => {
                    let at = v
                        .get("updated_at")
                        .and_then(Value::as_str)
                        .and_then(epoch)
                        .ok_or(Outcome::Unread(Unread::Malformed))?;
                    Some(at)
                }
            }
        }
        Err(Outcome::NotFound) => None,
        Err(other) => return Err(other),
    };
    cache.insert(number, present);
    Ok(present)
}

/// The `since` word of the header's next page: the second it asks from,
/// None where the answer names no next page.
fn next_since(headers: &[(String, String)]) -> Option<String> {
    let link = headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("link"))?
        .1
        .clone();
    link.split(',').find_map(link_next)
}

/// One `Link` header segment: its address's `since` word, None unless
/// the segment is the next page.
fn link_next(part: &str) -> Option<String> {
    let mut bits = part.trim().split(';');
    let url = bits.next()?.trim();
    let next = bits.any(|bit| {
        let bit = bit.trim();
        bit.eq_ignore_ascii_case("rel=\"next\"") || bit.eq_ignore_ascii_case("rel=next")
    });
    if !next {
        return None;
    }
    let inner = url.strip_prefix('<')?.strip_suffix('>')?;
    let query = inner.split_once('?')?.1;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix("since="))
        .map(str::to_string)
}

// The three deltas. Each refuses a cursor this module did not write
// before any ask, reads its lists capped, and answers what it has with
// more: never the cut outcome.

/// The tickets since a cursor: the issues the site lists, oldest first
/// up to the bound, each with its parts and whole but for its notes and
/// history. The notes
/// of the world's record are the conversation read's alone; this delta
/// gives none, as the industry's holds it.
pub fn tickets<A: Ask>(
    host: &mut A,
    from: Option<&str>,
    bound: u32,
) -> Result<wit_site::TicketDelta, Outcome> {
    let mut place = Place::parse(Of::Tickets, from)?;
    let items = issues_since(host, place.items.as_ref(), bound as usize)?;
    let no_comments: Vec<Entry<(u64, wit_site::Comment)>> = Vec::new();
    let took = take(&mut place, items.entries, no_comments, bound as usize);
    let gave = !took.items.is_empty();
    let mut tickets = Vec::with_capacity(took.items.len());
    for (_, issue) in took.items {
        let (text, _markers) = read_markers_of(&issue.body, Some(issue.number));
        // More parts than the document's one page holds are too many for
        // this read, and are never told as fewer.
        let parts = issue.parts.map_err(|word| {
            Outcome::Unread(match word {
                Unread::Cut => Unread::TooLarge,
                other => other,
            })
        })?;
        tickets.push(wit_out::TicketChange {
            digest: issue.digest,
            text,
            closed: issue.closed,
            parts,
        });
    }
    Ok(wit_site::TicketDelta {
        tickets,
        notes: Vec::new(),
        next: place.cursor(),
        more: took.more || (!items.ended && gave),
    })
}

/// The blueprints since a cursor: the issues the site lists and the
/// comments on them, oldest first up to the bound. A comment is a
/// blueprint's when its issue link names a blueprint this pass read. A
/// pass that a standing comment left with nothing to give is made again
/// at once, as for the changes ([`changes`]).
pub fn blueprints<A: Ask>(
    host: &mut A,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
) -> Result<wit_site::BlueprintDelta, Outcome> {
    let (first, held) = blueprints_pass(host, instance, from, bound)?;
    if !held {
        return Ok(first);
    }
    let (mut again, held) = blueprints_pass(host, instance, Some(&first.next), bound)?;
    again.more &= !held;
    Ok(again)
}

/// One pass of the blueprints delta, and whether a standing comment left
/// it with nothing to give.
fn blueprints_pass<A: Ask>(
    host: &mut A,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
) -> Result<(wit_site::BlueprintDelta, bool), Outcome> {
    let mut place = Place::parse(Of::Blueprints, from)?;
    let ItemsRead {
        entries,
        seen,
        ended,
    } = issues_since(host, place.items.as_ref(), bound as usize)?;
    let CommentsRead {
        entries: comment_entries,
        ended: comments_ended,
        stalled,
    } = comments_since(
        host,
        instance,
        place.comments.as_ref(),
        bound as usize,
        Half::Blueprints,
        &seen,
        place.items.as_ref().map(|mark| mark.at),
    )?;
    let took = take(&mut place, entries, comment_entries, bound as usize);
    let gave = !(took.items.is_empty() && took.comments.is_empty());
    let blueprints = took
        .items
        .into_iter()
        .map(|(no, issue)| {
            let title = issue.digest.title.clone();
            let (body, _markers) = read_markers_of(&issue.body, Some(no));
            let revision = reads_graphql::revision_of(&title, &issue.body);
            wit_out::BlueprintChange {
                no: no.to_string(),
                title,
                body,
                open: matches!(issue.digest.state, wit_out::TicketState::Open),
                closed: issue.closed,
                revision,
            }
        })
        .collect();
    let comments = took
        .comments
        .into_iter()
        .map(|(_, (number, comment))| (number.to_string(), comment))
        .collect();
    let delta = wit_site::BlueprintDelta {
        blueprints,
        comments,
        next: place.cursor(),
        more: took.more || ((!ended || !comments_ended) && gave) || stalled,
    };
    Ok((delta, stalled && !gave))
}

/// The changes since a cursor: the pull requests the site lists and the
/// comments on them, oldest first up to the bound, the changes list
/// resuming at the page the cursor holds. A comment is a change's when
/// its issue link names a change this pass read; the change read runs
/// first, and a comment of a change made meanwhile stands until the next
/// pass reads it (tehas-factory#5006).
///
/// A delta that says more never holds nothing. Where such a comment left a
/// pass with nothing to give, the next pass is made here at once; where
/// the list still does not give the change, the delta says no more waits,
/// and the comment stands behind its cursor for the next read.
pub fn changes<A: Ask>(
    host: &mut A,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
) -> Result<wit_site::ChangeDelta, Outcome> {
    let (first, held) = changes_pass(host, instance, from, bound)?;
    if !held {
        return Ok(first);
    }
    let (mut again, held) = changes_pass(host, instance, Some(&first.next), bound)?;
    again.more &= !held;
    Ok(again)
}

/// One pass of the changes delta, and whether a standing comment left it
/// with nothing to give.
fn changes_pass<A: Ask>(
    host: &mut A,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
) -> Result<(wit_site::ChangeDelta, bool), Outcome> {
    let mut place = Place::parse(Of::Changes, from)?;
    let read = changes_from(host, &place, bound as usize)?;
    let CommentsRead {
        entries: comment_entries,
        ended: comments_ended,
        stalled,
    } = comments_since(
        host,
        instance,
        place.comments.as_ref(),
        bound as usize,
        Half::Changes,
        &read.inner.seen,
        place.items.as_ref().map(|mark| mark.at),
    )?;
    let took = take(
        &mut place,
        read.inner.entries,
        comment_entries,
        bound as usize,
    );
    let gave = !(took.items.is_empty() && took.comments.is_empty());
    // The cursor resumes at the page of the first entry the bound left;
    // where a comment stood, at the start again, so the next pass reads
    // the list whole and the change it missed cannot be passed by.
    place.page = if stalled {
        None
    } else {
        took.past.unwrap_or_else(|| read.resume.clone())
    };
    let changes = took.items.into_iter().map(|(_, change)| change).collect();
    let comments = took
        .comments
        .into_iter()
        .map(|(_, (number, comment))| (number.to_string(), comment))
        .collect();
    let delta = wit_site::ChangeDelta {
        changes,
        comments,
        next: place.cursor(),
        more: took.more || ((!read.inner.ended || !comments_ended) && gave) || stalled,
    };
    Ok((delta, stalled && !gave))
}
