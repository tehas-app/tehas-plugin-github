use super::tickets::{filter_carried, Carries};
use super::*;
use crate::reads_graphql::{ticket_comments, FilesPage};
use crate::reads_open_work::Events;
use crate::reads_rest::issue::{Answered, Ask};
use std::collections::{BTreeMap, BTreeSet};

mod work_items;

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

/// The pages the open work walk turns at most; a queue still running
/// at the cap is `Unread(Cut)`.
const QUEUE_PAGES_MAX: usize = 80;

/// The pages one walk of one issue turns at most beside the queue, its
/// events or its notes: the thousand events the factory's own window
/// takes, a hundred to a page. A longer list is that issue's
/// `Unread(Cut)`, never a part of it handed over as the whole.
const ISSUE_PAGES_MAX: usize = 10;

/// The pages every issue read apart may turn together in one queue
/// read, asked after the queue's own last page. The asks go out one
/// after another inside the one time the host gives the call, so this
/// bounds their time as well as their number; it holds the newest notes
/// of one whole queue page, asked issue by issue.
const APART_PAGES_MAX: usize = 30;

/// Issues one queue page asks for, the factory's `ISSUE_PAGE`.
const QUEUE_PAGE: usize = 25;

/// The [`IssueAsk`] funnel under the board's name with the one count of
/// the read: the hundredth request is never issued, the part that would
/// ask it answers `Unread(Cut)` in place of the host ending the call.
struct WorkHost {
    inner: IssueAsk,
    spent: usize,
}

impl WorkHost {
    /// The requests the one count still lets out.
    fn calls_left(&self) -> usize {
        (CALLS_MAX - 1).saturating_sub(self.spent)
    }
}

/// The note documents the reads ask that no port method serves: the
/// twins ride the gates of the served read that asks them, judged by
/// the entry that carries them. The queue twins stand under the queue
/// read's own row, the one-ticket twin under the work item's; both reads
/// ask that one, and the entry of each lists it.
const NOTES_DOCUMENTS: [(&str, &str); 8] = [
    ("OpenWorkNotesCounted", "open-work"),
    ("OpenWorkChangesNotesCounted", "open-work"),
    ("OpenWorkEventsNotesCounted", "open-work"),
    ("OpenWorkEventsChangesNotesCounted", "open-work"),
    ("OpenWorkEventsNotesMovedCounted", "open-work"),
    ("OpenWorkEventsChangesNotesMovedCounted", "open-work"),
    ("OpenWorkEventsChangesNotesCountedMarked", "open-work"),
    ("OneTicketNotes", "work-item"),
];

impl Ask for WorkHost {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        if self.calls_left() == 0 {
            return Err(Outcome::Unread(Unread::Cut));
        }
        self.spent += 1;
        // A notes twin is asked by the component, never served as a port
        // method: its read's own served row answers for it at the gates,
        // and the request goes through the funnel by the twin's name.
        if let Some((_, method)) = NOTES_DOCUMENTS.iter().find(|(op, _)| *op == operation) {
            return match serving("board", method) {
                Serving::Refused => Err(Outcome::Refused(Refusal::Unsupported)),
                Serving::Ask { mapping, .. } => {
                    let mut shell = shell(Some(Meter {
                        caller: self.inner.caller.clone().unwrap_or_default(),
                        port: "board".to_string(),
                        pool: pool_of(mapping, operation),
                    }));
                    ask_answered(&mut shell, mapping, operation, &call)
                }
            };
        }
        self.inner.ask(operation, call)
    }
}

/// The read's asker, with the count at nothing spent.
fn work_host(board: &Board) -> WorkHost {
    WorkHost {
        inner: IssueAsk {
            port: "board",
            caller: board.caller.clone(),
        },
        spent: 0,
    }
}

/// Whether the ask narrows the queue: a filtered ask walks to the end
/// and holds its keeps to the bound, an unfiltered one is cut by it.
fn asked_narrow(filter: &wit_site::Filter) -> bool {
    !filter.carrying.is_empty()
        || !filter.carrying_any.is_empty()
        || filter.kind.is_some()
        || filter.target.is_some()
}

/// The served reads of the open changes read: the operation each ask
/// of the read names, by the method of the board that serves it. The
/// walk of the list (`BoardPulls`, plain; `BoardPullsFiles` where the
/// ask takes files), the pages of one change's files (`BoardMoreFiles`),
/// the one change of a numbered ask (`BoardOnePull`), the two activity
/// documents (`PullEvents`, `PullEventsLast`), and the blueprint read
/// for the closers (`issues.get`, with the repository read that tells
/// its absence), and the links of a change that its page did not give
/// (`ChangeCloses`). The blueprint's last edit is no question of this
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
    ("ChangeCloses", "change-links"),
    ("Viewer", "change-asking"),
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

/// The variables a document of the issues that carry any of several labels
/// names them by, one for each word of the closed set
/// ([`crate::table::label`]). The host sends a list of the component's words
/// for no variable, so each label has a variable of its own.
const LABELS: [&str; 20] = [
    "label0", "label1", "label2", "label3", "label4", "label5", "label6", "label7", "label8",
    "label9", "label10", "label11", "label12", "label13", "label14", "label15", "label16",
    "label17", "label18", "label19",
];

/// The words of [`LABELS`] for the marks a ticket carries any of. A variable
/// must have its word, so the names go round until each has one: the site
/// takes a label named twice as one. None where no mark is named, and where
/// there are more than the variables hold.
fn labels_asked(any: &[world::Mark]) -> Option<Labels> {
    let names: BTreeSet<String> = any.iter().map(crate::table::mark_name).collect();
    if names.is_empty() || names.len() > LABELS.len() {
        return None;
    }
    let round = names.iter().cycle().cloned();
    Some(LABELS.into_iter().zip(round).collect())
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

/// The blueprints of this project the change closes, by their numbers.
pub(super) fn closes_here(change: &wit_site::ChangeDigest) -> Vec<&str> {
    let numbers = change.closes.iter().filter_map(|closes| match closes {
        world::RefBlueprintNo::Here(no) => Some(no.as_str()),
        world::RefBlueprintNo::Elsewhere(_) => None,
    });
    numbers.collect()
}

/// Of each of `changes`, the open changes of `all` that close a blueprint of
/// this project it closes, itself counted where it is open, as the
/// factory's board reads siblings: more than `each` fails the read
/// `Unread(Cut)`; the siblings are the others, in the list's order. Where a
/// change of `all` is not whole, whose siblings it is among is not known, and
/// the read is cut; so are siblings that no answer has room for. The open changes are looked up by the
/// blueprints they close, put in order once for them all: `here`, which
/// is [`closes_here`], is asked once of each of both lists.
pub(super) fn siblings_of(
    changes: &[&wit_site::ChangeDigest],
    all: &[wit_site::ChangeDigest],
    each: wit_site::Bound,
    here: impl Fn(&wit_site::ChangeDigest) -> Vec<&str>,
) -> Result<Vec<Vec<wit_site::ChangeDigest>>, Unread> {
    if all.iter().any(change_links::marked) {
        return Err(Unread::Cut);
    }
    let mut closers: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (at, change) in all.iter().enumerate() {
        if matches!(change.state, world::ChangeState::Open) {
            for no in here(change) {
                closers.entry(no).or_default().push(at);
            }
        }
    }
    let sizes: Vec<usize> = all.iter().map(held).collect();
    let mut room = LIST_ROOM;
    let mut siblings = Vec::with_capacity(changes.len());
    // The last of `changes` each open change was found for.
    let mut found = vec![None; all.len()];
    for (nth, change) in changes.iter().enumerate() {
        let mut same: Vec<usize> = Vec::new();
        let closes = here(change);
        for at in closes.iter().filter_map(|no| closers.get(no)).flatten() {
            if found[*at].replace(nth) != Some(nth) {
                same.push(*at);
            }
        }
        if same.len() > each as usize {
            return Err(Unread::Cut);
        }
        let takes = same.iter().map(|at| sizes[*at]).sum();
        room = room.checked_sub(takes).ok_or(Unread::Cut)?;
        same.sort_unstable();
        let others = same.into_iter().map(|at| &all[at]);
        let others = others.filter(|other| other.no != change.no).cloned();
        siblings.push(others.collect());
    }
    Ok(siblings)
}

/// Whether the open work page can fill `ask`, decided before any
/// request. The page answers every open ticket read cut with no note,
/// with its marks, kind and target beside it, with its newest history of
/// the kinds the site keeps an item type of where the ask asks a
/// history, and with the open closing changes of this project where the
/// ask asks them: the marks, the kind and the target narrow the whole
/// page itself, and the events and the closers come from the page's own
/// document, each held to the ask's window. The notes a depth asks are
/// answered by the twins, the page's newest window in one request and
/// the whole walked apart under the twin's marks. A control ticket what
/// no reader vouches whole, a kind no item type gives and closing
/// changes of a state but the open what no document selects: the ports'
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
    // The page twin asks a hundred notes at the most: a last window
    // past the hundred is beyond what a page can answer, refused
    // before the walk. The twin road of a single ticket walks such a
    // window back page by page instead.
    if let world::Depth::Last(last) = &ask.depth {
        if last.notes as usize > crate::reads_open_work::NOTES_PAGE {
            return Err(Refusal::Unsupported);
        }
    }
    board_arms(ask, false)
}

