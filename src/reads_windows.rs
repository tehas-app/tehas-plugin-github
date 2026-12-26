//! The reads of a window of the last items, and of the whole: the newest
//! events of a ticket's history and of a change's activity, and the
//! newest notes of a ticket, each walked back from the newest to the
//! oldest until the window is full, and no further than the window asks;
//! and the events from the oldest to the newest, page after page.
//!
//! The parity reference is the factory's GitHub port, its
//! `ports/tickets.rs` (`history_of` at the back) and its built-in
//! adapter's `port/blueprints.rs` (`last_comments`, `comments_from`) and
//! `port/code_host/activity.rs` (the back walk of `activity_of`), each
//! cited where its rule is kept. The events of the walked pages are
//! ordered before the cut, an unmarking, an unassignment and a blocker
//! removed standing after the events that did the same thing in one
//! second; the change's events keep the site's order, whose times never
//! reorder the list. `more` comes from the overshoot: a walk that found
//! more than the window asked of the events it keeps says the whole
//! holds more, and a walk that met the history's beginning does not. A
//! page that says earlier events exist and names no mark to read back
//! from is `Unread(Malformed)`; a walk still running at the page cap is
//! `Unread(Inconsistent)`, for more may still stand before what was
//! read; a mark that breaks the mapping's rule for a page cursor is
//! `Refused(Invalid)` before the ask that would carry it.
//!
//! The notes walk is the count-anchored one of the factory: the issue's
//! own comment count says which page to start on, the pages run to the
//! first one short of a full page, and where the pages from there hold
//! fewer than the window asks, the count ran past the list and the read
//! starts again from the first page, `more` from the start offset beside
//! what was read. At zero asked no page is read and `more` is the
//! count's. The newest of the read are kept, oldest first.
//!
//! The walks hand every answer to [`crate::reads_graphql`]'s readers of
//! the history's events and read the pages' own page info themselves;
//! nothing here is made up, and no clock, network, file, environment or
//! process is read.

use std::collections::BTreeSet;

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_graphql::{self, Asked};
use crate::reads_rest::{
    self,
    issue::{Answered, Ask},
};
use crate::routes::{self, Call};

/// The walked page of a ticket's history, newest first under its
/// `last: 100, before: $cursor`, the component giving the mark.
pub const ISSUE_EVENTS_LAST: &str = "IssueEventsLast";

/// The walked page of a change's activity, same shape.
pub const PULL_EVENTS_LAST: &str = "PullEventsLast";

/// The walked page of a ticket's history, oldest first under its
/// `first: 100, after: $cursor`, the component giving the mark.
pub const ISSUE_EVENTS: &str = "IssueEvents";

/// The walked page of a change's activity, same shape.
pub const PULL_EVENTS: &str = "PullEvents";

/// The whole window's first page, asked beside the ticket digest: the
/// forward document, its history page riding the host's null cursor, the
/// walk carrying the mark from there.
pub const ISSUE_FIRST_WHOLE: &str = "IssueFirstWholeCounted";

/// The last window's first page, asked beside the ticket digest: the
/// back document, its history page riding the host's null cursor, the
/// walk carrying the mark from there.
pub const ISSUE_FIRST_LAST: &str = "IssueFirstLastCounted";

/// Items a page: what one page of these documents holds at most.
const PAGE: usize = 100;

/// The most pages one walk turns, the factory's `PAGES_MAX`: the list
/// that still says more after that hides more before than the cap read,
/// and the walk is `Unread(Inconsistent)`.
const PAGES_MAX: usize = 100;

/// The word each continued page carries the last page's mark under.
const CURSOR: &str = "cursor";

/// The word of a page size, and of which page, of the rest list.
const PER_PAGE: &str = "per_page";
const PAGE_WORD: &str = "page";

/// The ports' answer: the value, or the unread word for why the answer
/// is no value.
type Got<V> = Result<V, Unread>;

/// One event of a walked page, with the item type's `__typename` it was
/// read from, so a read with `only` can keep the kinds it asked alone.
pub type Walked = (String, wit_site::TicketEvent);

/// One page of a ticket's history, read back from the newest: the
/// events the page holds, the site's word on whether earlier events
/// exist, and the mark to read back from where it names one.
pub struct EventsPage {
    /// The number of the issue the page is of.
    pub number: u64,
    /// The page's events, with each one's item type.
    pub events: Vec<Walked>,
    /// The page says earlier events exist.
    pub more: bool,
    /// The mark the next-earlier page is asked under, where named.
    pub cursor: Option<String>,
}

