//! The changes that close a ticket, past the first page of them that a list
//! gives beside the ticket. Where the site counts more than its page gave,
//! the reader notes it behind the ones it has ([`page_note`]), and once the
//! tickets themselves are read, [`read_closers`] settles every such ticket.
//! A read hands on no note: the settling takes them all out.
//!
//! The page of a ticket does not say which changes it left out, so the open
//! changes of the project are read once for the whole call, a hundred at a
//! time and each with its origin and its links alone. Read to their end, they
//! name every open change of the repository that closes a ticket. One that the
//! page did not give is asked for by its number, and the rest are from forks
//! and are left out. What ended is not among them: a ticket that is asked for
//! merged or for all changes is whole where the open ones that name it and
//! the ended ones on its page are as many as the site counts, and else its
//! own changes are read, page after page ([`TICKET_CLOSERS`]).
//!
//! A list proves something only at its end: with one count on all its pages,
//! no change twice, and as many as counted. Each open change that the page of
//! a ticket gave must stand in it and name the ticket, and each change of the
//! repository must have all its links, for which it is asked
//! ([`change_links`]). A ticket that is not certain by that is told as cut.
//! What the settling asks is taken from the questions for links, so a ticket
//! whose own changes have links past the list can then be cut as well.
//!
//! The pages of the tickets and those of the open changes are
//! [`PAGES_MAX`] together, and the latter [`OPEN_PAGES_MAX`] at most. The
//! first page gives the count, so a list that is too long ends with it. The
//! questions by number and those for links are [`change_links::ASKS_MAX`]
//! together, and those for a ticket's own changes [`TICKET_ASKS_MAX`]. A
//! question that the host ends or refuses, or that the site has no answer
//! for, is the last one, and the list of tickets stands. A limit that names
//! its time and a sign-in that is gone fail the read, as on any page.
//!
//! The pure half (R13): the questions go through the `Ask` seam, and the
//! line for the log is handed to the caller.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Unread};

use crate::answer_size::held;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::change_links::{self, Counting, Why as LinksWhy};
use crate::reads_graphql::{self, Slot};
use crate::reads_rest::issue::Ask;
use crate::routes::Call;

/// The document that gives the open changes of the project.
pub const OPEN_PULLS: &str = "OpenPulls";

/// The document that gives the changes of one ticket, a page after the cursor.
pub const TICKET_CLOSERS: &str = "TicketClosers";

/// The document that gives one change by its number.
const PULL_BY_NUMBER: &str = "PullByNumber";

/// The open changes a ticket gives at most. One with more of the repository
/// is cut.
pub const OPEN_MAX: usize = 10;

/// The pages of the tickets and of the open changes in one call.
pub const PAGES_MAX: usize = 14;

/// The pages of the open changes in one call.
pub const OPEN_PAGES_MAX: usize = 10;

/// The questions for the changes of single tickets in one call.
pub const TICKET_ASKS_MAX: usize = 5;

/// The `first` of [`OPEN_PULLS`] and of [`TICKET_CLOSERS`].
const PAGE: usize = 100;

/// The numbers the log names of the tickets of one kind.
const TOLD_MAX: usize = 5;

/// What the page of a ticket left out.
struct Short {
    /// The site's count.
    total: u64,
    /// The changes it gave that are no open ones of this project.
    beside: u64,
    /// The open changes of this project it gave.
    open: BTreeSet<u64>,
}

/// A change of which nothing is known but its number.
fn blank(no: String) -> wit::ChangeDigest {
    wit::ChangeDigest {
        no,
        title: String::new(),
        state: wit::ChangeState::Open,
        head: String::new(),
        head_commit: String::new(),
        base: String::new(),
        base_commit: String::new(),
        author: None,
        author_relation: None,
        from_fork: true,
        draft: false,
        merge_state: wit::Mergeable::Unknown,
        marks: Vec::new(),
        closes: Vec::new(),
        says_closes: Vec::new(),
        size: None,
        body: None,
        created: 0,
        updated: 0,
        edited: None,
        editor: None,
        link: String::new(),
    }
}

