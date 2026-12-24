//! Several tickets in one question (`WorkItems`), and as many questions as
//! the keys of the call need: each ticket whole from its question's answer,
//! and what one needs beyond it, an older page of its history or of its
//! notes, from its own documents, as the work item read asks them.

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
        let answer = host.ask("WorkItems", asked_of(numbers, words))?;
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
    /// The keys go [`TICKETS`] to a question. What fails a question is the
    /// outcome of each of its tickets. An answer that is too large or does
    /// not read is that question's alone. Every other failure is one the next
    /// question would meet too: nothing further is asked, and each ticket
    /// not asked, or not read whole yet, has that outcome.
    ///
    /// A ticket its answer does not hold whole is read on from its own
    /// documents once every question is answered, the shortest first, so a
    /// long one takes no request a short one needed. One that fails there
    /// fails alone, but where the site gives out nothing further is sent and
    /// each ticket not read whole yet has that outcome too. One the call has
    /// no request left for is `Unread(Cut)`.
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
        let mut told: BTreeMap<usize, Told> = BTreeMap::new();
        let mut waiting: Vec<(usize, wit_site::WorkItem, Left)> = Vec::new();
        // What the tickets with no answer are told where nothing further is
        // asked.
        let mut stopped: Option<Outcome> = None;
        for (turn, part) in numbers.chunks(TICKETS).enumerate() {
            let places = turn * TICKETS..;
            let items = match self.question(&mut host, part, &words, asked) {
                Ok(items) => items,
                Err(outcome) => {
                    self.recorded("board", outcome.clone());
                    if !matches!(outcome, Outcome::Unread(_)) {
                        stopped = Some(outcome);
                        break;
                    }
                    part.iter().map(|_| Err(outcome.clone())).collect()
                }
            };
            for (at, item) in places.zip(items) {
                match item {
                    Err(outcome) => {
                        told.insert(at, Err(outcome));
                    }
                    Ok(mut item) => {
                        let left = left_of(&mut item, &ask);
                        if left.pages == 0 {
                            told.insert(at, kept(item.work, &ask, false));
                        } else {
                            waiting.push((at, item.work, left));
                        }
                    }
                }
            }
        }
        waiting.sort_by_key(|(_, _, left)| left.pages);
        for (at, work, left) in waiting {
            if stopped.is_some() {
                break;
            }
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
            told.insert(at, answer);
        }
        let rest = stopped.unwrap_or(Outcome::Unread(Unread::Cut));
        Ok(keys
            .iter()
            .cloned()
            .enumerate()
            .map(|(at, key)| {
                let answer = told.remove(&at).unwrap_or_else(|| Err(rest.clone()));
                (key, answer.map_err(crate::bindings::outcome_to_world))
            })
            .collect())
    }
}
