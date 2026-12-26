//! The three deltas: the cursor, the place it names, and the reads that
//! move it (tickets, blueprints, changes). The reference is the industry
//! port's `ports/deltas.rs`, ported as it stands with the three holds
//! tehas-factory#5006 asks for, each kept where its rule stands:
//!
//! - The comments list names a comment's item by its issue link and
//!   carries no pull request link, so a comment is matched to its item by
//!   the number that issue link names, held to the items this pass read:
//!   a comment of a change the changes read saw is that change's
//!   comment, a comment of another project is passed over, and a comment
//!   of an item the read has not reached stands (the read stops there
//!   and the next pass reads the list again; only items already taken in
//!   it are skipped).
//!   The number is the issue link's alone. The comment's page link says
//!   only whether it is of an issue or of a change, so that the blueprints
//!   do not ask about each change that has a comment, nor the changes
//!   about each issue.
//! - The two reads of the changes delta cannot let a change made between
//!   them, with a newer comment behind it, move the cursor past it: the
//!   standing comment above is what holds the cursor back, and the page
//!   it resumes at is set back to the one this pass began at, so the next
//!   pass reads those pages again and finds the change with its comment;
//!   where it does not, the pass after it reads the list from its start.
//! - A read with no cursor, or far behind, applies the page cap before
//!   it reads every page: past [`PAGES_MAX`] pages of a list it answers
//!   what it has, with more. The delta never answers the cut outcome.
//!
//! A page of the changes or of the issues that the site gives no answer
//! to for its size is asked again from the same cursor on the list's twin,
//! which takes the size ([`Walk`]); a page of the comments is asked
//! smaller on its own route. What a pass had read when a page failed is
//! given with more, and the next pass, which starts at that page, answers
//! the failure. Where it had nothing to give but its place had moved, it
//! gives the place, and says that more waits. An empty answer whose place has not
//! moved is given only where the lists were read to their end or stand at
//! a comment, or where an item waits for a later read, and anywhere else the
//! failure is the answer: nothing is passed over in silence, and one item the
//! site never gives holds the list there.
//!
//! The cursor text is this module's own `v1` text: the version, which
//! list, the second each of the two lists got to with the items already
//! taken in it, and for changes the page it resumes at. A cursor text
//! this module did not write is `Refused(Invalid)`; no older text reaches
//! it. A cursor marks the second a list got to and the items already
//! taken in that second: the second a list got to is read again whole
//! next pass, and only items already taken in it are skipped. Among them
//! stand the changes from forks that the list went on past and that are
//! still to be asked for ([`Later`]), each as a number no change has.
//!
//! Pure apart from the [`Ask`] seam: no request is built here beyond the
//! calls handed to the seam, and no effect of the host is touched (R13).
//! The values are the world's own records (`TicketDelta` and its kin),
//! as the plugin's other readers answer; the ports' shared delta types
//! join with the caller work (tehas-factory#3325).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::answer_size::{held, Room, LIST_ROOM};
use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::change_links::{left_out, marked, Fate, InOrder, Why, ASKS_MAX};
use crate::reads_graphql::{self, DeltaIssue, Slot};
use crate::reads_rest::{
    epoch,
    issue::{Answered, Ask, ISSUES_GET, PULLS_GET},
    read_markers_of, rest_account, segment, text_sum, web_link,
};
use crate::routes::Call;
use crate::status::sent_at;
use crate::web_words::Instance;

/// The one cursor text this module writes and reads. Other texts are
/// refused: no older text reaches this module.
const VERSION: &str = "v1";

/// The pages of one list one pass reads at most. Past them the pass
/// answers what it has, with more: a read with no cursor, or far behind,
/// never reads every page before it answers (tehas-factory#5006).
const PAGES_MAX: usize = 12;

/// The `per_page` of the comments list, in the order asked: the site's own
/// page size, and past a page it gives no answer to a smaller one. The
/// list is read on from the second its last comment stood at, so a page of
/// one would give the same comment for ever.
const REST_PAGES: [usize; 3] = [100, 25, 5];

/// The page sizes the twin of an items list is asked at, in order, once a
/// page of a hundred got no answer. A longest text is 262,144 bytes, and
/// three times that where every sign of it is an escape. Twenty five
/// changes of the first, with all their labels and links, are under what
/// one answer may take, and five changes or issues of the second, with
/// all their labels, links and parts. One is what GitHub finishes where
/// it finishes no other.
const SMALLER: [usize; 3] = [25, 5, 1];

/// The questions of an items list after which a pass that read smaller
/// pages ends, where it has something to give. The links of the changes and
/// the comments follow.
const SMALLER_ASKS: usize = 7;

/// As [`SMALLER_ASKS`] where the pages are of one item: the comments beside
/// them may meet a page of their own that is not finished.
const ALONE_ASKS: usize = 5;

/// What a page the site did not finish costs a call beside an answered
/// question, which costs one: GitHub ends such a page after ten seconds.
const UNFINISHED: usize = 10;

/// The cost at which a call asks nothing more once it has something to
/// give, where a list of its connection met a page that got no answer for
/// its size: there a question may cost ten seconds. The host's reader of
/// the three deltas ends after sixty seconds and keeps no place before all
/// three are read, so each may take a third of that with room left, at a
/// second for an answered question. The changes list ends there with
/// nothing to give too: its cursor holds the page it got to, so the next
/// call goes on.
const ENOUGH: usize = 14;

/// As [`ENOUGH`] while every page of the connection is answered: two such
/// calls and the few pages of the tickets are fifty seconds of the sixty.
const ORDINARY: usize = 23;

/// What the three deltas of an ordinary poll cost together at most.
const ORDINARY_POLL: usize = 2 * ORDINARY + 3;

/// The cost at which the issues list ends that gave only issues already
/// taken. Its cursor holds no page, so such a read is a failure, and it
/// looks for a new issue as long as the host may let it.
const LONGEST: usize = 40;

/// The most seconds one call of a delta lasts: the host's bound of a served
/// call (`SERVED_CALL_CAP` of its adapter host, which `tools/host_check.py`
/// holds this to).
const CALL_LASTS: i64 = 29;

/// The most seconds between the read of a list and the `date` of its answer:
/// GitHub ends a request that takes longer.
const ANSWER_TAKES: i64 = 10;

/// The seconds the clocks of a site differ by.
const CLOCKS_DIFFER: i64 = 1;

/// The seconds after its last touch, by the site's clock, in which an item may
/// be held back: less than a minute, which the callers of the deltas count
/// on.
pub(crate) const HELD_UNDER: i64 = 60;

/// The holds stay under it: the one by a `date` with its call, and the doubt
/// of the pages without one.
const _: () = assert!(ANSWER_TAKES + CLOCKS_DIFFER + CALL_LASTS < HELD_UNDER);
const _: () = assert!(CALL_LASTS + 2 * CLOCKS_DIFFER < HELD_UNDER);

/// How far a time of a list may be ahead of the `date` of its answer. The
/// clocks of one site differ by a second or so; past this the `date` is no
/// word on when the list was read.
const AHEAD: i64 = 60;

/// The changes from forks a place holds at most that wait for their links.
/// Where there are more, the ones that need the most questions are left out,
/// and among equals the last to come.
const LATER_MAX: usize = 20;

/// The calls after which a change is left out that none of them had a question
/// for. The changes of the repository are asked for first, and the first read
/// of a long project may take many calls in which they need every question:
/// three calls, as for one without an answer ([`TRIES`]), would lose there
/// what only has to wait.
const PASSED_MAX: u64 = 100;

/// Of so many places of a full answer one is kept for a change that waited, up
/// to the ones a call can ask for ([`ASKS_MAX`]). In the read of a long history
/// every answer but the last is full, and the ones that wait would run out of
/// places before it.
const SHARE: usize = 20;

/// Of so many calls that ask for such changes, one begins with the change that
/// waits the longest, whatever it needs. The others begin with the one that
/// needs the fewest questions.
const TURN: u64 = 4;

/// How often the links of a change from a fork are asked for before it is
/// left out, the first time in its place in the list among them.
const TRIES: u64 = 3;

/// The bytes a cursor stays under where it keeps such changes: past it they
/// are left out, and never a taken item or the page.
const CURSOR_MAX: usize = 1024;

/// What the numbers of the changes are below. A [`Later`] is written in a
/// cursor as its tries times this and its number, so it is no number of a
/// change, and a number of a change is no such word. A plugin that knows only
/// numbers reads it as an item it never meets.
const NUMBERS: u64 = 1_000_000_000_000;

/// One change by its number (`PullByNumber`).
const DELTA_CHANGE: &str = "PullByNumber";

/// The issues connection of the deltas: `since` the item mark, read on
/// by its cursor.
pub const DELTA_ISSUES: &str = "deltas.issues";

/// [`DELTA_ISSUES`] with the page size a word of the walk.
pub const DELTA_ISSUES_PAGE: &str = "deltas.issues-page";

/// The repository's issue comments list: `sort`ed by update, ascending,
/// `since` the comment mark, read on by time and by the header's page.
pub const DELTA_COMMENTS: &str = "deltas.comments";

/// The pull requests connection of the changes delta: read on by its
/// `after`, the page the cursor resumes at.
pub const DELTA_CHANGES: &str = "deltas.changes";

/// [`DELTA_CHANGES`] with the page size a word of the walk.
pub const DELTA_CHANGES_PAGE: &str = "deltas.changes-page";

/// Which list a place is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// The tickets.
    Tickets,
    /// The blueprints.
    Blueprints,
    /// The changes.
    Changes,
}

impl Of {
    /// The word the cursor text names the list by.
    pub fn word(self) -> &'static str {
        match self {
            Of::Tickets => "tickets",
            Of::Blueprints => "blueprints",
            Of::Changes => "changes",
        }
    }
}

/// How far one list of a place got: the second it reached and the items
/// already taken in it. The second is read again whole next pass, and
/// only the items named here are skipped in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The second the list got to.
    pub at: i64,
    /// The items already taken at that second.
    pub seen: Vec<u64>,
}

/// A change from a fork that the list went on past while its links are still to
/// be read: its number, and what is counted of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Later {
    /// The number of the change.
    pub number: u64,
    /// How often its links were asked for, in the last digit. The digit before
    /// it is the count of the questions it needs, zero where that is not
    /// known. The next one counts the calls towards a [`TURN`], for all the
    /// changes of a place, and stands at the first of them. Before those stand
    /// the calls that had no question for it. A plugin that knows the tries
    /// alone reads a number past its last try, and asks once more.
    pub tries: u64,
}

impl Later {
    /// One that no call has asked for yet, of so many questions.
    fn new(number: u64, needs: usize) -> Self {
        Later { number, tries: 0 }.needing(needs)
    }

    /// How often it was asked for.
    pub fn tried(self) -> u64 {
        self.tries % 10
    }