/// One page of a change's activity, read back from the newest.
pub struct PullPage {
    /// The number of the pull request the page is of.
    pub number: u64,
    /// The page's events, in the site's order.
    pub events: Vec<wit_site::ChangeEvent>,
    /// The page says earlier events exist.
    pub more: bool,
    /// The mark the next-earlier page is asked under, where named.
    pub cursor: Option<String>,
}

/// One page of a history answer read back from the newest: the events
/// of the one issue, each with its item type, the page's word on
/// whether earlier events exist, and its mark to read back from. The
/// walked document and the pages document answer this shape, the latter
/// beside its selections of what stands by the ticket; a node the site
/// holds not is skipped, an event whose label no mark can have is
/// dropped, and a page over its own hundred nodes is no answer.
pub fn events_page(body: &[u8]) -> Got<EventsPage> {
    let answer = data(body)?;
    let (issue, here) = issue_of(&answer)?;
    let number = issue_number(issue)?;
    let milestone = milestone_of(issue);
    let (events, more, cursor) = events_of(issue, milestone, here)?;
    Ok(EventsPage {
        number,
        events,
        more,
        cursor,
    })
}

/// One page of the change activity document read back from the newest,
/// its events in the site's order. A review not yet submitted is not
/// listed, a label no mark can have is dropped, and an unknown kind is
/// kept as unknown where its node carries its time.
pub fn pull_page(body: &[u8]) -> Got<PullPage> {
    let answer = data(body)?;
    let pull = answer
        .get("repository")
        .and_then(|r| r.get("pullRequest"))
        .filter(|p| !p.is_null())
        .ok_or(Unread::Malformed)?;
    let number = issue_number(pull)?;
    let events = pull
        .get("events")
        .filter(|e| !e.is_null())
        .ok_or(Unread::Malformed)?;
    let (more, cursor) = page_of(events)?;
    let nodes = events
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or(Unread::Malformed)?;
    if nodes.len() > PAGE || nodes.iter().any(|n| !n.is_object()) {
        return Err(Unread::Malformed);
    }
    let mut items = Vec::new();
    for node in nodes {
        match change_event_of(node) {
            Some(Some(event)) => items.push(event),
            Some(None) => {}
            None => return Err(Unread::Malformed),
        }
    }
    Ok(PullPage {
        number,
        events: items,
        more,
        cursor,
    })
}

/// The one issue of a history answer, with the project's id beside it:
/// None where the answer is no answer of the document.
fn issue_of(answer: &Value) -> Got<(&Value, Option<u64>)> {
    let repository = answer
        .get("repository")
        .filter(|r| r.is_object())
        .ok_or(Unread::Malformed)?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(
        repository
            .get("databaseId")
            .and_then(Value::as_u64)
            .ok_or(Unread::Malformed)?,
    );
    let issue = repository
        .get("issue")
        .filter(|i| i.is_object())
        .ok_or(Unread::Malformed)?;
    Ok((issue, here))
}

/// The number of a node, the site's whole number above zero.
fn issue_number(node: &Value) -> Got<u64> {
    node.get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or(Unread::Malformed)
}

/// The issue's milestone, the id and title an event must name to be of
/// a target, as the history reads it.
fn milestone_of(issue: &Value) -> Option<(u64, &str)> {
    match issue.get("milestone") {
        None | Some(Value::Null) => None,
        Some(m) => Some((
            m.get("number").and_then(Value::as_u64).filter(|n| *n > 0)?,
            m.get("title")?.as_str()?,
        )),
    }
}

/// The page info of a connection read back from the newest: its word on
/// whether earlier items stand, and the mark to continue under.
fn page_of(events: &Value) -> Got<(bool, Option<String>)> {
    let page = events
        .get("pageInfo")
        .filter(|p| !p.is_null())
        .ok_or(Unread::Malformed)?;
    let more = page
        .get("hasPreviousPage")
        .and_then(Value::as_bool)
        .ok_or(Unread::Malformed)?;
    let cursor = page
        .get("startCursor")
        .and_then(Value::as_str)
        .map(str::to_string);
    Ok((more, cursor))
}

