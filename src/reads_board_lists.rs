//! The board's closed and target lists: the tickets closed at or after
//! an asked time, and every ticket aimed at a target whatever its state,
//! each item answered whole from its document's own selection. Both ask
//! one of the two persisted documents and, when the ask keeps a window
//! of the changes that closed each ticket, the document's closers twin;
//! the milestone of the target stays the port call's own word, which
//! the host fills from the call in flight. Each item answers its work
//! item whole as [`crate::reads_graphql`]'s queue reader reads one:
//! blockers, parts and mentions and all, and an item the one answer
//! cannot vouch whole is the ports' unread word for that item alone.
//!
//! The parity reference is the factory's GitHub port,
//! `port/board/work.rs`: the closed list ordered by the time each
//! ticket last stood, a close counting as an update, held to the asked
//! time on the item's own closed stamp; the target's tickets every
//! state, oldest opened first; the page the site answers continued
//! under the cursor the last page gave, to no more than [`LIST_PAGES_MAX`]
//! pages. Where the factory reads the cursor it trusts it; this reader
//! holds it first to the mapping's rule for a page cursor, so a cursor
//! text this component never wrote is the ports' `Refused(Invalid)`
//! before the ask that would carry it.
//!
//! The words of the four documents that are not the port call's are
//! the component's own, named as each document's mapping declares
//! them: the closed pair declares the page cursor the last page
//! answered beside the closed stamp, the asked second written the way
//! the site reads it, and the target pair the cursor alone, the
//! milestone staying the host's word of the call in flight. An
//! unstamppable time is `Refused(Invalid)` with nothing asked. More
//! items than the bound and more pages than the cap are
//! `Unread(Cut)`, never a short list; a
//! count that disagrees with the nodes it gives, a number answered
//! twice, and a list that ends short of its own count are
//! `Unread(Inconsistent)`; a body that does not decode and a field
//! every item has that does not read are `Unread(Malformed)`, never a
//! value made up here.

use std::collections::BTreeSet;

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::reads_graphql::{self, Got, ItemState};
use crate::reads_rest::issue::Ask;
use crate::routes::{self, Call};

/// The closed queue page: the tickets of the repository closed since a
/// time, newest updated first, the host filling the repository alone.
pub const BOARD_CLOSED: &str = "BoardClosedCounted";

/// The closed queue page with the changes that closed each ticket.
pub const BOARD_CLOSED_CLOSERS: &str = "BoardClosedClosersCounted";

/// A target's tickets, every state, oldest opened first, the host
/// filling the repository and the milestone of the call in flight.
pub const BOARD_TARGET: &str = "BoardTargetCounted";

/// A target's tickets with the changes that closed each of them.
pub const BOARD_TARGET_CLOSERS: &str = "BoardTargetClosersCounted";

/// The closed page the document asks, the factory's `CLOSED_PAGE`.
const CLOSED_PAGE: usize = 25;

/// The target page the document asks, the factory's `OPEN_PAGE`.
const TARGET_PAGE: usize = 50;

/// The most pages one read turns, the factory's `LIST_PAGES_MAX`: the
/// list that still says more after that is cut, never read on.
const LIST_PAGES_MAX: u32 = 40;

/// The word the closed document takes the stamp under.
const SINCE: &str = "since";

/// The word each continued page carries the last page's cursor under.
const AFTER: &str = "after";

/// The tickets closed at or after `since`, newest updated first as the
/// site gives them, each whole: the plain document, or its closers twin
/// where `closers` says the ask keeps a window of the changes that
/// closed each ticket. The asked time is written before any ask; a time
/// that stands no second the site can read is `Refused(Invalid)` with
/// nothing asked. The site's own since filter is held to the answer: a
/// row it closed before the time, or gives no closing time for at all,
/// is left out. Past `bound` items and past [`LIST_PAGES_MAX`] pages it
/// is `Unread(Cut)`, never a short list.
pub fn closed_work<A: Ask>(
    host: &mut A,
    since: wit_site::At,
    closers: bool,
    bound: wit_site::Bound,
) -> Result<Vec<(String, Got<wit_site::WorkItem>)>, Outcome> {
    pages(
        host,
        if closers {
            BOARD_CLOSED_CLOSERS
        } else {
            BOARD_CLOSED
        },
        CLOSED_PAGE,
        ItemState::Closed,
        closers,
        Some(since),
        bound as usize,
    )
}