    /// The questions its links need, None where that is not known.
    fn needs(self) -> Option<usize> {
        usize::try_from(self.digit(10)).ok().filter(|n| *n > 0)
    }

    /// The questions it is taken to need: all of a call where it is not known.
    fn weight(self) -> usize {
        self.needs().unwrap_or(ASKS_MAX)
    }

    fn turn(self) -> u64 {
        self.digit(100)
    }

    /// The calls that had no question for it.
    fn passed(self) -> u64 {
        self.tries / 1000
    }

    /// The digit of the counts that stands for `of`.
    fn digit(self, of: u64) -> u64 {
        self.tries / of % 10
    }

    /// The same with that digit another one.
    fn with(self, of: u64, digit: u64) -> Self {
        let tries = self.tries - of * self.digit(of) + of * digit.min(9);
        Later { tries, ..self }
    }

    fn needing(self, needs: usize) -> Self {
        self.with(10, u64::try_from(needs).unwrap_or(9))
    }

    fn at_turn(self, turn: u64) -> Self {
        self.with(100, turn)
    }

    fn tried_again(self) -> Self {
        self.with(1, self.tried() + 1)
    }

    fn passed_again(self) -> Self {
        let tries = self.tries + 1000;
        Later { tries, ..self }
    }

    /// The word of a cursor for it, None where the number or the tries are
    /// none that can be written.
    pub fn packed(self) -> Option<u64> {
        let fits = (1..NUMBERS).contains(&self.number) && self.tries > 0;
        let high = self.tries.checked_mul(NUMBERS).filter(|_| fits)?;
        high.checked_add(self.number)
    }

    /// What a word of a cursor names, None where it is the number of an item.
    pub fn unpacked(word: u64) -> Option<Later> {
        let (tries, number) = (word / NUMBERS, word % NUMBERS);
        (tries > 0 && number > 0).then_some(Later { number, tries })
    }
}

/// Where the lists of one delta stand: the second each got to with its
/// taken items, and for the changes the page it resumes at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Which list.
    pub of: Of,
    /// How far the items list got.
    pub items: Option<Mark>,
    /// How far the comments list got.
    pub comments: Option<Mark>,
    /// The page the changes list resumes at, of the changes place only.
    pub page: Option<String>,
    /// The changes still to be asked for, of the changes place only.
    pub later: Vec<Later>,
}

impl Place {
    /// The place a cursor names, refusing any text this module did not
    /// write: no ask has happened yet when this is called, so a cursor
    /// that is none sends nothing.
    pub fn parse(of: Of, from: Option<&str>) -> Result<Self, Outcome> {
        let refused = || Outcome::Refused(Refusal::Invalid);
        let Some(text) = from else {
            return Ok(Self {
                of,
                items: None,
                comments: None,
                page: None,
                later: Vec::new(),
            });
        };
        let parts: Vec<&str> = text.split(' ').collect();
        if parts.len() != 5 || parts[0] != VERSION || parts[1] != of.word() {
            return Err(refused());
        }
        let (items, comments, page) = match (
            parts[2].strip_prefix("i="),
            parts[3].strip_prefix("c="),
            parts[4].strip_prefix("p="),
        ) {
            (Some(i), Some(c), Some(p)) => (i, c, p),
            _ => return Err(refused()),
        };
        let mut items = mark_of(items).ok_or_else(refused)?;
        let mut later = Vec::new();
        if let Some(mark) = items.as_mut().filter(|_| of == Of::Changes) {
            later.extend(mark.seen.iter().copied().filter_map(Later::unpacked));
            mark.seen.retain(|word| Later::unpacked(*word).is_none());
        }
        let comments = mark_of(comments).ok_or_else(refused)?;
        let page = if page == "-" {
            None
        } else {
            if of != Of::Changes || !page_ok(page) {
                return Err(refused());
            }
            Some(page.to_string())
        };
        Ok(Self {
            of,
            items,
            comments,
            page,
            later,
        })
    }

    /// The cursor text of this place.
    pub fn cursor(&self) -> String {
        let mut items = self.items.clone();
        if let Some(mark) = &mut items {
            mark.seen
                .extend(self.later.iter().filter_map(|one| one.packed()));
        }
        format!(
            "{VERSION} {} i={} c={} p={}",
            self.of.word(),
            mark_text(items.as_ref()),
            mark_text(self.comments.as_ref()),
            self.page.as_deref().unwrap_or("-"),
        )
    }
}

/// The cursor of a reader that starts at a second it has read up to:
/// each mark names the second with nothing taken in it, so the next pass
/// reads that second again and answers only what it has not taken.
pub fn resume_cursor(of: Of, items: Option<i64>, comments: Option<i64>) -> String {
    let place = Place {
        of,
        items: items.map(|at| Mark {
            at,
            seen: Vec::new(),
        }),
        comments: comments.map(|at| Mark {
            at,
            seen: Vec::new(),
        }),
        page: None,
        later: Vec::new(),
    };
    place.cursor()
}

/// The mark a cursor word names: `-` for none, else the second, a colon,
/// and the items taken in it, each a plain decimal and none of them
/// twice. The outer None is a word that names no mark.
fn mark_of(word: &str) -> Option<Option<Mark>> {
    if word == "-" {
        return Some(None);
    }
    let (at, seen) = word.split_once(':')?;
    let at: i64 = decimal(at)?.parse().ok()?;
    let mut taken = Vec::new();
    if !seen.is_empty() {
        for part in seen.split(',') {
            let id: u64 = decimal(part)?.parse().ok()?;
            if taken.contains(&id) {
                return None;
            }
            taken.push(id);
        }
    }
    Some(Some(Mark { at, seen: taken }))
}

/// The cursor word of a mark: none is `-`, a mark its second, a colon,
/// and its taken items joined by commas.
fn mark_text(mark: Option<&Mark>) -> String {
    match mark {
        None => "-".to_string(),
        Some(mark) => format!(
            "{}:{}",
            mark.at,
            mark.seen
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<String>>()
                .join(",")
        ),
    }
}

/// A plain decimal word: digits alone, no sign, no leading zero.
fn decimal(word: &str) -> Option<&str> {
    if word.is_empty()
        || !word.bytes().all(|b| b.is_ascii_digit())
        || (word.len() > 1 && word.starts_with('0'))
    {
        return None;
    }
    Some(word)
}

/// A page cursor the resume word may carry: the site's own run, kept
/// whole and short.
fn page_ok(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= 256
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'_' | b'-'))
}

/// Whether an item of a second is still to be taken: past the second the
/// list got to, or in it and not among the items already taken.
fn fresh(mark: Option<&Mark>, at: i64, id: u64) -> bool {
    match mark {
        None => true,
        Some(mark) => at > mark.at || (at == mark.at && !mark.seen.contains(&id)),
    }
}

/// The mark a list moves to when it takes an item: to its second with
/// only it taken, or into the second it stands at with it added.
fn advance(mark: &mut Option<Mark>, at: i64, id: u64) {
    match mark {
        Some(mark) if at > mark.at => {
            mark.at = at;
            mark.seen = vec![id];
        }
        Some(mark) if at == mark.at => {
            if !mark.seen.contains(&id) {
                mark.seen.push(id);
            }
        }
        Some(_) => {}
        None => *mark = Some(Mark { at, seen: vec![id] }),
    }
}

/// The `since` word of a mark: the second it stands at, as the site
/// writes it. The second is asked inclusive: the read re-reads it whole.
fn since(mark: Option<&Mark>) -> Option<String> {
    mark.map(|mark| stamp(mark.at))
}

/// The site's word of a second: UTC, the strict shape it reads back.
fn stamp(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        (rest / 60) % 60,
        rest % 60
    )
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

/// One entry of a list the read gave: the second it stands at, the item
/// it is, the value it gives (None for an item passed over, which moves
/// the mark and is told to no one), the page of the list it was read
/// from, which the changes cursor resumes at, the room its value takes
/// in the answer, and whether the pass ends before it.
struct Entry<T> {
    at: i64,
    id: u64,
    room: usize,
    value: Option<T>,
    page: Option<String>,
    waits: bool,
}

/// The entries of a read, oldest first: the site gives its lists so,
/// and the sort keeps it so whatever the answer says.
fn oldest_first<T>(mut entries: Vec<Entry<T>>) -> Vec<Entry<T>> {
    entries.sort_by(|a, b| a.at.cmp(&b.at).then(a.id.cmp(&b.id)));
    entries
}

/// The page of the list each of the entries was read from.
fn pages_of<T>(entries: &[Entry<T>]) -> Vec<Option<String>> {
    entries.iter().map(|entry| entry.page.clone()).collect()
}

/// What one pass takes: the items and comments it gives, whether the bound
/// left more of them, whether the pass ended before an entry that waits, and
/// the pages of the items it left.
struct Took<A, B> {
    items: Vec<(u64, A)>,
    comments: Vec<(u64, B)>,
    more: bool,
    waits: bool,
    left: Vec<Option<String>>,
}

/// The take of the two lists: oldest first, an item of a second before a
/// comment of the same one, the marks moved as each entry is taken or
/// passed over, and the bound held to the entries that give, as the room
/// of one answer is ([`LIST_ROOM`]), of which the first entry may take
/// more. An entry the bound or the room stops is not taken and its mark
/// does not move: the read comes back to it. So it is with an item that
/// waits, and with every entry behind it.
fn take<A: Clone, B: Clone>(
    place: &mut Place,
    items: Vec<Entry<A>>,
    comments: Vec<Entry<B>>,
    bound: usize,
) -> Took<A, B> {
    let items = oldest_first(items);
    let comments = oldest_first(comments);
    let mut took_items = Vec::new();
    let mut took_comments = Vec::new();
    let mut more = false;
    let mut waits = false;
    let mut room = 0usize;
    let mut i = 0usize;
    let mut j = 0usize;
    loop {
        let from_items = match (items.get(i), comments.get(j)) {
            (None, None) => break,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (Some(item), Some(comment)) => item.at <= comment.at,
        };
        let count = took_items.len() + took_comments.len();
        let full = |next: usize| count >= bound || (count > 0 && room + next > LIST_ROOM);
        if from_items {
            let entry = &items[i];
            if entry.waits {
                waits = true;
                break;
            }
            if entry.value.is_some() && full(entry.room) {
                more = true;
                break;
            }
            room += entry.room;
            advance(&mut place.items, entry.at, entry.id);
            if let Some(value) = entry.value.clone() {
                took_items.push((entry.id, value));
            }
            i += 1;
        } else {
            let entry = &comments[j];
            if entry.value.is_some() && full(entry.room) {
                more = true;
                break;
            }
            room += entry.room;
            advance(&mut place.comments, entry.at, entry.id);
            if let Some(value) = entry.value.clone() {
                took_comments.push((entry.id, value));
            }
            j += 1;
        }
    }
    Took {
        items: took_items,
        comments: took_comments,
        more,
        waits,
        left: pages_of(&items[i..]),
    }
}