/// The guard of the work item: the ticket read answers the queue page's
/// shape under its filter alone (the queue page carries no mark, kind
/// or target, so [`filter_carried`] keeps them off the ticket read), and
/// the ask's arms as the page holds them ([`board_arms`]), and beside
/// the open closing changes those of every state, which the ticket's own
/// document answers.
fn work_item_carried(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    filter_carried(&ask.filter, Carries::OpenWork)?;
    board_arms(ask, true)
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
/// item, decided before any request: no control ticket (the factory
/// reads it whole and no reader here vouches its history yet), a history
/// of the kinds an item type gives, and the closing changes open alone,
/// or of every state where `every` says the read's document lists them.
/// The notes a depth asks are answered by the twins: a window of the
/// newest, or the whole walked back under the twin's marks. Each
/// refusal below is the ports' `Refused(Unsupported)`, not an answer of
/// empty lists the ask never meant.
fn board_arms(ask: &wit_site::BoardAsk, every: bool) -> Result<(), Refusal> {
    if ask.control.is_some() {
        return Err(Refusal::Unsupported);
    }
    if ask.history_by_kind.iter().any(|(kind, _)| {
        crate::reads_graphql::history_item_types(Some(std::slice::from_ref(kind))).is_none()
    }) {
        return Err(Refusal::Unsupported);
    }
    match ask.changes {
        None | Some((world::ChangeStates::Open, _)) => Ok(()),
        Some((world::ChangeStates::All, _)) if every => Ok(()),
        Some(_) => Err(Refusal::Unsupported),
    }
}

/// Whether the ask reads the history: a window of it, or a window kept
/// per kind of happening. The page holds both, the newest hundred events
/// of the kinds it asks.
fn history_asked(ask: &wit_site::BoardAsk) -> bool {
    ask.history.is_some() || !ask.history_by_kind.is_empty()
}

/// The events the ask reads of each ticket.
fn events_of(ask: &wit_site::BoardAsk) -> Events {
    if !ask.history_by_kind.is_empty() {
        Events::Named
    } else if ask.history.is_some() {
        Events::Every
    } else {
        Events::NotAsked
    }
}

/// Whether the ask names the kind a ticket's move is told as: its events
/// come from the documents that select one.
fn moves_asked(ask: &wit_site::BoardAsk) -> bool {
    crate::reads_graphql::asks_moves(ask.history_by_kind.iter().map(|(kind, _)| *kind))
}

/// What the ask takes of each ticket's notes: none, the newest window
/// the depth names (cut text and all at depth cut), or every note,
/// walked back under the twin's marks.
#[derive(Clone, Copy)]
enum NotesAsk {
    None,
    Window { keep: u32, cut: bool },
    All,
}

/// The depth's note ask: the cut of no note and the last window of none
/// take none, a cut of notes or a last window of them takes the newest
/// window of every ticket the page holds, and the whole depth walks
/// every note apart.
fn notes_of(ask: &wit_site::BoardAsk) -> NotesAsk {
    match &ask.depth {
        world::Depth::Cut(cut) if cut.notes > 0 => NotesAsk::Window {
            keep: u32::from(cut.notes),
            cut: true,
        },
        world::Depth::Last(last) if last.notes > 0 => NotesAsk::Window {
            keep: last.notes,
            cut: false,
        },
        world::Depth::All => NotesAsk::All,
        _ => NotesAsk::None,
    }
}

/// The standing document the ask reads and what it carries: the plain
/// queue page, its events twin, its closers twin and their four, and the
/// events twins that select a ticket's move where the ask names it.
fn open_work_base(ask: &wit_site::BoardAsk) -> (&'static str, bool) {
    let changes = ask.changes.is_some();
    let document = match (history_asked(ask), changes, moves_asked(ask)) {
        (false, false, _) => "OpenWorkCounted",
        (true, false, false) => "OpenWorkEventsCounted",
        (true, false, true) => "OpenWorkEventsMovedCounted",
        (false, true, _) => "OpenWorkChangesCounted",
        (true, true, false) => "OpenWorkEventsChangesCounted",
        (true, true, true) => "OpenWorkEventsChangesMovedCounted",
    };
    (document, changes)
}

/// The labels a walk names on each of its pages, each beside its variable.
type Labels = Vec<(&'static str, String)>;

/// The document the walk asks: the notes twin of the standing shape
/// where the ask takes a window of notes, the standing document itself
/// where it takes none or walks them all apart (the twins carry the
/// page and its newest note bodies in one request). Beside them stand the
/// labels the site narrows its list by, where the ask names marks it takes
/// any of and the shape has a document for it: the page of events and
/// closers has one, for the asks made every round. The other shapes have
/// none, name no label, and are narrowed by [`stands`] alone.
fn open_work_shape(
    ask: &wit_site::BoardAsk,
) -> (&'static str, &'static str, bool, NotesAsk, Labels) {
    let (base, changes) = open_work_base(ask);
    let (plain, labels) = match (base, labels_asked(&ask.filter.carrying_any)) {
        ("OpenWorkEventsChangesCounted", Some(labels)) => {
            ("OpenWorkEventsChangesCountedMarked", labels)
        }
        _ => (base, Vec::new()),
    };
    let notes = notes_of(ask);
    let operation = match notes {
        NotesAsk::Window { .. } => sized_twin(plain),
        NotesAsk::None | NotesAsk::All => plain,
    };
    (operation, plain, changes, notes, labels)
}

/// The words of one page of the walk: the labels it is held to, those of
/// its size where the document takes one, and the mark it reads on from.
fn page_call(shape: &QueueShape<'_>, sized: &[(&str, &str)], cursor: Option<&str>) -> Call {
    let labels = shape.labels.iter().map(|(name, label)| (*name, &**label));
    let mark = cursor.map(|mark| ("cursor", mark));
    let words: Vec<_> = labels.chain(sized.iter().copied()).chain(mark).collect();
    changes_call(&words)
}

/// The notes twin of the standing document `plain`, which takes the page
/// size as a word and carries what `plain` does.
fn sized_twin(plain: &str) -> &'static str {
    match plain {
        "OpenWorkCounted" => "OpenWorkNotesCounted",
        "OpenWorkEventsCounted" => "OpenWorkEventsNotesCounted",
        "OpenWorkEventsMovedCounted" => "OpenWorkEventsNotesMovedCounted",
        "OpenWorkChangesCounted" => "OpenWorkChangesNotesCounted",
        "OpenWorkEventsChangesCounted" => "OpenWorkEventsChangesNotesCounted",
        "OpenWorkEventsChangesCountedMarked" => "OpenWorkEventsChangesNotesCountedMarked",
        _ => "OpenWorkEventsChangesNotesMovedCounted",
    }
}

/// One item as the queue's own pages left it, before any apart read.
struct Walked {
    number: String,
    entry: QueueEntry,
    /// The busy ticket's plan, its history still to be read apart.
    busy: Option<crate::reads_open_work::Apart>,
    /// Whether its notes are still to be read apart.
    notes: bool,
    /// The room it takes in the answer, as far as it is read.
    room: usize,
}

impl Walked {
    /// The item with the room it takes, held to the ask where nothing of
    /// it is still to be read. The issue and its blueprint are one text,
    /// and the blueprint gives it whole with its markers, so the ticket
    /// beside it gives none: its `raw` stands empty.
    fn of(
        number: String,
        mut entry: QueueEntry,
        mut busy: Option<crate::reads_open_work::Apart>,
        notes: bool,
        ask: &wit_site::BoardAsk,
    ) -> Self {
        if let QueueEntry::Whole(work) = &mut entry {
            work.ticket.raw = None;
        }
        if let Some(busy) = &mut busy {
            busy.work.ticket.raw = None;
        }
        let entry = holds(entry, ask);
        let room = CUT_ROOM
            + match (&busy, &entry) {
                (Some(busy), _) => held(&busy.work),
                (None, QueueEntry::Whole(work)) => held(work.as_ref()),
                (None, _) => 0,
            };
        Walked {
            number,
            entry,
            busy,
            notes,
            room,
        }
    }

    /// Whether the issue carries a mark of the factory's own. A label of
    /// the project is none: an issue template can give it to anyone who
    /// files an issue.
    fn carries_own_mark(&self) -> bool {
        let work = match (&self.busy, &self.entry) {
            (Some(busy), _) => &busy.work,
            (None, QueueEntry::Whole(work)) => work.as_ref(),
            (None, _) => return false,
        };
        work.ticket.digest.marks.iter().any(|mark| {
            use wit_site::Mark;
            matches!(
                mark,
                Mark::Act(_) | Mark::State(_) | Mark::Choice(_) | Mark::Epic
            )
        })
    }
}

/// The items held to the room of one answer: the issues with no mark of
/// the factory's own are cut first, and of those the greatest first, each
/// `Unread(Cut)` for itself. The order of the items stays.
fn fitted(items: &mut [Walked]) {
    let rooms: Vec<_> = items
        .iter()
        .map(|item| (item.carries_own_mark(), item.room))
        .collect();
    for at in outgrown(&rooms, LIST_ROOM) {
        let item = &mut items[at];
        item.entry = QueueEntry::Unread(Unread::Cut);
        (item.busy, item.notes, item.room) = (None, false, CUT_ROOM);
    }
}

/// What one turn of the walk came to: its items, or a moved count.
enum QueueWalk {
    Done(Vec<Walked>),
    Drift(u64),
}

/// What one walk reads: its document, its parts, and its rules.
struct QueueShape<'a> {
    operation: &'static str,
    /// The standing document of the same shape, asked when the twin
    /// page is refused for size at the floor: the page stands for the
    /// rest, and each ticket's notes go apart to the one-ticket twin.
    plain: &'static str,
    ask: &'a wit_site::BoardAsk,
    events: Events,
    changes: bool,
    not_read: &'a [String],
    narrow: bool,
    bound: wit_site::Bound,
    cap: usize,
    /// What the ask takes of each ticket's notes: the page twin carries
    /// the newest window beside the page; the whole walks apart.
    notes: NotesAsk,
    /// The labels every page of the walk names.
    labels: Labels,
}