/// The note for a page of a ticket's changes, of the `first` its document
/// asks: none where it gave them all, and where it did not an entry of no
/// number, which no change of the site reads as. `base` is the key each
/// change names its project under.
pub fn page_note(
    page: &Value,
    here: Option<u64>,
    first: usize,
    base: &str,
) -> Option<Result<Option<wit::ChangeDigest>, Unread>> {
    let total = page.get("totalCount").and_then(Value::as_u64)?;
    let nodes = page.get("nodes").and_then(Value::as_array)?;
    match reads_graphql::counted(total, nodes.len(), Some(first)) {
        Ok(()) => return Some(Ok(None)),
        Err(Unread::Cut) => {}
        Err(word) => return Some(Err(word)),
    }
    let mut seen = BTreeSet::new();
    let mut note = blank(String::new());
    for node in nodes {
        let id = |of: &Value| of.get("databaseId").and_then(Value::as_u64);
        let project = node.get(base).and_then(id)?;
        let number = reads_graphql::number_of(node)?;
        let state = node.get("state").and_then(Value::as_str)?;
        if state == "OPEN" && Some(project) == here {
            note.closes.push(wit::RefBlueprintNo::Here(number.clone()));
        }
        if !seen.insert((project, number)) {
            return Some(Err(Unread::Inconsistent));
        }
    }
    let beside = nodes.len() - note.closes.len();
    note.title = format!("{total} {beside}");
    Some(Ok(Some(note)))
}

/// Whether an entry is the note of its ticket ([`page_note`]) and no change.
pub fn is_note(change: &wit::ChangeDigest) -> bool {
    change.no.is_empty()
}

/// Takes the note out of a ticket's changes and reads it.
fn short_of(changes: &mut Vec<wit::ChangeDigest>) -> Option<Short> {
    let note = changes.remove(changes.iter().position(is_note)?);
    let mut words = note.title.split(' ').map(|word| word.parse().ok());
    let mut word = || words.next().flatten().unwrap_or_default();
    let (total, beside) = (word(), word());
    let open = note.closes.iter().filter_map(here);
    Some(Short {
        total,
        beside,
        open: open.collect(),
    })
}

/// Whether the change is an open one from a fork.
pub fn open_fork(change: &wit::ChangeDigest) -> bool {
    change.from_fork && matches!(change.state, wit::ChangeState::Open)
}

/// The states of the changes a read gives of its tickets.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum States {
    Open,
    Merged,
    All,
}

impl States {
    fn takes(self, change: &wit::ChangeDigest) -> bool {
        match self {
            States::All => true,
            States::Open => matches!(change.state, wit::ChangeState::Open),
            States::Merged => matches!(change.state, wit::ChangeState::Merged(_)),
        }
    }
}

/// The read whose tickets [`read_closers`] settles.
pub struct Read {
    pub states: States,
    /// The pages of the tickets themselves.
    pub pages: usize,
    /// The requests of the call before the first question, for
    /// [`change_links::Read::before`].
    pub before: usize,
    /// Whether the pages of the tickets count the changes closed without a
    /// merge.
    pub every: bool,
    /// The bytes the answer has room for beside what it holds.
    pub room: usize,
}

/// One ticket, by its number, with the changes its page gave.
pub struct Ticket<'a> {
    pub number: u64,
    pub changes: &'a mut Vec<wit::ChangeDigest>,
}

/// What the settling came to.
#[derive(Default)]
pub struct Settled {
    /// The tickets that are cut, each by its place.
    pub cut: BTreeSet<usize>,
    /// The tickets with an open change from a fork that they were not given,
    /// each by its place.
    pub forks: BTreeSet<usize>,
    /// The questions made of those that are shared with the ones for links.
    pub asks: usize,
    /// Why the tickets that are cut are, each by its number.
    why: BTreeMap<Why, BTreeSet<u64>>,
}

impl Settled {
    fn cut_for(&mut self, at: usize, number: u64, why: Why) {
        self.cut.insert(at);
        self.why.entry(why).or_default().insert(number);
    }
}

/// Why it is not certain which changes a ticket has, in the words of the log.
type Why = &'static str;