/// What one read of an items list gave: its entries and every number
/// its pages carried (taken or not, which is what a comment is matched
/// to), and whether the list ended.
struct ItemsRead<T> {
    entries: Vec<Entry<T>>,
    seen: BTreeSet<u64>,
    ended: bool,
}

impl<T> ItemsRead<T> {
    /// The page a walk asked, or None where it failed and the pass has
    /// entries to give before it, or `moved` its place to it. The call then
    /// asks nothing more: the time of a second page that was not finished is
    /// the time of the deltas beside it.
    fn unless_broken<P>(
        &self,
        walk: &mut Walk,
        moved: bool,
        page: Result<P, Outcome>,
    ) -> Result<Option<P>, Outcome> {
        match page {
            Err(outcome)
                if (moved || !self.entries.is_empty())
                    && (walk.refused || of_the_page(&outcome)) =>
            {
                walk.enough = 0;
                Ok(None)
            }
            page => page.map(Some),
        }
    }

    /// Whether the entries are more than a take of `enough` gives: past it,
    /// or past the room of one answer.
    fn full(&self, enough: usize) -> bool {
        self.entries.len() > enough || self.room() > LIST_ROOM
    }

    /// Takes in an item a page carried. One touched again while its list was
    /// read stands on two pages, and its later state is the one to give.
    fn carried(&mut self, entry: Entry<T>) {
        if let Some(had) = self.entries.iter().position(|had| had.id == entry.id) {
            if self.entries[had].at >= entry.at {
                return;
            }
            self.entries.remove(had);
        }
        self.entries.push(entry);
    }

    fn room(&self) -> usize {
        self.entries.iter().map(|entry| entry.room).sum()
    }
}

/// The room of an issue in the answer: the ticket with its text and its
/// parts, or the blueprint, which is less.
fn issue_room(issue: &DeltaIssue) -> usize {
    let parts = issue.parts.as_ref().map_or(0, held);
    held(&issue.digest) + issue.body.room() + parts + BESIDE
}

/// The words around an item in the answer, with room to spare.
const BESIDE: usize = 256;

/// The page sizes the calls of one component learnt, each a place in its
/// sizes, zero the hundred: of the issues, which the tickets and the
/// blueprints both list, of the changes, and of the comments. The host
/// makes one component for each connection, so what is learnt here ends
/// with the connection and is in no cursor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Learnt {
    issues: usize,
    changes: usize,
    comments: usize,
    /// What the last two calls cost, the later one first.
    spent: [usize; 2],
}

impl Learnt {
    /// The questions of a call of a list whose size is at `items`. The three
    /// deltas follow one another and share their time, so what the two
    /// before it took beyond their part is taken from this one's. It still
    /// reads on until it has something to give.
    fn walk(&self, items: usize) -> Walk {
        let spent: usize = self.spent.iter().sum();
        let careful = (3 * ENOUGH).saturating_sub(spent).clamp(1, ENOUGH);
        let met = [self.issues, self.changes, self.comments] != [0; 3];
        Walk {
            items: Size::from(items),
            comments: Size::from(self.comments),
            enough: match met {
                true => careful,
                false => ORDINARY_POLL.saturating_sub(spent).clamp(1, ORDINARY),
            },
            careful,
            asked: 0,
            cost: 0,
            gives: false,
            waits: false,
            first: None,
            refused: false,
            links: InOrder::default(),
        }
    }

    /// Keeps what a call learnt of the comments' size, and its cost.
    fn keep(&mut self, walk: &Walk) {
        self.comments = walk.comments.learnt();
        self.keep_cost(walk);
    }

    fn keep_cost(&mut self, walk: &Walk) {
        self.spent = [walk.cost, self.spent[0]];
    }
}

/// The page sizes of one list in one call. A page the site gives no answer
/// to for its size is asked smaller, and the size that answered holds for
/// the rest of the call.
#[derive(Clone, Copy, Default)]
struct Size {
    at: usize,
    /// Whether a page of this call got no answer for its size.
    met: bool,
}

impl Size {
    fn from(at: usize) -> Self {
        Size { at, met: false }
    }

    /// The next smaller size, or the `last` one, the smallest, where the site
    /// did not finish the page: each such page costs a call ten of its
    /// under thirty seconds, and its account an unknown part of what
    /// GitHub lets it ask in an hour, so the call meets one of them.
    fn down(&mut self, finished: bool, last: usize) {
        self.met = true;
        self.at = if finished { self.at + 1 } else { last };
    }

    /// What the next call starts at: the size this one came down to, or,
    /// where none of its pages was refused, the next larger one.
    fn learnt(self) -> usize {
        match self.met {
            true => self.at,
            false => self.at.saturating_sub(1),
        }
    }
}

/// The questions of one call of a delta. The first page of an items list is
/// the standing document's own hundred, unless a call before it on the same
/// component met a page that got no answer for its size ([`Learnt`]).
struct Walk {
    /// The place in the sizes of the items list: zero the hundred, then
    /// those of [`SMALLER`].
    items: Size,
    /// The place in [`REST_PAGES`].
    comments: Size,
    /// The questions of the items list this pass asked.
    asked: usize,
    /// What the questions of the call cost ([`UNFINISHED`]).
    cost: usize,
    /// The cost at which the call asks nothing more once it has something to
    /// give: [`ORDINARY`] or less, and `careful` from the first page that got
    /// no answer for its size.
    enough: usize,
    /// [`ENOUGH`] or less, by what the calls before this one took.
    careful: usize,
    /// Whether the pass has something to give or a place that moved, so an
    /// answer of it is never an empty one over something not read.
    gives: bool,
    /// Whether the pass has an item to give, or one that waits for a later
    /// read, of which it says more: it may end where the call asked enough.
    waits: bool,
    /// The answer to the first page that got none for its size.
    first: Option<Outcome>,
    /// Whether the last page of the items list got no answer for its size.
    refused: bool,
    /// The changes the call settled, and the questions it has for them.
    links: InOrder,
}

/// Whether a failure is of the page asked and not of the whole site: the
/// answer cannot be read, or did not come this time.
fn of_the_page(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Unread(_) | Outcome::Unavailable { .. })
}

const TOO_LARGE: Outcome = Outcome::Unread(Unread::TooLarge);

impl Walk {
    /// Counts a question by its answer, `smaller` whether a smaller one may
    /// be answered, and says whether the site finished it. Too large an
    /// answer is one it finished.
    fn finished(&mut self, told: &Result<Answered, Outcome>, smaller: bool) -> bool {
        let finished = match told {
            Ok(_) => !smaller,
            Err(outcome) => *outcome == TOO_LARGE || !(smaller || of_the_page(outcome)),
        };
        self.cost += if finished { 1 } else { UNFINISHED };
        finished
    }

    /// Whether the pass asks another page of its items list, `gives`
    /// whether it has an item to give, `most` the cost it ends at where it
    /// has none.
    fn goes_on(&self, gives: bool, most: usize) -> bool {
        match (self.items.at, gives) {
            (0, _) => self.asked < PAGES_MAX,
            (at, true) => {
                let most = if at < SMALLER.len() {
                    SMALLER_ASKS
                } else {
                    ALONE_ASKS
                };
                self.asked < most && self.cost < self.enough
            }
            (_, false) => self.asked == 0 || self.cost < most,
        }
    }

    /// One page of an items list, `list` its standing document and its
    /// twin. A page past the site's resource limits is asked smaller
    /// whatever stands beside that word. A host that does not know the twin
    /// leaves the call with the answer the standing document had.
    fn page<A: Ask>(
        &mut self,
        host: &mut A,
        list: (&str, &str),
        arguments: &[(String, String)],
    ) -> Result<Answered, Outcome> {
        loop {
            let mut words = arguments.to_vec();
            let size = self.items.at.checked_sub(1).and_then(|at| SMALLER.get(at));
            let document = match size {
                None => list.0,
                Some(size) => {
                    words.push(("first".to_string(), size.to_string()));
                    list.1
                }
            };
            self.asked += 1;
            let (told, smaller) = host.ask_told(document, call(words));
            let finished = self.finished(&told, smaller);
            self.refused = smaller;
            if smaller && self.items.at < SMALLER.len() {
                self.items.down(finished, SMALLER.len());
                self.enough = self.enough.min(self.careful);
                let malformed = Outcome::Unread(Unread::Malformed);
                self.first.get_or_insert(told.err().unwrap_or(malformed));
                continue;
            }
            return match told {
                Err(Outcome::Refused(Refusal::Unsupported)) if size.is_some() => {
                    self.items = Size::default();
                    let unsupported = Outcome::Refused(Refusal::Unsupported);
                    Err(self.first.clone().unwrap_or(unsupported))
                }
                // The page of one is past the limits too: it is the item
                // that cannot be read, and no question of the App's rights.
                Err(Outcome::Refused(_)) if smaller => Err(TOO_LARGE),
                told => told,
            };
        }
    }

    /// One page of the comments list from the second `from`, and whether it
    /// is a full one. `held` keeps the size as it is.
    fn comments_page<A: Ask>(
        &mut self,
        host: &mut A,
        from: Option<i64>,
        held: bool,
    ) -> Result<(Answered, Vec<Value>, bool), Outcome> {
        loop {
            let size = REST_PAGES[self.comments.at];
            let mut query = vec![
                ("sort".to_string(), "updated".to_string()),
                ("direction".to_string(), "asc".to_string()),
                ("per_page".to_string(), size.to_string()),
            ];
            if let Some(at) = from {
                query.push(("since".to_string(), stamp(at)));
            }
            let (told, smaller) = host.ask_told(DELTA_COMMENTS, query_call(query));
            let finished = self.finished(&told, smaller);
            let last = REST_PAGES.len() - 1;
            if smaller && !held && self.comments.at < last {
                self.comments.down(finished, last);
                self.enough = self.enough.min(self.careful);
                continue;
            }
            let answer = told?;
            let rows: Vec<Value> = serde_json::from_slice(&answer.body)
                .map_err(|_| Outcome::Unread(Unread::Malformed))?;
            let full = rows.len() >= size;
            return Ok((answer, rows, full));
        }
    }
}

