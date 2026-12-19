//! The typed readers of the open-work pages that ask more than the plain
//! queue page: `OpenWorkEvents`, `OpenWorkChanges` and
//! `OpenWorkEventsChanges` of the corpus. Each decodes one document's
//! 2xx answer into the ports' value: the queue page, read as
//! [`crate::reads_graphql::open_work`] reads it, with each issue's
//! history read from the events the page holds and its open closing
//! changes read from the changes the site links as closing it. What the
//! document does not ask stands as a list not read: empty, with the word
//! for more, the factory's own `not_read`; nothing is made up here.
//!
//! The parity reference is the factory's GitHub port,
//! `port/board/work.rs`: the page of 25 open issues, the newest hundred
//! events of the kinds the page asks, the rule that those events must
//! vouch for the labels the issue carries, and the ten open changes that
//! close each issue, each a whole change's digest read as `open_changes`
//! reads it. Where the factory reads a cut page again on its own, this
//! reader has no second question to ask (tehas-factory#3325): a list the
//! one answer cannot vouch whole is no whole answer and reads the ports'
//! unread word for why, `Cut` where the page says more stands outside it
//! than the one answer holds, `Inconsistent` where a count disagrees with
//! the nodes it gives or the events do not vouch for the marks the issue
//! carries, and `Malformed` only for an answer that does not parse as its
//! document. A page that carries `errors` is no answer at all, as in
//! every reader here; the factory fails such an item alone where its
//! node stands, and that joining belongs to the caller work. By the
//! move measure, ninety five in a hundred of the counted lines of the
//! open work wiring measured new against the factory's board port:
//! the reader bodies and the window rules are the factory's.
//!
//! The words of the values are the factory's, held in its GitHub port
//! (R1): the account of each actor, the mark each label spells, the
//! happening each event is, and the digest of each closing change are
//! read by the same functions the other graphql readers use
//! ([`crate::reads_graphql`]).

use std::collections::BTreeSet;

use serde_json::Value;
use tehas_ports::Unread;

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_graphql::{self, Got};

/// A reader's answer inside the module: None is an answer that does not
/// parse as its document, and `Some(Err(word))` one that parses and is
/// no value for the word's reason.
type Read<T> = Option<Got<T>>;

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

/// The answer of a read in the ports' words: what does not parse is
/// `Malformed`.
fn worded<T>(read: Read<T>) -> Got<T> {
    read.unwrap_or(Err(Unread::Malformed))
}

/// The open issues one queue page asks for, the factory's `ISSUE_PAGE`.
const WORK_PAGE: usize = 25;

/// The newest events of the kinds asked that one page holds, the
/// factory's timeline window (`last: 100`).
const EVENTS_PAGE: usize = 100;

/// The changes that close one issue a page asks for, the factory's
/// `CLOSING_MAX`. An issue with more is `Unread(Cut)`.
const CLOSING_MAX: usize = 10;

/// The open work read of the page with events (`OpenWorkEvents`): the
/// open issues of the one page, each its own answer, in the site's
/// order, each ticket with its history read from the events the page
/// holds. The closing changes are what this document does not ask: a
/// list not read. The page itself must be the list, as in
/// [`crate::reads_graphql::open_work`]: a null node, a number given
/// twice, a page info saying more follows and a count the nodes do not
/// reach fail the read; an issue whose own parts do not read whole
/// fails its entry alone, and so does one whose events the one answer
/// cannot vouch.
pub fn open_work_events(body: &[u8]) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    worded(queue_page(body, true, false))
}

/// The open work read of the page with the closing changes
/// (`OpenWorkChanges`): the open issues of the one page, each with the
/// open changes of this project the site links as closing it, read as
/// `open_changes` reads a change. The history is what this document
/// does not ask: a list not read. The page is held to as in
/// [`open_work_events`].
pub fn open_work_changes(body: &[u8]) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    worded(queue_page(body, false, true))
}

/// The open work read of the page with both (`OpenWorkEventsChanges`):
/// each issue with its history read from the page's events and its open
/// closing changes read from the page's links, as the dispatcher's poll
/// asks the queue.
pub fn open_work_events_changes(body: &[u8]) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    worded(queue_page(body, true, true))
}

