//! Several tickets in one question (`WorkItemsCounted` of the corpus): each of
//! [`TICKETS`] as the work item read answers it, but that the changes naming it
//! are not asked. The parts are read by the readers of the queue's pages
//! and of the ticket's own documents.

use serde_json::Value;
use tehas_ports::Unread;

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_aliases::{aliases, Alias};
use crate::reads_graphql::{self, from_iso, Got, ItemState, Selects};
use crate::reads_open_work::{self, Events, History, CLOSERS_PAGE};

/// The places of one question: the variable each takes its ticket's number
/// from, and the one that says whether it holds a ticket. The host sends a
/// stored document's body under a cap of bytes (tests/test_operations.py
/// holds each to it), and a fourth place goes past it.
pub const PLACES: [(&str, &str); 3] = [("n0", "use0"), ("n1", "use1"), ("n2", "use2")];

/// The tickets one question holds.
pub const TICKETS: usize = PLACES.len();

/// What the question asked of each ticket beside the ticket itself.
#[derive(Clone, Copy)]
pub struct Asked<'a> {
    /// The events of its history.
    pub events: Events,
    /// The changes that close it, and whether of every state.
    pub changes: Option<bool>,
    /// Its newest notes.
    pub notes: bool,
    /// The labels whose events the ask does not read.
    pub not_read: &'a [String],
}

/// One ticket as the answer gives it.
pub struct Item {
    /// The ticket, its lists as the answer holds them.
    pub work: wit_site::WorkItem,
    /// What its own events document must still say: the pages it has, by
    /// the answer's count, and the labels its events must vouch for.
    pub history: Option<(usize, Vec<String>)>,
}

/// The `WorkItemsCounted` answer, each ticket its own.
pub fn work_items(body: &[u8], asked: Asked<'_>) -> Got<Vec<Alias<Item>>> {
    aliases(body, |node, here| {
        item_of(node, here, asked).unwrap_or(Err(Unread::Malformed))
    })
}

/// One ticket read, None where it does not parse.
fn item_of(node: &Value, here: Option<u64>, asked: Asked<'_>) -> Option<Got<Item>> {
    macro_rules! take {
        ($read:expr) => {
            match $read? {
                Ok(value) => value,
                Err(word) => return Some(Err(word)),
            }
        };
    }
    let selects = Selects {
        closers: false,
        mentions: false,
    };
    let mut work = take!(reads_graphql::work_item_in(
        node,
        here,
        ItemState::Every,
        selects
    ));
    as_the_ticket_read(&mut work, node, here)?;
    if asked.notes {
        let link = work.ticket.digest.link.clone();
        let window = take!(reads_open_work::notes_window(node.get("comments")?, &link));
        *reads_graphql::ticket_comments(&mut work) = wit_site::TookComment {
            items: window.items,
            more: window.more,
        };
    }
    let mut history = None;
    if asked.events != Events::NotAsked {
        let carried = reads_open_work::kept(asked.not_read, &work.ticket.digest.labels);
        match reads_open_work::page_history(node, here, &carried, asked.events)? {
            History::Whole(took) => work.ticket.history = took,
            History::Word(word) => return Some(Err(word)),
            History::Apart { pages, .. } => history = Some((pages, carried)),
        }
    }
    if let Some(every) = asked.changes {
        work.changes = take!(reads_open_work::closing(
            node,
            here,
            CLOSERS_PAGE,
            "baseRepository",
            every
        ));
    }
    Some(Ok(Item { work, history }))
}

/// What the ticket read tells that a queue's row leaves out: whether the
/// milestone is open and when it is due, the author's standing on the
/// blueprint, the ghost where the site names no editor, the text's markers
/// read as those of this very ticket, and what closed it.
fn as_the_ticket_read(
    work: &mut wit_site::WorkItem,
    node: &Value,
    here: Option<u64>,
) -> Option<()> {
    let ticket = &mut work.ticket;
    if let Some(target) = &mut ticket.digest.target {
        let milestone = node.get("milestone")?;
        target.open = Some(match milestone.get("state")?.as_str()? {
            "OPEN" => true,
            "CLOSED" => false,
            _ => return None,
        });
        target.due = match milestone.get("dueOn")? {
            Value::Null => None,
            at => Some(from_iso(at.as_str()?)?),
        };
    }
    let number = node.get("number")?.as_u64();
    let raw = ticket.raw.as_deref()?;
    let (text, markers) = crate::reads_rest::read_markers_of(raw, number);
    ticket.text = text.chars().take(reads_graphql::CUT_TEXT).collect();
    ticket.markers = markers.clone();
    if !matches!(ticket.digest.state, wit::TicketState::Open) {
        ticket.closer = reads_graphql::closed_by(node, here)?;
    }
    let blueprint = work.blueprints.first_mut()?;
    blueprint.body = text;
    blueprint.markers = markers;
    blueprint.author_relation = ticket.digest.author_relation;
    if blueprint.edited.is_some() && blueprint.editor.is_none() {
        blueprint.editor = Some(reads_graphql::ghost());
    }
    Some(())
}