const LONG: Why = "the project has more open changes than one call reads";
const CHANGED: Why = "the open changes do not agree with the ticket";
const LINKS: Why = "a change of the repository has links that were not read";
const SPENT: Why = "the call had no question left for them";
const FAULT: Why = "they could not be read this time";
const ROOM: Why = "the answer has no room for them";

/// What a question came to, or why it is not known. The flag beside says that
/// no other question goes out after it.
type Known<T> = Result<T, (Why, bool)>;

/// Why a question has no answer, and whether it is the last one of the call;
/// or the failure of the read.
fn unanswered<T>(outcome: Outcome) -> Result<Known<T>, Outcome> {
    if matches!(outcome, Outcome::SignedOut | Outcome::Spent { .. }) {
        return Err(outcome);
    }
    let (why, last) = change_links::unanswered(&outcome);
    let why = match why {
        LinksWhy::Spent => SPENT,
        LinksWhy::Time => "the call had no time left for them",
        LinksWhy::Refused => "the question for them was refused",
        _ => FAULT,
    };
    Ok(Err((why, last)))
}

/// The tickets by their numbers, how many and the first of them.
fn named(tickets: &BTreeSet<u64>) -> String {
    let first: Vec<String> = tickets
        .iter()
        .take(TOLD_MAX)
        .map(|number| format!("#{number}"))
        .collect();
    let rest = match tickets.len().saturating_sub(TOLD_MAX) {
        0 => String::new(),
        rest => format!(" and {rest} more"),
    };
    format!("{} ({}{rest})", tickets.len(), first.join(", "))
}

/// The line for the log: the tickets that have more changes from forks than
/// they give, and those that `settled` cut. It names no change and no number
/// of changes, so it is the same as long as the tickets are. A change from a
/// fork whose links were not all given is not asked for them: where those
/// given do not name the ticket, there is no line for it.
pub fn told(forks: &BTreeSet<u64>, settled: &Settled) -> Option<String> {
    let more = (!forks.is_empty()).then(|| {
        format!(
            "tickets with more changes from forks than are told: {}",
            named(forks)
        )
    });
    let cut = settled.why.iter().map(|(why, tickets)| {
        format!(
            "tickets cut, not all of their changes could be read: {}: {}",
            named(tickets),
            why
        )
    });
    let parts: Vec<String> = more.into_iter().chain(cut).collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// One open change of the project, as [`OPEN_PULLS`] gives it.
struct Open {
    from_fork: bool,
    /// The issues of this project it closes, as far as they are read.
    closes: BTreeSet<u64>,
    /// The site's count of its links, where not all were given.
    short: Option<u64>,
    /// Every link of it, where they were read past the list.
    links: Option<Vec<wit::RefBlueprintNo>>,
}

/// The words of one question.
fn question(number: Option<u64>, cursor: Option<&str>, every: Option<bool>) -> Call {
    let number = number.map(|number| ("number".to_string(), number.to_string()));
    let cursor = cursor.map(|cursor| ("after".to_string(), cursor.to_string()));
    let every = every.map(|every| ("every".to_string(), every.to_string()));
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: number.into_iter().chain(cursor).chain(every).collect(),
        body: None,
        trigger: None,
    }
}

/// The pages of one list held together: one count, no change twice, and as
/// many as counted at the end.
#[derive(Default)]
struct Pages {
    total: Option<u64>,
    seen: BTreeSet<(u64, u64)>,
}

impl Pages {
    /// Takes one page of `list` in, each of its changes by the project and
    /// the number `key` reads: the mark of the next page, or none at the end.
    fn take<'a>(
        &mut self,
        list: &'a Value,
        key: impl Fn(&Value) -> Option<(u64, u64)>,
    ) -> Option<(&'a Vec<Value>, Option<String>)> {
        let total = list.get("totalCount").and_then(Value::as_u64)?;
        let info = list.get("pageInfo")?;
        let nodes = reads_graphql::nodes_of(list, PAGE)?;
        if *self.total.get_or_insert(total) != total {
            return None;
        }
        for node in nodes {
            if !self.seen.insert(key(node)?) {
                return None;
            }
        }
        if info.get("hasNextPage").and_then(Value::as_bool)? {
            let next = info.get("endCursor").and_then(Value::as_str)?;
            return Some((nodes, Some(next.to_string())));
        }
        (self.seen.len() as u64 == total).then_some((nodes, None))
    }
}

