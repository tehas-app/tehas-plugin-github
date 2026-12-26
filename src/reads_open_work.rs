//! The typed readers of the open-work pages that ask more than the plain
//! queue page: `OpenWorkEventsCounted`, `OpenWorkChangesCounted` and
//! `OpenWorkEventsChangesCounted` of the corpus. Each decodes one document's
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
//! reads it. Where the factory reads a cut page again on its own, the
//! plain readers here have no second question to ask
//! (tehas-factory#3325): a list the one answer cannot vouch whole is no
//! whole answer and reads the ports' unread word for why, `Cut` where
//! the page says more stands outside it than the one answer holds,
//! `Inconsistent` where a count disagrees with the nodes it gives or
//! the events do not vouch for the marks the issue carries, and
//! `Malformed` only for an answer that does not parse as its document.
//! A plain page that carries `errors` is no answer at all, as in every
//! reader here. The walked page reads GitHub's errors by their paths,
//! as the factory's `issue_page` does: its data answers beside errors
//! that all lie under its issues, each error under one issue's node
//! failing that item alone with its own word (forbidden where the error
//! says FORBIDDEN, else inconsistent) while the rest of the page
//! answers whole; an error outside the issue nodes, one whose place the
//! read cannot name, or data that does not parse fails the read whole.
//! A ticket whose history the walked page cannot vouch is handed on as
//! busy, with the plan of the apart read the caller asks of the
//! ticket's own document (see [`Apart`]). By the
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
use crate::ticket_closers::{page_note, OPEN_MAX};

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
pub(crate) const EVENTS_PAGE: usize = 100;

/// The newest notes every page twin asks beside the page (`last: 100`),
/// one request for the whole page: the newest hundred bodies of every
/// ticket it holds, the word for older ones in the answer.
pub const NOTES_PAGE: usize = 100;

/// The page sizes the notes walk asks its twins at, in order: the queue
/// page of 25 and its halvings to the floor 5. A page the port answers
/// too large is re-asked from the same cursor at the next size, and no
/// page is asked twice at the same size. The staged measure of a busy
/// project: a page of 25 with notes 100 came to 635,455 bytes with the
/// fattest ticket at 167 KB, so the halving from 25 and the floor 5 keep
/// the answer under the host's bounds.
pub const PAGE_LADDER: [usize; 4] = [WORK_PAGE, 12, 6, 5];

/// The changes that close one issue a page asks for, the factory's
/// `CLOSING_MAX`. What more an issue has is read apart
/// ([`crate::ticket_closers`]).
const CLOSING_MAX: usize = 10;

/// The open work read of the page with events (`OpenWorkEventsCounted`): the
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
    worded(queue_page(body, Events::Every, false, &[]))
}

/// The open work read of the page with the closing changes
/// (`OpenWorkChangesCounted`): the open issues of the one page, each with the
/// open changes of this project the site links as closing it, read as
/// `open_changes` reads a change. The history is what this document
/// does not ask: a list not read. The page is held to as in
/// [`open_work_events`].
pub fn open_work_changes(body: &[u8]) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    worded(queue_page(body, Events::NotAsked, true, &[]))
}

/// The open work read of the page with both (`OpenWorkEventsChangesCounted`):
/// each issue with its history read from the page's events and its open
/// closing changes read from the page's links, as the dispatcher's poll
/// asks the queue.
pub fn open_work_events_changes(body: &[u8]) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    worded(queue_page(body, Events::Every, true, &[]))
}

/// The events a read asks of each ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Events {
    /// None.
    NotAsked,
    /// Every event of the item types the document takes.
    Every,
    /// Those of the kinds the ask names, where an event of a listed type
    /// that reads as unknown is of none, but a ticket's move.
    Named,
}

impl Events {
    /// Whether an event of item type `typename`, read as `what`, stands in
    /// this ask.
    fn takes(self, typename: &str, what: &wit::Happened) -> bool {
        self != Events::Named || reads_graphql::of_the_kinds(typename, what)
    }
}