/// One item of the walked queue as the read answers it: whole, the
/// ports' unread word for that item alone, the site's word that the
/// actor may not read the issue, where the error lying under its node
/// said FORBIDDEN, or the refusal of its own apart read.
enum QueueEntry {
    /// The item as the read answers it, boxed to keep the word's side
    /// of the entry small.
    Whole(Box<wit_site::WorkItem>),
    Unread(Unread),
    Forbidden,
    /// The request of the item's own apart read was refused, by the host
    /// or by the site: the refusal it got, never a cut, which would say
    /// its answer is longer than its bound.
    Refused(Refusal),
}

/// One walk of the queue: every page pins its count to the first
/// page's, no number and no mark stands twice, the list closes when a
/// page says nothing follows, and the items then number the count. Past
/// the bound or the cap it is `Unread(Cut)`; a moving count is
/// [`QueueWalk::Drift`]. Each item keeps its own word: an error lying
/// under one issue of a page fails that item alone, and an issue the ask's
/// filter leaves out is counted and not kept. What is kept is held to the
/// room of one answer after each page ([`fitted`]). No issue is read
/// apart here: what one needs beside its page waits until the queue's
/// last page is read ([`Aparts`]), so no issue takes the room or the time
/// of the queue's own pages.
fn queue_walk(host: &mut WorkHost, shape: &QueueShape<'_>) -> Result<QueueWalk, Outcome> {
    let QueueShape {
        ask,
        narrow,
        bound,
        cap,
        notes,
        ..
    } = *shape;
    let mut read: Vec<Walked> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut cursors: BTreeSet<String> = BTreeSet::new();
    let mut total: Option<u64> = None;
    let mut pages = 0usize;
    let mut cursor: Option<String> = None;
    // The rung the next page opens its ladder at, as the page before it
    // says: with a window of notes the size that answered, never above
    // it. The keep is the walk's own, so a second walk starts again at
    // the 25.
    let mut kept = 0usize;
    loop {
        let asked_with = cursor.clone();
        let (page, rung, unnoted) = ask_page(host, shape, asked_with.as_deref(), kept)?;
        kept = rung;
        pages += 1;
        match total {
            None => {
                total = Some(page.total);
                if !narrow && page.total > u64::from(bound) {
                    return Err(Outcome::Unread(Unread::Cut));
                }
            }
            Some(pin) if pin != page.total => return Ok(QueueWalk::Drift(page.total)),
            Some(_) => {}
        }
        for item in page.items {
            let crate::reads_open_work::QueueItem {
                number,
                answer,
                apart,
            } = item;
            if !seen.insert(number.clone()) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            let entry = match answer {
                crate::reads_open_work::ItemAnswer::Whole(work) => QueueEntry::Whole(work),
                crate::reads_open_work::ItemAnswer::Unread(word) => QueueEntry::Unread(word),
                crate::reads_open_work::ItemAnswer::Forbidden => QueueEntry::Forbidden,
            };
            let stands = match &apart {
                Some(busy) => stands(&busy.work, &ask.filter),
                None => keeps(&entry, &ask.filter),
            };
            if stands {
                let notes = unnoted || matches!(notes, NotesAsk::All);
                read.push(Walked::of(number, entry, apart, notes, ask));
            }
        }
        fitted(&mut read);
        if !page.more {
            break;
        }
        let next = page.cursor.ok_or(Outcome::Unread(Unread::Malformed))?;
        crate::routes::check_value("cursor", &next)
            .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
        if !cursors.insert(next.clone()) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        if pages >= cap {
            return Err(Outcome::Unread(Unread::Cut));
        }
        cursor = Some(next);
    }
    let count = u64::try_from(seen.len()).unwrap_or(u64::MAX);
    if Some(count) != total {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(QueueWalk::Done(read))
}

/// Whether the ask holds a whole window of the history, which stands the
/// walk of a ticket's own document to its last page.
fn whole_asked(ask: &wit_site::BoardAsk) -> bool {
    matches!(&ask.history, Some(wit_site::Window::Whole(_)))
        || ask
            .history_by_kind
            .iter()
            .any(|(_, window)| matches!(window, wit_site::Window::Whole(_)))
}

/// The ticket's own events document, walked back under the marks the
/// document gives: page after page under the marks its pages answer.
/// The ask decides the walk before it begins: where it holds a Whole
/// window the walk goes on to the last page, where every window is a
/// last one it may stop where the carried marks stand vouched and each
/// kind the ask names has gathered at least its newest ([`gathered`]).
/// The document's end must find the marks vouched over every page the
/// walk has seen, else the ports' `Unread(Inconsistent)`; the kept
/// history of a walked-to-end document says nothing more stands. The
/// walk turns `most` pages and no more: a page saying earlier events
/// stand outside continues only where one more is left, and where a
/// whole walk is asked and the answer counts the history, only where all
/// its pages fit; no room is `Unread(Cut)`. Every ask names the document
/// with the number the component holds, the shape of the change
/// documents' questions, the cursor handed on
/// from page to page as the walked calls do; the queue page is no part
/// of this read, asked again never. A page of another ticket is
/// `Unread(Inconsistent)`; a mark breaking the mapping's rule for a
/// page cursor is the ports' `Refused(Invalid)` before the ask.
fn apart_walk(
    host: &mut WorkHost,
    ask: &wit_site::BoardAsk,
    number: &str,
    carried: &[String],
    most: usize,
) -> Result<wit_site::TookTicketEvent, Outcome> {
    crate::routes::check_value("number", number).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
    let asked = number
        .parse::<u64>()
        .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
    // The ask decides the walk before it begins: any Whole window
    // stands the walk to the last page, last windows alone may stop
    // at a vouch.
    let whole = whole_asked(ask);
    let document = if moves_asked(ask) {
        "IssueEventsLastMoved"
    } else {
        "IssueEventsLast"
    };
    let mut turned = 0usize;
    let mut nodes: Vec<serde_json::Value> = Vec::new();
    let mut events: Vec<wit_site::TicketEvent> = Vec::new();
    let mut cursor: Option<String> = None;
    let more = loop {
        let words: Vec<(&str, &str)> = match &cursor {
            Some(mark) => vec![("number", number), ("cursor", mark)],
            None => vec![("number", number)],
        };
        let answer = host.ask(document, changes_call(&words))?;
        turned += 1;
        let page = crate::reads_open_work::apart_page(&answer.body, asked, events_of(ask))
            .map_err(Outcome::Unread)?;
        // The walk goes from the newest page back, so each further
        // page stands BEFORE what is gathered: the whole reads oldest
        // first as one document would, and two events of one second
        // keep the order the document gives them across the page edge.
        nodes.splice(0..0, page.nodes);
        events.splice(0..0, page.events);
        if !page.more {
            // The document's end: the carried marks must stand vouched
            // over every page the walk has seen, and the history then
            // says nothing more stands.
            if !crate::reads_open_work::vouches(&nodes, carried) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            break false;
        }
        if !whole && crate::reads_open_work::vouches(&nodes, carried) && gathered(&events, ask) {
            break page.more;
        }
        let next = page.cursor.ok_or(Outcome::Unread(Unread::Malformed))?;
        crate::routes::check_value("cursor", &next)
            .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
        // The walk continues only where the whole of it fits: where
        // the answer counts the history, the room is held against all
        // its pages, never against the pages one hopes for; where none
        // stands, or the walk may stop before the end, the next page
        // alone is held.
        let pages = page
            .total
            .filter(|_| whole)
            .map_or(0, crate::reads_open_work::history_pages);
        if pages.max(turned + 1) > most {
            return Err(Outcome::Unread(Unread::Cut));
        }
        cursor = Some(next);
    };
    // Oldest first, the order of the contract: of two events of one
    // second the addition stands before the removal, whatever the pages
    // held them on; two of one kind keep the order the pages gathered
    // them in, the walk having put each older page before the newer.
    events.sort_by(|a, b| {
        a.at.cmp(&b.at).then_with(|| {
            crate::reads_graphql::is_removal(&a.what)
                .cmp(&crate::reads_graphql::is_removal(&b.what))
        })
    });
    let held = wit_site::TookTicketEvent {
        items: events,
        more,
    };
    take_history(&held, ask).map_err(Outcome::Unread)
}

/// How much of a note's text depth cut keeps, in characters: the same
/// bound as the standing ticket read's cut.
const CUT_NOTE_TEXT: usize = 200;

/// The notes a page asks for where the read takes none from it: one a
/// ticket, the fewest its twin can be asked, and the page leaves it
/// unread.
const NO_NOTES: &str = "1";

/// One page of the walked queue without its notes: the standing document
/// at its own 25, and past a too large answer its twin from the same
/// cursor at the smaller sizes of the ladder, no size asked twice. The
/// page after one that answered small opens one size above it, so the
/// queue goes back to its larger pages. Beside the page stands the rung
/// the next one opens at. Too large at the floor is the answer.
fn standing_page(
    host: &mut WorkHost,
    shape: &QueueShape<'_>,
    cursor: Option<&str>,
    kept: usize,
) -> Result<(crate::reads_open_work::WorkPage, usize), Outcome> {
    let QueueShape {
        plain,
        events,
        changes,
        not_read,
        ..
    } = *shape;
    for rung in kept..crate::reads_open_work::PAGE_LADDER.len() {
        let asked = if rung == 0 {
            host.ask(plain, page_call(shape, &[], cursor))
        } else {
            let size = crate::reads_open_work::PAGE_LADDER[rung].to_string();
            let sized = [("first", size.as_str()), ("notes", NO_NOTES)];
            host.ask(sized_twin(plain), page_call(shape, &sized, cursor))
        };
        let answer = match asked {
            Err(Outcome::Unread(Unread::TooLarge)) => continue,
            asked => asked?,
        };
        let page =
            crate::reads_open_work::work_page(&answer.body, events, changes, not_read, false)
                .map_err(Outcome::Unread)?;
        return Ok((page, rung.saturating_sub(1)));
    }
    Err(Outcome::Unread(Unread::TooLarge))
}

/// One page of the walked queue, asked by the shape, with the rung the
/// next page opens at. The plain and the whole-depth reads ask their
/// standing document ([`standing_page`]). A window of notes
/// asks the page twin, whose page size is the component's own word: the
/// ladder opens at rung `kept`, the size the walk last answered at (the
/// 25 for the first page of every walk), and on the port's word for a
/// too-large answer the page is re-asked from the SAME cursor one rung
/// down, the 12, the 6, the floor 5, never the same size twice and never
/// a size above the kept one. The rung of the size that answered is
/// given back for the rest of the walk. Refused at the floor, the
/// standing page stands for the rest and the answer's last word says its
/// notes are not read: every ticket's go apart to the one-ticket twin
/// after the queue, the ticket too large even alone being `Unread(Cut)`
/// alone, and the walk holds the floor for its later turns.
fn ask_page(
    host: &mut WorkHost,
    shape: &QueueShape<'_>,
    cursor: Option<&str>,
    kept: usize,
) -> Result<(crate::reads_open_work::WorkPage, usize, bool), Outcome> {
    let QueueShape {
        operation,
        events,
        changes,
        not_read,
        notes,
        ..
    } = *shape;
    if !matches!(notes, NotesAsk::Window { .. }) {
        let (page, next) = standing_page(host, shape, cursor, kept)?;
        return Ok((page, next, false));
    }
    let notes_word = crate::reads_open_work::NOTES_PAGE.to_string();
    for rung in kept..crate::reads_open_work::PAGE_LADDER.len() {
        let size_word = crate::reads_open_work::PAGE_LADDER[rung].to_string();
        let sized = [
            ("first", size_word.as_str()),
            ("notes", notes_word.as_str()),
        ];
        let answer = match host.ask(operation, page_call(shape, &sized, cursor)) {
            // The port's word for a too-large answer: the same cursor
            // at the next size down, no size asked twice.
            Err(Outcome::Unread(Unread::TooLarge)) => continue,
            Ok(answer) => answer,
            Err(outcome) => return Err(outcome),
        };
        match crate::reads_open_work::work_page(&answer.body, events, changes, not_read, true) {
            Ok(page) => return Ok((page, rung, false)),
            // An answer the twin's own reader says too large to give
            // whole is asked smaller too, from the same cursor.
            Err(Unread::TooLarge) => continue,
            Err(word) => return Err(Outcome::Unread(word)),
        }
    }
    // Refused at the floor. The standing page answers the queue for the
    // rest of the walk, and every ticket's notes are left to the
    // one-ticket twin. The walk holds the floor rung, so its later turns
    // ask no size above it.
    let (page, _) = standing_page(host, shape, cursor, 0)?;
    Ok((page, crate::reads_open_work::PAGE_LADDER.len() - 1, true))
}

/// The one-ticket twin: the newest notes of one ticket, asked by the
/// number the component holds, the window the read takes and the mark
/// to read back under. The number is held to the table's own rule
/// before the ask; the answer is held to the ticket by the reader.
fn twin_page(
    host: &mut WorkHost,
    number: &str,
    link: &str,
    before: Option<&str>,
) -> Result<crate::reads_open_work::NotesPage, Outcome> {
    crate::routes::check_value("number", number).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
    let asked = number
        .parse::<u64>()
        .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
    let notes_word = crate::reads_open_work::NOTES_PAGE.to_string();
    let mut words: Vec<(&str, &str)> = vec![("number", number), ("notes", notes_word.as_str())];
    if let Some(mark) = before {
        words.push(("before", mark));
    }
    let answer = host.ask("OneTicketNotes", changes_call(&words))?;
    crate::reads_open_work::notes_page(&answer.body, asked, link).map_err(Outcome::Unread)
}

/// The one-ticket twin asked a window past the hundred it asks by:
/// page after page under the before mark the window before answered,
/// a hundred notes each page, until the asked number stands gathered
/// or the ticket has nothing older. No room for a further page in the
/// call is the ticket's own `Unread(Cut)`, held by the one count. The
/// gathered newest are cut to the ask by the caller, as today.
fn twin_window(
    host: &mut WorkHost,
    number: &str,
    link: &str,
    keep: u32,
) -> Result<wit_site::TookComment, Outcome> {
    let mut items: Vec<wit_site::Comment> = Vec::new();
    let mut before: Option<String> = None;
    let more = loop {
        let page = twin_page(host, number, link, before.as_deref())?;
        items.splice(0..0, page.items);
        if !page.more || u64::try_from(items.len()).unwrap_or(u64::MAX) >= u64::from(keep) {
            break page.more;
        }
        before = Some(page.cursor.ok_or(Outcome::Unread(Unread::Malformed))?);
    };
    Ok(wit_site::TookComment { items, more })
}

/// Every note of one ticket, walked back under the marks the twin
/// gives: page after page under the start cursor it answers, each older
/// page standing BEFORE what is gathered, the whole oldest first. The
/// walk turns `most` pages and no more, held against all its pages by the
/// page's own count, never against the pages one hopes for: no room, and
/// a list past the largest bound the call can take, are the ticket's own
/// `Unread(Cut)`.
fn notes_walk(
    host: &mut WorkHost,
    number: &str,
    link: &str,
    most: usize,
) -> Result<wit_site::TookComment, Outcome> {
    let mut items: Vec<wit_site::Comment> = Vec::new();
    let mut before: Option<String> = None;
    let mut turned = 0usize;
    let more = loop {
        let page = twin_page(host, number, link, before.as_deref())?;
        turned += 1;
        items.splice(0..0, page.items);
        if u64::try_from(items.len()).unwrap_or(u64::MAX) > u64::from(tehas_ports::ALL_MAX.get()) {
            return Err(Outcome::Unread(Unread::Cut));
        }
        if !page.more {
            break false;
        }
        let pages = page.total.map_or(0, crate::reads_open_work::history_pages);
        if pages.max(turned + 1) > most {
            return Err(Outcome::Unread(Unread::Cut));
        }
        before = Some(page.cursor.ok_or(Outcome::Unread(Unread::Malformed))?);
    };
    Ok(wit_site::TookComment { items, more })
}

/// The notes the twin page holds, kept to the ask's window: the newest
/// `keep`, `more` telling the older ones dropped beside the window's
/// own older side, and at depth cut each text cut to the standing bound
/// with its raw left out. Their number is never the reason for a cut
/// word.
fn hold_notes(took: &wit_site::TookComment, keep: u32, cut: bool) -> wit_site::TookComment {
    let keep = keep as usize;
    let skip = took.items.len().saturating_sub(keep);
    let mut items = took.items[skip..].to_vec();
    if cut {
        for note in &mut items {
            note.body = note.body.chars().take(CUT_NOTE_TEXT).collect();
            note.raw = None;
        }
    }
    wit_site::TookComment {
        items,
        more: took.more || skip > 0,
    }
}

/// The apart reads of one queue read, made after the queue's own last
/// page: the pages they may still turn, and what stopped them. The
/// queue is whole by then, so what one issue cannot have read is that
/// issue's own unread word and never its neighbours'.
struct Aparts<'a> {
    board: &'a Board,
    host: &'a mut WorkHost,
    ask: &'a wit_site::BoardAsk,
    /// What the one count stood at when the queue was read.
    from: usize,
    /// Whether a refused request was recorded in this read.
    refused: bool,
    /// Whether the site or the time of the call gave out: no further
    /// request goes out.
    stopped: bool,
}