/// The call of a persisted question with the caller's argument words.
fn call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The call of a rest read with the caller's query pairs.
fn query_call(query: Vec<(String, String)>) -> Call {
    Call {
        arguments: Vec::new(),
        query,
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The issues connection page by page: `since` the mark, read on by its
/// cursor, as many pages as the walk allows ([`Walk::goes_on`]). Every
/// number a page carried is noted for the comments to match to; only fresh
/// items become entries. A page that fails ends the read where there is
/// something to give, and the list did not end then.
///
/// An issue given in the last second of a page and touched again in that second
/// is listed before the end of the page, and on no page behind it. So one that
/// may have been touched since the list was read waits for a later read
/// ([`Times`]), and the mark stays before it.
///
/// The cursor names a second and no page of this list, so a read that found
/// only items already taken, and not the list's end, is a failure: the next
/// one would find the same.
fn issues_since<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    mark: Option<&Mark>,
    enough: usize,
) -> Result<ItemsRead<DeltaIssue>, Outcome> {
    let mut read = ItemsRead {
        entries: Vec::new(),
        seen: BTreeSet::new(),
        ended: false,
    };
    walk.asked = 0;
    let mut cursor: Option<String> = None;
    let mut times = Times::default();
    while walk.goes_on(!read.entries.is_empty(), LONGEST) {
        let mut arguments = Vec::new();
        if let Some(word) = since(mark) {
            arguments.push(("since".to_string(), word));
        }
        if let Some(word) = &cursor {
            arguments.push(("cursor".to_string(), word.clone()));
        }
        let page = walk
            .page(host, (DELTA_ISSUES, DELTA_ISSUES_PAGE), &arguments)
            .and_then(|a| {
                let page = reads_graphql::delta_issues(&a.body).map_err(Outcome::Unread)?;
                Ok((page, sent_at(&a.headers)))
            });
        let Some(((issues, next), sent)) = read.unless_broken(walk, false, page)? else {
            return Ok(read);
        };
        let newest = issues.iter().map(|issue| issue.updated).max();
        times.pages.push((sent, newest));
        for issue in issues {
            read.seen.insert(issue.number);
            if fresh(mark, issue.updated, issue.number) {
                read.carried(Entry {
                    at: issue.updated,
                    id: issue.number,
                    room: issue_room(&issue),
                    waits: false,
                    value: Some(issue),
                    page: None,
                });
            }
        }
        times.settle(&mut read.entries);
        read.ended = next.is_none();
        if read.ended || read.full(enough) {
            return Ok(read);
        }
        cursor = next;
    }
    match read.entries.is_empty() {
        true => Err(walk.first.clone().unwrap_or(TOO_LARGE)),
        false => Ok(read),
    }
}

/// When the pages of a list were sent, and the last second of what each has:
/// the one rule by which an issue or a change waits for a later read.
///
/// What is touched in the second a list is read in may get a place that the
/// read has passed. So what may have been touched since the first page was
/// read waits, on whatever page it stands ([`Times::held`]). Where no page up
/// to one says by its `date` when it was sent, [`in_doubt`] says how far the
/// read gives.
///
/// A caller that asks again at once gets the same answer until those seconds
/// are over ([`HELD_UNDER`]). That is right: until then no answer can say that
/// nothing more was touched in them, and one that gave the item would move the
/// place past what was. An item touched again waits from its last touch and
/// comes in its last state alone; the others stand before it and come.
///
/// The seconds are the site's. A `date` that is late by its own clock holds an
/// item back for as much longer, and one that is ahead of it for as much
/// shorter, which no answer shows. One that stands still holds an item back
/// until a call reads something that is more than a minute past it ([`AHEAD`]).
/// A call reads only so far, by its bound and its time: a project where nothing
/// more is touched, or where more was touched within that minute than one call
/// reads, waits for as long as the `date` stands.
///
/// Without a `date` nothing waits for time to pass: every call gives at least
/// its oldest new item, so a list at rest is read to its end by about as many
/// calls as it has pages. What is touched in the second its last page is read
/// in can then be missed.
#[derive(Default)]
struct Times {
    /// For each page the second its answer says, and the last one it holds.
    pages: Vec<(Option<i64>, Option<i64>)>,
}

impl Times {
    /// The last second of what the pages hold.
    fn newest(&self) -> Option<i64> {
        self.pages.iter().filter_map(|(_, newest)| *newest).max()
    }

    /// The second an answer was sent in, None where it does not say so, or
    /// says what is no word on it: something on the list is well past that
    /// second. It is held to all pages, as the last one may hold nothing, and
    /// a later one may show an earlier one to be wrong.
    fn its_own(&self, sent: Option<i64>) -> Option<i64> {
        let newest = self.newest();
        sent.filter(|sent| newest.is_none_or(|at| at <= sent.saturating_add(AHEAD)))
    }

    /// The first second a page was sent in.
    fn first(&self) -> Option<i64> {
        let sent = self
            .pages
            .iter()
            .filter_map(|(sent, _)| self.its_own(*sent));
        sent.min()
    }

    /// The last seconds of the pages before the first that says when it was
    /// sent.
    fn undated(&self) -> Vec<i64> {
        let before = |page: &&(Option<i64>, Option<i64>)| self.its_own(page.0).is_none();
        let pages = self.pages.iter().take_while(before);
        pages.filter_map(|(_, newest)| *newest).collect()
    }

    /// The second from which on an item may have been touched since the first
    /// page was read.
    fn held(&self) -> Option<i64> {
        self.first().map(|sent| sent - ANSWER_TAKES - CLOCKS_DIFFER)
    }

    /// Says of each item read whether it waits, and gives the last second that
    /// is given in part, as no `date` says that it is over.
    fn settle<T>(&self, entries: &mut [Entry<T>]) -> Option<i64> {
        let held = self.held();
        let doubt = in_doubt(entries, &self.undated());
        for entry in entries {
            let later = doubt.is_some_and(|doubt| entry.at > doubt);
            entry.waits = later || held.is_some_and(|held| entry.at >= held);
        }
        doubt.or_else(|| self.newest().filter(|_| held.is_none()))
    }
}

/// The last second a read gives where pages of it, which end at the seconds
/// `ends`, do not say when they were sent: the first of those ends that is no
/// longer before the newest item read than a call lasts, and that has an item
/// to give. A later read starts at that second.
fn in_doubt<T>(entries: &[Entry<T>], ends: &[i64]) -> Option<i64> {
    let newest = entries.iter().map(|entry| entry.at).max()?;
    let first = entries.iter().map(|entry| entry.at).min()?;
    let since = newest - CALL_LASTS - 2 * CLOCKS_DIFFER;
    let near = |end: &i64| *end >= first && *end >= since;
    ends.iter().copied().filter(near).min()
}

/// A page of the changes list, by the cursor that asks for it, and the last
/// second of what stands before it, None at the page the pass began at.
struct Page {
    cursor: Option<String>,
    before: Option<i64>,
}

/// What one read of the pull requests list gave, beside the entries.
struct ChangesRead {
    inner: ItemsRead<wit_site::ChangeDigest>,
    /// The pages of the list the pass came to, in their order. The last is
    /// where the next pass starts where the entries run out.
    pages: Vec<Page>,
    /// When the pages were sent.
    times: Times,
    /// The second given in part, where there is one ([`Times::settle`]).
    open: Option<i64>,
    /// The changes the list goes on past while their links are to be read.
    later: Vec<Later>,
    /// The calls towards a [`TURN`].
    turn: u64,
}

impl ChangesRead {
    /// The page the next pass starts at: the first one read that holds an
    /// entry of the `left` ones, as the site promises no order of what stands
    /// in one second; where none is left, the last one come to.
    ///
    /// What is touched in the second a list was read in may be listed before
    /// what stands in that second already, so a place inside that second
    /// passes it over. So the place stays before all the seconds of which an
    /// item waits, also where the one that stood at the end of a page is on a
    /// later one now. Without a `date` it stays before the last second given,
    /// as long as the pass gave something or its list ended: a second that
    /// many pages are in is then still read to its end.
    fn resumes(&self, left: &[Option<String>], stays: bool) -> Option<String> {
        let open = self.open.filter(|_| stays);
        let at = self.page_of(left, open.into_iter().chain(self.times.held()).min());
        self.pages[at].cursor.clone()
    }

    /// The first page of the `left` ones, or the last one come to, or the last
    /// before it with nothing of the second `open` in front of it.
    fn page_of(&self, left: &[Option<String>], open: Option<i64>) -> usize {
        let last = self.pages.len() - 1;
        let first = self.pages.iter().position(|p| left.contains(&p.cursor));
        let at = first.unwrap_or(last);
        let over = |open: i64| {
            let over = |page: &Page| page.before.is_none_or(|before| before < open);
            self.pages.iter().rposition(over).unwrap_or(0)
        };
        open.map_or(at, |open| at.min(over(open)))
    }

    /// Whether the list goes on behind the pages read, and the place stays
    /// before pages the pass came past for the seconds that are held back
    /// alone. Then more waits, though the pass gave nothing and its place is as
    /// it was: the pages behind it were not read. It is over when those seconds
    /// are, since the next first page is sent later and the place moves on
    /// then; for a `date` that stands still see [`Times`].
    fn stays_held(&self, left: &[Option<String>]) -> bool {
        let held = self.times.held();
        !self.inner.ended && self.page_of(left, held) < self.page_of(left, None)
    }
}

/// The pull requests connection page by page: read on by its `after`,
/// the page the cursor resumes at, as [`issues_since`] is. Each fresh
/// digest becomes an entry carrying the page it was read from, so the
/// cursor can resume at the page of the first entry the bound left; where
/// none is left it resumes at the page after the last one read, at the one
/// that failed, or at the last of the list.
fn changes_from<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    place: &Place,
    enough: usize,
) -> Result<ChangesRead, Outcome> {
    let mark = place.items.clone();
    let mut read = ChangesRead {
        inner: ItemsRead {
            entries: Vec::new(),
            seen: BTreeSet::new(),
            ended: false,
        },
        pages: vec![Page {
            cursor: place.page.clone(),
            before: None,
        }],
        times: Times::default(),
        open: None,
        later: Vec::new(),
        turn: 0,
    };
    walk.asked = 0;
    let mut after = place.page.clone();
    while walk.goes_on(!read.inner.entries.is_empty(), walk.enough) {
        let moved = after != place.page;
        let mut arguments = Vec::new();
        if let Some(word) = &after {
            arguments.push(("after".to_string(), word.clone()));
        }
        let page = walk
            .page(host, (DELTA_CHANGES, DELTA_CHANGES_PAGE), &arguments)
            .and_then(|a| {
                let page = reads_graphql::delta_changes(&a.body).map_err(Outcome::Unread)?;
                Ok((page, sent_at(&a.headers)))
            });
        let Some(((changes, next), sent)) = read.inner.unless_broken(walk, moved, page)? else {
            return Ok(read);
        };
        let newest = changes.iter().map(|change| change.updated).max();
        read.times.pages.push((sent, newest));
        for change in changes {
            let Some(number) = change.no.parse::<u64>().ok() else {
                return Err(Outcome::Unread(Unread::Malformed));
            };
            if !(1..NUMBERS).contains(&number) {
                return Err(Outcome::Unread(Unread::Malformed));
            }
            read.inner.seen.insert(number);
            if fresh(mark.as_ref(), change.updated, number) {
                read.inner.carried(Entry {
                    at: change.updated,
                    id: number,
                    room: held(&change),
                    waits: false,
                    value: Some(change),
                    page: after.clone(),
                });
            }
        }
        read.open = read.times.settle(&mut read.inner.entries);
        match next {
            Some(next) => read.pages.push(Page {
                cursor: Some(next),
                before: read.times.newest(),
            }),
            None => read.inner.ended = true,
        }
        // The links of a change of the repository come before the pages behind
        // it.
        let entries = read.inner.entries.iter();
        let own = entries.filter_map(|entry| entry.value.as_ref().filter(|one| !left_out(one)));
        let asks = own.map(InOrder::asks);
        let short = asks
            .max()
            .is_some_and(|asks| asks > 0 && walk.cost + asks >= walk.enough);
        if read.inner.ended || short || read.inner.full(enough) {
            return Ok(read);
        }
        after = read.pages.last().and_then(|page| page.cursor.clone());
    }
    Ok(read)
}