/// One page of a walked queue: the site's count, its word that a
/// further page follows, the mark to read on from, and the page's items
/// each answered on its own. The walk keeps the count and turns the
/// pages; this reader gives its part.
pub struct WorkPage {
    /// The site's count of the whole list.
    pub total: u64,
    /// Whether the site says a further page follows.
    pub more: bool,
    /// The mark the page names to read on from, where it names one.
    pub cursor: Option<String>,
    /// The page's issues, each with its own answer, in the site's order.
    pub items: Vec<QueueItem>,
}

/// One item of a walked page: the number the site names it by, its own
/// answer, and where the history the page holds could not vouch the
/// marks the ticket carries, the plan of the apart read the caller asks
/// of the ticket's own document.
pub struct QueueItem {
    /// The number the site names this issue by.
    pub number: String,
    /// The item's own answer, whole, unread alone, or refused by the
    /// site where an error lay under its node.
    pub answer: ItemAnswer,
    /// The busy ticket's apart plan, where the page could not vouch
    /// its history; the answer then stands as the page's own word
    /// alone, never as this work item.
    pub apart: Option<Apart>,
}

/// An item's own answer: whole, the ports' unread word for that item
/// alone, or the site's word that the actor may not read it, where the
/// error lying under its node said FORBIDDEN.
#[derive(Debug)]
pub enum ItemAnswer {
    /// The item as the page reads it, boxed to keep the word's side
    /// of the answer small.
    Whole(Box<wit_site::WorkItem>),
    /// The item's own unread word, alone.
    Unread(Unread),
    /// The error lying under this item's node said FORBIDDEN.
    Forbidden,
}

/// The plan of the apart read of a busy ticket: the work as the page
/// read it with its history left for the walk, the pages a walk of the
/// ticket's own document turns by the page's own count of the events,
/// and the marks that walk must see vouched.
pub struct Apart {
    /// The item as the page reads it beside the plain work, its
    /// history awaiting the apart read: the placeholder says nothing
    /// is vouched, and no answer goes out with it.
    pub work: wit_site::WorkItem,
    /// The pages the ticket's own document would turn for its events,
    /// by the page's own count: the caller starts a whole walk only
    /// where all of them fit the room it gives one ticket.
    pub pages: usize,
    /// The carried marks the apart pages must see vouched.
    pub carried: Vec<String>,
}

/// The walked page of one of the queue documents, twin and standing
/// alike: a page that says more follows is no failure, the walk reads
/// on under its mark. `notes` says the document asked the newest notes
/// of every ticket beside the page; its answer holds them, and an
/// older side of any ticket's notes is told, never cut for the number.
pub fn work_page(
    body: &[u8],
    events: Events,
    changes: bool,
    not_read: &[String],
    notes: bool,
) -> Got<WorkPage> {
    worded(page_answer(body, events, changes, not_read, true, notes))
}