impl Aparts<'_> {
    /// The pages the next walk may turn: those of one walk, of all the
    /// apart reads together and of the call, whichever is least.
    fn pages_left(&self) -> usize {
        if self.stopped {
            return 0;
        }
        let used = self.host.spent.saturating_sub(self.from);
        ISSUE_PAGES_MAX
            .min(APART_PAGES_MAX.saturating_sub(used))
            .min(self.host.calls_left())
    }

    /// Every item of the queue, in its order, with what it needed beside
    /// its page, held to the ask, and after each read all of them to the
    /// room of one answer ([`fitted`]). The issues that carry a mark of the
    /// factory's own are walked first, so the histories that anyone can
    /// make long take no room from them; then the shortest histories, so
    /// a long one takes no room a short one needed.
    fn aparts_read(mut self, mut items: Vec<Walked>) -> Result<Vec<(String, QueueEntry)>, Outcome> {
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|at| {
            let item = &items[*at];
            let pages = item.busy.as_ref().map_or(0, |busy| busy.pages);
            (!item.carries_own_mark(), pages)
        });
        for at in order {
            let item = &mut items[at];
            if item.busy.is_none() && !item.notes {
                continue;
            }
            let read = std::mem::replace(&mut item.entry, QueueEntry::Unread(Unread::Cut));
            let mut entry = match item.busy.take() {
                Some(busy) => self.history_apart(&item.number, busy)?,
                None => read,
            };
            if let (true, QueueEntry::Whole(work)) = (item.notes, &mut entry) {
                match self.notes_apart(&item.number, &work.ticket.digest.link)? {
                    Ok(took) => *ticket_comments(work) = took,
                    Err(word) => entry = word,
                }
            }
            *item = Walked::of(item.number.clone(), entry, None, false, self.ask);
            fitted(&mut items);
        }
        Ok(items
            .into_iter()
            .map(|item| (item.number, item.entry))
            .collect())
    }

    /// The busy ticket with its history read from its own document
    /// ([`apart_walk`]). A whole walk starts only where all its pages, by
    /// the queue page's count, fit its room; one that may stop earlier
    /// starts where a page is left.
    fn history_apart(
        &mut self,
        number: &str,
        busy: crate::reads_open_work::Apart,
    ) -> Result<QueueEntry, Outcome> {
        let most = self.pages_left();
        let planned = if whole_asked(self.ask) { busy.pages } else { 1 };
        if planned > most {
            return Ok(QueueEntry::Unread(Unread::Cut));
        }
        let got = apart_walk(self.host, self.ask, number, &busy.carried, most);
        Ok(match self.own_word(number, got)? {
            Ok(took) => {
                let mut work = busy.work;
                work.ticket.history = took;
                QueueEntry::Whole(Box::new(work))
            }
            Err(word) => word,
        })
    }

    /// The ticket's notes from the one-ticket twin: every one at the whole
    /// depth ([`notes_walk`]), else its newest window, asked once. An
    /// answer too large even for the one ticket is its cut.
    fn notes_apart(
        &mut self,
        number: &str,
        link: &str,
    ) -> Result<Result<wit_site::TookComment, QueueEntry>, Outcome> {
        let most = self.pages_left();
        if most == 0 {
            return Ok(Err(QueueEntry::Unread(Unread::Cut)));
        }
        let got = if matches!(notes_of(self.ask), NotesAsk::All) {
            notes_walk(self.host, number, link, most)
        } else {
            twin_page(self.host, number, link, None).map(|page| wit_site::TookComment {
                items: page.items,
                more: page.more,
            })
        };
        Ok(self.own_word(number, got)?.map_err(|word| match word {
            QueueEntry::Unread(Unread::TooLarge) => QueueEntry::Unread(Unread::Cut),
            word => word,
        }))
    }

    /// One apart read's answer, its failure as that ticket's own word
    /// where it is one: an unread word as it stands; the site's word that
    /// it holds no such issue, which disagrees with the page that named
    /// it, as inconsistent; a refused request, by the host or by the
    /// site, as the ticket's refusal of that kind and never its cut, the
    /// refusal recorded once for the read. A timeout, a site that does
    /// not answer and a spent limit are the ticket's cut, recorded,
    /// and no further apart read is asked: the queue was read whole
    /// before them, so its other issues stand. The actor signed out or
    /// forbidden is no ticket's word and ends the read: an issue moved or
    /// deleted is no such issue or an error in the answer, never a denial
    /// of the request. A report has no place for the issue, so the log's
    /// line names the one whose read was forbidden.
    fn own_word<T>(
        &mut self,
        number: &str,
        got: Result<T, Outcome>,
    ) -> Result<Result<T, QueueEntry>, Outcome> {
        let outcome = match got {
            Ok(value) => return Ok(Ok(value)),
            Err(outcome) => outcome,
        };
        match outcome {
            Outcome::Unread(word) => return Ok(Err(QueueEntry::Unread(word))),
            Outcome::NotFound => return Ok(Err(QueueEntry::Unread(Unread::Inconsistent))),
            Outcome::Refused(refusal) => {
                if !self.refused {
                    self.refused = true;
                    self.board.recorded("board", outcome);
                }
                return Ok(Err(QueueEntry::Refused(refusal)));
            }
            Outcome::Unavailable { .. } | Outcome::Spent { .. } => {
                self.stopped = true;
                self.board.recorded("board", outcome);
            }
            outcome => {
                if outcome == Outcome::Forbidden {
                    crate::wit_shell::tell(&format!(
                        "open work not read: GitHub denied the read of issue {number}"
                    ));
                }
                return Err(outcome);
            }
        }
        Ok(Err(QueueEntry::Unread(Unread::Cut)))
    }
}