/// An asker whose questions count into the cost of the call.
struct Costed<'a, A> {
    host: &'a mut A,
    walk: &'a mut Walk,
}

impl<A: Ask> Ask for Costed<'_, A> {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.ask_told(operation, call).0
    }

    fn ask_told(&mut self, operation: &str, call: Call) -> (Result<Answered, Outcome>, bool) {
        let (told, smaller) = self.host.ask_told(operation, call);
        self.walk.finished(&told, smaller);
        (told, smaller)
    }
}

/// Settles the changes of the repository that the pass can give, in their
/// order ([`InOrder`]): one made whole has its links, one left out moves the
/// mark and is told to no one, and before one that waits the pass ends. That
/// one is told by its number. A change is asked for as long as the call has
/// room for it, and always where nothing of the repository stands before it
/// and the place does not move without it. Those from forks follow
/// ([`forks_asked`]).
fn whole_in_order<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    place: &Place,
    read: &mut ChangesRead,
    bound: usize,
) -> Result<Option<u64>, Outcome> {
    let mut entries = oldest_first(std::mem::take(&mut read.inner.entries));
    let (mut count, mut room) = (0usize, 0usize);
    let mut stands = None;
    for n in 0..entries.len() {
        if entries[n].waits {
            break;
        }
        let of_a_fork = |entry: &Entry<_>| entry.value.as_ref().is_some_and(left_out);
        if of_a_fork(&entries[n]) {
            continue;
        }
        let first = entries[..n].iter().all(of_a_fork)
            && read.resumes(&pages_of(&entries), read.inner.ended) == place.page;
        let entry = &mut entries[n];
        let Some(change) = entry.value.as_mut().filter(|change| marked(change)) else {
            count += 1;
            room += entry.room;
            continue;
        };
        // One the bound or the room keeps out of this answer is not asked for.
        if count >= bound || (count > 0 && room + entry.room > LIST_ROOM) {
            entry.waits = true;
            break;
        }
        let beside = (!first).then(|| walk.enough.saturating_sub(walk.cost));
        let mut links = std::mem::take(&mut walk.links);
        let fate = links.settle_in_order(&mut Costed { host, walk }, change, beside, false);
        walk.links = links;
        match fate? {
            Fate::Whole => {
                entry.room = held(change);
                count += 1;
                room += entry.room;
            }
            Fate::Out => (entry.value, entry.room) = (None, 0),
            Fate::Waits | Fate::Later => {
                entry.waits = true;
                stands = Some(entry.id);
                break;
            }
        }
    }
    read.inner.entries = entries;
    Ok(stands)
}

/// Which half of the site a comments read reads for: which probe names
/// an unknown number, and whether a kept comment's markers are read as
/// a blueprint's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Half {
    Blueprints,
    Changes,
}

/// What one read of the comments list gave: its entries (a comment of
/// an item this pass read is given, one passed over moves the mark and
/// is told to no one), whether the list ended, and whether the read
/// stood at a comment of an item it should have read and did not.
struct CommentsRead {
    entries: Vec<Entry<(u64, wit_site::Comment)>>,
    ended: bool,
    stalled: bool,
}

impl CommentsRead {
    /// Whether the pass has something to give, or a place that moved.
    fn gives(&self, walk: &Walk) -> bool {
        walk.gives || !self.entries.is_empty()
    }

    /// Whether the read ends here with what the pass has: the question
    /// failed, and the pass is no empty answer without it. The next pass
    /// starts at the comment this one did not reach.
    fn may_end(&self, walk: &Walk, outcome: &Outcome) -> bool {
        self.gives(walk) && of_the_page(outcome)
    }

    /// Whether the read asks nothing more, as where many comments stand on
    /// items read before, each asked for alone ([`ENOUGH`]).
    fn enough(&self, walk: &Walk) -> bool {
        (self.gives(walk) || walk.waits) && walk.cost >= walk.enough
    }
}

/// The comments list page by page: `sort`ed by update ascending,
/// `since` the mark, capped at [`PAGES_MAX`] pages, smaller ones once a
/// page got no answer for its size. A full page reads on
/// from the second its last comment stood at, so a comment edited
/// meanwhile is not lost; where a page is all of the second it was asked
/// from and the header names a next one, the next larger page is asked: no
/// page of that size reaches past the second. A comment is kept when its issue link names an
/// item this pass read (fault one, tehas-factory#5006: the list carries
/// the issue link and no pull request link, so that link is what names
/// the item); a comment of another project, or of an item the site does
/// not hold at all for this half, is passed over, its mark moved and its
/// story told once; and a comment whose item the site holds and whose
/// own time stands at or past the second the items list started from, so
/// this pass should have read that item and did not, stops the read and
/// stands (fault two): the comment mark does not move past it, and the
/// changes cursor goes back so the next pass reads those pages again and
/// takes the change with the comment on it.
///
/// Where a question fails, or the call has asked enough, the read ends with
/// what the pass has, if there is anything to give
/// ([`CommentsRead::may_end`], [`CommentsRead::enough`]).
fn comments_since<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    instance: &Instance,
    place: &Place,
    enough: usize,
    half: Half,
    mut seen: BTreeSet<u64>,
) -> Result<CommentsRead, Outcome> {
    let mark = place.comments.as_ref();
    let items_from = place.items.as_ref().map(|mark| mark.at);
    // An item taken in the second the items list got to is one the caller
    // has. The page of it may stand before the one this pass started at.
    seen.extend(place.items.iter().flat_map(|mark| &mark.seen));
    let (owner, name) = instance.words();
    let malformed = || Outcome::Unread(Unread::Malformed);
    let mut read = CommentsRead {
        entries: Vec::new(),
        ended: false,
        stalled: false,
    };
    let mut ids: BTreeMap<u64, i64> = BTreeMap::new();
    let mut probes: BTreeMap<u64, Option<i64>> = BTreeMap::new();
    let mut gave = 0usize;
    let mut room = 0usize;
    let mut from: Option<i64> = mark.map(|mark| mark.at);
    let mut held_size = false;
    for _page in 0..PAGES_MAX {
        if read.enough(walk) {
            return Ok(read);
        }
        let (answer, rows, full) = match walk.comments_page(host, from, held_size) {
            Err(outcome) if read.may_end(walk, &outcome) => return Ok(read),
            page => page?,
        };
        let mut times = Vec::with_capacity(rows.len());
        for row in &rows {
            times.push(comment_times(row).ok_or_else(malformed)?);
        }
        let last = times.last().map(|(_, _, at)| *at);
        let mut stopped = false;
        for (row, (id, created, updated)) in rows.iter().zip(times) {
            // One edited while the list was read comes again, later: that
            // is the state to give.
            if let Some(had) = ids.insert(id, updated) {
                if had >= updated {
                    ids.insert(id, had);
                    continue;
                }
                if let Some(at) = read.entries.iter().position(|entry| entry.id == id) {
                    let old = read.entries.remove(at);
                    gave -= usize::from(old.value.is_some());
                    room -= old.room;
                }
            }
            if !fresh(mark, updated, id) {
                continue;
            }
            let target = comment_target(row, owner, name).ok_or_else(malformed)?;
            let value = match target {
                Target::Foreign => None,
                Target::Number(number) => {
                    if seen.contains(&number) {
                        Some((number, comment(row, id, created, updated, half, number)?))
                    } else if of_the_other_half(row, instance, half, number, id) {
                        None
                    } else {
                        if !probes.contains_key(&number) {
                            if read.enough(walk) {
                                return Ok(read);
                            }
                            walk.cost += 1;
                        }
                        let parent = match probe(host, &mut probes, half, number) {
                            Err(outcome) if read.may_end(walk, &outcome) => {
                                return Ok(read);
                            }
                            parent => parent?,
                        };
                        match parent {
                            None => None,
                            Some(parent) if items_from.is_none_or(|from| parent >= from) => {
                                read.stalled = true;
                                stopped = true;
                                break;
                            }
                            Some(_) => {
                                Some((number, comment(row, id, created, updated, half, number)?))
                            }
                        }
                    }
                }
            };
            let takes = value.as_ref().map_or(0, |(_, one)| held(one) + BESIDE);
            if value.is_some() {
                gave += 1;
                room += takes;
            }
            read.entries.push(Entry {
                at: updated,
                id,
                room: takes,
                value,
                page: None,
                waits: false,
            });
            if gave > enough || room > LIST_ROOM {
                return Ok(read);
            }
        }
        if stopped {
            return Ok(read);
        }
        if !full {
            read.ended = true;
            return Ok(read);
        }
        // Read on by time so a comment edited meanwhile is not lost, and
        // by a larger page when this one stands all of the second it was
        // asked from.
        if last != from {
            from = last;
            continue;
        }
        if !names_next(&answer.headers) {
            read.ended = true;
            return Ok(read);
        }
        if walk.comments.at > 0 {
            walk.comments.at -= 1;
            held_size = true;
        } else if read.gives(walk) {
            return Ok(read);
        } else {
            return Err(TOO_LARGE);
        }
    }
    Ok(read)
}

/// Whether a comment's issue link names an item of this repository (the
/// number it names) or of another one, and None where the link is no
/// comment address at all.
enum Target {
    Number(u64),
    Foreign,
}

/// Whether a comment's page link says that its item `number` is of the half
/// this read is not for: a change for the blueprints, an issue for the
/// changes. Every other link, of this half, of neither, of another project or
/// site, or of another number or comment, says nothing, and the item is
/// asked about.
fn of_the_other_half(row: &Value, instance: &Instance, half: Half, number: u64, id: u64) -> bool {
    let (owner, name) = instance.words();
    let other = match half {
        Half::Blueprints => "pull",
        Half::Changes => "issues",
    };
    let page = format!("https://github.com/{owner}/{name}/{other}/{number}#issuecomment-{id}");
    row.get("html_url")
        .and_then(Value::as_str)
        .is_some_and(|link| link.eq_ignore_ascii_case(&page))
}