/// The queue page of one of the three documents: the open issues, each
/// named by its number and answered on its own, in the site's order.
/// `events` and `changes` say what the document asked beside the plain
/// item; the page itself is read as the plain read reads it.
fn queue_page(
    body: &[u8],
    events: bool,
    changes: bool,
) -> Read<Vec<(String, Got<wit_site::WorkItem>)>> {
    let answer = reads_graphql::data(body)?;
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let total = issues.get("totalCount").and_then(Value::as_u64)?;
    let nodes = take!(reads_graphql::last_page(issues, WORK_PAGE));
    let mut out = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for node in &nodes {
        let number = reads_graphql::number_of(node)?;
        if !seen.insert(number.clone()) {
            return Some(Err(Unread::Inconsistent));
        }
        out.push((number, worded(item_of(node, here, events, changes))));
    }
    if let Err(word) = reads_graphql::counted(total, nodes.len(), Some(WORK_PAGE)) {
        return Some(Err(word));
    }
    Some(Ok(out))
}

/// One open issue of the page as its work item: the plain item as
/// [`crate::reads_graphql`]'s queue reader reads it, with the parts the
/// document asked beside it. A part the one answer cannot vouch whole
/// fails this item alone, with its own word.
fn item_of(
    node: &Value,
    here: Option<u64>,
    events: bool,
    changes: bool,
) -> Read<wit_site::WorkItem> {
    let mut work = take!(reads_graphql::work_item_of(node, here));
    if events {
        work.ticket.history = take!(page_history(node, here, &work.ticket.digest.labels));
    }
    if changes {
        work.changes = take!(closing(node, here));
    }
    Some(Ok(work))
}

/// The history the page holds for one issue: the newest hundred events
/// of the kinds the document asks, whole: the page info saying no
/// earlier event stands outside the page, the count its nodes, each node
/// a whole event read as the ports' happening (an event whose label no
/// mark can have is dropped, never refused), oldest first, the removal
/// of one second standing after the addition it answers.
///
/// The events must also vouch for the marks the issue carries (see
/// [`vouches`]): GitHub cuts a timeline short and says nothing, so a
/// page that holds all it counts yet leaves the newest event of a
/// carried label a removal is an answer that does not add up, and the
/// factory's re-read apart is the caller work here. A page that says an
/// earlier event stands outside it names the cursor to read on from (the
/// history reader's precedent) and is `Cut`: this reader asks no second
/// question.
fn page_history(
    node: &Value,
    here: Option<u64>,
    carried: &[String],
) -> Read<wit_site::TookTicketEvent> {
    let events = node.get("events").filter(|e| !e.is_null())?;
    let page = events.get("pageInfo").filter(|p| !p.is_null())?;
    if page.get("hasPreviousPage").and_then(Value::as_bool)? {
        page.get("startCursor")
            .and_then(Value::as_str)
            .filter(|c| !c.is_empty())?;
        return Some(Err(Unread::Cut));
    }
    let total = events.get("totalCount").and_then(Value::as_u64)?;
    let nodes = events.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > EVENTS_PAGE {
        return None;
    }
    if let Err(word) = reads_graphql::counted(total, nodes.len(), Some(EVENTS_PAGE)) {
        return Some(Err(word));
    }
    let milestone = match node.get("milestone") {
        None | Some(Value::Null) => None,
        Some(m) => Some((
            m.get("number").and_then(Value::as_u64).filter(|n| *n > 0)?,
            m.get("title").and_then(Value::as_str)?,
        )),
    };
    let mut items = Vec::new();
    for event in nodes {
        if event.is_null() {
            // The page counts this event and gives nothing: a count the
            // nodes do not reach, of the kind no second question mends.
            return Some(Err(Unread::Inconsistent));
        }
        if !event.is_object() {
            return None;
        }
        match reads_graphql::event_of(event, milestone, here) {
            Some(Some(happened)) => items.push(happened),
            Some(None) => {}
            None => return None,
        }
    }
    items.sort_by(|a, b| {
        a.at.cmp(&b.at).then_with(|| {
            reads_graphql::is_removal(&a.what).cmp(&reads_graphql::is_removal(&b.what))
        })
    });
    if !vouches(nodes, carried) {
        return Some(Err(Unread::Inconsistent));
    }
    Some(Ok(wit_site::TookTicketEvent { items, more: false }))
}