/// The number of a node, a whole one above zero.
fn number(node: &Value) -> Option<u64> {
    reads_graphql::number_of(node)?.parse().ok()
}

fn id(of: &Value) -> Option<u64> {
    of.get("databaseId").and_then(Value::as_u64)
}

/// One open change of project `here`, and its number.
fn open_of(node: &Value, here: u64) -> Option<(u64, Open)> {
    let links = node.get("closingIssuesReferences")?;
    let total = links.get("totalCount").and_then(Value::as_u64)?;
    let mut closes = BTreeSet::new();
    let mut given = 0;
    let nodes = links.get("nodes").and_then(Value::as_array)?;
    for issue in nodes.iter().filter(|issue| !issue.is_null()) {
        given += 1;
        if id(issue.get("repository")?)? == here {
            closes.insert(number(issue)?);
        }
    }
    let open = Open {
        from_fork: node.get("isCrossRepository").and_then(Value::as_bool)?,
        closes,
        short: (given != total).then_some(total),
        links: None,
    };
    Some((number(node)?, open))
}

/// The open changes of the project, of `most` pages at most.
fn open_pulls<A: Ask>(host: &mut A, most: usize) -> Result<Known<BTreeMap<u64, Open>>, Outcome> {
    let mut all = BTreeMap::new();
    let mut pages = Pages::default();
    let mut cursor: Option<String> = None;
    for _ in 0..most {
        let answer = match host.ask(OPEN_PULLS, question(None, cursor.as_deref(), None)) {
            Ok(answer) => answer,
            Err(outcome) => return unanswered(outcome),
        };
        let mut read = || {
            let answer = reads_graphql::data(&answer.body)?;
            let project = answer.get("repository")?;
            let here = id(project)?;
            let key = |node: &Value| Some((here, number(node)?));
            let (nodes, next) = pages.take(project.get("pullRequests")?, key)?;
            for node in nodes {
                all.extend([open_of(node, here)?]);
            }
            Some(next)
        };
        match read() {
            None => return Ok(Err((FAULT, false))),
            Some(None) => return Ok(Ok(all)),
            Some(next) => cursor = next,
        }
        if pages.total > Some((most * PAGE) as u64) {
            break;
        }
    }
    Ok(Err((LONG, false)))
}

/// The changes of one ticket from its own pages, those of its project whole.
fn ticket_closers<A: Ask>(
    host: &mut A,
    ticket: u64,
    every: bool,
    asks: &mut usize,
) -> Result<Known<Vec<wit::ChangeDigest>>, Outcome> {
    let mut all = Vec::new();
    let mut pages = Pages::default();
    let mut cursor: Option<String> = None;
    while *asks > 0 {
        *asks -= 1;
        let words = question(Some(ticket), cursor.as_deref(), Some(every));
        let answer = match host.ask(TICKET_CLOSERS, words) {
            Ok(answer) => answer,
            Err(outcome) => return unanswered(outcome),
        };
        let mut read = || {
            let answer = reads_graphql::data(&answer.body)?;
            let project = answer.get("repository")?;
            let here = id(project)?;
            let list = project
                .get("issue")?
                .get("closedByPullRequestsReferences")?;
            let base = |node: &Value| id(node.get("baseRepository")?);
            let (nodes, next) = pages.take(list, |node| Some((base(node)?, number(node)?)))?;
            for node in nodes.iter().filter(|node| base(node) == Some(here)) {
                all.push(reads_graphql::pull_of(node, Some(here))?.ok()?);
            }
            Some(next)
        };
        match read() {
            None => return Ok(Err((FAULT, false))),
            Some(None) => return Ok(Ok(all)),
            Some(next) => cursor = next,
        }
    }
    Ok(Err((SPENT, false)))
}

