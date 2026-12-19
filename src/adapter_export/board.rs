use super::tickets::{filter_carried, Carries};
use super::*;
use crate::reads_graphql::FilesPage;
use crate::reads_rest::issue::{Answered, Ask};
use std::collections::{BTreeMap, BTreeSet};

/// The requests one port call may issue in all: the host's own limit of
/// a call (its `limits().call`, tehas-factory#2508), held here so the
/// component stops itself one request before the host cuts it off. The
/// count is one for the whole `open_changes` read — list pages, file
/// pages, blueprint reads and event pages alike: the hundredth request
/// of the call is never issued, and the read that would ask it answers
/// `Unread(Cut)`, the caller's word and not a refusal in the middle.
const CALLS_MAX: usize = 100;

/// The pages either walked list reads turns at most: the factory's own
/// cap of its board walk. A list still running at the cap is
/// `Unread(Cut)`, never a part of it handed over as the whole.
const LIST_PAGES: usize = 50;

/// The served reads of the open changes read: the operation each ask
/// of the read names, by the method of the board that serves it. The
/// walk of the list (`BoardPulls`, plain; `BoardPullsFiles` where the
/// ask takes files), the pages of one change's files (`BoardMoreFiles`),
/// the one change of a numbered ask (`BoardOnePull`), the two activity
/// documents (`PullEvents`, `PullEventsLast`), and the blueprint read
/// for the closers (`issues.get`, with the repository read that tells
/// its absence). The blueprint's last edit is no question of this
/// read: no caller of it reads the closer's last edit, so both words
/// of that edit stand empty, edited or not, rather than ask a second
/// question per blueprint
/// (`crate::reads_rest::issue::blueprint_and_digest`).
const CHANGES_SERVED: &[(&str, &str)] = &[
    ("BoardPulls", "open-changes"),
    ("BoardPullsFiles", "open-changes-files"),
    ("BoardMoreFiles", "open-changes-more-files"),
    ("BoardOnePull", "open-changes-one"),
    ("PullEvents", "open-changes-events"),
    ("PullEventsLast", "open-changes-events-last"),
    ("issues.get", "open-changes-blueprint"),
    // The one read of the repository that tells absence from lost
    // access: a closer's 404, and a change gone between its questions
    // of this read, are judged by it (`reads_rest::issue::visible_or`,
    // tehas-app/tehas-factory#4083).
    ("repos.get", "open-changes-seen"),
];

/// The asker of the open changes read: the same funnel as
/// [`IssueAsk`], under the board's name and the handle's caller, with
/// the one count of the call. The count is kept here, not in the legs:
/// every shape of the read draws on it, and it answers `Unread(Cut)`
/// in place of the hundredth request of any of them.
struct ChangesHost<'a> {
    board: &'a Board,
    spent: &'a mut usize,
    /// Whether the project of the call still stands: `None` until
    /// something the read named goes missing, then the one answer of
    /// the read's single [`Self::project_seen`].
    seen: Option<bool>,
}

impl ChangesHost<'_> {
    /// Whether the project of the call still answers: the one
    /// `repos.get` of the read, asked lazily — only when a numbered
    /// change or a change's events went missing mid-read — and kept
    /// for the rest of the call, so no call asks it twice and a call
    /// that misses nothing asks it not at all. While the project
    /// stands, a change the site holds none for is left out, the
    /// filter's own word; when the project answers NotFound too, lost
    /// access never reads as an empty list and the whole read fails
    /// (`reads_rest::issue::visible_or`, the blueprint read's hold).
    fn project_seen(&mut self) -> Result<bool, Outcome> {
        if let Some(seen) = self.seen {
            return Ok(seen);
        }
        let seen = match self.ask("repos.get", changes_call(&[])) {
            Ok(_) => true,
            Err(Outcome::NotFound) => false,
            Err(outcome) => return Err(outcome),
        };
        self.seen = Some(seen);
        Ok(seen)
    }
}

impl Ask for ChangesHost<'_> {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        if *self.spent + 1 >= CALLS_MAX {
            return Err(Outcome::Unread(Unread::Cut));
        }
        *self.spent += 1;
        let Some((_, method)) = CHANGES_SERVED.iter().find(|(op, _)| *op == operation) else {
            return Err(Outcome::Refused(Refusal::Unsupported));
        };
        match serving("board", method) {
            Serving::Refused => Err(Outcome::Refused(Refusal::Unsupported)),
            Serving::Ask { mapping, operation } => {
                let mut shell = shell(Some(Meter {
                    caller: self.board.caller.clone().unwrap_or_default(),
                    port: "board".to_string(),
                    pool: pool_of(mapping, &operation),
                }));
                ask_answered(&mut shell, mapping, &operation, &call)
            }
        }
    }
}

/// A call of the component's own words: the numbers, cursors and file
/// marks the open changes read speaks, and nothing else — the states,
/// the head, the owner and the name stay the host's words, filled from
/// the port call in flight.
fn changes_call(words: &[(&str, &str)]) -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: words
            .iter()
            .map(|(name, word)| (name.to_string(), word.to_string()))
            .collect(),
        body: None,
        trigger: None,
    }
}

/// The words of a page of a walked list: the mark the page before
/// answered, where one stands. The first page names none.
fn walked_call(word: &str, cursor: Option<&str>) -> Call {
    match cursor {
        Some(mark) => changes_call(&[(word, mark)]),
        None => changes_call(&[]),
    }
}