/// Whether the walk has gathered what each last window of the ask
/// wants: the plain window its own newest, each kind the ask names its
/// newest of that kind. A whole window is asked nothing here: where
/// the ask holds one the walk goes on to the last page by its own rule.
fn gathered(events: &[wit_site::TicketEvent], ask: &wit_site::BoardAsk) -> bool {
    let enough = |count: usize, window: &wit_site::Window| match window {
        wit_site::Window::Whole(_) => true,
        wit_site::Window::Last(n) => count >= *n as usize,
    };
    ask.history
        .as_ref()
        .is_none_or(|window| enough(events.len(), window))
        && ask.history_by_kind.iter().all(|(kind, window)| {
            enough(
                events
                    .iter()
                    .filter(|event| {
                        same_happening(&crate::reads_graphql::kind_of_happening(&event.what), kind)
                    })
                    .count(),
                window,
            )
        })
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
    // Oldest first, the order of the contract: of two events of one
    // second the addition stands before the removal; two of one kind
    // keep the order the pages gave them.
    items.sort_by(|a, b| {
        a.at.cmp(&b.at).then_with(|| {
            crate::reads_graphql::is_removal(&a.what)
                .cmp(&crate::reads_graphql::is_removal(&b.what))
        })
    });
    Ok(wit_site::TookTicketEvent { items, more })
}

/// When a closer ended: the time it merged or closed, and nothing while
/// it stands open, the ports' own `ended` (`console/ports/src/board.rs`).
fn ended(change: &wit_site::ChangeDigest) -> Option<wit_site::At> {
    match &change.state {
        world::ChangeState::Open => None,
        world::ChangeState::Merged(merged) => Some(merged.at),
        world::ChangeState::Closed(closed) => Some(closed.at),
    }
}

/// The closing changes one ticket answers, kept to the window the ask
/// keeps, on the ports' one order of them (`console/ports/src/board.rs`,
/// `ordered`): the open ones first, in the order the read gave them, then
/// the ended ones newest first by the time each ended, ties broken by the
/// higher number. The window keeps the FIRST items of that order: a whole
/// window takes them all, a kept list past its bound being that ticket's
/// own `Unread(Cut)`, and a last window takes its n and answers `more`
/// when ended ones fell out of it, more changes than the window being no
/// fault, while more open ones of the repository than the window takes is
/// that ticket's own `Unread(Cut)`, alone, never a short list handed over as
/// the whole. The open ones of the repository stand before those from forks,
/// which cut no ticket: they fill the places the others leave
/// ([`forks_fitted`]).
/// `more` stands beside what the page already told. A change that would be
/// left out as it stands ([`change_links::left_out`]) takes no place: it is
/// kept beside the others until the links are read, but not past the last
/// place, and the window is taken once more then ([`works_settled`]). The
/// queue page reads its closers open alone; a ticket's own read of every
/// state and the lists' closers ([`held_to_window`]) need the whole order.
pub(super) fn take_closers(
    took: &world::TookChangeDigest,
    window: &wit_site::Window,
) -> Got<world::TookChangeDigest> {
    let placed = |change: &wit_site::ChangeDigest| !change_links::left_out(change);
    let places = |changes: &[wit_site::ChangeDigest]| changes.iter().filter(|c| placed(c)).count();
    let mut items = took.items.clone();
    let note = items
        .iter()
        .position(ticket_closers::is_note)
        .map(|at| items.remove(at));
    items.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
    let (forks, own): (Vec<_>, Vec<_>) = items.into_iter().partition(ticket_closers::open_fork);
    let n = match window {
        wit_site::Window::Whole(bound) => {
            if places(&own) > *bound as usize {
                return Err(Unread::Cut);
            }
            usize::MAX
        }
        wit_site::Window::Last(each) => *each as usize,
    };
    let (mut own, mut rest): (Vec<_>, Vec<_>) =
        own.into_iter().partition(|change| ended(change).is_none());
    rest.sort_by_key(|change| {
        std::cmp::Reverse((ended(change), change.no.parse::<u64>().unwrap_or(u64::MAX)))
    });
    let open_max = ticket_closers::OPEN_MAX.min(n);
    if places(&own) > open_max {
        return Err(Unread::Cut);
    }
    let open = places(&own) + places(&forks);
    let mut room = n - open.min(open_max);
    let ended = rest.len();
    rest.retain(|change| {
        let stands = room > 0;
        room -= usize::from(stands && placed(change));
        stands
    });
    let dropped = rest.len() < ended;
    own.extend(forks);
    own.extend(rest);
    own.extend(note);
    Ok(world::TookChangeDigest {
        items: own,
        more: took.more || dropped,
    })
}