/// Every ticket aimed at the target of the call in flight, whatever its
/// state, oldest opened first, each whole: the plain document, or its
/// closers twin where `closers` says the ask keeps a window of the
/// changes that closed each ticket. The milestone is no word of this
/// component's: the host fills it from the port call in flight. Past
/// `bound` items and past [`LIST_PAGES_MAX`] pages it is
/// `Unread(Cut)`, never a short list.
pub fn target_work<A: Ask>(
    host: &mut A,
    closers: bool,
    bound: wit_site::Bound,
) -> Result<Vec<(String, Got<wit_site::WorkItem>)>, Outcome> {
    pages(
        host,
        if closers {
            BOARD_TARGET_CLOSERS
        } else {
            BOARD_TARGET
        },
        TARGET_PAGE,
        ItemState::Every,
        closers,
        None,
        bound as usize,
    )
}

/// One list read: `operation` asked page by page, `page_size` its
/// document's own page, `ask` the state its rows stand in, `closers`
/// whether the document selected the changes that closed each ticket,
/// and `not_before` the time the closed rows are held to, if any — the
/// closed list's pages carry its stamp as the component's own word,
/// written before any ask, so an unstamppable time asks nothing. Each
/// page continues under the cursor the last page answered, held first
/// to the mapping's rule for a page cursor: a text that breaks it is
/// `Refused(Invalid)` before the ask that would carry it, with no
/// further request. A page's count must stand on every page alike, the
/// nodes read must reach it when the list ends, and a number answered
/// twice is no list.
fn pages<A: Ask>(
    host: &mut A,
    operation: &str,
    page_size: usize,
    ask: ItemState,
    closers: bool,
    not_before: Option<wit_site::At>,
    bound: usize,
) -> Result<Vec<(String, Got<wit_site::WorkItem>)>, Outcome> {
    // The asked time is written before the first ask: a time that
    // stands no second the site can read has no stamp its document
    // could take, and nothing is asked with it.
    let at = match not_before {
        None => None,
        Some(since) => Some(stamp(since).ok_or(Outcome::Refused(Refusal::Invalid))?),
    };
    let mut out: Vec<(String, Got<wit_site::WorkItem>)> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut read: u64 = 0;
    let mut total: Option<u64> = None;
    let mut cursor: Option<String> = None;
    let mut exhausted = false;
    for _ in 1..=LIST_PAGES_MAX {
        let mut variables = Vec::new();
        if let Some(word) = &at {
            variables.push((SINCE.to_string(), word.clone()));
        }
        if let Some(word) = &cursor {
            variables.push((AFTER.to_string(), word.clone()));
        }
        let call = Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables,
            body: None,
            trigger: None,
        };
        let answer = host.ask(operation, call)?;
        let body = reads_graphql::data(&answer.body).ok_or_else(malformed)?;
        let given = page_of(&body, page_size)?;
        match total {
            None => total = Some(given.total),
            Some(want) if want != given.total => {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            Some(_) => {}
        }
        for node in given.nodes {
            let number = reads_graphql::number_of(node).ok_or_else(malformed)?;
            if !seen.insert(number.clone()) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            read += 1;
            let item = match standing(node, not_before)? {
                // A row the keep rule leaves out takes no entry: it is
                // no item of the list asked, and it is not unread.
                Standing::Out => continue,
                // A row this component cannot vouch is the ports' word
                // for that row alone; the list goes on with the rest.
                Standing::Alone(word) => Err(word),
                Standing::Item => match reads_graphql::work_item_in(
                    node,
                    given.here,
                    ask,
                    reads_graphql::Selects {
                        closers,
                        mentions: true,
                    },
                ) {
                    None => Err(Unread::Malformed),
                    Some(got) => got,
                },
            };
            out.push((number, item));
            if out.len() > bound {
                return Err(Outcome::Unread(Unread::Cut));
            }
        }
        if !given.more {
            exhausted = true;
            break;
        }
        let next = given.cursor.ok_or(Outcome::Refused(Refusal::Invalid))?;
        routes::check_value("cursor", &next).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
        cursor = Some(next);
    }
    if !exhausted {
        return Err(Outcome::Unread(Unread::Cut));
    }
    if Some(read) != total {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(out)
}

/// What one page gives: the project the answer answers, its nodes in
/// the site's order, the count it stands by, whether it says more
/// follows, and the cursor it names to continue from.
struct Given<'a> {
    here: Option<u64>,
    nodes: &'a Vec<Value>,
    total: u64,
    more: bool,
    cursor: Option<String>,
}