/// The events of one issue's connection, each with its item type, with
/// the page's word on more and its mark beside. A null node is skipped,
/// as the history skips it; an event no word of it reads fails the
/// page.
fn events_of(
    issue: &Value,
    milestone: Option<(u64, &str)>,
    here: Option<u64>,
) -> Got<(Vec<Walked>, bool, Option<String>)> {
    let events = issue
        .get("events")
        .filter(|e| !e.is_null())
        .ok_or(Unread::Malformed)?;
    let (more, cursor) = page_of(events)?;
    let nodes = events
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or(Unread::Malformed)?;
    if nodes.len() > PAGE {
        return Err(Unread::Malformed);
    }
    let mut items = Vec::new();
    for node in nodes {
        if node.is_null() {
            continue;
        }
        if !node.is_object() {
            return Err(Unread::Malformed);
        }
        match reads_graphql::event_of(node, milestone, here) {
            Some(Some(event)) => {
                let typename = node
                    .get("__typename")
                    .and_then(Value::as_str)
                    .ok_or(Unread::Malformed)?
                    .to_string();
                items.push((typename, event));
            }
            Some(None) => {}
            None => return Err(Unread::Malformed),
        }
    }
    Ok((items, more, cursor))
}

/// One event of a change's activity, read as the ports' happening, or
/// dropped: the same words the activity read keeps, an unknown kind
/// kept where its node carries its time, a review not yet submitted not
/// listed, and a label no mark can have dropped.
fn change_event_of(node: &Value) -> Option<Option<wit_site::ChangeEvent>> {
    let kind = word(node, "__typename")?;
    let by = match node.get("actor").or_else(|| node.get("author")) {
        None | Some(Value::Null) => None,
        Some(account) => Some(account_of(account)?),
    };
    let at_of = |key: &str| {
        node.get(key)
            .and_then(Value::as_str)
            .and_then(reads_graphql::from_iso)
    };
    let (what, at, committed) = match kind {
        "PullRequestCommit" => {
            let commit = node.get("commit").filter(|c| c.is_object())?;
            let at = reads_graphql::from_iso(word(commit, "committedDate")?)?;
            (wit::ChangeHappened::Pushed, at, Some(at))
        }
        "HeadRefForcePushedEvent" => {
            let at = at_of("createdAt")?;
            let committed = match node.get("afterCommit") {
                None | Some(Value::Null) => None,
                Some(commit) => Some(reads_graphql::from_iso(word(commit, "committedDate")?)?),
            };
            (wit::ChangeHappened::Pushed, at, committed)
        }
        "IssueComment" => (wit::ChangeHappened::Commented, at_of("createdAt")?, None),
        "PullRequestReview" => {
            if word(node, "state")? == "PENDING" {
                return Some(None);
            }
            (wit::ChangeHappened::Reviewed, at_of("submittedAt")?, None)
        }
        kind @ ("LabeledEvent" | "UnlabeledEvent") => {
            let label = node.get("label").filter(|l| l.is_object())?;
            let Some(mark) = reads_graphql::mark_of(word(label, "name")?) else {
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

/// The word of a node.
fn word<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get(key).and_then(Value::as_str)
}

/// The account of an actor, as the activity reads it: the login folded,
/// the kind by the site's word, the id where the answer gives one.
fn account_of(node: &Value) -> Option<wit_site::Account> {
    let login = word(node, "login").filter(|l| !l.is_empty())?;
    let kind = match word(node, "__typename") {
        Some("User") => wit::AccountKind::Person,
        Some("Bot") => wit::AccountKind::Bot,
        _ => wit::AccountKind::Unknown,
    };
    Some(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: reads_graphql::folded(login),
        id: node
            .get("databaseId")
            .and_then(Value::as_u64)
            .map(|d| d.to_string()),
        kind,
    })
}

/// The body of a graphql answer, None where it answers nothing the
/// documents here read.
fn data(body: &[u8]) -> Got<Value> {
    reads_graphql::data(body).ok_or(Unread::Malformed)
}

/// The newest `wanted` events of the ticket's history, oldest first, as
/// the pages of the walked document walk back from the newest: the walk
/// stops when it has found more than `wanted` of the events `keep`
/// asks, or when a page says the history began. The events of the pages
/// are joined oldest first and ordered before the cut, an unmarking, an
/// unassignment and a blocker removed standing after the events that
/// did the same thing in one second; the newest `wanted` are kept, and
/// `more` tells the found past the window, so an overshoot says the
/// whole holds more. `first` is a page already read beside the digest,
/// its number the caller held to the one asked; where none stands, the
/// walk asks the document itself. The number is the component's own word
/// on this document: every page of the walk asks it, and each page's
/// answer is held to it besides ([`ask_page`]).
pub fn events_back<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    wanted: usize,
    first: Option<EventsPage>,
    vouch: Asked,
    keep: &mut dyn FnMut(&Walked) -> bool,
) -> Result<(Vec<Walked>, bool), Outcome> {
    let words = vec![("number".to_string(), number.to_string())];
    let (overshot, pages) = walk(
        host,
        &Question {
            operation,
            number,
            words: &words,
        },
        wanted,
        first.map(|page| (page.number, page.events, page.more, page.cursor)),
        &Reader {
            map: &|body| {
                events_page(body).map(|page| (page.number, page.events, page.more, page.cursor))
            },
            vouch,
        },
        |events: &Vec<Walked>| events.iter().filter(|event| keep(event)).cloned().collect(),
    )?;
    let mut kept: Vec<Walked> = Vec::new();
    for page in pages.into_iter().rev() {
        kept.extend(page);
    }
    kept.sort_by(|(_, a), (_, b)| by_time(a, b));
    if kept.len() > wanted {
        kept.drain(..kept.len() - wanted);
    }
    Ok((kept, overshot))
}

/// The newest `wanted` events of the change's activity, oldest first:
/// the same walk, keeping every event the page gives in the site's
/// order, which its times never reorder. The number is the component's
/// own word on this document: every page of the walk asks it, and each
/// page's answer is held to it besides ([`ask_page`]).
pub fn pull_events_back<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    wanted: usize,
    vouch: Asked,
) -> Result<(Vec<wit_site::ChangeEvent>, bool), Outcome> {
    let words = vec![("number".to_string(), number.to_string())];
    let (overshot, pages) = walk(
        host,
        &Question {
            operation,
            number,
            words: &words,
        },
        wanted,
        None,
        &Reader {
            map: &|body| {
                pull_page(body).map(|page| (page.number, page.events, page.more, page.cursor))
            },
            vouch,
        },
        |events: &Vec<wit_site::ChangeEvent>| events.clone(),
    )?;
    let mut kept: Vec<wit_site::ChangeEvent> = Vec::new();
    for page in pages.into_iter().rev() {
        kept.extend(page);
    }
    if kept.len() > wanted {
        kept.drain(..kept.len() - wanted);
    }
    Ok((kept, overshot))
}

