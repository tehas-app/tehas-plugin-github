use super::tickets::{filter_carried, Carries};
use super::*;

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

/// Whether a change filter is every open change and nothing else: the
/// one filter the board reads siblings beside, since they are read from
/// the list itself.
fn every_open(filter: &wit_site::ChangeFilter) -> bool {
    matches!(filter.states, world::ChangeStates::Open)
        && filter.author.is_none()
        && filter.head.is_none()
        && filter.carrying.is_empty()
        && filter.closing.is_empty()
        && filter.merged_since.is_none()
        && filter.updated_since.is_none()
        && filter.numbers.is_empty()
        && !filter.bodies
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

    /// A served persisted read: the body names `BoardPulls` and gives no
    /// variable, the host filling the states, the branch and the page; the
    /// 2xx answer reads into the changes, in the order of their numbers.
    /// The ask is kept: the documents carry the states and the head alone
    /// and read no closing blueprints or activity, so an ask of either, or
    /// a filter past the states and the head, is refused before any
    /// request ([`change_filter_carried`]). Files are read on the files
    /// document (`BoardPullsFiles`), each change's first page: more than
    /// the ask's bound fails the read `Unread(Cut)`, and a change whose
    /// files run to a second page is refused, `Refused(Unsupported)`,
    /// since that page's cursor is no word the host fills. Siblings are
    /// read from the list itself, as the factory's board reads them, so
    /// they are answered beside every open change alone (any other filter
    /// is refused before any request), and only from a whole list: a page
    /// that says more follows is refused, never a part of the list read
    /// as the whole. A list that names a change of another state or head
    /// than asked is `Unread(Inconsistent)` on every path ([`all_asked`]).
    fn open_changes(
        &self,
        ask: wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeItem> {
        let unread = ask.closing
            || ask.activity.is_some()
            || (ask.siblings.is_some() && !every_open(&ask.filter));
        let check = if unread {
            Err(Refusal::Unsupported)
        } else {
            change_filter_carried(&ask.filter, ChangesCarry::BoardPulls)
        };
        checked_on(self, "board", check)?;
        if ask.files.is_none() && ask.siblings.is_none() {
            let changes =
                self.read_words("board", "open-changes", no_words(), read_open_changes)?;
            let digests: Vec<wit_site::ChangeDigest> =
                changes.iter().map(|item| item.change.clone()).collect();
            if !all_asked(&ask.filter, &digests) {
                return Err(self.recorded("board", Outcome::Unread(Unread::Inconsistent)));
            }
            return self.within("board", changes, bound);
        }
        let method = if ask.files.is_some() {
            "open-changes-files"
        } else {
            "open-changes"
        };
        let page = self.read_words("board", method, no_words(), read_board_page)?;
        let failed = |outcome| Err(self.recorded("board", outcome));
        if page.more {
            return failed(if ask.siblings.is_some() {
                Outcome::Refused(Refusal::Unsupported)
            } else {
                Outcome::Unread(Unread::Cut)
            });
        }
        let all: Vec<wit_site::ChangeDigest> = page
            .items
            .iter()
            .map(|(change, _)| change.clone())
            .collect();
        if !all_asked(&ask.filter, &all) {
            return failed(Outcome::Unread(Unread::Inconsistent));
        }
        let mut items = Vec::with_capacity(page.items.len());
        for (change, first) in page.items {
            let files = match (ask.files, first) {
                (Some(each), Some(first)) if first.total > u64::from(each) => {
                    return failed(Outcome::Unread(Unread::Cut))
                }
                (Some(_), Some(first)) if first.more => {
                    return failed(Outcome::Refused(Refusal::Unsupported))
                }
                (Some(_), Some(first)) => Some(first.files),
                (Some(_), None) => return failed(Outcome::Unread(Unread::Malformed)),
                (None, _) => None,
            };
            let siblings = match ask.siblings {
                Some(each) => match siblings_of(&change, &all, each) {
                    Ok(siblings) => siblings,
                    Err(word) => return failed(Outcome::Unread(word)),
                },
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