/// The queue page read, walked and plain alike: for a walk, more
/// standing outside is the walk's to answer; a plain page saying so is
/// `Cut` and must count its nodes. A number twice is `Inconsistent`.
/// The walked page takes its data beside the errors that all lie under
/// its issues, each such error failing its item alone; the plain page
/// holds its answer by `data`, which no error survives.
fn page_answer(
    body: &[u8],
    events: Events,
    changes: bool,
    not_read: &[String],
    walked: bool,
    notes: bool,
) -> Read<WorkPage> {
    let (answer, placed) = if walked {
        reads_graphql::page_data(body)?
    } else {
        (reads_graphql::data(body)?, Vec::new())
    };
    let repository = answer.get("repository").filter(|r| r.is_object())?;
    // The document selects the project's id: an answer without it is no answer.
    let here = Some(repository.get("databaseId").and_then(Value::as_u64)?);
    let issues = repository.get("issues").filter(|i| !i.is_null())?;
    let total = issues.get("totalCount").and_then(Value::as_u64)?;
    let nodes = reads_graphql::nodes_of(issues, WORK_PAGE)?;
    let page = issues.get("pageInfo").filter(|p| !p.is_null())?;
    let more = page.get("hasNextPage").and_then(Value::as_bool)?;
    if !walked {
        if more {
            return Some(Err(Unread::Cut));
        }
        if let Err(word) = reads_graphql::counted(total, nodes.len(), Some(WORK_PAGE)) {
            return Some(Err(word));
        }
    }
    // An error naming a place the page's nodes do not reach names no
    // item the read could answer with a number: the read whole does
    // not add up.
    if placed.iter().any(|(at, _)| *at >= nodes.len()) {
        return Some(Err(Unread::Inconsistent));
    }
    let cursor = page
        .get("endCursor")
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
        .map(str::to_string);
    let mut items = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (at, node) in nodes.iter().enumerate() {
        let number = reads_graphql::number_of(node)?;
        if !seen.insert(number.clone()) {
            return Some(Err(Unread::Inconsistent));
        }
        // The error lying under an issue's node gives that item its
        // own word, whatever the node holds beside it; the other items
        // read whole from the same answer.
        let (answer, apart) = match placed.iter().find(|(failed, _)| *failed == at) {
            Some((_, reads_graphql::IssueWord::Forbidden)) => (ItemAnswer::Forbidden, None),
            Some((_, reads_graphql::IssueWord::Inconsistent)) => {
                (ItemAnswer::Unread(Unread::Inconsistent), None)
            }
            None => match worded(item_of(node, here, events, changes, not_read, notes)) {
                Ok(ItemAnswered::Whole(work)) => (ItemAnswer::Whole(Box::new(work)), None),
                Ok(ItemAnswered::Busy {
                    work,
                    pages,
                    carried,
                    word,
                }) => (
                    ItemAnswer::Unread(word),
                    Some(Apart {
                        work,
                        pages,
                        carried,
                    }),
                ),
                Err(word) => (ItemAnswer::Unread(word), None),
            },
        };
        items.push(QueueItem {
            number,
            answer,
            apart,
        });
    }
    Some(Ok(WorkPage {
        total,
        more,
        cursor,
        items,
    }))
}

/// One item of the page as the page reads it: whole, or busy, the work
/// standing ready for the apart read of the ticket's own document. An
/// item's own unread word is the `Err` side of the read, not a value:
/// a word the ticket's own document could not mend ends the item there.
enum ItemAnswered {
    /// The item as the page reads it, history vouched whole.
    Whole(wit_site::WorkItem),
    /// The page could not vouch the history: the work beside its
    /// history's plan, and the page's own word for the ticket.
    Busy {
        work: wit_site::WorkItem,
        pages: usize,
        carried: Vec<String>,
        word: Unread,
    },
}

/// One page of the ticket's own events document, read for the walk
/// back: the events the document asks, the nodes it gives beside them
/// (for the vouch, which reads the nodes the whole walk has seen), the
/// page's word on whether earlier events stand outside it and the mark
/// to read back from, and the site's count of the events, which the
/// caller plans the rest of the walk against. Another ticket's answer
/// is `Inconsistent`; a page that does not parse as the document is
/// `Malformed`. The vouch is the walk's to hold, over every page it
/// has seen (see [`vouches`]).
pub struct ApartPage {
    /// The events the page holds, in the ports' words.
    pub events: Vec<wit_site::TicketEvent>,
    /// The event nodes the page gives, as the site gave them.
    pub nodes: Vec<Value>,
    /// Whether the page says earlier events stand outside it.
    pub more: bool,
    /// The mark the next-earlier page is asked under, where named.
    pub cursor: Option<String>,
    /// The site's count of the ticket's events, where the answer
    /// carries one: the caller plans the rest of the walk against it,
    /// and where none stands the walk draws on the call's one count
    /// alone.
    pub total: Option<u64>,
}

/// One page of the ticket's own events document, held to the number
/// the caller asked it by.
pub fn apart_page(body: &[u8], number: u64, asked: Events) -> Got<ApartPage> {
    let page = crate::reads_windows::events_page(body).map_err(|_| Unread::Malformed)?;
    if page.number != number {
        return Err(Unread::Inconsistent);
    }
    let answer = reads_graphql::data(body).ok_or(Unread::Malformed)?;
    let events = answer
        .get("repository")
        .and_then(|r| r.get("issue"))
        .and_then(|i| i.get("events"))
        .filter(|e| !e.is_null())
        .ok_or(Unread::Malformed)?;
    Ok(ApartPage {
        events: page
            .events
            .into_iter()
            .filter(|(typename, event)| asked.takes(typename, &event.what))
            .map(|(_, event)| event)
            .collect(),
        nodes: events
            .get("nodes")
            .and_then(Value::as_array)
            .cloned()
            .ok_or(Unread::Malformed)?,
        more: page.more,
        cursor: page.cursor,
        total: events.get("totalCount").and_then(Value::as_u64),
    })
}