/// The pages a whole window turns at most: the hundred requests one port
/// call may make, less the one the host cuts and the two a ticket's own
/// read asks before its history.
pub const WHOLE_PAGES: usize = 97;

/// One page of a list read forward: the number of the issue or change
/// the answer is of, held to the one asked before the page's own word,
/// and its items beside the cursor to read on from, where more follows.
type Onward<E> = (u64, Got<(Vec<E>, Option<String>)>);

/// One page of a ticket's history read forward (`IssueEvents`, and the
/// first page beside the ticket's digest, `IssueFirstWholeCounted`).
fn history_on(body: &[u8]) -> Got<Onward<Walked>> {
    let (number, page) = reads_graphql::history_numbered(body)?;
    Ok((number, page.map(|page| (page.events, page.next))))
}

/// The whole of a ticket's history, oldest first, of the events `keep`
/// asks: the forward document read page after page under the cursor the
/// page before gave. `first` is the answer of a page already read beside
/// the digest; where none stands, the walk asks the document itself. The
/// host fills the number from the call in flight, and every page's answer
/// is held to it. More events than `bound`, and a list still running
/// after [`WHOLE_PAGES`], are `Unread(Cut)`, never a part as the whole.
pub fn events_whole<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    bound: usize,
    first: Option<&[u8]>,
    vouch: Asked,
    keep: &mut dyn FnMut(&Walked) -> bool,
) -> Result<Vec<wit_site::TicketEvent>, Outcome> {
    let asked = Question {
        operation,
        number,
        words: &[],
    };
    let mut kept = walk_on(
        host,
        &asked,
        (bound, WHOLE_PAGES),
        first,
        vouch,
        history_on,
        keep,
    )?;
    kept.sort_by(|(_, a), (_, b)| by_time(a, b));
    Ok(kept.into_iter().map(|(_, event)| event).collect())
}