/// Leaves of the open changes from forks as many in `changes` as have a place
/// beside the others: of ten open ones, and of the window. The first by
/// number stay. It gives whether one was left out.
fn forks_fitted(changes: &mut Vec<wit_site::ChangeDigest>, window: &wit_site::Window) -> bool {
    let (wit_site::Window::Whole(n) | wit_site::Window::Last(n)) = window;
    let others = changes.iter().filter(|c| !ticket_closers::open_fork(c));
    let open = others.clone().filter(|c| ended(c).is_none()).count();
    let mut room = ticket_closers::OPEN_MAX
        .saturating_sub(open)
        .min((*n as usize).saturating_sub(others.count()));
    let all = changes.len();
    changes.retain(|change| {
        let stays = !ticket_closers::open_fork(change) || room > 0;
        room -= usize::from(stays && ticket_closers::open_fork(change));
        stays
    });
    changes.len() < all
}

/// The page's history and closers kept to the ask, on one item: what
/// stands unasked is what the document answered beside the plain item,
/// not read or vouched whole as its reader vouched it. An item the
/// read did not vouch keeps its own word, alone.
fn holds(item: QueueEntry, ask: &wit_site::BoardAsk) -> QueueEntry {
    let QueueEntry::Whole(mut work) = item else {
        return item;
    };
    // The notes the page twin holds, kept to the ask's window; the
    // whole depth carries what its walk gathered, unwindowed.
    if let NotesAsk::Window { keep, cut } = notes_of(ask) {
        let notes = ticket_comments(&mut work);
        *notes = hold_notes(notes, keep, cut);
    }
    if history_asked(ask) {
        match take_history(&work.ticket.history, ask) {
            Ok(took) => work.ticket.history = took,
            Err(word) => return QueueEntry::Unread(word),
        }
    }
    if let Some((_, window)) = &ask.changes {
        match take_closers(&work.changes, window) {
            Ok(took) => work.changes = took,
            Err(word) => return QueueEntry::Unread(word),
        }
    }
    QueueEntry::Whole(work)
}

/// Whether an item of the page stands where the ask narrows: every mark
/// of `carrying` among its marks, one of `carrying_any` where it names
/// any, its kind and its target as asked. An item the answer does not
/// vouch keeps its entry: the page cannot say it stands out.
fn keeps(item: &QueueEntry, filter: &wit_site::Filter) -> bool {
    match item {
        QueueEntry::Whole(work) => stands(work, filter),
        QueueEntry::Unread(_) | QueueEntry::Forbidden | QueueEntry::Refused(_) => true,
    }
}

/// Whether the work a page read stands where the ask narrows.
fn stands(work: &wit_site::WorkItem, filter: &wit_site::Filter) -> bool {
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
/// `closedByPullRequestsReferences`, and with it the longest window that is
/// served. A ticket with more is settled after the read
/// ([`ticket_closers`]).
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
    /// The queue walked to its end, then what single issues need beside it
    /// ([`Aparts`]), and last the links of the changes that their page did
    /// not give whole ([`works_settled`]), the whole read sharing one count
    /// ([`WorkHost`]). A second walk starts only where all its pages
    /// fit the room left; a count that moves twice, a number twice, a
    /// mark twice and a list short of its count are
    /// `Unread(Inconsistent)`, the bound and the cap `Unread(Cut)`.
    fn open_work_walked(
        &self,
        ask: &wit_site::BoardAsk,
        bound: wit_site::Bound,
    ) -> Result<Vec<(String, QueueEntry)>, Outcome> {
        let (operation, plain, changes, notes, labels) = open_work_shape(ask);
        let events = events_of(ask);
        let narrow = asked_narrow(&ask.filter);
        let not_read: Vec<String> = ask
            .marks_not_read
            .iter()
            .map(crate::table::mark_name)
            .collect();
        let cap = if narrow {
            QUEUE_PAGES_MAX
        } else {
            QUEUE_PAGES_MAX.min(
                usize::try_from(bound)
                    .unwrap_or(usize::MAX)
                    .div_ceil(QUEUE_PAGE),
            )
        };
        let mut host = work_host(self);
        let mut drifted = false;
        let shape = QueueShape {
            operation,
            plain,
            ask,
            events,
            changes,
            not_read: &not_read,
            narrow,
            bound,
            cap,
            notes,
            labels,
        };
        loop {
            match queue_walk(&mut host, &shape) {
                Ok(QueueWalk::Done(items)) => {
                    let pages = host.spent;
                    let aparts = Aparts {
                        board: self,
                        from: pages,
                        host: &mut host,
                        ask,
                        refused: false,
                        stopped: false,
                    };
                    let mut items = aparts.aparts_read(items)?;
                    let works = items.iter_mut().filter_map(|(_, entry)| match entry {
                        QueueEntry::Whole(work) => Some(work.as_mut()),
                        _ => None,
                    });
                    let before = host.spent;
                    let cut = works_settled(&mut host, pages, before, ask, works.collect())?;
                    let whole = items
                        .iter_mut()
                        .filter(|(_, entry)| matches!(entry, QueueEntry::Whole(_)));
                    for ((_, entry), _) in whole.zip(cut).filter(|(_, cut)| *cut) {
                        *entry = QueueEntry::Unread(Unread::Cut);
                    }
                    return Ok(items);
                }
                Ok(QueueWalk::Drift(total)) => {
                    if drifted {
                        return Err(Outcome::Unread(Unread::Inconsistent));
                    }
                    drifted = true;
                    // A second walk starts only where it all fits.
                    let pages = usize::try_from(total)
                        .unwrap_or(usize::MAX)
                        .div_ceil(QUEUE_PAGE);
                    if host.spent + pages.min(cap) >= CALLS_MAX {
                        return Err(Outcome::Unread(Unread::Inconsistent));
                    }
                }
                Err(outcome) => return Err(outcome),
            }
        }
    }

    /// The ticket's own events document, walked back under the marks
    /// the document gives ([`apart_walk`]): the carried marks stand
    /// vouched or the read is the ports' word, a whole window past
    /// what the document gives is `Unread(Cut)`, and marks named in
    /// `marks_not_read` stand aside.
    fn apart_history(
        &self,
        host: &mut WorkHost,
        ask: &wit_site::BoardAsk,
        number: &str,
        labels: &[String],
    ) -> Result<wit_site::TookTicketEvent, Outcome> {
        let not_read: Vec<String> = ask
            .marks_not_read
            .iter()
            .map(crate::table::mark_name)
            .collect();
        let carried = crate::reads_open_work::kept(&not_read, labels);
        let most = host.calls_left();
        apart_walk(host, ask, number, &carried, most)
    }

    /// The ticket's own closers document, asked once: the slot of the
    /// ticket's number answers, the open changes or those of every state
    /// as the ask names them, kept to its window. The two are two
    /// documents: one that lists the changes closed without a merge counts
    /// them too, and enough of those would hide an open one from a read
    /// that never asked for them.
    fn apart_closers(
        &self,
        host: &mut WorkHost,
        number: &str,
        states: world::ChangeStates,
        window: &wit_site::Window,
    ) -> Result<world::TookChangeDigest, Outcome> {
        let every = matches!(states, world::ChangeStates::All);
        let answer = if every {
            crate::routes::check_value("number", number)
                .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
            host.ask("OneTicketClosers", changes_call(&[("number", number)]))?
        } else {
            host.ask("IssuesWithClosers", no_words())?
        };
        let took = crate::reads_open_work::apart_closers(&answer.body, number, every)
            .map_err(Outcome::Unread)?
            .map_err(Outcome::Unread)?;
        take_closers(&took, window).map_err(Outcome::Unread)
    }

    /// Which list document the read asks: the plain one, or its closers
    /// twin where the ask keeps a window of the changes that closed
    /// each ticket. The twin asks the closers of every state, on the
    /// connection its document gives; the ask's state word says which
    /// of them the answer keeps, and its window how many: every closer
    /// of a whole window no longer than the ten the twin asks
    /// ([`CLOSERS_ASKED`]), the open alone or the merged alone of a
    /// last window of no more than the same ten, the kept closers held
    /// to the window after the read ([`held_to_window`]). The closed
    /// word, and every window past these shapes, is beyond what the
    /// twin expresses: the ports' `Refused(Unsupported)`, recorded,
    /// before any request.
    fn closers_asked(&self, ask: &wit_site::BoardAsk) -> Answer<Option<(wit_site::Window, Kept)>> {
        let Some((states, window)) = &ask.changes else {
            return Ok(None);
        };
        let (kept, most) = match (states, window) {
            (world::ChangeStates::All, wit_site::Window::Whole(most)) => (Kept::Every, *most),
            (world::ChangeStates::Open, wit_site::Window::Last(most)) => (Kept::Open, *most),
            (world::ChangeStates::Merged, wit_site::Window::Last(most)) => (Kept::Merged, *most),
            _ => return Err(self.recorded("board", Outcome::Refused(Refusal::Unsupported))),
        };
        if most > CLOSERS_ASKED {
            return Err(self.recorded("board", Outcome::Refused(Refusal::Unsupported)));
        }
        Ok(Some((*window, kept)))
    }
}