/// One page of notes: the newest held, the word that an older side
/// stands outside the window, the mark to read back from under it, and
/// the site's count of the ticket's notes.
pub struct NotesPage {
    /// The notes the page holds, newest window first.
    pub items: Vec<wit_site::Comment>,
    /// Whether the page says an older note stands outside it.
    pub more: bool,
    /// The mark the next-older page is asked under, where named.
    pub cursor: Option<String>,
    /// The site's count of the ticket's notes, where the answer carries
    /// one: the caller plans the rest of the walk against it.
    pub total: Option<u64>,
}

/// The notes window of a comments connection asked `last`: the newest
/// notes held and the word for the older side. An older side is told,
/// never cut for the number: `more` says it and `cursor` names the mark
/// to read back under. A null note is the answer's `Inconsistent`; a
/// note or a window whose fields do not read is `Malformed`.
pub(crate) fn notes_window(comments: &Value, link_base: &str) -> Read<NotesPage> {
    let page = comments.get("pageInfo").filter(|p| !p.is_null())?;
    let more = page.get("hasPreviousPage").and_then(Value::as_bool)?;
    let cursor = page
        .get("startCursor")
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
        .map(str::to_string);
    let total = comments.get("totalCount").and_then(Value::as_u64);
    let nodes = comments.get("nodes").and_then(Value::as_array)?;
    let mut items = Vec::with_capacity(nodes.len());
    for note in nodes {
        if note.is_null() {
            return Some(Err(Unread::Inconsistent));
        }
        items.push(note_of(note, link_base)?);
    }
    Some(Ok(NotesPage {
        items,
        more,
        cursor,
        total,
    }))
}

/// One page of the one-ticket twin, held to the ticket it was asked of:
/// another ticket's answer, or one naming no ticket at all, is
/// `Inconsistent`; one that does not parse as the document is
/// `Malformed`. The window of notes it holds is read as the page's own
/// notes window is ([`notes_window`]).
pub fn notes_page(body: &[u8], number: u64, link_base: &str) -> Got<NotesPage> {
    let answer = reads_graphql::data(body).ok_or(Unread::Malformed)?;
    let issue = answer
        .get("repository")
        .and_then(|r| r.get("issue"))
        .filter(|i| !i.is_null())
        .ok_or(Unread::Inconsistent)?;
    if issue.get("number").and_then(Value::as_u64) != Some(number) {
        return Err(Unread::Inconsistent);
    }
    let comments = issue
        .get("comments")
        .filter(|c| !c.is_null())
        .ok_or(Unread::Malformed)?;
    worded(notes_window(comments, link_base))
}

/// One note of the connection as the port's comment: the id the site
/// makes it by, its author and last editor, its times, and its text
/// without our markers; the link opens the ticket at the note, the
/// shape the site gives every comment its anchor. The editor answer is
/// the one the notes read gives its notes; an edit whose account the site
/// no longer names is its ghost's. An edited note the answer leaves
/// without an editor of an id is refused as a marker: the standing
/// rule vouches no edit the answers leave unaccounted for, so the markers
/// the reading found stand refused, empty, while the text stands whole
/// (the find-marked rule, tehas-app/tehas-plugin-github#196).
///
/// The text and its last edit come from one answer, and we take it that
/// GitHub gives the two of one moment there; it is not shown. If it does
/// not, a stranger's text is given with a trusted account as its editor.
fn note_of(note: &Value, link_base: &str) -> Option<wit_site::Comment> {
    let id = note
        .get("databaseId")
        .and_then(Value::as_u64)
        .filter(|i| *i > 0)?;
    let raw = note.get("body").and_then(Value::as_str)?;
    let created = reads_graphql::from_iso(note.get("createdAt").and_then(Value::as_str)?)?;
    let edited_at = note.get("lastEditedAt").and_then(Value::as_str);
    let edited = match edited_at {
        None => None,
        Some(at) => Some(reads_graphql::from_iso(at)?),
    };
    let author = actor(note.get("author"))?;
    let editor = actor(note.get("editor"))?.or_else(|| edited.map(|_| reads_graphql::ghost()));
    let (body, markers) = crate::reads_rest::read_markers(raw);
    let vouched = editor.as_ref().is_some_and(|e| e.id.is_some());
    Some(wit_site::Comment {
        id: id.to_string(),
        author,
        editor: editor.clone(),
        created,
        edited,
        body,
        markers: if edited.is_some() && !vouched {
            Vec::new()
        } else {
            markers
        },
        revision: edited_at.unwrap_or_default().to_owned(),
        raw: Some(raw.to_owned()),
        link: format!("{link_base}#issuecomment-{id}"),
    })
}