/// One page of the list, or `Unread(Malformed)` where the decoded body
/// is no answer of its document: no project, no count, no page info, a
/// node that is no object, and more nodes than the document's own page
/// are none of them an answer the document gives.
fn page_of(answer: &Value, page_size: usize) -> Result<Given<'_>, Outcome> {
    let repository = answer
        .get("repository")
        .filter(|r| r.is_object())
        .ok_or_else(malformed)?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(
        repository
            .get("databaseId")
            .and_then(Value::as_u64)
            .ok_or_else(malformed)?,
    );
    let issues = repository
        .get("issues")
        .filter(|i| !i.is_null())
        .ok_or_else(malformed)?;
    let total = issues
        .get("totalCount")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let page = issues
        .get("pageInfo")
        .filter(|p| !p.is_null())
        .ok_or_else(malformed)?;
    let more = page
        .get("hasNextPage")
        .and_then(Value::as_bool)
        .ok_or_else(malformed)?;
    let nodes = issues
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(malformed)?;
    if nodes.len() > page_size || nodes.iter().any(|n| !n.is_object()) {
        return Err(malformed());
    }
    let cursor = page
        .get("endCursor")
        .and_then(Value::as_str)
        .map(str::to_string);
    Ok(Given {
        here,
        nodes,
        total,
        more,
        cursor,
    })
}

/// How a row stands before its item is read.
enum Standing {
    /// An item of the list asked: read its work item whole.
    Item,
    /// No item of the list asked: it takes no entry and no word.
    Out,
    /// The ports' unread word for this row alone.
    Alone(Unread),
}

/// How a row of the closed list stands before its item is read: the
/// site's own since filter is held to the answer, and a row it closed
/// before the asked time is not an item of the list asked. A row of the
/// closed list stands closed or open by the site's word; a row the site
/// closed before the time, or calls closed and gives no closing time
/// for, is left out — a close counting as an update of the ticket — and
/// a closed row whose closing time does not read is that row alone,
/// unread, never guessed. The target list holds nothing out: its rows
/// stand in every state.
fn standing(node: &Value, not_before: Option<wit_site::At>) -> Result<Standing, Outcome> {
    let Some(not_before) = not_before else {
        return Ok(Standing::Item);
    };
    match node.get("state").and_then(Value::as_str) {
        // An open row of the closed list is no closed item at or after
        // the time: the keep rule leaves it out.
        Some("OPEN") => Ok(Standing::Out),
        Some("CLOSED") => match node.get("closedAt").and_then(Value::as_str) {
            // A row the site calls closed and gives no time for closed
            // nothing at or after the asked second.
            None => Ok(Standing::Out),
            Some(at) => match reads_graphql::from_iso(at) {
                // A closing time that does not read cannot be held to
                // the time: the row alone is unread.
                None => Ok(Standing::Alone(Unread::Malformed)),
                Some(at) if at < not_before => Ok(Standing::Out),
                Some(_) => Ok(Standing::Item),
            },
        },
        // A state word outside the site's two is no answer of a list
        // that names its own state in every filter it carries.
        Some(_) => Err(Outcome::Unread(Unread::Inconsistent)),
        // No state word at all is a field every item has that does not
        // read.
        None => Err(malformed()),
    }
}

/// The ports' `Unread(Malformed)`, spelled once for the page arms.
fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

/// The asked second as the site writes it, held to the mapping's own
/// rule for a datetime word: None is a time that stands no second the
/// site reads, which no read may ask with.
fn stamp(secs: wit_site::At) -> Option<String> {
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let word = format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        (rest / 60) % 60,
        rest % 60,
    );
    routes::check_value("datetime", &word).ok()?;
    Some(word)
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