/// The item a comment's issue link names: `api.github.com`'s issue
/// address of this repository and the number it names, held to the
/// instance's two words, case folded as the site folds them; another
/// project's is a comment of no item of this delta.
fn comment_target(row: &Value, owner: &str, name: &str) -> Option<Target> {
    let url = row.get("issue_url")?.as_str()?;
    let rest = url.strip_prefix("https://api.github.com/repos/")?;
    let parts: Vec<&str> = rest.split('/').collect();
    match parts.as_slice() {
        [o, r, "issues", word] if segment(o) && segment(r) && decimal(word).is_some() => {
            let number = word.parse::<u64>().ok().filter(|number| *number > 0)?;
            if o.eq_ignore_ascii_case(owner) && r.eq_ignore_ascii_case(name) {
                Some(Target::Number(number))
            } else {
                Some(Target::Foreign)
            }
        }
        _ => None,
    }
}

/// The number, the writing time and the touching time of one comment
/// row, None where a field every comment has does not read.
fn comment_times(row: &Value) -> Option<(u64, i64, i64)> {
    let id = row.get("id").and_then(Value::as_u64).filter(|id| *id > 0)?;
    let created = epoch(row.get("created_at")?.as_str()?)?;
    let updated = epoch(row.get("updated_at")?.as_str()?)?;
    Some((id, created, updated))
}

/// One comment row as the world's comment: its author as the rest reads
/// it, its text without the markers this realm counts, its revision the
/// sum of the text as it stands. Who edited a touched comment is no word
/// of this answer, so none is told, as the blueprint's comments read
/// holds it too.
fn comment(
    row: &Value,
    id: u64,
    created: i64,
    updated: i64,
    half: Half,
    number: u64,
) -> Result<wit_site::Comment, Outcome> {
    let malformed = || Outcome::Unread(Unread::Malformed);
    let link = row
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !web_link(link) || !link.ends_with(&format!("#issuecomment-{id}")) {
        return Err(malformed());
    }
    let author = match row.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => rest_account(user).ok_or_else(malformed)?,
    };
    let raw = match row.get("body") {
        None | Some(Value::Null) => "",
        Some(body) => body.as_str().ok_or_else(malformed)?,
    };
    let item = match half {
        Half::Blueprints => Some(number),
        Half::Changes => None,
    };
    let (body, markers) = read_markers_of(raw, item);
    Ok(wit_site::Comment {
        id: id.to_string(),
        author,
        editor: None,
        created,
        edited: (updated > created).then_some(updated),
        body,
        markers,
        revision: text_sum(raw),
        raw: Some(raw.to_string()),
        link: link.to_string(),
    })
}

/// Whether the site holds the number as an item of this half's kind,
/// with the second it last stood at: the pull request read answers a
/// change, the issue read an issue whose answer names no pull request.
/// None is a number the site holds by no such name, whose comment is
/// passed over; each number is asked once a pass.
fn probe<A: Ask>(
    host: &mut A,
    cache: &mut BTreeMap<u64, Option<i64>>,
    half: Half,
    number: u64,
) -> Result<Option<i64>, Outcome> {
    if let Some(known) = cache.get(&number) {
        return Ok(*known);
    }
    let (operation, as_issue) = match half {
        Half::Blueprints => (ISSUES_GET, true),
        Half::Changes => (PULLS_GET, false),
    };
    let present = match host.ask(
        operation,
        call(vec![("number".to_string(), number.to_string())]),
    ) {
        Ok(answer) => {
            let v: Value = serde_json::from_slice(&answer.body)
                .map_err(|_| Outcome::Unread(Unread::Malformed))?;
            let pull = v.get("pull_request").is_some_and(|pull| !pull.is_null());
            match (as_issue, pull) {
                // An issue number the site holds as a pull request is no
                // blueprint's item; a pull request answer, which names no
                // pull request of its own, is a change.
                (true, true) => None,
                _ => {
                    let at = v
                        .get("updated_at")
                        .and_then(Value::as_str)
                        .and_then(epoch)
                        .ok_or(Outcome::Unread(Unread::Malformed))?;
                    Some(at)
                }
            }
        }
        Err(Outcome::NotFound) => None,
        Err(other) => return Err(other),
    };
    cache.insert(number, present);
    Ok(present)
}

/// Whether the answer names a next page. Its address says nothing more: it
/// asks from the same second as the page it is of.
fn names_next(headers: &[(String, String)]) -> bool {
    let link = headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("link"));
    link.is_some_and(|(_, word)| {
        word.split(',').any(|part| {
            part.split(';').skip(1).any(|bit| {
                let bit = bit.trim();
                bit.eq_ignore_ascii_case("rel=\"next\"") || bit.eq_ignore_ascii_case("rel=next")
            })
        })
    })
}

// The three deltas. Each refuses a cursor this module did not write
// before any ask, reads its lists capped, and answers what it has with
// more: never the cut outcome.

/// The tickets since a cursor: the issues the site lists, oldest first
/// up to the bound, each with its parts and whole but for its notes and
/// history. The notes
/// of the world's record are the conversation read's alone; this delta
/// gives none, as the industry's holds it. While a ticket waits for a later
/// read ([`issues_since`]) the delta says more, with its place as it was where
/// it gives nothing.
pub fn tickets<A: Ask>(
    host: &mut A,
    learnt: &mut Learnt,
    from: Option<&str>,
    bound: u32,
) -> Result<wit_site::TicketDelta, Outcome> {
    let mut place = Place::parse(Of::Tickets, from)?;
    let mut walk = learnt.walk(learnt.issues);
    let items = issues_since(host, &mut walk, place.items.as_ref(), bound as usize);
    learnt.issues = walk.items.learnt();
    learnt.keep_cost(&walk);
    let items = items?;
    let no_comments: Vec<Entry<(u64, wit_site::Comment)>> = Vec::new();
    let took = take(&mut place, items.entries, no_comments, bound as usize);
    let gave = !took.items.is_empty();
    let mut tickets = Vec::with_capacity(took.items.len());
    for (_, issue) in took.items {
        let (text, _markers) = read_markers_of(&issue.body, Some(issue.number));
        // More parts than the document's one page holds are too many for
        // this read, and are never told as fewer.
        let parts = issue.parts.map_err(|word| {
            Outcome::Unread(match word {
                Unread::Cut => Unread::TooLarge,
                other => other,
            })
        })?;
        tickets.push(wit_out::TicketChange {
            digest: issue.digest,
            text,
            closed: issue.closed,
            parts,
        });
    }
    Ok(wit_site::TicketDelta {
        tickets,
        notes: Vec::new(),
        next: place.cursor(),
        more: took.more || took.waits || (!items.ended && gave),
    })
}

/// The blueprints since a cursor: the issues the site lists and the
/// comments on them, oldest first up to the bound. A comment is a
/// blueprint's when its issue link names a blueprint this pass read. A
/// pass that a standing comment left with nothing to give is made again
/// at once. One with a blueprint that waits for a later read is not: it says
/// more, with its place as it was where it gives nothing.
pub fn blueprints<A: Ask>(
    host: &mut A,
    learnt: &mut Learnt,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
) -> Result<wit_site::BlueprintDelta, Outcome> {
    let mut walk = learnt.walk(learnt.issues);
    let passes = || {
        let (first, held) = blueprints_pass(host, &mut walk, instance, from, bound)?;
        if !held {
            return Ok(first);
        }
        let next = Some(first.next.as_str());
        match blueprints_pass(host, &mut walk, instance, next, bound) {
            Ok((mut again, held)) => {
                again.more &= !held;
                Ok(again)
            }
            Err(outcome) => match moved(Of::Blueprints, from, &first.next)? {
                true => Ok(wit_site::BlueprintDelta {
                    more: true,
                    ..first
                }),
                false => Err(outcome),
            },
        }
    };
    let told = { passes }();
    learnt.issues = walk.items.learnt();
    learnt.keep(&walk);
    told
}

/// Whether more waits behind a pass that took nothing off the bound: a list
/// not read to its end, where the pass gives something or its place moved.
/// So a caller who reads on always gets further, and one who notes how far
/// the lists are read is not told that this one is read to its end.
fn waits(ended: bool, gave: bool, moved: bool) -> bool {
    !ended && (gave || moved)
}

/// Whether a pass left its place elsewhere than its cursor `from` had it.
fn moved(of: Of, from: Option<&str>, next: &str) -> Result<bool, Outcome> {
    Ok(Place::parse(of, from)? != Place::parse(of, Some(next))?)
}

/// One pass of the blueprints delta, and whether a standing comment left it
/// with nothing to give and no blueprint that waits for a later read.
fn blueprints_pass<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
) -> Result<(wit_site::BlueprintDelta, bool), Outcome> {
    let mut place = Place::parse(Of::Blueprints, from)?;
    let ItemsRead {
        entries,
        seen,
        ended,
    } = issues_since(host, walk, place.items.as_ref(), bound as usize)?;
    walk.gives = entries.iter().any(|entry| !entry.waits);
    walk.waits = !entries.is_empty();
    let CommentsRead {
        entries: comment_entries,
        ended: comments_ended,
        stalled,
    } = comments_since(
        host,
        walk,
        instance,
        &place,
        bound as usize,
        Half::Blueprints,
        seen,
    )?;
    let took = take(&mut place, entries, comment_entries, bound as usize);
    let gave = !(took.items.is_empty() && took.comments.is_empty());
    let blueprints = took
        .items
        .into_iter()
        .map(|(no, issue)| {
            let title = issue.digest.title.clone();
            let (body, _markers) = read_markers_of(&issue.body, Some(no));
            let revision = reads_graphql::revision_of(&title, &issue.body);
            wit_out::BlueprintChange {
                no: no.to_string(),
                title,
                body,
                open: matches!(issue.digest.state, wit_out::TicketState::Open),
                closed: issue.closed,
                revision,
            }
        })
        .collect();
    let comments = took
        .comments
        .into_iter()
        .map(|(_, (number, comment))| (number.to_string(), comment))
        .collect();
    let held = stalled && !gave && !took.waits;
    let next = place.cursor();
    let on = moved(Of::Blueprints, from, &next)?;
    let delta = wit_site::BlueprintDelta {
        blueprints,
        comments,
        next,
        more: took.more || took.waits || waits(ended && comments_ended, gave, on),
    };
    Ok((delta, held))
}