/// The guard of the open changes read, decided before any request. The
/// documents carry the states, the head and one mark alone; the
/// component keeps the rest, and what no leg can answer is refused
/// rather than answered empty: bodies (no document of this read selects
/// them), more marks than one (the site's labels word takes any of
/// several, not every one), a merge or an update time and the filter's
/// closing blueprints (no document selects them, and the closers the
/// read gives are the `closing` of the ask, read apart), the asking
/// account as author (no board document asks the viewer), and siblings
/// beside numbers (they are read from the walked list, which a numbered
/// read does not walk). A filter of every state names its numbers: a walk of every
/// state would read the closed history, so the fifth shape asks each
/// named number direct and no list is walked. A mark of no word is the
/// caller's bad input, `Refused(Invalid)`.
fn changes_carried(ask: &wit_site::ChangeAsk) -> Result<(), Refusal> {
    if ask
        .filter
        .carrying
        .iter()
        .any(|mark| crate::table::mark_name(mark).is_empty())
    {
        return Err(Refusal::Invalid);
    }
    let numbered = !ask.filter.numbers.is_empty();
    let unsupported = ask.filter.bodies
        || ask.filter.carrying.len() > 1
        || ask.filter.merged_since.is_some()
        || ask.filter.updated_since.is_some()
        || !ask.filter.closing.is_empty()
        || matches!(ask.filter.author, Some(world::Author::Me))
        || (numbered && ask.siblings.is_some())
        || (matches!(ask.filter.states, world::ChangeStates::All) && !numbered);
    if unsupported {
        return Err(Refusal::Unsupported);
    }
    Ok(())
}

/// Whether the component narrows the list itself: an author or a mark,
/// which no list document carries as a word. Where it does not, every
/// change of the answer must be one the filter asked, or the answer
/// disagrees with the read
/// ([`all_asked`]).
fn narrowed_by_the_component(filter: &wit_site::ChangeFilter) -> bool {
    filter.author.is_some() || !filter.carrying.is_empty()
}

/// A number the component asks a change document by: the reader of a
/// digest vouched it a decimal, but a word that is none is no answer
/// of the site, fail closed.
fn asked_no(word: &str) -> Result<u64, Outcome> {
    word.parse::<u64>()
        .map_err(|_| Outcome::Unread(Unread::Inconsistent))
}

/// The open changes of `all` that close a blueprint of this project
/// `change` closes, `change` itself counted where it is open, as the
/// factory's board reads siblings: more than `each` fails the read
/// `Unread(Cut)`; the siblings are the others, in the list's order.
fn siblings_of(
    change: &wit_site::ChangeDigest,
    all: &[wit_site::ChangeDigest],
    each: wit_site::Bound,
) -> Result<Vec<wit_site::ChangeDigest>, Unread> {
    use world::{ChangeState, RefBlueprintNo};
    let here = |c: &wit_site::ChangeDigest| -> Vec<String> {
        c.closes
            .iter()
            .filter_map(|r| match r {
                RefBlueprintNo::Here(no) => Some(no.clone()),
                RefBlueprintNo::Elsewhere(_) => None,
            })
            .collect()
    };
    let closes = here(change);
    if closes.is_empty() {
        return Ok(Vec::new());
    }
    let same: Vec<&wit_site::ChangeDigest> = all
        .iter()
        .filter(|c| matches!(c.state, ChangeState::Open))
        .filter(|c| here(c).iter().any(|no| closes.contains(no)))
        .collect();
    if same.len() > each as usize {
        return Err(Unread::Cut);
    }
    Ok(same
        .into_iter()
        .filter(|c| c.no != change.no)
        .cloned()
        .collect())
}

/// Whether the open work page can fill `ask`, decided before any
/// request. The page answers every open ticket read cut with no note,
/// with its marks, kind and target beside it, with its newest history of
/// the kinds the site keeps an item type of where the ask asks a
/// history, and with the open closing changes of this project where the
/// ask asks them: the marks, the kind and the target narrow the whole
/// page itself, and the events and the closers come from the page's own
/// document, each held to the ask's window. A depth past the cut of no
/// note asks comments the page does not read, a control ticket what no
/// reader vouches whole, a kind no item type gives and closing changes
/// of a state but the open what no document selects: the ports'
/// `Refused(Unsupported)`, not an answer of empty lists the ask never
/// meant. A mark of no word is the caller's bad input,
/// `Refused(Invalid)`. The marks not read narrow nothing it reads.
fn open_work_carried(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    let unnamed = ask
        .filter
        .carrying
        .iter()
        .chain(&ask.filter.carrying_any)
        .any(|mark| crate::table::mark_name(mark).is_empty());
    if unnamed {
        return Err(Refusal::Invalid);
    }
    if let Some(target) = &ask.filter.target {
        if crate::routes::check_value("number", target).is_err() {
            return Err(Refusal::Invalid);
        }
    }
    board_arms(ask)
}

/// The guard of the work item: the ticket read answers the queue page's
/// shape under its filter alone (the queue page carries no mark, kind
/// or target, so [`filter_carried`] keeps them off the ticket read), and
/// the ask's arms as the page holds them ([`board_arms`]).
fn work_item_carried(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    filter_carried(&ask.filter, Carries::OpenWork)?;
    board_arms(ask)
}

/// Whether two kinds of happening are the one kind: the binding's own
/// identity, the ports' enums carrying no equality of their own.
fn same_happening(held: &wit_site::HappenedKind, asked: &wit_site::HappenedKind) -> bool {
    std::mem::discriminant(held) == std::mem::discriminant(asked)
}

/// Whether a ticket's kind is the one asked: the named kinds by their
/// identity, a kind of a word of its own by that word.
fn same_kind(held: &wit_site::Kind, asked: &wit_site::Kind) -> bool {
    match (held, asked) {
        (wit_site::Kind::Other(held), wit_site::Kind::Other(asked)) => held == asked,
        (wit_site::Kind::Other(_), _) | (_, wit_site::Kind::Other(_)) => false,
        _ => std::mem::discriminant(held) == std::mem::discriminant(asked),
    }
}