/// Whether the page's events vouch for the labels the issue carries, the
/// factory's `vouches` (`port/board/work.rs`): the newest application or
/// removal of each label the issue carries must be an application. Of
/// two in one second, or two with no time, the removal is the newer; an
/// event with no time is older than any; of two alike, the later in the
/// answer is the newer. A carried label no event of the page names vouches
/// for nothing: the timeline was cut where the page cannot see it.
fn vouches(events: &[Value], carried: &[String]) -> bool {
    carried.iter().all(|label| {
        let mut newest: Option<(Option<i64>, bool, usize)> = None;
        for (at, event) in events.iter().enumerate() {
            let removal = match event.get("__typename").and_then(Value::as_str) {
                Some("LabeledEvent") => false,
                Some("UnlabeledEvent") => true,
                _ => continue,
            };
            if event
                .get("label")
                .and_then(|l| l.get("name"))
                .and_then(Value::as_str)
                != Some(label.as_str())
            {
                continue;
            }
            let when = match event.get("createdAt") {
                None | Some(Value::Null) => None,
                Some(at) => match at.as_str().and_then(reads_graphql::from_iso) {
                    Some(t) => Some(t),
                    // A time that does not read vouches for nothing.
                    None => return false,
                },
            };
            let this = (when, removal, at);
            if newest.is_none_or(|seen| this > seen) {
                newest = Some(this);
            }
        }
        newest.is_some_and(|(_, removal, _)| !removal)
    })
}

/// The open changes of this project that the site links as closing the
/// issue, whole, as the factory's `closing` reads them
/// (`port/board/work.rs`): the count its nodes, each change of another
/// project and every change not open left out, each that stands here
/// read whole as `open_changes` reads it, in number order and never the
/// same number twice. A connection the one answer cannot vouch whole is
/// no answer: more changes than the page asked for are `Cut`, a count
/// the nodes do not reach is `Inconsistent`, and a change that does not
/// read whole is the item's own word.
fn closing(node: &Value, here: Option<u64>) -> Read<wit::TookChangeDigest> {
    let references = node
        .get("closedByPullRequestsReferences")
        .filter(|c| !c.is_null())?;
    let total = references.get("totalCount").and_then(Value::as_u64)?;
    let nodes = references.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > CLOSING_MAX {
        return None;
    }
    if let Err(word) = reads_graphql::counted(total, nodes.len(), Some(CLOSING_MAX)) {
        return Some(Err(word));
    }
    let mut open = Vec::new();
    for pull in nodes {
        if pull.is_null() {
            // A link the page counts and answers with nothing has no
            // number to fail and no repository to place: it does not
            // add up.
            return Some(Err(Unread::Inconsistent));
        }
        if !pull.is_object() {
            return None;
        }
        // The list named this change: one with no number does not add
        // up, and one that names no repository names nothing to keep or
        // to leave out.
        if reads_graphql::number_of(pull).is_none() {
            return Some(Err(Unread::Inconsistent));
        }
        let repository = pull.get("repository").filter(|r| r.is_object())?;
        let id = repository.get("databaseId").and_then(Value::as_u64)?;
        if Some(id) != here {
            continue;
        }
        if pull.get("state").and_then(Value::as_str)? != "OPEN" {
            continue;
        }
        open.push(take!(reads_graphql::pull_of(pull, here)));
    }
    // `number_of` vouched each number a decimal, so each parses.
    open.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
    if open.windows(2).any(|w| w[0].no == w[1].no) {
        return Some(Err(Unread::Inconsistent));
    }
    Some(Ok(wit::TookChangeDigest {
        items: open,
        more: false,
    }))
}