/// The changes since a cursor: the pull requests the site lists and the
/// comments on them, oldest first up to the bound, the changes list
/// resuming at the page the cursor holds. A comment is a change's when
/// its issue link names a change this pass read; the change read runs
/// first, and a comment of a change made meanwhile stands until the next
/// pass reads it (tehas-factory#5006).
///
/// A delta that says more gives something or has moved its place, but for three
/// that say more with their place as it was, so that no caller takes the list
/// as read to its end. One holds a change back that may have been touched since
/// its list was read ([`Times`]): a call after those seconds gives the change.
/// The other keeps a change that is still to be asked for while the site's answer to
/// that question is of no change, a sign-in that is over or a limit with its
/// time: it says more for as long as that lasts, which may be more than a
/// minute, and holds no other change. The third read only changes already
/// taken, of seconds that are held back, and did not come to the end of its
/// list: it says more until those seconds are over. None is a reason to read
/// again at once: the call asks no question more for it. Where a standing
/// comment left a pass with nothing to give, the next pass is made here at
/// once; where the list still does not give the change, the delta says no more waits,
/// and the comment stands behind its cursor for the next read.
///
/// A change that its list gave not whole is asked for its links right behind
/// the list. Where it stays not whole the pass ends before it: what stands
/// before it is given, the place is kept there, and the comments on it wait
/// too ([`whole_in_order`]). Where nothing stands before it, the read is cut.
/// The changes of the repository are asked for first. One from a fork that is
/// not whole then holds nothing up: the place keeps its number, and the calls
/// ask for it with the questions they have left ([`forks_asked`]). While the
/// place keeps one, the delta says more.
///
/// `told` is the line for the log on the changes not whole.
pub fn changes<A: Ask>(
    host: &mut A,
    learnt: &mut Learnt,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
    told: &mut Option<String>,
) -> Result<wit_site::ChangeDelta, Outcome> {
    let mut walk = learnt.walk(learnt.changes);
    let passes = || {
        let mut pass = |from, again| changes_pass(host, &mut walk, instance, from, bound, again);
        let (mut first, held, later) = pass(from, false)?;
        first.more |= later;
        if !held {
            return Ok(first);
        }
        let next = Some(first.next.as_str());
        match pass(next, true) {
            Ok((mut again, held, later)) => {
                again.more = (again.more && !held) || later;
                Ok(again)
            }
            Err(outcome) => match moved(Of::Changes, from, &first.next)? {
                true => Ok(wit_site::ChangeDelta {
                    more: true,
                    ..first
                }),
                false => Err(outcome),
            },
        }
    };
    let got = { passes }();
    *told = walk.links.told();
    learnt.changes = walk.items.learnt();
    learnt.keep(&walk);
    got
}

/// One pass of the changes delta, whether a standing comment left it with
/// nothing to give behind a list read to its end, and whether a change is held
/// back that a later call gives. `again` says that it is the second pass of
/// its call.
fn changes_pass<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    instance: &Instance,
    from: Option<&str>,
    bound: u32,
    again: bool,
) -> Result<(wit_site::ChangeDelta, bool, bool), Outcome> {
    let mut place = Place::parse(Of::Changes, from)?;
    let mut read = changes_from(host, walk, &place, bound as usize)?;
    let stands = whole_in_order(host, walk, &place, &mut read, bound as usize)?;
    let mut entries = std::mem::take(&mut read.inner.entries);
    // Where none waits, the ones of the list are asked for before the comments.
    if place.later.is_empty() {
        let of = Forks {
            comments: &[],
            over: false,
            by_number: false,
            bound: bound as usize,
            first: true,
            again,
        };
        forks_asked(host, walk, &mut place, &mut read, &mut entries, of);
    }
    let given = entries.iter().take_while(|entry| !entry.waits).count();
    let resumes = read.resumes(&pages_of(&entries[given..]), read.inner.ended);
    walk.gives = given > 0 || resumes != place.page;
    walk.waits = !entries.is_empty();
    if stands.is_some() && !walk.gives {
        return Err(Outcome::Unread(Unread::Cut));
    }
    let CommentsRead {
        entries: comment_entries,
        ended: mut comments_ended,
        stalled,
    } = comments_since(
        host,
        walk,
        instance,
        &place,
        bound as usize,
        Half::Changes,
        std::mem::take(&mut read.inner.seen),
    )?;
    // A comment on the change the pass ended before waits with it.
    let mut comment_entries = oldest_first(comment_entries);
    let on_it = |entry: &Entry<(u64, wit_site::Comment)>| {
        entry
            .value
            .as_ref()
            .is_some_and(|(no, _)| Some(*no) == stands)
    };
    if let Some(at) = comment_entries.iter().position(on_it) {
        comment_entries.truncate(at);
        comments_ended = false;
    }
    let listed: Vec<(i64, u64)> = entries.iter().map(|entry| (entry.at, entry.id)).collect();
    // Behind a comment that stands in the second pass too, nothing more of
    // the lists comes in this call.
    let over = read.inner.ended && stands.is_none() && (comments_ended || (stalled && again));
    let of = Forks {
        comments: &comment_entries,
        over,
        // What a pass gives is dropped where a second one follows it.
        by_number: !(stalled && read.inner.ended && !again),
        bound: bound as usize,
        first: false,
        again,
    };
    let mut found = forks_asked(host, walk, &mut place, &mut read, &mut entries, of);
    let rest = (bound as usize).saturating_sub(found.len());
    let took = take(&mut place, entries, comment_entries, rest);
    let gave = !(took.items.is_empty() && took.comments.is_empty());
    let ended = read.inner.ended && !took.waits;
    // One the pass took from the list is not asked for by its number, and one
    // it left comes by the list again.
    let mark = place.items.clone();
    let taken = |id: u64| {
        let entry = listed.iter().find(|(_, one)| *one == id);
        entry.is_some_and(|(at, _)| !fresh(mark.as_ref(), *at, id))
    };
    place.later.retain(|one| !taken(one.number));
    let passed = read.later.iter().copied().filter(|one| taken(one.number));
    place.later.extend(passed);
    if let Some(first) = place.later.first_mut() {
        *first = first.at_turn(read.turn);
    }
    let many = |place: &Place| place.later.len() > LATER_MAX;
    leave_out(&mut place, walk, Why::Places, many);
    // The cursor resumes at the page of the first entry the pass left;
    // where a comment stood behind a list read to its end, at the page this
    // pass began at, so the next pass reads those pages again and the
    // change it missed cannot be passed by; the change was made while they
    // were read, or it would be on them. Where the second pass misses it
    // too, the list is read from its start. In a list not read to its end
    // the change is still to come.
    if !(stalled && read.inner.ended) {
        place.page = read.resumes(&took.left, gave || read.inner.ended);
    } else if again {
        place.page = None;
    }
    let stays = read.stays_held(&took.left);
    // The ones that waited are older than all the list gives.
    found.sort_by_key(|change| change.updated);
    found.extend(took.items.into_iter().map(|(_, change)| change));
    let changes = found;
    let comments = took
        .comments
        .into_iter()
        .map(|(_, (number, comment))| (number.to_string(), comment))
        .collect();
    let held = stalled && read.inner.ended && !gave;
    let long = |place: &Place| place.cursor().len() >= CURSOR_MAX;
    leave_out(&mut place, walk, Why::Cursor, long);
    let next = place.cursor();
    let on = moved(Of::Changes, from, &next)?;
    let delta = wit_site::ChangeDelta {
        changes,
        comments,
        next,
        more: took.more || waits(ended && comments_ended, gave, on),
    };
    let later = took.waits || stays || !place.later.is_empty();
    Ok((delta, held, later))
}

/// What a pass knows where it comes to the changes from forks.
struct Forks<'a> {
    /// The comments of the pass.
    comments: &'a [Entry<(u64, wit_site::Comment)>],
    /// Whether the lists are read to their end.
    over: bool,
    /// Whether the ones that waited may be asked for by their numbers.
    by_number: bool,
    /// What the answer gives at most.
    bound: usize,
    /// Whether the comments are still to be read. A change that gets no
    /// question before them may get one after.
    first: bool,
    /// Whether it is the second pass of its call.
    again: bool,
}

/// A change from a fork whose links a pass may ask for: its place among the
/// entries where the list of the pass gave it, None where it waited by its
/// number.
struct Fork {
    later: Later,
    entry: Option<usize>,
}

/// Where something stands in an answer: its time, whether it is a comment, and
/// its number.
type Stand = (i64, bool, u64);

/// The time at which one that waited stands in an answer: before all others.
const WAITED: i64 = i64::MIN;

impl Fork {
    /// Whether the answer has room for it beside what it `holds`: for one of
    /// the list, beside what stands before it, and for one that waited beside
    /// all of it, or in one of the places kept for those ([`SHARE`]).
    fn has_room(
        &self,
        entries: &[Entry<wit_site::ChangeDigest>],
        holds: &[(Stand, usize)],
        bound: usize,
    ) -> bool {
        let (before, takes) = self
            .entry
            .and_then(|n| entries.get(n))
            .map_or((None, 0), |entry| {
                (Some((entry.at, false, entry.id)), entry.room)
            });
        let own = holds
            .iter()
            .filter(|(at, _)| before.is_none_or(|before| *at < before));
        let (count, room) = own.fold((0, 0), |(count, room), (_, one)| (count + 1, room + one));
        let waited = holds.iter().filter(|(at, _)| at.0 == WAITED).count();
        let kept = before.is_none() && waited < ASKS_MAX.min(bound / SHARE);
        (count < bound || kept) && (count == 0 || room + takes <= LIST_ROOM)
    }

    /// Whether its links can be asked for with so many `questions`, at a cost
    /// of no more than `left`.
    fn has_questions(&self, questions: usize, left: usize) -> bool {
        let needs = self.later.needs().unwrap_or(1);
        needs <= questions && needs + usize::from(self.entry.is_none()) <= left
    }
}