/// Whether a mark the item carries is the one asked, by the label word
/// behind it: the marks of no word stand refused before the page is
/// read, and the mapping names each mark by its one label.
fn carries_mark(marks: &[world::Mark], asked: &world::Mark) -> bool {
    let asked = crate::table::mark_name(asked);
    !asked.is_empty()
        && marks
            .iter()
            .any(|held| crate::table::mark_name(held) == asked)
}

/// The guard of the ask's arms, shared by the queue page and the work
/// item, decided before any request: the plain cut of no note alone, no
/// control ticket (the factory reads it whole and no reader here vouches
/// its history yet), a history of the kinds an item type gives, and the
/// closing changes open alone. Each is the ports'
/// `Refused(Unsupported)`, not an answer of empty lists the ask never
/// meant.
fn board_arms(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    let cut_alone = matches!(ask.depth, world::Depth::Cut(world::DepthCut { notes: 0 }));
    if !cut_alone || ask.control.is_some() {
        return Err(Refusal::Unsupported);
    }
    if ask.history_by_kind.iter().any(|(kind, _)| {
        crate::reads_graphql::history_item_types(Some(std::slice::from_ref(kind))).is_none()
    }) {
        return Err(Refusal::Unsupported);
    }
    if ask
        .changes
        .as_ref()
        .is_some_and(|(states, _)| !matches!(states, world::ChangeStates::Open))
    {
        return Err(Refusal::Unsupported);
    }
    Ok(())
}

/// Whether the ask reads the history: a window of it, or a window kept
/// per kind of happening. The page holds both, the newest hundred events
/// of the kinds it asks.
fn history_asked(ask: &wit_site::BoardAsk) -> bool {
    ask.history.is_some() || !ask.history_by_kind.is_empty()
}