/// One open change by its number.
fn change_alone<A: Ask>(host: &mut A, number: u64) -> Result<Known<wit::ChangeDigest>, Outcome> {
    let answer = match host.ask(PULL_BY_NUMBER, question(Some(number), None, None)) {
        Ok(answer) => answer,
        Err(outcome) => return unanswered(outcome),
    };
    let slots = reads_graphql::pulls_by_number(&answer.body).map(|(_, slots)| slots);
    let change = slots.ok().and_then(|slots| match slots.into_iter().next() {
        Some(Slot::Node(_, Ok(change))) if States::Open.takes(&change) => Some(change),
        _ => None,
    });
    Ok(change.ok_or((FAULT, false)))
}

/// The links of the changes of the repository that the list of the open ones
/// did not give, where one of `tickets` could be among them. It gives the
/// questions made.
fn own_links<A: Ask>(
    host: &mut A,
    opens: &mut BTreeMap<u64, Open>,
    tickets: &[(Ticket<'_>, Option<Short>)],
    read: &Read,
) -> Result<usize, Outcome> {
    let open_to_one = |number: &u64, open: &Open| {
        tickets.iter().any(|(ticket, short)| {
            let page = short.as_ref().map(|short| &short.open);
            page.is_some_and(|page| !page.contains(number)) && !open.closes.contains(&ticket.number)
        })
    };
    let mut asked: Vec<wit::ChangeDigest> = opens
        .iter()
        .filter(|(number, open)| !open.from_fork && open_to_one(number, open))
        .filter_map(|(number, open)| {
            let mut change = blank(number.to_string());
            change.from_fork = false;
            change_links::noted(&mut change.closes, Some(open.short?), false, None);
            Some(change)
        })
        .collect();
    let mut host = Counting::of(host);
    let settled = change_links::read_links(
        &mut host,
        asked.iter_mut().collect(),
        change_links::Read {
            before: read.before,
            named: false,
            each_asked: false,
            room: read.room,
            copies: 1,
            asks: change_links::ASKS_MAX,
        },
    );
    if let Some(outcome) = settled.failed {
        return Err(outcome);
    }
    for change in asked.iter().filter(|change| !change_links::marked(change)) {
        if let Some(open) = change.no.parse().ok().and_then(|no| opens.get_mut(&no)) {
            open.short = None;
            open.closes = change.closes.iter().filter_map(here).collect();
            open.links = Some(change.closes.clone());
        }
    }
    Ok(host.asked)
}

/// The number of a link of this project.
fn here(link: &wit::RefBlueprintNo) -> Option<u64> {
    match link {
        wit::RefBlueprintNo::Here(number) => number.parse().ok(),
        wit::RefBlueprintNo::Elsewhere(_) => None,
    }
}

/// The open changes that name a ticket, where the list of them and the page of
/// the ticket agree and none of the repository could name it unread.
fn naming(
    opens: &BTreeMap<u64, Open>,
    ticket: u64,
    short: &Short,
    states: States,
) -> Result<BTreeSet<u64>, Why> {
    let agrees = |number: &u64| {
        let open = opens.get(number);
        open.is_some_and(|open| open.short.is_some() || open.closes.contains(&ticket))
    };
    if !short.open.iter().all(agrees) {
        return Err(CHANGED);
    }
    let (named, others): (Vec<_>, Vec<_>) = opens
        .iter()
        .partition(|(number, open)| open.closes.contains(&ticket) || short.open.contains(number));
    let unread = |(_, open): &(_, &Open)| !open.from_fork && open.short.is_some();
    if states != States::Merged && others.iter().any(unread) {
        return Err(LINKS);
    }
    Ok(named.into_iter().map(|(number, _)| *number).collect())
}

/// Settles the changes of every ticket whose page did not give them all. A
/// ticket that is not cut then has, of the states asked, every change of the
/// repository, and with [`States::Merged`] and [`States::All`] every one that
/// ended. The note of a ticket is gone either way.
pub fn read_closers<A: Ask>(
    host: &mut A,
    tickets: Vec<Ticket<'_>>,
    read: &Read,
) -> Result<Settled, Outcome> {
    let mut settled = Settled::default();
    let mut tickets: Vec<(Ticket<'_>, Option<Short>)> = tickets
        .into_iter()
        .map(|ticket| {
            let short = short_of(ticket.changes);
            (ticket, short)
        })
        .collect();
    if tickets.iter().all(|(_, short)| short.is_none()) {
        return Ok(settled);
    }
    let most = OPEN_PAGES_MAX.min(PAGES_MAX.saturating_sub(read.pages));
    let mut opens = open_pulls(host, most)?;
    if let (Ok(opens), States::Open | States::All) = (&mut opens, read.states) {
        settled.asks = own_links(host, opens, &tickets, read)?;
    }
    let mut room = read.room;
    let mut fits = |changes: &[wit::ChangeDigest]| {
        let left = room.checked_sub(changes.iter().map(held).sum());
        left.map(|left| room = left).ok_or(ROOM)
    };
    // The tickets by the open changes that name them, those by what they still
    // need, the fewest first: none takes a question from one that needs less.
    let mut own_pages: Vec<(u64, usize)> = Vec::new();
    let mut by_number: Vec<(usize, usize, Vec<u64>)> = Vec::new();
    for (at, (ticket, short)) in tickets.iter().enumerate() {
        let Some(short) = short else {
            continue;
        };
        let named = match &opens {
            Ok(opens) => naming(opens, ticket.number, short, read.states),
            Err((why, _)) => Err(*why),
        };
        let all = |named: &BTreeSet<u64>| named.len() as u64 + short.beside == short.total;
        match (named, &opens) {
            (Ok(named), Ok(opens)) if read.states == States::Open || all(&named) => {
                let missing = named.iter().filter(|number| !short.open.contains(number));
                let (forks, own): (Vec<u64>, Vec<u64>) =
                    missing.partition(|number| opens[number].from_fork);
                if read.states != States::Merged {
                    if !forks.is_empty() {
                        settled.forks.insert(at);
                    }
                    by_number.push((own.len(), at, own));
                }
            }
            (Err(why), _) if read.states == States::Open => {
                settled.cut_for(at, ticket.number, why);
            }
            _ => own_pages.push((short.total, at)),
        }
    }
    own_pages.sort_unstable();
    by_number.sort_unstable();
    let mut ended = opens.as_ref().err().filter(|(_, last)| *last).copied();
    let mut asks = TICKET_ASKS_MAX;
    for (total, at) in own_pages {
        let ticket = &mut tickets[at].0;
        let got = match ended {
            Some(ended) => Err(ended),
            None if total > (asks * PAGE) as u64 => Err((SPENT, false)),
            None => ticket_closers(host, ticket.number, read.every, &mut asks)?,
        };
        let took = got.and_then(|mut all| {
            all.retain(|change| read.states.takes(change));
            fits(&all).map_err(|why| (why, false))?;
            *ticket.changes = all;
            Ok(())
        });
        if let Err((why, last)) = took {
            ended = ended.or(last.then_some((why, last)));
            settled.cut_for(at, ticket.number, why);
        }
    }
    let mut alone: BTreeMap<u64, wit::ChangeDigest> = BTreeMap::new();
    for (_, at, own) in by_number {
        let unread: Vec<u64> = own
            .iter()
            .filter(|number| !alone.contains_key(number))
            .copied()
            .collect();
        let mut why = match settled.asks + unread.len() > change_links::ASKS_MAX {
            true => Some(SPENT),
            false => ended.filter(|_| !unread.is_empty()).map(|(why, _)| why),
        };
        for number in unread {
            if why.is_some() {
                break;
            }
            settled.asks += 1;
            match change_alone(host, number)? {
                Err((failed, last)) => {
                    why = Some(failed);
                    ended = last.then_some((failed, last));
                }
                Ok(mut change) => {
                    let links = opens
                        .as_ref()
                        .ok()
                        .and_then(|opens| opens[&number].links.as_ref());
                    if let (Some(links), false) = (links, change_links::labels_missing(&change)) {
                        change.closes.clone_from(links);
                    }
                    alone.insert(number, change);
                }
            }
        }
        let ticket = &mut tickets[at].0;
        let changes: Vec<_> = own.iter().filter_map(|no| alone.get(no)).cloned().collect();
        match why.map_or_else(|| fits(&changes), Err) {
            Ok(()) => ticket.changes.extend(changes),
            Err(why) => settled.cut_for(at, ticket.number, why),
        }
    }
    Ok(settled)
}