/// Asks for the links of the changes from forks, with the questions that the
/// lists and the changes of the repository left. It takes nothing from them,
/// and no failure of it fails the call.
///
/// A change that the list gave stands in its place among the entries where it
/// is whole now. Every other leaves no value there, so the list goes on past
/// it, and waits by its number in the place. The ones that waited before are
/// asked for by their numbers in every call that has questions left, and given
/// beside the entries, before them. One that was touched since is left to the
/// list, which gives it in its newer state, so no older one comes last. No
/// change is given with links that were not all read.
///
/// The one that needs the fewest questions goes first, and among equals the
/// one that stands first in the place; for the one that waits the longest see
/// [`TURN`]. One asked for [`TRIES`] times is left out, and so is one that
/// [`PASSED_MAX`] calls had no question for; the log names each. A question
/// without an answer that ends those of the call is a try of the changes of
/// the list behind it too. Where a call that has nothing else to give has no
/// room for any question, that is a try of the first. An answer that is of no
/// change, a sign-in that is over or a limit with its time, is the last
/// question and no try: the place keeps what it has, and the next read of the
/// list meets the answer and says it.
fn forks_asked<A: Ask>(
    host: &mut A,
    walk: &mut Walk,
    place: &mut Place,
    read: &mut ChangesRead,
    entries: &mut [Entry<wit_site::ChangeDigest>],
    of: Forks,
) -> Vec<wit_site::ChangeDigest> {
    let reached = entries.iter().take_while(|entry| !entry.waits).count();
    let listed: BTreeSet<u64> = entries.iter().map(|entry| entry.id).collect();
    let kept = std::mem::take(&mut place.later);
    walk.links.waited(kept.iter().map(|one| one.number));
    let turn = kept.iter().map(|one| one.turn()).max().unwrap_or(0);
    let kept = kept.into_iter().map(|one| one.at_turn(0));
    // The ones that the list gives again are the list's to give.
    let (stay, kept): (Vec<Later>, Vec<Later>) = kept.partition(|one| listed.contains(&one.number));
    let waited = kept.into_iter().map(|later| Fork { later, entry: None });
    let mut pool: Vec<Fork> = waited.collect();
    let mut links = std::mem::take(&mut walk.links);
    // What the answer holds, by its place in it, and the room each takes.
    let mut holds: Vec<(Stand, usize)> = Vec::new();
    for (at, entry) in entries.iter_mut().enumerate().take(reached) {
        let Some(change) = entry.value.as_mut() else {
            continue;
        };
        if !left_out(change) {
            holds.push(((entry.at, false, entry.id), entry.room));
            continue;
        }
        let needs = InOrder::asks(change);
        if needs > 0 {
            let later = Later::new(entry.id, needs);
            let entry = Some(at);
            pool.push(Fork { later, entry });
            continue;
        }
        // Never read whole, which takes no question to say.
        let _ = links.settle_in_order(&mut Costed { host, walk }, change, Some(0), false);
        (entry.value, entry.room) = (None, 0);
    }
    let written = of.comments.iter().filter(|entry| entry.value.is_some());
    holds.extend(written.map(|entry| ((entry.at, true, entry.id), entry.room)));

    let (mut found, mut later, mut tried) = (Vec::new(), Vec::new(), Vec::new());
    let mut asked = false;
    let longest = turn + 1 >= TURN;
    // A call that has nothing else to give takes the time of an ordinary one
    // for the first of them, where the calls before it left it its share.
    let idle = of.over && holds.is_empty() && pool.iter().all(|one| one.entry.is_none());
    let most = match idle && walk.enough >= ENOUGH {
        true => ORDINARY,
        false => walk.enough,
    };
    while !links.limited() {
        let left = if asked { walk.enough } else { most }.saturating_sub(walk.cost);
        let fits = |one: &Fork| {
            (one.entry.is_some() || of.by_number)
                && one.has_room(entries, &holds, of.bound)
                && one.has_questions(links.left(), left)
        };
        let able = pool.iter().enumerate().filter(|(_, one)| fits(one));
        let next = match longest && !asked {
            true => able.max_by_key(|(at, one)| (one.later.passed(), std::cmp::Reverse(*at))),
            false => able.min_by_key(|(at, one)| (one.later.weight(), *at)),
        };
        let Some(at) = next.map(|(at, _)| at) else {
            break;
        };
        asked = true;
        let Fork { later: one, entry } = pool.remove(at);
        let mut costed = Costed { host, walk };
        let listed = entry.map(|n| &mut entries[n]);
        let came = match listed {
            Some(Entry {
                value: Some(change),
                room,
                at,
                id,
                ..
            }) => {
                let came = linked(&mut costed, &mut links, change);
                if matches!(came, Again::Listed) {
                    *room = held(change);
                    holds.push(((*at, false, *id), *room));
                }
                came
            }
            Some(_) => Again::Over,
            None => once_more(&mut costed, &mut links, place.items.as_ref(), one, left),
        };
        match came {
            Again::Listed | Again::Over => {}
            Again::Whole(change) => {
                let takes = held(&*change);
                let room: usize = holds.iter().map(|(_, room)| room).sum();
                if room > 0 && room + takes > LIST_ROOM {
                    later.push(one);
                } else {
                    holds.push(((WAITED, false, one.number), takes));
                    found.push(*change);
                }
            }
            Again::Tried => tried.push(one.tried_again()),
            Again::Needs(needs) => later.push(one.needing(needs)),
            Again::Stays => tried.push(one),
            Again::Limited => {
                pool.insert(at, Fork { later: one, entry });
            }
            Again::Failed(why) => tried.extend(without_answer(&mut links, one, why)),
        }
    }
    if of.first {
        // The others keep their note, and are met behind the comments.
        let waits: BTreeSet<usize> = pool.iter().filter_map(|one| one.entry).collect();
        for (at, entry) in entries.iter_mut().enumerate().take(reached) {
            if !waits.contains(&at) && entry.value.as_ref().is_some_and(marked) {
                (entry.value, entry.room) = (None, 0);
            }
        }
        later.extend(tried);
        read.later = later;
        walk.links = links;
        return found;
    }
    // The answer ends before the first one it has no room for, which the list
    // gives again with all that stands behind it.
    let full = |one: &&Fork| !one.has_room(entries, &holds, of.bound);
    let stop = pool.iter().filter(full).filter_map(|one| one.entry).min();
    if let Some(entry) = stop.and_then(|n| entries.get_mut(n)) {
        entry.waits = true;
    }
    pool.retain(|one| one.entry.is_none_or(|n| stop.is_none_or(|stop| n < stop)));
    // The ones that got no question.
    let limited = links.limited();
    let left = most.saturating_sub(walk.cost);
    let none_asked = !asked && idle && links.left() == ASKS_MAX;
    for (n, fork) in pool.into_iter().enumerate() {
        let room = fork.has_room(entries, &holds, of.bound);
        let short = room && !fork.has_questions(links.left(), left);
        let Fork { later: one, entry } = fork;
        let why = match entry {
            Some(_) => links.ended(),
            None => (n == 0 && none_asked && short).then_some(Why::Time),
        };
        // Before the end of the lists only the changes of the repository can
        // have taken the questions of one that waited.
        let passed = short && (of.over || entry.is_some() || links.left() < one.weight());
        if limited {
            later.push(one);
        } else if let Some(why) = why {
            tried.extend(without_answer(&mut links, one, why));
        } else if of.again || !passed {
            later.push(one);
        } else if one.passed() + 1 < PASSED_MAX {
            if entry.is_some() {
                links.short(one.number, Why::Spent, Fate::Later);
            }
            later.push(one.passed_again());
        } else {
            links.short(one.number, Why::Passed, Fate::Out);
        }
    }
    walk.links = links;
    for entry in entries.iter_mut().take(reached) {
        if entry.value.as_ref().is_some_and(marked) {
            (entry.value, entry.room) = (None, 0);
        }
    }
    read.turn = match asked && !limited {
        true if longest => 0,
        true => turn + 1,
        false => turn,
    };
    later.extend(tried);
    let (new, waits): (Vec<Later>, Vec<Later>) = later
        .into_iter()
        .partition(|one| listed.contains(&one.number));
    read.later.extend(new);
    place.later = waits;
    place.later.extend(stay);
    found
}

/// One more try of a change that had no answer, None where that was the last.
fn without_answer(links: &mut InOrder, one: Later, why: Why) -> Option<Later> {
    let one = one.tried_again();
    let more = one.tried() < TRIES;
    let fate = if more { Fate::Later } else { Fate::Out };
    links.short(one.number, why, fate);
    more.then_some(one)
}

/// Leaves changes out of a place that has `too_many` of them: the ones that
/// need the most questions first, and among equals the last. The log names
/// every one.
fn leave_out(place: &mut Place, walk: &mut Walk, why: Why, too_many: impl Fn(&Place) -> bool) {
    let turn = place.later.first().map_or(0, |one| one.turn());
    while too_many(place) {
        let all = place.later.iter().enumerate();
        let most = all.max_by_key(|(at, one)| (one.weight(), *at));
        let Some(at) = most.map(|(at, _)| at) else {
            return;
        };
        let one = place.later.remove(at);
        if let Some(first) = place.later.first_mut() {
            *first = first.at_turn(turn);
        }
        walk.links.short(one.number, why, Fate::Out);
    }
}

/// What came of asking for one change again.
enum Again {
    /// It is whole.
    Whole(Box<wit_site::ChangeDigest>),
    /// It is whole where the list gave it.
    Listed,
    /// It needs so many questions, more than the call has left.
    Needs(usize),
    /// The answer is of no change, and the last one of the call.
    Limited,
    /// It is not to be asked for again: it is gone, or too large, which the
    /// log says.
    Over,
    /// It stays to be asked for, and this was no try.
    Stays,
    /// Its links had no answer, which the log says already.
    Tried,
    /// It had no answer.
    Failed(Why),
}

impl Again {
    /// What a question without an answer makes of it, `why` where that is of
    /// the change.
    fn of(why: Option<Why>) -> Self {
        why.map_or(Again::Limited, Again::Failed)
    }
}

/// Asks for the links of a change that the list gave.
fn linked<A: Ask>(
    host: &mut Costed<'_, A>,
    links: &mut InOrder,
    change: &mut wit_site::ChangeDigest,
) -> Again {
    let beside = host.walk.enough.saturating_sub(host.walk.cost);
    match links.settle_in_order(host, change, Some(beside), true) {
        Ok(Fate::Whole) => Again::Listed,
        Ok(Fate::Out) => Again::Over,
        Ok(Fate::Later) => Again::Tried,
        Ok(Fate::Waits) => Again::Failed(Why::Fault),
        Err(outcome) => Again::of(links.unasked(&outcome)),
    }
}

/// Asks for one change by its number, and for its links, at a cost of no more
/// than `left`.
fn once_more<A: Ask>(
    host: &mut Costed<'_, A>,
    links: &mut InOrder,
    mark: Option<&Mark>,
    one: Later,
    left: usize,
) -> Again {
    let most = host.walk.cost + left;
    let mut words = call(Vec::new());
    words
        .variables
        .push(("number".to_string(), one.number.to_string()));
    let answer = match host.ask(DELTA_CHANGE, words) {
        Ok(answer) => answer,
        Err(outcome) => return Again::of(links.unasked(&outcome)),
    };
    let slot = reads_graphql::pulls_by_number_bodies(&answer.body)
        .ok()
        .and_then(|(_, slots)| slots.into_iter().next());
    let mut change = match slot {
        Some(Slot::NotFound) => return Again::Over,
        Some(Slot::Node(number, Ok(change))) if number == one.number.to_string() => change,
        _ => return Again::Failed(Why::Fault),
    };
    if fresh(mark, change.updated, one.number) {
        return Again::Stays;
    }
    let needs = InOrder::asks(&change);
    if needs > links.left() {
        return Again::Needs(needs);
    }
    let beside = most.saturating_sub(host.walk.cost);
    if needs > beside {
        return Again::Failed(Why::Time);
    }
    let later = one.tried() + 1 < TRIES;
    match links.settle_in_order(host, &mut change, Some(beside), later) {
        Ok(Fate::Whole) => Again::Whole(Box::new(change)),
        Ok(Fate::Out) => Again::Over,
        Ok(Fate::Later) => Again::Tried,
        Ok(Fate::Waits) => Again::Failed(Why::Fault),
        Err(outcome) => Again::of(links.unasked(&outcome)),
    }
}