/// The whole of a change's activity, in the site's order: the same walk,
/// its number the component's own word on every page, as
/// [`pull_events_back`] gives it. `most` is the pages it may turn.
pub fn pull_events_whole<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    bound: usize,
    most: usize,
    vouch: Asked,
) -> Result<Vec<wit_site::ChangeEvent>, Outcome> {
    let words = vec![("number".to_string(), number.to_string())];
    let asked = Question {
        operation,
        number,
        words: &words,
    };
    walk_on(
        host,
        &asked,
        (bound, most),
        None,
        vouch,
        reads_graphql::activity_numbered,
        &mut |_| true,
    )
}

/// The walk of a list read forward, to its end: the items `keep` asks,
/// in the order the pages give them, held to the bound and the pages of
/// `limits`. A page of another item, and a cursor given twice, are
/// `Unread(Inconsistent)`.
fn walk_on<A: Ask, E>(
    host: &mut A,
    asked: &Question<'_>,
    limits: (usize, usize),
    first: Option<&[u8]>,
    vouch: Asked,
    read: fn(&[u8]) -> Got<Onward<E>>,
    keep: &mut dyn FnMut(&E) -> bool,
) -> Result<Vec<E>, Outcome> {
    let (bound, most) = limits;
    let mut kept: Vec<E> = Vec::new();
    let mut cursors: BTreeSet<String> = BTreeSet::new();
    let mut page = match first {
        Some(body) => read(body),
        None => read(&ask_body(host, asked, None, vouch)?),
    };
    loop {
        let (number, items) = page.map_err(Outcome::Unread)?;
        if number != asked.number {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let (items, next) = items.map_err(Outcome::Unread)?;
        kept.extend(items.into_iter().filter(|item| keep(item)));
        if kept.len() > bound {
            return Err(Outcome::Unread(Unread::Cut));
        }
        let Some(next) = next else {
            return Ok(kept);
        };
        routes::check_value("cursor", &next).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
        if !cursors.insert(next.clone()) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        if cursors.len() >= most {
            return Err(Outcome::Unread(Unread::Cut));
        }
        page = read(&ask_body(host, asked, Some(&next), vouch)?);
    }
}

/// The order of two events of a ticket: by their time, and of one second
/// an unmarking, an unassignment and a blocker removed after the events
/// that did the same thing.
fn by_time(a: &wit_site::TicketEvent, b: &wit_site::TicketEvent) -> std::cmp::Ordering {
    a.at.cmp(&b.at)
        .then_with(|| reads_graphql::is_removal(&a.what).cmp(&reads_graphql::is_removal(&b.what)))
}

/// What one page of the walk's document gives: the number the answer
/// names, the page's events, its word on earlier events, and the mark
/// it names to read back under.
type PageOf<E> = (u64, Vec<E>, bool, Option<String>);

/// The mapping of one page answer to the page's shape.
type MapOf<'a, E> = &'a dyn Fn(&[u8]) -> Result<PageOf<E>, Unread>;

/// How one page of the walk's document is read: the mapping of the
/// answer to the page's shape, and the path a null at the asked item
/// must be vouched by to be the site's word that it holds none.
struct Reader<'a, E> {
    /// The answer of a page read to the page's shape.
    map: MapOf<'a, E>,
    /// The asked path of the keyed read.
    vouch: Asked,
}

/// The question the walk asks on every page: the document named, the
/// item held to the number asked, and the words the component gives of
/// its own beside the mark the page before answered.
struct Question<'a> {
    operation: &'a str,
    number: u64,
    words: &'a [(String, String)],
}

