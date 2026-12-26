//! Several tickets in one question (`WorkItemsCounted`), and as many questions as
//! the keys of the call need: each ticket whole from its question's answer,
//! and what one needs beyond it, an older page of its history or of its
//! notes, from its own documents, as the work item read asks them. The
//! tickets of a question too large for one answer are asked one by one.

use std::collections::VecDeque;

use super::*;
use crate::reads_work_items::{Asked as ItemsAsked, Item, PLACES, TICKETS};

/// The answer of one ticket.
type Told = Result<wit_site::WorkItem, Outcome>;

/// The words a question takes beside its tickets, by name.
type Words = Vec<(&'static str, String)>;

/// The words of every question of the call, from the ask: the lists it
/// takes of each ticket, and how many of the newest notes, one where it
/// takes none, for the document names a number either way.
fn question_of(ask: &wit_site::BoardAsk) -> (ItemsAsked<'static>, Words) {
    let changes = ask
        .changes
        .as_ref()
        .map(|(states, _)| matches!(states, world::ChangeStates::All));
    let page = crate::reads_open_work::NOTES_PAGE;
    let notes = match notes_of(ask) {
        NotesAsk::None => None,
        NotesAsk::Window { keep, .. } => Some(page.min(keep as usize)),
        NotesAsk::All => Some(page),
    };
    let asked = ItemsAsked {
        events: events_of(ask),
        changes,
        notes: notes.is_some(),
        not_read: &[],
    };
    let words = vec![
        ("events", history_asked(ask).to_string()),
        ("changes", changes.is_some().to_string()),
        ("every", (changes == Some(true)).to_string()),
        ("noted", notes.is_some().to_string()),
        ("notes", notes.unwrap_or(1).to_string()),
    ];
    (asked, words)
}

/// The question of `numbers`, [`TICKETS`] at most: a place with no ticket
/// is left out by its `use` word, and names none.
fn asked_of(numbers: &[u64], words: &Words) -> Call {
    let mut call = changes_call(&[]);
    for (at, (number, used)) in PLACES.into_iter().enumerate() {
        let asked = numbers.get(at);
        let words = [
            (number, asked.unwrap_or(&0).to_string()),
            (used, asked.is_some().to_string()),
        ];
        call.variables
            .extend(words.map(|(name, word)| (name.to_string(), word)));
    }
    let words = words.iter();
    call.variables
        .extend(words.map(|(name, word)| (name.to_string(), word.clone())));
    call
}

/// Whether the failure of a ticket's own read is the site's or the
/// account's: the next ticket's would meet it too.
fn gives_out(outcome: &Outcome) -> bool {
    matches!(
        outcome,
        Outcome::Unavailable { .. } | Outcome::Spent { .. } | Outcome::SignedOut
    )
}

/// What one ticket still needs of its own documents.
struct Left {
    /// The labels its events must vouch for, where the answer does not
    /// hold its history whole.
    history: Option<Vec<String>>,
    /// Whether the ask takes older notes than the answer holds.
    notes: bool,
    /// The requests both take at least.
    pages: usize,
}

/// What the call holds for one of its keys.
enum Place {
    /// Nothing yet.
    Open,
    /// Its ticket, and what it still needs of its own documents.
    Waiting(wit_site::WorkItem, Left),
    /// Its answer.
    Told(Told),
}

impl Place {
    /// Its answer, where it has one.
    fn read(&mut self) -> Option<&mut Told> {
        match self {
            Place::Told(answer) => Some(answer),
            Place::Open | Place::Waiting(..) => None,
        }
    }
}

/// The tickets held to the room of one answer ([`LIST_ROOM`]), the greatest
/// cut first, each `Unread(Cut)` for its own key ([`outgrown`]).
fn fit(places: &mut [Place]) {
    let rooms: Vec<_> = places
        .iter()
        .map(|place| {
            let room = match place {
                Place::Waiting(work, _) | Place::Told(Ok(work)) => held(work),
                Place::Open | Place::Told(Err(_)) => 0,
            };
            (false, CUT_ROOM + room)
        })
        .collect();
    for at in outgrown(&rooms, LIST_ROOM) {
        places[at] = Place::Told(Err(Outcome::Unread(Unread::Cut)));
    }
}

/// What `item` still needs for `ask`.
fn left_of(item: &mut Item, ask: &wit_site::BoardAsk) -> Left {
    let held = ticket_comments(&mut item.work);
    let older = held.more
        && match notes_of(ask) {
            NotesAsk::All => true,
            NotesAsk::Window { keep, .. } => held.items.len() < keep as usize,
            NotesAsk::None => false,
        };
    let mut pages = usize::from(older);
    let history = item.history.take().map(|(turns, carried)| {
        pages += if whole_asked(ask) { turns } else { 1 };
        carried
    });
    Left {
        history,
        notes: older,
        pages,
    }
}

/// The ticket kept to the windows of the ask, as the work item read keeps
/// them: a list past its window is `Unread(Cut)`.
fn kept(mut work: wit_site::WorkItem, ask: &wit_site::BoardAsk, walked: bool) -> Told {
    if let NotesAsk::Window { keep, cut } = notes_of(ask) {
        let notes = ticket_comments(&mut work);
        *notes = hold_notes(notes, keep, cut);
    }
    // A history walked apart is kept to the ask by its walk.
    if history_asked(ask) && !walked {
        work.ticket.history = take_history(&work.ticket.history, ask).map_err(Outcome::Unread)?;
    }
    if let Some((_, window)) = &ask.changes {
        work.changes = take_closers(&work.changes, window).map_err(Outcome::Unread)?;
    }
    Ok(work)
}

/// The ticket with what the one answer left out, read from its own
/// documents under the count the whole call shares.
fn finished(
    host: &mut WorkHost,
    ask: &wit_site::BoardAsk,
    number: &str,
    mut work: wit_site::WorkItem,
    left: Left,
) -> Told {
    if left.pages > host.calls_left() {
        return Err(Outcome::Unread(Unread::Cut));
    }
    let walked = left.history.is_some();
    if let Some(carried) = left.history {
        let most = host.calls_left();
        work.ticket.history = apart_walk(host, ask, number, &carried, most)?;
    }
    if left.notes {
        let link = work.ticket.digest.link.clone();
        *ticket_comments(&mut work) = match notes_of(ask) {
            NotesAsk::Window { keep, .. } => twin_window(host, number, &link, keep)?,
            _ => {
                let most = host.calls_left();
                notes_walk(host, number, &link, most)?
            }
        };
    }
    kept(work, ask, walked)
}

/// The changes of every ticket read, settled together ([`works_settled`])
/// after the last other request: a ticket of more changes than the answer
/// gave gets the rest, and a change of more links is asked for those. A
/// ticket whose changes are not all known then, or that has one that is not
/// whole and must not be left out, is `Unread(Cut)`, that ticket alone.
/// `pages` is how many questions of several tickets the call asked. Where
/// nothing further is asked, `stopped` stands for the answer of every
/// question; what fails the settling is the word of each ticket that it was
/// for, and is given back.
fn settled(
    host: &mut WorkHost,
    pages: usize,
    places: &mut [Place],
    ask: &wit_site::BoardAsk,
    stopped: Option<&Outcome>,
) -> Option<Outcome> {
    let before = host.spent;
    let mut asker = |operation: &str, call: Call| match stopped {
        Some(outcome) => Err(outcome.clone()),
        None => host.ask(operation, call),
    };
    let works = places.iter_mut().filter_map(Place::read);
    let works: Vec<_> = works.filter_map(|answer| answer.as_mut().ok()).collect();
    let open = |change: &_| ticket_closers::is_note(change) || change_links::marked(change);
    let short: Vec<bool> = works
        .iter()
        .map(|work| work.changes.items.iter().any(open))
        .collect();
    let done = works_settled(&mut asker, pages, before, ask, works);
    let read = places.iter_mut().filter_map(Place::read);
    let read = read.filter(|answer| answer.is_ok());
    match done {
        Ok(cut) => {
            for (answer, _) in read.zip(cut).filter(|(_, cut)| *cut) {
                *answer = Err(Outcome::Unread(Unread::Cut));
            }
            None
        }
        Err(outcome) => {
            for (answer, _) in read.zip(short).filter(|(_, short)| *short) {
                *answer = Err(outcome.clone());
            }
            Some(outcome)
        }
    }
}

impl Board {
    /// The answer of one question, each of its tickets its own, or the
    /// failure of the question.
    fn question(
        &self,
        host: &mut WorkHost,
        numbers: &[u64],
        words: &Words,
        asked: ItemsAsked<'_>,
    ) -> Result<Vec<Result<Item, Outcome>>, Outcome> {
        let answer = host.ask("WorkItemsCounted", asked_of(numbers, words))?;
        if crate::reads_graphql::holds_none(&answer.body, NO_PROJECT) {
            return Err(Outcome::NotFound);
        }
        crate::reads_work_items::work_items(&answer.body, asked)
            .and_then(|items| crate::reads_aliases::held(items, numbers))
            .map_err(Outcome::Unread)
    }

    /// Each ticket's answer in the order asked, a key given twice twice, or
    /// for every key the refusal of an ask that cannot be asked. The ask's
    /// filter and its control are not applied.
    ///
    /// The keys go [`TICKETS`] to a question. Where the answer is too large
    /// for several, each of them is asked alone, once every question of
    /// several is asked: ten keys take no more than thirteen questions, and
    /// a ticket too large alone is `Unread(TooLarge)` for its own key. What
    /// else fails a question is the outcome of each of its tickets. An answer
    /// that does not read is that question's alone. Every other failure is
    /// one the next question would meet too: nothing further is asked, and
    /// each ticket not asked, or not read whole yet, has that outcome.
    ///
    /// A ticket its answer does not hold whole is read on from its own
    /// documents once every question is answered, the shortest first, so a
    /// long one takes no request a short one needed. One that fails there
    /// fails alone, but where the site gives out nothing further is sent and
    /// each ticket not read whole yet has that outcome too. One the call has
    /// no request left for is `Unread(Cut)`. After each read the tickets are
    /// held to the room of one answer ([`fit`]).
    ///
    /// Last of all come the changes that the answers did not give, and those
    /// they gave not whole are asked for the rest of their links
    /// ([`settled`]), where the questions, those of one ticket among them, and
    /// the tickets' own documents left the call that. A ticket that is no longer of this project has no work here, and
    /// so no change to ask for.
    pub(super) fn items_together(
        &self,
        keys: &[wit_site::TicketKey],
        ask: &wit_site::BoardAsk,
    ) -> Answer<Vec<(wit_site::TicketKey, Answer<wit_site::WorkItem>)>> {
        let mut ask = ask.clone();
        ask.control = None;
        checked_on(self, "board", board_arms(&ask, true))?;
        let numbers = self.asked_numbers("board", keys)?;
        let (mut asked, words) = question_of(&ask);
        let not_read: Vec<String> = ask
            .marks_not_read
            .iter()
            .map(crate::table::mark_name)
            .collect();
        asked.not_read = &not_read;
        let mut host = work_host(self);
        let mut places: Vec<Place> = numbers.iter().map(|_| Place::Open).collect();
        // What the tickets with no answer are told where nothing further is
        // asked.
        let mut stopped: Option<Outcome> = None;
        let mut questions: VecDeque<_> = (0..numbers.len())
            .step_by(TICKETS)
            .map(|at| at..numbers.len().min(at + TICKETS))
            .collect();
        while let Some(part) = questions.pop_front() {
            let items = match self.question(&mut host, &numbers[part.clone()], &words, asked) {
                Ok(items) => items,
                Err(Outcome::Unread(Unread::TooLarge)) if part.len() > 1 => {
                    questions.extend(part.map(|at| at..at + 1));
                    continue;
                }
                Err(outcome) => {
                    self.recorded("board", outcome.clone());
                    if !matches!(outcome, Outcome::Unread(_)) {
                        stopped = Some(outcome);
                        break;
                    }
                    part.clone().map(|_| Err(outcome.clone())).collect()
                }
            };
            for (at, item) in part.zip(items) {
                places[at] = match item {
                    Err(outcome) => Place::Told(Err(outcome)),
                    Ok(mut item) => {
                        let left = left_of(&mut item, &ask);
                        if left.pages == 0 {
                            Place::Told(kept(item.work, &ask, false))
                        } else {
                            Place::Waiting(item.work, left)
                        }
                    }
                };
            }
            fit(&mut places);
        }
        let pages = host.spent;
        let mut order: Vec<(usize, usize)> = places
            .iter()
            .enumerate()
            .filter_map(|(at, place)| match place {
                Place::Waiting(_, left) => Some((left.pages, at)),
                _ => None,
            })
            .collect();
        order.sort_unstable();
        for (_, at) in order {
            if stopped.is_some() {
                break;
            }
            let (work, left) = match std::mem::replace(&mut places[at], Place::Open) {
                Place::Waiting(work, left) => (work, left),
                // Cut for the room of the answer while another was read.
                other => {
                    places[at] = other;
                    continue;
                }
            };
            let number = numbers[at].to_string();
            let answer = finished(&mut host, &ask, &number, work, left);
            if let Err(outcome) = &answer {
                if !matches!(outcome, Outcome::Unread(_)) {
                    self.recorded("board", outcome.clone());
                }
                if gives_out(outcome) {
                    stopped = Some(outcome.clone());
                }
            }
            places[at] = Place::Told(answer);
            fit(&mut places);
        }
        let failed = settled(&mut host, pages, &mut places, &ask, stopped.as_ref());
        if let (Some(outcome), None) = (failed, &stopped) {
            self.recorded("board", outcome);
        }
        let rest = stopped.unwrap_or(Outcome::Unread(Unread::Cut));
        Ok(keys
            .iter()
            .cloned()
            .zip(places)
            .map(|(key, place)| {
                let answer = match place {
                    Place::Told(answer) => answer,
                    Place::Open | Place::Waiting(..) => Err(rest.clone()),
                };
                (key, answer.map_err(crate::bindings::outcome_to_world))
            })
            .collect())
    }
}