/// The account an actor answer gives: None where the site names nobody,
/// and None from the reader where a named actor does not read. The kind
/// is the site's typename, the id the database id it makes the account
/// by, the login folded as every read folds it
/// ([`reads_graphql::folded`]).
fn actor(v: Option<&Value>) -> Option<Option<wit_site::Account>> {
    match v {
        None | Some(Value::Null) => Some(None),
        Some(a) => {
            let login = a
                .get("login")
                .and_then(Value::as_str)
                .filter(|l| !l.is_empty())?;
            let kind = match a.get("__typename").and_then(Value::as_str) {
                Some("User") => wit::AccountKind::Person,
                Some("Bot") => wit::AccountKind::Bot,
                _ => wit::AccountKind::Unknown,
            };
            let id = match a.get("databaseId") {
                None | Some(Value::Null) => {
                    if matches!(
                        a.get("__typename").and_then(Value::as_str),
                        Some("User") | Some("Bot")
                    ) {
                        return None;
                    }
                    None
                }
                Some(i) => Some(i.as_u64()?.to_string()),
            };
            Some(Some(wit_site::Account {
                realm: wit_site::Realm::Tickets,
                login: reads_graphql::folded(login),
                id,
                kind,
            }))
        }
    }
}

/// The closing changes a ticket's own closers document holds: the open
/// ones of `IssuesWithClosers`, or with `every` those of every state of
/// `OneTicketClosers`. Either answers in the slot of the number asked, a
/// slot it holds not for it being `Inconsistent`, as is a count its
/// nodes do not reach; more open changes of the repository than the ten is
/// `Cut`.
pub fn apart_closers(body: &[u8], number: &str, every: bool) -> Got<Got<wit::TookChangeDigest>> {
    let slots = reads_graphql::closers_slots(body, |node, here| {
        closing(node, here, CLOSERS_PAGE, "baseRepository", every)
    })
    .map_err(|_| Unread::Malformed)?;
    Ok(
        match slots
            .into_iter()
            .find(|slot| matches!(slot, reads_graphql::Slot::Node(held, _) if held == number))
        {
            Some(reads_graphql::Slot::Node(_, got)) => got,
            _ => Err(Unread::Inconsistent),
        },
    )
}

/// The changes page of the closers document, the `first` it asks.
pub(crate) const CLOSERS_PAGE: usize = 20;

/// The carried labels that stand for a vouch: the marks the ask reads
/// no events of vouch for nothing and against nothing.
pub fn kept(not_read: &[String], labels: &[String]) -> Vec<String> {
    labels
        .iter()
        .filter(|label| !not_read.iter().any(|skip| skip == *label))
        .cloned()
        .collect()
}