/// The walk of either document, page by page from the newest: each page
/// is held to the number asked, and the words the component gives ride
/// the question ([`Question`]). The found count is of what the keep
/// rule holds; it passing `wanted` says more without reading on, and a
/// page saying earlier events exist with no mark is `Unread(Malformed)`.
/// The pages come back newest first; the caller joins them oldest first.
fn walk<A: Ask, E, K>(
    host: &mut A,
    asked: &Question<'_>,
    wanted: usize,
    first: Option<PageOf<E>>,
    reader: &Reader<'_, E>,
    mut keep: K,
) -> Result<(bool, Vec<Vec<E>>), Outcome>
where
    K: FnMut(&Vec<E>) -> Vec<E>,
{
    let mut pages: Vec<Vec<E>> = Vec::new();
    let mut found = 0usize;
    let mut page: PageOf<E> = match first {
        Some(page) => page,
        None => ask_page(host, asked, None, reader)?,
    };
    let mut turned = 1usize;
    let overshot = loop {
        let kept = keep(&page.1);
        found += kept.len();
        pages.push(kept);
        if found > wanted {
            break true;
        }
        if !page.2 {
            break false;
        }
        let next = page.3.ok_or(Outcome::Unread(Unread::Malformed))?;
        routes::check_value("cursor", &next).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
        if turned == PAGES_MAX {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        turned += 1;
        page = ask_page(host, asked, Some(&next), reader)?;
    };
    Ok((overshot, pages))
}

/// One page of the walk's document: a page of another item is
/// `Unread(Inconsistent)`.
fn ask_page<A: Ask, E>(
    host: &mut A,
    asked: &Question<'_>,
    cursor: Option<&str>,
    reader: &Reader<'_, E>,
) -> Result<PageOf<E>, Outcome> {
    let body = ask_body(host, asked, cursor, reader.vouch)?;
    let page = (reader.map)(&body).map_err(Outcome::Unread)?;
    if page.0 != asked.number {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(page)
}

/// The answer to one page of a walk, asked under `cursor` where one was
/// named and under the component's own words of the question beside it:
/// the site's word that it holds no issue or change of the number asked
/// is `NotFound`.
fn ask_body<A: Ask>(
    host: &mut A,
    asked: &Question<'_>,
    cursor: Option<&str>,
    vouch: Asked,
) -> Result<Vec<u8>, Outcome> {
    let mut variables: Vec<(String, String)> = asked.words.to_vec();
    if let Some(mark) = cursor {
        variables.push((CURSOR.to_string(), mark.to_string()));
    }
    let call = Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    };
    let answer = host.ask(asked.operation, call)?;
    if reads_graphql::holds_none(&answer.body, vouch) {
        return Err(Outcome::NotFound);
    }
    Ok(answer.body)
}

/// The newest `wanted` notes of the issue whose rest read counted
/// `count`, oldest first, as the factory reads them
/// (`port/blueprints.rs`, `last_comments`): at `wanted` zero no page is
/// read and `more` is the count's; else the count says which page to
/// start on, and where the pages from there hold fewer than `wanted`,
/// the count ran past the list and the read starts again from the first
/// page. `more` is the start offset beside what was read; the pages run
/// to the first one short of a full page, no more than [`PAGES_MAX`] of
/// them, the list still running at the cap being `Unread(Cut)`.
pub fn notes_back<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    count: usize,
    wanted: usize,
) -> Result<(Vec<wit_site::Comment>, bool), Outcome> {
    if wanted == 0 {
        return Ok((Vec::new(), count > 0));
    }
    let first = count.saturating_sub(wanted) / PAGE + 1;
    let mut read = notes_from(host, operation, number, first)?;
    let mut before = (first - 1) * PAGE;
    if first > 1 && read.len() < wanted {
        read = notes_from(host, operation, number, 1)?;
        before = 0;
    }
    let more = before + read.len() > wanted;
    let items = read.split_off(read.len().saturating_sub(wanted));
    Ok((items, more))
}

/// The issue's notes on page `first` and every page after it, until a
/// page holds fewer than a full one: the rest list oldest first, each
/// page asked for a full one of a hundred. A page that says a next one
/// exists while holding fewer than a full one still ends the read: the
/// list is what the pages gave.
fn notes_from<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    first: usize,
) -> Result<Vec<wit_site::Comment>, Outcome> {
    let mut all: Vec<wit_site::Comment> = Vec::new();
    for offset in 0..PAGES_MAX {
        let answer = notes_page(host, operation, number, first + offset)?;
        let took = reads_rest::comments(&answer.headers, &answer.body).map_err(Outcome::Unread)?;
        let full = took.items.len() == PAGE;
        all.extend(took.items);
        if !full {
            return Ok(all);
        }
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// One page of the issue's notes, `page` counting the first as one.
fn notes_page<A: Ask>(
    host: &mut A,
    operation: &str,
    number: u64,
    page: usize,
) -> Result<Answered, Outcome> {
    let call = Call {
        arguments: vec![("number".to_string(), number.to_string())],
        query: vec![
            (PER_PAGE.to_string(), PAGE.to_string()),
            (PAGE_WORD.to_string(), page.to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    host.ask(operation, call)
}