/// The page selector's pair: the method of the read and its reader.
type QueuePage = (&'static str, Reader<Vec<(String, Got<wit_site::WorkItem>)>>);

/// Which queue page the ask reads: the plain one, the page with the
/// newest hundred events where it asks a history, the page with the open
/// closing changes where it asks them, and the page with both.
fn open_work_page(ask: &wit_site::BoardAsk) -> QueuePage {
    match (history_asked(ask), ask.changes.is_some()) {
        (false, false) => ("open-work", read_open_work),
        (true, false) => ("open-work-events", read_open_work_events),
        (false, true) => ("open-work-changes", read_open_work_changes),
        (true, true) => ("open-work-events-changes", read_open_work_events_changes),
    }
}

/// The window of a list the page holds, oldest first: the whole window
/// alone, a longer list being that item's `Unread(Cut)`, never a short
/// list handed over as the whole; and the newest n of it, `more` naming
/// the older ones dropped.
fn window_items<T: Clone>(items: &[T], window: &wit_site::Window) -> Got<(Vec<T>, bool)> {
    match window {
        wit_site::Window::Whole(bound) => {
            if items.len() > *bound as usize {
                return Err(Unread::Cut);
            }
            Ok((items.to_vec(), false))
        }
        wit_site::Window::Last(n) => {
            let keep = (*n as usize).min(items.len());
            let skip = items.len() - keep;
            Ok((items[skip..].to_vec(), skip > 0))
        }
    }
}

/// The history the page holds, kept to the ask: of the kinds asked alone
/// where a window stands kept per kind, each kind its own window and
/// each kind once by its first, the windows merged oldest first, a
/// removal standing after the addition it answers as the page ordered
/// them; else the whole window of the ask. A window past what the page
/// vouches is the item's own `Unread(Cut)`.
fn take_history(
    took: &wit_site::TookTicketEvent,
    ask: &wit_site::BoardAsk,
) -> Got<wit_site::TookTicketEvent> {
    if ask.history_by_kind.is_empty() {
        let Some(window) = &ask.history else {
            return Ok(wit_site::TookTicketEvent {
                items: took.items.clone(),
                more: took.more,
            });
        };
        let (items, dropped) = window_items(&took.items, window)?;
        return Ok(wit_site::TookTicketEvent {
            items,
            more: took.more || dropped,
        });
    }
    let mut asked: Vec<(wit_site::HappenedKind, wit_site::Window)> = Vec::new();
    for (kind, window) in &ask.history_by_kind {
        if !asked.iter().any(|(kept, _)| same_happening(kept, kind)) {
            asked.push((*kind, *window));
        }
    }
    let mut items: Vec<wit_site::TicketEvent> = Vec::new();
    let mut more = took.more;
    for (kind, window) in &asked {
        let each: Vec<wit_site::TicketEvent> = took
            .items
            .iter()
            .filter(|event| {
                same_happening(&crate::reads_graphql::kind_of_happening(&event.what), kind)
            })
            .cloned()
            .collect();
        let (kept, dropped) = window_items(&each, window)?;
        items.extend(kept);
        more |= dropped;
    }
    items.sort_by(|a, b| {
        a.at.cmp(&b.at).then_with(|| {
            crate::reads_graphql::is_removal(&a.what)
                .cmp(&crate::reads_graphql::is_removal(&b.what))
        })
    });
    Ok(wit_site::TookTicketEvent { items, more })
}

/// The closing changes the page holds, kept within the window the ask
/// keeps: more open changes of this project than the window takes is the
/// item's own `Unread(Cut)`, a last window drops the older numbers and
/// answers `more` for them.
fn take_closers(
    took: &world::TookChangeDigest,
    window: &wit_site::Window,
) -> Got<world::TookChangeDigest> {
    let (items, dropped) = window_items(&took.items, window)?;
    Ok(world::TookChangeDigest {
        items,
        more: took.more || dropped,
    })
}

/// The page's history and closers kept to the ask, on one item: what
/// stands unasked is what the document answered beside the plain item,
/// not read or vouched whole as its reader vouched it.
fn holds(item: Got<wit_site::WorkItem>, ask: &wit_site::BoardAsk) -> Got<wit_site::WorkItem> {
    let mut work = item?;
    if history_asked(ask) {
        work.ticket.history = take_history(&work.ticket.history, ask)?;
    }
    if let Some((_, window)) = &ask.changes {
        work.changes = take_closers(&work.changes, window)?;
    }
    Ok(work)
}

/// Whether an item of the page stands where the ask narrows: every mark
/// of `carrying` among its marks, one of `carrying_any` where it names
/// any, its kind and its target as asked. An item the answer does not
/// vouch keeps its entry: the page cannot say it stands out.
fn keeps(item: &Got<wit_site::WorkItem>, filter: &wit_site::Filter) -> bool {
    let Ok(work) = item else {
        return true;
    };
    let digest = &work.ticket.digest;
    filter
        .carrying
        .iter()
        .all(|mark| carries_mark(&digest.marks, mark))
        && (filter.carrying_any.is_empty()
            || filter
                .carrying_any
                .iter()
                .any(|mark| carries_mark(&digest.marks, mark)))
        && filter.kind.as_ref().is_none_or(|kind| {
            digest
                .kind
                .as_ref()
                .is_some_and(|held| same_kind(held, kind))
        })
        && filter.target.as_ref().is_none_or(|target| {
            digest
                .target
                .as_ref()
                .is_some_and(|held| &held.id == target)
        })
}

/// The most closers the twins ask for one ticket: the `first` of their
/// `closedByPullRequestsReferences`, so no answer of theirs can hold
/// more. A window past it asks what no document can give.
const CLOSERS_ASKED: u32 = 10;

/// The depth both list documents can fill: each ticket cut, with no
/// note, no history and no closing change read beside them beyond the
/// closers the ask keeps, and no control ticket: a depth past a cut of
/// no note, a history window, a window kept per kind of happening and a
/// control ticket are the ports' `Refused(Unsupported)`, not an answer
/// of empty lists the ask never meant. The marks not read narrow
/// nothing the reads take.
fn list_depth(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    let cut_alone = matches!(ask.depth, world::Depth::Cut(world::DepthCut { notes: 0 }));
    if !cut_alone
        || ask.history.is_some()
        || !ask.history_by_kind.is_empty()
        || ask.control.is_some()
    {
        return Err(Refusal::Unsupported);
    }
    Ok(())
}

/// Whether the closed queue document can answer `ask`, decided before
/// any request: it lists closed tickets alone and carries no mark, no
/// kind and no target ([`Carries::ClosedSince`]: open tickets asked of
/// it are the caller's bad input), and it reads each ticket as
/// [`list_depth`] holds.
fn closed_list_carried(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    filter_carried(&ask.filter, Carries::ClosedSince)?;
    list_depth(ask)
}

/// Whether the target list document can answer `ask`, decided before any
/// request: it lists every state and narrows no mark, no kind and no
/// target of its own ([`Carries::OpenWork`]: the milestone is the port
/// call's word, the host's to fill, and no filter word may name another
/// target); a filter that names a state is beyond what a list of every
/// state expresses, and reads each ticket as [`list_depth`] holds.
fn target_list_carried(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    filter_carried(&ask.filter, Carries::OpenWork)?;
    if ask.filter.open.is_some() {
        return Err(Refusal::Unsupported);
    }
    list_depth(ask)
}

impl Board {
    /// Which list document the read asks: the plain one, or its closers
    /// twin where the ask keeps a window of the changes that closed
    /// each ticket. The twin asks the closers of every state, on the
    /// connection its document gives: an ask that names other states,
    /// or a window that is no whole of no more than the ten the twin
    /// asks ([`CLOSERS_ASKED`]), is beyond what it expresses, the
    /// ports' `Refused(Unsupported)`, recorded, before any request.
    /// That no answer gives a ticket more closers than the window is
    /// held afterwards ([`held_to_window`]).
    fn closers_asked(&self, ask: &wit_site::BoardAsk) -> Answer<Option<wit_site::Bound>> {
        let Some((states, window)) = &ask.changes else {
            return Ok(None);
        };
        if !matches!(states, world::ChangeStates::All) {
            return Err(self.recorded("board", Outcome::Refused(Refusal::Unsupported)));
        }
        let most = self.whole_window("board", window)?;
        if most > CLOSERS_ASKED {
            return Err(self.recorded("board", Outcome::Refused(Refusal::Unsupported)));
        }
        Ok(Some(most))
    }
}

/// The closers the twins answered are held to the window the ask kept:
/// a ticket the answer closed by more changes than the caller takes is
/// that ticket's own `Unread(Cut)`, alone, never a short list of
/// closers handed over as the whole.
fn held_to_window(
    items: Vec<(String, Got<wit_site::WorkItem>)>,
    most: Option<wit_site::Bound>,
) -> Vec<(String, Got<wit_site::WorkItem>)> {
    let Some(most) = most else {
        return items;
    };
    items
        .into_iter()
        .map(|(number, item)| {
            let item = match item {
                Ok(work) if work.changes.items.len() > most as usize => Err(Unread::Cut),
                other => other,
            };
            (number, item)
        })
        .collect()
}

/// The list the readers answered, as the ports answer a list: each item
/// by its number, whole or the ports' unread word for that item alone.
fn list_items(
    items: Vec<(String, Got<wit_site::WorkItem>)>,
) -> wit_site::WholeTupleTicketKeyResultWorkItemOutcome {
    items
        .into_iter()
        .map(|(number, item)| (wit_site::TicketKey::Number(number), entry_answer(item)))
        .collect()
}

impl wit_site::GuestBoard for Board {
    /// The board's handle opens, bound to the host's instance and
    /// actor; the opening makes the handle and asks nothing of the site
    /// (10.2). The reads on it answer through the funnel, and the gates
    /// keep the ports' `Refused(Unsupported)` over what is not served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Board> {
        Ok(wit_site::Board::new(Board {
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// A served persisted read: the body names the queue page the ask
    /// needs ([`open_work_page`]) and gives no variable, the host filling
    /// the page; the answer names each issue it holds, and an issue it
    /// cannot vouch whole is unread, alone. A mark, a kind or a target
    /// narrows the whole page itself ([`keeps`]); a history, a history by
    /// kind and the closing changes are carried by the page's own
    /// document and held to the ask's window ([`holds`]). The control is
    /// none: no host asks it, so a component answers none. The ask is
    /// kept before any request ([`open_work_carried`]).
    fn open_work(
        &self,
        ask: wit_site::BoardAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::OpenWork> {
        checked_on(self, "board", open_work_carried(&ask))?;
        let (method, read) = open_work_page(&ask);
        let items = self.read_words("board", method, no_words(), read)?;
        let items = items
            .into_iter()
            .filter(|(_, item)| keeps(item, &ask.filter))
            .map(|(number, item)| (number, holds(item, &ask)))
            .collect();
        let items = self.within("board", items, bound)?;
        Ok(wit_site::OpenWork {
            items: items
                .into_iter()
                .map(|(number, item)| (wit_site::TicketKey::Number(number), entry_answer(item)))
                .collect(),
            control: None,
        })
    }

    /// The one ticket of the queue, under the queue page's own guard
    /// ([`work_item_carried`]): the ask's filter is the ticket read's
    /// alone, and its arms are what the page holds. The read is the
    /// ticket read's own, under the board's name
    /// ([`crate::reads_rest::issue::work_item`]), answering the queue
    /// page's shape beside the ticket. Where the ask reads a history or
    /// the closing changes, the queue page the same ask reads beside it
    /// carries them: the item the page holds of that number answers, its
    /// own unread word alone, and a page that does not vouch whole, or
    /// holds no item of the number, fails the call, recorded: a page
    /// that cannot vouch cannot say a ticket stands open. A key that is
    /// no number is refused as the factory answers it, before the
    /// ticket is read.
    fn work_item(
        &self,
        key: wit_site::TicketKey,
        ask: wit_site::BoardAsk,
    ) -> Answer<wit_site::WorkItem> {
        checked_on(self, "board", work_item_carried(&ask))?;
        // The number the page is searched by, held before the read: a
        // key that is no number is the ports' `Refused(Unsupported)`,
        // recorded, the word and the outcome the ticket read's own
        // number check answers it with — held here, no key the read
        // refused can stand past it, and the read itself answers under
        // a number alone.
        let number = match &key {
            wit_site::TicketKey::Number(number) => number.clone(),
            wit_site::TicketKey::Key(_) => {
                return Err(self.recorded("board", Outcome::Refused(Refusal::Unsupported)));
            }
        };
        let mut host = IssueAsk {
            port: "board",
            caller: self.caller.clone(),
        };
        let mut work = crate::reads_rest::issue::work_item(&mut host, &key)
            .map_err(|outcome| self.recorded("board", outcome))?;
        if !history_asked(&ask) && ask.changes.is_none() {
            return Ok(work);
        }
        let (method, read) = open_work_page(&ask);
        let items = self.read_words("board", method, no_words(), read)?;
        let page = items
            .into_iter()
            .find(|(held, _)| *held == number)
            .map(|(_, item)| item)
            .ok_or_else(|| self.recorded("board", Outcome::Unread(Unread::Inconsistent)))?
            .map_err(|word| self.recorded("board", Outcome::Unread(word)))?;
        if history_asked(&ask) {
            work.ticket.history = take_history(&page.ticket.history, &ask)
                .map_err(|word| self.recorded("board", Outcome::Unread(word)))?;
        }
        if let Some((_, window)) = &ask.changes {
            work.changes = take_closers(&page.changes, window)
                .map_err(|word| self.recorded("board", Outcome::Unread(word)))?;
        }
        Ok(work)
    }

    /// The closed queue: the tickets closed at or after `since`, newest
    /// updated first, each whole from the document's selection, read
    /// page by page under the cursor the last page answered. The stamp
    /// of the asked time is the component's own word, held to the
    /// mapping's rule before any ask, so an unstamppable time is
    /// `Refused(Invalid)` with nothing asked. The ask is kept by
    /// [`closed_list_carried`]; the closers twin is asked where the ask
    /// keeps a window of the changes that closed each ticket
    /// ([`Board::closers_asked`]). More items than the bound and more
    /// pages than the cap are `Unread(Cut)`, recorded once, never a
    /// short list; an item the answer cannot vouch is unread alone.
    fn closed_work(
        &self,
        ask: wit_site::BoardAsk,
        since: wit_site::At,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTupleTicketKeyResultWorkItemOutcome> {
        checked_on(self, "board", closed_list_carried(&ask))?;
        let most = self.closers_asked(&ask)?;
        let mut host = IssueAsk {
            port: "board",
            caller: self.caller.clone(),
        };
        let items = crate::reads_board_lists::closed_work(&mut host, since, most.is_some(), bound)
            .map_err(|outcome| self.recorded("board", outcome))?;
        Ok(list_items(held_to_window(items, most)))
    }

    /// A target's tickets, every state, oldest opened first, each whole
    /// from the document's selection, read page by page under the
    /// cursor the last page answered. The milestone is no word of this
    /// component's: the host fills it from the port call in flight. The
    /// ask is kept by [`target_list_carried`]; the closers twin is
    /// asked as `closed_work` asks it. The bound and the page cap answer
    /// as in [`Board::closed_work`].
    fn target_work(
        &self,
        ask: wit_site::BoardAsk,
        _target: wit_site::TargetId,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTupleTicketKeyResultWorkItemOutcome> {
        checked_on(self, "board", target_list_carried(&ask))?;
        let most = self.closers_asked(&ask)?;
        let mut host = IssueAsk {
            port: "board",
            caller: self.caller.clone(),
        };
        let items = crate::reads_board_lists::target_work(&mut host, most.is_some(), bound)
            .map_err(|outcome| self.recorded("board", outcome))?;
        Ok(list_items(held_to_window(items, most)))
    }

    /// The open changes of the ask, as one port call of the component's
    /// own asking. The states, the head, the owner and the name are the
    /// host's words, filled from the port call in flight; the pages, the
    /// numbers and the file marks the read turns are this component's,
    /// and no request of the call carries a number but the one the call
    /// asked it for.
    ///
    /// A filter that names no numbers walks the list: `BoardPulls`, or
    /// `BoardPullsFiles` where the ask takes files — that document
    /// carries each change's first page of files beside it, free. The
    /// walk turns at most [`LIST_PAGES`] pages, pins each page's count
    /// to the first's, holds each number of the list to once, takes the
    /// mark the page before answered as the mapping's rule holds it, and
    /// a list that ends short of its own count is `Unread(Inconsistent)`
    /// — never a part of the list handed over as the whole, and never a
    /// short list over the ask: a list still running at the cap, and
    /// more changes the filter takes than the bound, is `Unread(Cut)`.
    /// The component narrows the pages it read by what no document word
    /// can say — the author and one mark ([`change_taken`]); where it
    /// narrows nothing itself, a change of another state or head than
    /// asked is `Unread(Inconsistent)` on the whole read
    /// ([`all_asked`]).
    ///
    /// A filter that names its numbers asks no list: the host fills the
    /// states from the port call, and where they say All a walk would
    /// read the closed history, so the read asks each named number
    /// direct — two questions each, the change itself (`BoardOnePull`)
    /// and its first page of files (`BoardMoreFiles`), one where files
    /// are not asked — and more numbers than the bound is
    /// `Unread(Cut)` before any request. The numbers of a filter are a
    /// filter: a number the site names no change for is left out while
    /// the project itself still answers — the one `repos.get` of the
    /// call, asked only where something went missing — and the whole
    /// read fails `Forbidden` when the project answers NotFound too,
    /// so lost access never reads as an empty list.
    ///
    /// A change whose files run past its first page walks on under the
    /// mark the page before answered, its count pinned to the count the
    /// first page gave; more files than the ask's bound per change is
    /// `Unread(Cut)`, and files whose pages do not sum to the count are
    /// `Unread(Inconsistent)`. The closers the ask keeps are read apart,
    /// from the blueprint read: the one question for each blueprint of
    /// the read, held apart across the whole read, a blueprint the site
    /// names none for left out (the ports' word for it, [`NotFound`],
    /// is that blueprint's, not the read's) and any other failure of a
    /// question failing the read. The activity the ask keeps is read
    /// beside each change the read kept: the last document walked back
    /// from the newest for a last window, one page of the forward one
    /// for a whole window, a page that says more follows being
    /// `Unread(Cut)`; a change gone between the list and its events
    /// window is left out with it, the same hold of the one project
    /// read as the numbered ask above. Every request of every shape draws on the one
    /// count of the call ([`CALLS_MAX`]): the read that would issue the
    /// hundredth answers `Unread(Cut)`, the caller's word and not a
    /// refusal in the middle. What the ask holds that no leg answers is
    /// refused before any request ([`changes_carried`]).
    fn open_changes(
        &self,
        ask: wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeItem> {
        checked_on(self, "board", changes_carried(&ask))?;
        let failed = |outcome| self.recorded("board", outcome);
        let mut spent = 0usize;
        let mut host = ChangesHost {
            board: self,
            spent: &mut spent,
            seen: None,
        };
        let mut items = if ask.filter.numbers.is_empty() {
            self.changes_walked(&mut host, &ask, bound)
        } else {
            self.changes_numbered(&mut host, &ask, bound)
        }
        .map_err(failed)?;
        if ask.closing {
            self.changes_closings(&mut host, &mut items)
                .map_err(failed)?;
        }
        if let Some(window) = &ask.activity {
            self.changes_events(&mut host, &mut items, window)
                .map_err(failed)?;
            // A change gone between the list and its events keeps no
            // window and is left out with it (tehas-app/tehas-plugin-github#145).
            items.retain(|item| item.activity.is_some());
        }
        self.within("board", items, bound)
    }

    /// A served persisted read: the body names `ItemsWithState` and gives
    /// no variable, the host filling each number of the aliased question
    /// from the numbers asked, alias i the i-th number. Each number has
    /// one answer in the order asked: a number that names neither a
    /// ticket nor a change is `NotFound` alone, and a node of another type
    /// or state is unread alone ([`Handle::batch`]).
    fn as_blockers(&self, numbers: Vec<String>) -> Vec<(String, Answer<wit_site::Blocker>)> {
        let answers = self.batch(
            "board",
            "as-blockers",
            &numbers,
            |number| Some(number.as_str()),
            read_as_blockers,
        );
        each_key(&numbers, answers)
    }
}

impl Board {
    /// The walk of the list: the pages of `BoardPulls`, or of
    /// `BoardPullsFiles` where the ask takes files, turned under the
    /// marks the pages themselves answered — no word of these documents
    /// but the cursor is the component's, and the host fills the states
    /// and the head from the port call. Every page gives its changes
    /// and pins its count to the first page's; the list ends when a
    /// page says nothing follows and its changes then number its own
    /// count, or the read answers `Cut` (cap, bound) or
    /// `Inconsistent` (drift, a number twice, a list short of its
    /// count). The files the ask takes are walked on from each kept
    /// change's first page ([`Board::files_of`]); the siblings from the
    /// whole list, as the factory's board reads them.
    fn changes_walked(
        &self,
        host: &mut ChangesHost,
        ask: &wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Result<Vec<wit_site::ChangeItem>, Outcome> {
        let operation = if ask.files.is_some() {
            "BoardPullsFiles"
        } else {
            "BoardPulls"
        };
        let mut read: Vec<(wit_site::ChangeDigest, Option<FilesPage>)> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut cursors: BTreeSet<String> = BTreeSet::new();
        let mut total: Option<u64> = None;
        let mut pages = 0usize;
        let mut cursor: Option<String> = None;
        loop {
            let answer = host.ask(operation, walked_call("cursor", cursor.as_deref()))?;
            let page = crate::reads_graphql::board_page(&answer.body).map_err(Outcome::Unread)?;
            pages += 1;
            match total {
                None => total = Some(page.total),
                Some(pin) if pin != page.total => {
                    return Err(Outcome::Unread(Unread::Inconsistent))
                }
                Some(_) => {}
            }
            for (change, first) in page.items {
                if !seen.insert(change.no.clone()) {
                    return Err(Outcome::Unread(Unread::Inconsistent));
                }
                read.push((change, first));
            }
            let kept = read
                .iter()
                .filter(|(change, _)| change_taken(&ask.filter, None, change))
                .count();
            if kept > bound as usize {
                return Err(Outcome::Unread(Unread::Cut));
            }
            if !page.more {
                break;
            }
            let next = page.cursor.ok_or(Outcome::Unread(Unread::Malformed))?;
            crate::routes::check_value("cursor", &next)
                .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
            if !cursors.insert(next.clone()) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            if pages >= LIST_PAGES {
                return Err(Outcome::Unread(Unread::Cut));
            }
            cursor = Some(next);
        }
        let count = u64::try_from(read.len()).unwrap_or(u64::MAX);
        if Some(count) != total {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let all: Vec<wit_site::ChangeDigest> =
            read.iter().map(|(change, _)| change.clone()).collect();
        if !narrowed_by_the_component(&ask.filter) && !all_asked(&ask.filter, &all) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let mut items = Vec::new();
        for (change, first) in read
            .into_iter()
            .filter(|(change, _)| change_taken(&ask.filter, None, change))
        {
            let files = match (ask.files, first) {
                (Some(each), Some(first)) => Some(self.files_of(host, &change.no, first, each)?),
                (Some(_), None) => return Err(Outcome::Unread(Unread::Malformed)),
                (None, _) => None,
            };
            let siblings = match ask.siblings {
                Some(each) => siblings_of(&change, &all, each).map_err(Outcome::Unread)?,
                None => Vec::new(),
            };
            items.push(wit_site::ChangeItem {
                change,
                files,
                closing: Vec::new(),
                siblings,
                activity: None,
            });
        }
        Ok(items)
    }

    /// The numbered ask: each named number asked direct, its change
    /// from `BoardOnePull` and its files from `BoardMoreFiles` — the
    /// request carries the number of the call and no other, and a
    /// change the answer names of another number fails the read. A
    /// number the site names no change for is left out while the
    /// project still answers its one read, the filter's own word —
    /// what is not there is left out, as the reader of 2.1 did — and
    /// the whole read fails `Forbidden` when the project is gone too;
    /// a change the filter leaves out is left out. More
    /// numbers than the bound, deduped by value, answers `Unread(Cut)`
    /// before any request. Siblings beside numbers are refused before
    /// any request ([`changes_carried`]).
    fn changes_numbered(
        &self,
        host: &mut ChangesHost,
        ask: &wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Result<Vec<wit_site::ChangeItem>, Outcome> {
        let mut numbers: Vec<u64> = Vec::new();
        for word in &ask.filter.numbers {
            crate::routes::check_value("number", word)
                .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
            let no = word
                .parse::<u64>()
                .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
            if !numbers.contains(&no) {
                numbers.push(no);
            }
        }
        if numbers.len() > bound as usize {
            return Err(Outcome::Unread(Unread::Cut));
        }
        let mut items = Vec::new();
        for no in numbers {
            let word = no.to_string();
            let answer = host.ask("BoardOnePull", changes_call(&[("number", &word)]))?;
            let Some(change) =
                crate::reads_graphql::board_one_pull(&answer.body).map_err(Outcome::Unread)?
            else {
                // The numbers of a filter are a filter: a change the
                // site holds none for is left out while the project
                // itself stands, and fails the read when it is gone
                // too (tehas-app/tehas-plugin-github#145).
                if host.project_seen()? {
                    continue;
                }
                return Err(Outcome::Forbidden);
            };
            if !change_taken(&ask.filter, None, &change) {
                continue;
            }
            let files = match ask.files {
                Some(each) => {
                    let answer = host.ask("BoardMoreFiles", changes_call(&[("number", &word)]))?;
                    let first = match crate::reads_graphql::board_more_files(&answer.body)
                        .map_err(Outcome::Unread)?
                    {
                        Some(first) => first,
                        None => {
                            // Gone between the change question and
                            // its files: left out the same way.
                            if host.project_seen()? {
                                continue;
                            }
                            return Err(Outcome::Forbidden);
                        }
                    };
                    Some(self.files_of(host, &word, first, each)?)
                }
                None => None,
            };
            items.push(wit_site::ChangeItem {
                change,
                files,
                closing: Vec::new(),
                siblings: Vec::new(),
                activity: None,
            });
        }
        Ok(items)
    }

    /// The files of one change, from the first page the list or the
    /// first question gave: the count of the first page is the count of
    /// the list, more files than the ask's bound is `Unread(Cut)`
    /// before the pages past the first are asked, and the pages walk
    /// on under `BoardMoreFiles` — whose answer names no number of its
    /// change, so the request carrying the number of the call alone is
    /// the hold there is. The mark each page names is the mapping's own
    /// rule's, taken once; a change that went null between its questions
    /// disagrees with its own first question, `Unread(Inconsistent)`,
    /// and pages that do not sum to the pinned count fail the read the
    /// same way.
    fn files_of(
        &self,
        host: &mut ChangesHost,
        no: &str,
        first: FilesPage,
        each: wit_site::Bound,
    ) -> Result<Vec<wit_site::ChangedFile>, Outcome> {
        if first.total > u64::from(each) {
            return Err(Outcome::Unread(Unread::Cut));
        }
        let mut files = first.files;
        let total = first.total;
        let mut cursor = first.cursor;
        let mut more = first.more;
        let mut cursors: BTreeSet<String> = BTreeSet::new();
        let mut pages = 1usize;
        while more {
            let next = cursor.ok_or(Outcome::Unread(Unread::Malformed))?;
            crate::routes::check_value("cursor", &next)
                .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
            if !cursors.insert(next.clone()) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            if pages >= LIST_PAGES {
                return Err(Outcome::Unread(Unread::Cut));
            }
            let answer = host.ask(
                "BoardMoreFiles",
                changes_call(&[("number", no), ("files", &next)]),
            )?;
            let page = crate::reads_graphql::board_more_files(&answer.body)
                .map_err(Outcome::Unread)?
                .ok_or(Outcome::Unread(Unread::Inconsistent))?;
            if page.total != total {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            files.extend(page.files);
            pages += 1;
            if files.len() > each as usize {
                return Err(Outcome::Unread(Unread::Cut));
            }
            more = page.more;
            cursor = page.cursor;
        }
        if u64::try_from(files.len()).unwrap_or(u64::MAX) != total {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        Ok(files)
    }

    /// The closers of every kept change, read apart: the one question
    /// of each blueprint of the read ([`crate::reads_rest::issue::blueprint_and_digest`]),
    /// held apart across the whole read — no blueprint of the read is
    /// asked twice, whatever changes close it — a blueprint the site
    /// names none for is left out alone (its [`NotFound`], never the
    /// read's), and any other failure of a question fails the read. The
    /// digest the question brings answers with its blueprint; the
    /// second question for the closer is the one taken out, not the one
    /// added.
    fn changes_closings(
        &self,
        host: &mut ChangesHost,
        items: &mut [wit_site::ChangeItem],
    ) -> Result<(), Outcome> {
        use world::RefBlueprintNo;
        let mut held: BTreeMap<String, Option<(wit_site::Blueprint, wit_site::TicketDigest)>> =
            BTreeMap::new();
        for item in items.iter_mut() {
            let mut closing = Vec::new();
            let mut once: BTreeSet<String> = BTreeSet::new();
            for closes in &item.change.closes {
                let RefBlueprintNo::Here(no) = closes else {
                    continue;
                };
                if !once.insert(no.clone()) {
                    continue;
                }
                let entry = match held.get(no) {
                    Some(entry) => entry.clone(),
                    None => {
                        let got = match crate::reads_rest::issue::blueprint_and_digest(host, no) {
                            Ok(pair) => Some(pair),
                            Err(Outcome::NotFound) => None,
                            Err(outcome) => return Err(outcome),
                        };
                        held.insert(no.clone(), got.clone());
                        got
                    }
                };
                if let Some((blueprint, digest)) = entry {
                    closing.push((blueprint, Some(digest)));
                }
            }
            item.closing = closing;
        }
        Ok(())
    }

    /// The activity of every kept change, in its window: a last window
    /// walks the last document back from the newest ([`pull_events_back`]
    /// `(crate::reads_windows::pull_events_back)`), a whole window reads
    /// the forward document once — a page that says more follows, or
    /// more events than the window, is `Unread(Cut)`. Both documents
    /// ask their change by this component's word, the number of the
    /// call alone, and the pull request answered is held to it. A
    /// change gone between the list and this read is left out with its
    /// window, the one project read telling its standing from lost
    /// access, as in [`Board::changes_numbered`].
    fn changes_events(
        &self,
        host: &mut ChangesHost,
        items: &mut [wit_site::ChangeItem],
        window: &wit_site::Window,
    ) -> Result<(), Outcome> {
        for item in items.iter_mut() {
            let no = item.change.no.clone();
            let number = asked_no(&no)?;
            let took = match window {
                wit_site::Window::Last(wanted) => {
                    let walked = crate::reads_windows::pull_events_back(
                        host,
                        crate::reads_windows::PULL_EVENTS_LAST,
                        number,
                        *wanted as usize,
                        ASKED_PULL,
                    );
                    let (items, more) = match walked {
                        Ok(walked) => walked,
                        // Gone between the list and this read: left
                        // out while the project stands, the read
                        // failed when the project is gone too.
                        Err(Outcome::NotFound) => {
                            if host.project_seen()? {
                                continue;
                            }
                            return Err(Outcome::Forbidden);
                        }
                        Err(outcome) => return Err(outcome),
                    };
                    wit_site::TookChangeEvent { items, more }
                }
                wit_site::Window::Whole(bound) => {
                    let answer = host.ask("PullEvents", changes_call(&[("number", &no)]))?;
                    if crate::reads_graphql::holds_none(&answer.body, ASKED_PULL) {
                        // The same hold as the numbered ask above.
                        if host.project_seen()? {
                            continue;
                        }
                        return Err(Outcome::Forbidden);
                    }
                    let (answered, events) = crate::reads_graphql::activity_numbered(&answer.body)
                        .map_err(Outcome::Unread)?;
                    if answered != number {
                        return Err(Outcome::Unread(Unread::Inconsistent));
                    }
                    let took = events.map_err(Outcome::Unread)?;
                    if took.more || took.items.len() > *bound as usize {
                        return Err(Outcome::Unread(Unread::Cut));
                    }
                    took
                }
            };
            item.activity = Some(took);
        }
        Ok(())
    }
}