/// Which closers of the twin's every-state answer the read keeps, by
/// the ask's state word: every one, the open alone, or the merged
/// alone. The change reader has already read each closer's state; a
/// state the ask leaves out tells `more` nothing. Where the page of a
/// ticket did not give every closer, that is settled after the read
/// ([`ticket_closers`]).
#[derive(Clone, Copy)]
enum Kept {
    Every,
    Open,
    Merged,
}

impl Kept {
    /// Whether a closer of the answer stands in the kept state.
    fn keeps(self, change: &wit_site::ChangeDigest) -> bool {
        matches!(
            (self, &change.state),
            (Kept::Every, _)
                | (Kept::Open, world::ChangeState::Open)
                | (Kept::Merged, world::ChangeState::Merged(_))
        )
    }
}

/// The closers the twins answered are kept to the ask: where the ask
/// named a state, only the closers of that state stand, the state the
/// change reader already read, and `more` stands as the document
/// answered it, a filter of the other states saying nothing more. Then
/// the kept closers answer through the ports' window rule beside the
/// ask's kept-state word ([`take_closers`]): a last window takes the
/// first of the closers' order and says `more` when ended ones fell
/// out, never cutting for changes past it, while more open ones than
/// the window takes and a kept list past a whole window's bound are
/// that ticket's own `Unread(Cut)`, alone, its neighbours answering;
/// a ticket whose count names closers past the ten the twin asks keeps the
/// note of it, for [`works_settled`].
fn held_to_window(
    items: Vec<(String, Got<wit_site::WorkItem>)>,
    closers: Option<(wit_site::Window, Kept)>,
) -> Vec<(String, Got<wit_site::WorkItem>)> {
    let Some((window, kept)) = closers else {
        return items;
    };
    items
        .into_iter()
        .map(|(number, item)| {
            let item = match item {
                Ok(mut work) => {
                    let stays = |change: &_| ticket_closers::is_note(change) || kept.keeps(change);
                    work.changes.items.retain(stays);
                    match take_closers(&work.changes, &window) {
                        Ok(took) => {
                            work.changes = took;
                            Ok(work)
                        }
                        Err(word) => Err(word),
                    }
                }
                other => other,
            };
            (number, item)
        })
        .collect()
}

/// Whether the ask is of the open changes of a ticket and of no others.
fn open_alone(ask: &wit_site::BoardAsk) -> bool {
    matches!(ask.changes, Some((world::ChangeStates::Open, _)))
}

/// The states of the changes the ask takes.
fn states_asked(states: world::ChangeStates) -> ticket_closers::States {
    match states {
        world::ChangeStates::Open => ticket_closers::States::Open,
        world::ChangeStates::Merged => ticket_closers::States::Merged,
        _ => ticket_closers::States::All,
    }
}

/// The changes beside each ticket of a read, settled together after
/// `before` requests, `pages` of them the tickets' own list. First come the
/// changes that the page of a ticket did not give
/// ([`ticket_closers::read_closers`]), then the links ([`links_settled`]). A
/// change that is not whole then is
/// left out of every ticket, and each says that there are more, but not where
/// the ask is of open changes alone ([`open_alone`]): what is left out is
/// from a fork, and the open changes of the repository are all there. What
/// the page itself told stands either way. Then the window of the ask is
/// taken of what is left ([`take_closers`]), and the open changes from forks
/// fill it as far as there is room ([`forks_fitted`]); the log names the
/// tickets with more of those. What it gives is of each ticket whether it is
/// cut: not all of its changes are known, its window does not hold them, or
/// holds one that must not be left out.
pub(super) fn works_settled<A: Ask>(
    host: &mut A,
    pages: usize,
    before: usize,
    ask: &wit_site::BoardAsk,
    mut works: Vec<&mut wit_site::WorkItem>,
) -> Result<Vec<bool>, Outcome> {
    let Some((states, window)) = &ask.changes else {
        return Ok(vec![false; works.len()]);
    };
    let room = |works: &[&mut wit_site::WorkItem]| {
        let holds: usize = works.iter().map(|work| CUT_ROOM + held(&**work)).sum();
        LIST_ROOM.saturating_sub(holds)
    };
    let closers = ticket_closers::Read {
        states: states_asked(*states),
        pages,
        before,
        every: true,
        room: room(&works),
    };
    let numbers: Vec<u64> = works
        .iter()
        .map(|work| crate::reads_lists::number_of(&work.ticket.digest).unwrap_or_default())
        .collect();
    let tickets = works.iter_mut().zip(&numbers).map(|(work, number)| {
        let changes = &mut work.changes.items;
        ticket_closers::Ticket {
            number: *number,
            changes,
        }
    });
    let closers = ticket_closers::read_closers(host, tickets.collect(), &closers)?;
    let read = change_links::Read {
        asks: change_links::ASKS_MAX.saturating_sub(closers.asks),
        ..of_list(before, room(&works))
    };
    let stand = works.iter_mut().enumerate();
    let changes = stand
        .filter(|(at, _)| !closers.cut.contains(at))
        .flat_map(|(_, work)| work.changes.items.iter_mut());
    let kept = links_settled(host, changes.collect(), read)?;
    let mut forks = BTreeSet::new();
    let settled = works.into_iter().zip(numbers).enumerate();
    let settled = settled.map(|(at, (work, number))| {
        if closers.cut.contains(&at) {
            return true;
        }
        let changes = &mut work.changes;
        let all = changes.items.len();
        changes
            .items
            .retain(|change| !change_links::left_out(change));
        changes.more |= !open_alone(ask) && changes.items.len() < all;
        match take_closers(changes, window) {
            Ok(took) => *changes = took,
            Err(_) => return true,
        }
        if forks_fitted(&mut changes.items, window) || closers.forks.contains(&at) {
            forks.insert(number);
        }
        let mut numbers = changes.items.iter().map(|change| &change.no);
        numbers.any(|no| kept.contains(no))
    });
    let settled = settled.collect();
    tell_tickets(&forks, &closers);
    Ok(settled)
}