/// The queue page of one of the three documents: the open issues, each
/// named by its number and answered on its own, in the site's order.
/// `events` and `changes` say what the document asked beside the plain
/// item; the page itself is read as the plain read reads it.
fn queue_page(
    body: &[u8],
    events: Events,
    changes: bool,
    not_read: &[String],
) -> Read<Vec<(String, Got<wit_site::WorkItem>)>> {
    page_answer(body, events, changes, not_read, false, false).map(|page| {
        page.map(|page| {
            page.items
                .into_iter()
                .map(|item| {
                    let answer = match item.answer {
                        ItemAnswer::Whole(work) => Ok(*work),
                        ItemAnswer::Unread(word) => Err(word),
                        // The plain page holds its answer by `data`,
                        // which no error survives: no item of it is
                        // refused by the site, and one standing so
                        // fails closed.
                        ItemAnswer::Forbidden => Err(Unread::Inconsistent),
                    };
                    (item.number, answer)
                })
                .collect()
        })
    })
}

/// One open issue of the page as its work item: the plain item as
/// [`crate::reads_graphql`]'s queue reader reads it, with the parts the
/// document asked beside it. A part the one answer cannot vouch whole
/// fails this item alone, with its own word. `notes` says the document
/// asked the newest notes of every ticket: the page's notes connection
/// answers the issue's notes, its own blueprint's comments
/// ([`crate::reads_graphql::ticket_comments`]), the older side of a
/// ticket's notes told by the window's word, never cut for their number.
fn item_of(
    node: &Value,
    here: Option<u64>,
    events: Events,
    changes: bool,
    not_read: &[String],
    notes: bool,
) -> Read<ItemAnswered> {
    let mut work = take!(reads_graphql::work_item_of(node, here));
    if notes {
        let comments = node.get("comments").filter(|c| !c.is_null())?;
        let window = take!(notes_window(comments, &work.ticket.digest.link));
        *reads_graphql::ticket_comments(&mut work) = wit_site::TookComment {
            items: window.items,
            more: window.more,
        };
    }
    let mut busy: Option<(usize, Vec<String>, Unread)> = None;
    if events != Events::NotAsked {
        // The marks the ask reads no events of stand aside.
        let carried = kept(not_read, &work.ticket.digest.labels);
        match page_history(node, here, &carried, events)? {
            History::Whole(took) => work.ticket.history = took,
            History::Word(word) => return Some(Err(word)),
            History::Apart { word, pages } => {
                // The placeholder says nothing is vouched: this work
                // item answers only through the apart read, never as
                // it stands.
                work.ticket.history = wit_site::TookTicketEvent {
                    items: Vec::new(),
                    more: true,
                };
                busy = Some((pages, carried, word));
            }
        }
    }
    if changes {
        work.changes = take!(closing(node, here, CLOSING_MAX, "repository", false));
    }
    Some(Ok(match busy {
        None => ItemAnswered::Whole(work),
        Some((pages, carried, word)) => ItemAnswered::Busy {
            work,
            pages,
            carried,
            word,
        },
    }))
}

/// What the events the page holds came to: whole, or unable to vouch
/// with the plan of the ticket's own read, or a word that read mends
/// no more either.
pub(crate) enum History {
    /// The page vouched the history whole.
    Whole(wit_site::TookTicketEvent),
    /// The page cannot vouch the history: `word` is the page's own
    /// word for the ticket, `pages` what a walk of the ticket's own
    /// document would turn by the page's own count of the events.
    Apart { word: Unread, pages: usize },
    /// A word no second question mends: a count the nodes do not
    /// reach, a node the page counts and answers with nothing.
    Word(Unread),
}