/// [`works_settled`] for a list whose tickets each have a word of their own.
fn list_works_settled<A: Ask>(
    host: &mut A,
    pages: usize,
    ask: &wit_site::BoardAsk,
    items: &mut [(String, Got<wit_site::WorkItem>)],
) -> Result<(), Outcome> {
    let works = items.iter_mut().filter_map(|(_, work)| work.as_mut().ok());
    let cut = works_settled(host, pages, pages, ask, works.collect())?;
    let whole = items.iter_mut().filter(|(_, work)| work.is_ok());
    for ((_, work), _) in whole.zip(cut).filter(|(_, cut)| *cut) {
        *work = Err(Unread::Cut);
    }
    Ok(())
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

    /// The queue the ask selects ([`open_work_shape`]), walked page by
    /// page ([`Board::open_work_walked`]). An item the answer cannot
    /// vouch whole is unread, alone, and an error lying under one
    /// issue's node gives that item its own word, refused or unread,
    /// while the page answers the rest; a busy ticket reads its own
    /// events document back after the queue's last page ([`Aparts`]),
    /// its neighbours always answering. A mark, a kind or a target
    /// narrows the page itself ([`keeps`]); its carried parts are held
    /// to the ask's window ([`holds`]). The ask is kept before any
    /// request ([`open_work_carried`]).
    fn open_work(
        &self,
        ask: wit_site::BoardAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::OpenWork> {
        let _call = in_call("board.open_work");
        checked_on(self, "board", open_work_carried(&ask))?;
        let items = self
            .open_work_walked(&ask, bound)
            .map_err(|outcome| self.recorded("board", outcome))?;
        let items = self.within("board", items, bound)?;
        Ok(wit_site::OpenWork {
            items: items
                .into_iter()
                .map(|(number, item)| {
                    let answer = match item {
                        QueueEntry::Whole(work) => Ok(*work),
                        QueueEntry::Unread(word) => {
                            Err(crate::bindings::outcome_to_world(Outcome::Unread(word)))
                        }
                        QueueEntry::Forbidden => {
                            Err(crate::bindings::outcome_to_world(Outcome::Forbidden))
                        }
                        QueueEntry::Refused(refusal) => {
                            Err(crate::bindings::outcome_to_world(Outcome::Refused(refusal)))
                        }
                    };
                    (wit_site::TicketKey::Number(number), answer)
                })
                .collect(),
            control: None,
        })
    }

    /// Several tickets in one question ([`Board::items_together`]). No
    /// key asks nothing.
    fn work_items(
        &self,
        keys: Vec<wit_site::TicketKey>,
        ask: wit_site::BoardAsk,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::WorkItem>)> {
        let _call = in_call("board.work_items");
        if keys.is_empty() {
            return Vec::new();
        }
        each_key(&keys, self.items_together(&keys, &ask))
    }

    /// The ticket read's own ([`crate::reads_rest::issue::work_item`]),
    /// under the queue page's guard ([`work_item_carried`]). A history
    /// and the closing changes answer from the ticket's own documents
    /// ([`Board::apart_history`], [`Board::apart_closers`]), no queue
    /// page hunted. The read shares one count ([`WorkHost`]); a part
    /// with no room left is `Unread(Cut)` alone.
    fn work_item(
        &self,
        key: wit_site::TicketKey,
        ask: wit_site::BoardAsk,
    ) -> Answer<wit_site::WorkItem> {
        let _call = in_call("board.work_item");
        checked_on(self, "board", work_item_carried(&ask))?;
        // The number the apart documents are keyed by: a key that is no
        // number is the ports' `Refused(Unsupported)`, recorded, before
        // the ticket is read.
        let number = match &key {
            wit_site::TicketKey::Number(number) => number.clone(),
            wit_site::TicketKey::Key(_) => {
                return Err(self.recorded("board", Outcome::Refused(Refusal::Unsupported)));
            }
        };
        let mut host = work_host(self);
        let mut work = crate::reads_rest::issue::work_item(&mut host, &key)
            .map_err(|outcome| self.recorded("board", outcome))?;
        if history_asked(&ask) {
            work.ticket.history = self
                .apart_history(&mut host, &ask, &number, &work.ticket.digest.labels)
                .map_err(|outcome| self.recorded("board", outcome))?;
        }
        if let Some((states, window)) = &ask.changes {
            work.changes = self
                .apart_closers(&mut host, &number, *states, window)
                .map_err(|outcome| self.recorded("board", outcome))?;
        }
        // The notes the ask takes, from the one-ticket twin: the newest
        // window in one request up to the hundred the twin asks by, a
        // longer window walked back page by page under the marks the
        // twin gives, the whole walked back as ever.
        match notes_of(&ask) {
            NotesAsk::None => {}
            NotesAsk::Window { keep, cut } => {
                let link = work.ticket.digest.link.clone();
                let took = if keep as usize > crate::reads_open_work::NOTES_PAGE {
                    twin_window(&mut host, &number, &link, keep)
                        .map_err(|outcome| self.recorded("board", outcome))?
                } else {
                    let notes = twin_page(&mut host, &number, &link, None)
                        .map_err(|outcome| self.recorded("board", outcome))?;
                    wit_site::TookComment {
                        items: notes.items,
                        more: notes.more,
                    }
                };
                *ticket_comments(&mut work) = hold_notes(&took, keep, cut);
            }
            NotesAsk::All => {
                let link = work.ticket.digest.link.clone();
                let most = host.calls_left();
                *ticket_comments(&mut work) = notes_walk(&mut host, &number, &link, most)
                    .map_err(|outcome| self.recorded("board", outcome))?;
            }
        }
        let before = host.spent;
        let cut = works_settled(&mut host, before, before, &ask, vec![&mut work])
            .map_err(|outcome| self.recorded("board", outcome))?;
        if cut.contains(&true) {
            return Err(self.recorded("board", Outcome::Unread(Unread::Cut)));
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
        let _call = in_call("board.closed_work");
        checked_on(self, "board", closed_list_carried(&ask))?;
        let closers = self.closers_asked(&ask)?;
        let mut host = IssueAsk {
            port: "board",
            caller: self.caller.clone(),
        };
        let mut host = change_links::Counting::of(&mut host);
        let items =
            crate::reads_board_lists::closed_work(&mut host, since, closers.is_some(), bound)
                .map_err(|outcome| self.recorded("board", outcome))?;
        let mut items = held_to_window(items, closers);
        let before = host.asked;
        list_works_settled(&mut host, before, &ask, &mut items)
            .map_err(|outcome| self.recorded("board", outcome))?;
        Ok(list_items(items))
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
        let _call = in_call("board.target_work");
        checked_on(self, "board", target_list_carried(&ask))?;
        let closers = self.closers_asked(&ask)?;
        let mut host = IssueAsk {
            port: "board",
            caller: self.caller.clone(),
        };
        let mut host = change_links::Counting::of(&mut host);
        let items = crate::reads_board_lists::target_work(&mut host, closers.is_some(), bound)
            .map_err(|outcome| self.recorded("board", outcome))?;
        let mut items = held_to_window(items, closers);
        let before = host.asked;
        list_works_settled(&mut host, before, &ask, &mut items)
            .map_err(|outcome| self.recorded("board", outcome))?;
        Ok(list_items(items))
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
    /// refusal in the middle. Last of all a change of more links than its
    /// page gave is asked for the rest ([`list_settled`]), and the siblings
    /// are read; one that is not whole then is left out of the list, or
    /// cuts the read where its branch is in the repository, where it is named
    /// by its number, and where siblings are asked. What the ask holds that
    /// no leg answers is refused before any request ([`changes_carried`]).
    fn open_changes(
        &self,
        ask: wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeItem> {
        let _call = in_call("board.open_changes");
        checked_on(self, "board", changes_carried(&ask))?;
        let failed = |outcome| self.recorded("board", outcome);
        let mut spent = 0usize;
        let mut host = ChangesHost {
            board: self,
            spent: &mut spent,
            seen: None,
        };
        let named = !ask.filter.numbers.is_empty();
        let (mut items, mut all) = if named {
            let items = self.changes_numbered(&mut host, &ask, bound);
            items.map(|items| (items, Vec::new()))
        } else {
            self.changes_walked(&mut host, &ask, bound)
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
        let digests: Vec<_> = items.iter().map(|item| item.change.clone()).collect();
        let read = change_links::Read {
            named,
            each_asked: ask.closing,
            copies: ask.siblings.map_or(1, |_| items.len()),
            ..of_list(*host.spent, room_beside(&digests))
        };
        let changes = items.iter_mut().map(|item| &mut item.change).collect();
        list_settled(&mut host, changes, read).map_err(failed)?;
        items.retain(|item| !change_links::marked(&item.change));
        if let Some(each) = ask.siblings {
            for change in &mut all {
                let whole = items.iter().find(|item| item.change.no == change.no);
                if let Some(item) = whole {
                    change.closes.clone_from(&item.change.closes);
                }
            }
            let changes: Vec<_> = items.iter().map(|item| &item.change).collect();
            let siblings = siblings_of(&changes, &all, each, closes_here)
                .map_err(|word| failed(Outcome::Unread(word)))?;
            for (item, siblings) in items.iter_mut().zip(siblings) {
                item.siblings = siblings;
            }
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
        let _call = in_call("board.as_blockers");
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
    /// change's first page ([`Board::files_of`]). Beside the changes kept
    /// stands the whole list, which the siblings are read from.
    fn changes_walked(
        &self,
        host: &mut ChangesHost,
        ask: &wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Result<(Vec<wit_site::ChangeItem>, Vec<wit_site::ChangeDigest>), Outcome> {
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
                .filter(|(change, _)| {
                    change_taken(&ask.filter, None, change) && !change_links::left_out(change)
                })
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
            items.push(wit_site::ChangeItem {
                change,
                files,
                closing: Vec::new(),
                siblings: Vec::new(),
                activity: None,
            });
        }
        Ok((items, all))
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
            // Of more links than its page gave: it is not handed on
            // ([`change_links::Read::each_asked`]).
            if change_links::marked(&item.change) {
                continue;
            }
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
    /// walks the last document back from the newest
    /// ([`pull_events_back`](crate::reads_windows::pull_events_back)), a
    /// whole window reads the forward document to its end
    /// ([`pull_events_whole`](crate::reads_windows::pull_events_whole)),
    /// more events than the window being `Unread(Cut)`. The pages past
    /// the first of a whole window have the limits of the queue's apart
    /// reads, for one change and for all of them together, so that no
    /// long change spends the call. Both documents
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
        let mut further = APART_PAGES_MAX;
        for item in items.iter_mut() {
            let number = asked_no(&item.change.no)?;
            let before = *host.spent;
            let walked = match window {
                wit_site::Window::Last(wanted) => crate::reads_windows::pull_events_back(
                    host,
                    crate::reads_windows::PULL_EVENTS_LAST,
                    number,
                    *wanted as usize,
                    ASKED_PULL,
                ),
                wit_site::Window::Whole(bound) => crate::reads_windows::pull_events_whole(
                    host,
                    crate::reads_windows::PULL_EVENTS,
                    number,
                    *bound as usize,
                    ISSUE_PAGES_MAX.min(further + 1),
                    ASKED_PULL,
                )
                .map(|items| (items, false)),
            };
            let (items, more) = match walked {
                Ok(walked) => walked,
                // Gone between the list and this read: left out while
                // the project stands, the read failed when the project
                // is gone too.
                Err(Outcome::NotFound) => {
                    if host.project_seen()? {
                        continue;
                    }
                    return Err(Outcome::Forbidden);
                }
                Err(outcome) => return Err(outcome),
            };
            further = further.saturating_sub((*host.spent - before).saturating_sub(1));
            item.activity = Some(wit_site::TookChangeEvent { items, more });
        }
        Ok(())
    }
}