/// The pages a walk of the ticket's own document turns for `total`
/// events or notes, by the hundred either document asks; a count of none
/// still asks the one page that says where the list ends.
pub(crate) fn history_pages(total: u64) -> usize {
    usize::try_from(total.div_ceil(EVENTS_PAGE as u64).max(1)).unwrap_or(usize::MAX)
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
/// carried label a removal is an answer that does not add up, and a
/// page that says an earlier event stands outside it names the cursor
/// to read on from (the history reader's precedent). Either way the
/// page cannot vouch the history: the ticket's own document, walked
/// back under the marks it gives, may still vouch them, and the page
/// hands the ticket on busy with that plan (see [`Apart`], and the
/// walked read's room rule in `adapter_export`). Words no second
/// question mends, a count the nodes do not reach and a node the page
/// counts and answers with nothing, stay the item's own.
pub(crate) fn page_history(
    node: &Value,
    here: Option<u64>,
    carried: &[String],
    asked: Events,
) -> Option<History> {
    let events = node.get("events").filter(|e| !e.is_null())?;
    let page = events.get("pageInfo").filter(|p| !p.is_null())?;
    let total = events.get("totalCount").and_then(Value::as_u64);
    if page.get("hasPreviousPage").and_then(Value::as_bool)? {
        page.get("startCursor")
            .and_then(Value::as_str)
            .filter(|c| !c.is_empty())?;
        return Some(History::Apart {
            word: Unread::Cut,
            pages: total.map_or(1, history_pages),
        });
    }
    let total = total?;
    let nodes = events.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > EVENTS_PAGE {
        return None;
    }
    if let Err(word) = reads_graphql::counted(total, nodes.len(), Some(EVENTS_PAGE)) {
        return Some(History::Word(word));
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
            return Some(History::Word(Unread::Inconsistent));
        }
        if !event.is_object() {
            return None;
        }
        match reads_graphql::event_of(event, milestone, here) {
            Some(Some(happened)) => {
                let typename = event.get("__typename").and_then(Value::as_str)?;
                if asked.takes(typename, &happened.what) {
                    items.push(happened);
                }
            }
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
        return Some(History::Apart {
            word: Unread::Inconsistent,
            pages: history_pages(total),
        });
    }
    Some(History::Whole(wit_site::TookTicketEvent {
        items,
        more: false,
    }))
}

/// Whether the page's events vouch for the labels the issue carries, the
/// factory's `vouches` (`port/board/work.rs`): the newest application or
/// removal of each label the issue carries must be an application. Of
/// two in one second, or two with no time, the removal is the newer; an
/// event with no time is older than any; of two alike, the later in the
/// answer is the newer. A carried label no event of the page names vouches
/// for nothing: the timeline was cut where the page cannot see it.
pub(crate) fn vouches(events: &[Value], carried: &[String]) -> bool {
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

/// The changes of this project that the site links as closing the issue,
/// whole, as the factory's `closing` reads them
/// (`port/board/work.rs`): the count its nodes, each change of another
/// project left out, and every change not open unless `every` asks for
/// those too, each that stands here read whole as `open_changes` reads
/// it, in number order and never the same number twice. A connection the one answer cannot vouch whole is
/// no answer: a count the nodes do not reach is `Inconsistent`, and a change
/// that does not read whole is the item's own word. More open changes of the
/// repository than [`OPEN_MAX`] are `Cut`. More changes than the page asked
/// for have the note of it behind them ([`page_note`]).
pub(crate) fn closing(
    node: &Value,
    here: Option<u64>,
    page: usize,
    base_key: &str,
    every: bool,
) -> Read<wit::TookChangeDigest> {
    let references = node
        .get("closedByPullRequestsReferences")
        .filter(|c| !c.is_null())?;
    let total = references.get("totalCount").and_then(Value::as_u64)?;
    let nodes = references.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > page {
        return None;
    }
    if let Err(word) = reads_graphql::counted(total, nodes.len(), Some(page)) {
        if word != Unread::Cut {
            return Some(Err(word));
        }
    }
    let mut kept = Vec::new();
    let mut open = 0usize;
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
        let repository = pull.get(base_key).filter(|r| r.is_object())?;
        let id = repository.get("databaseId").and_then(Value::as_u64)?;
        if Some(id) != here {
            continue;
        }
        match pull.get("state").and_then(Value::as_str)? {
            "OPEN" => {}
            _ if every => {}
            _ => continue,
        }
        let change = take!(reads_graphql::pull_of(pull, here));
        let own = !change.from_fork && matches!(change.state, wit::ChangeState::Open);
        open += usize::from(own);
        kept.push(change);
    }
    // `number_of` vouched each number a decimal, so each parses.
    kept.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
    if kept.windows(2).any(|w| w[0].no == w[1].no) {
        return Some(Err(Unread::Inconsistent));
    }
    if open > OPEN_MAX {
        return Some(Err(Unread::Cut));
    }
    kept.extend(take!(page_note(references, here, page, base_key)));
    Some(Ok(wit::TookChangeDigest {
        items: kept,
        more: false,
    }))
}
