//! The issues a change closes, past the first page of them that a list
//! gives beside the change ([`reads_graphql::CLOSING_PAGE`]); where the
//! site counts more, or gives fewer than it counts, the reader notes it on
//! the change ([`noted`]), and once every other request of the read is made,
//! [`read_links`] asks for the links a hundred at a time and either makes
//! the change whole or leaves it marked. A read hands on no marked change:
//! it takes it out ([`marked`]).
//!
//! A change whose branch is in the repository, and one that the caller named
//! by its number, is never left out ([`kept`]): the caller is told of it
//! ([`Settled::cut`]) and answers `Unread(Cut)` in its place. The changes
//! delta alone gives its changes in their order and settles them one by one
//! ([`InOrder`]), with rules of its own. One from a fork
//! may be left out, open, closed or merged, and whoever opened it. A ticket
//! of the board says then that it has more changes, but not where open changes
//! alone are asked for: there, and in every other list, the line in the log is
//! all that says it. So a list by an author can be without a change from a
//! fork, and a ticket can be without the merged change that closed it.
//!
//! In the lists settled whole the questions for links take what the read has
//! left. They are
//! the last requests of a call, [`ASKS_MAX`] at most, none after
//! [`BEFORE_MAX`] requests. The changes that are never left out go first,
//! then those that need the fewest questions. A question that the host ends
//! or refuses, or that the site has no answer for, is the last one, and so is
//! one past a limit of the site that names no time. Then the changes not
//! read are left out and the rest of the list stands. A limit that names its
//! time and a sign-in that is gone fail the read, as on any page.
//!
//! The log has one line of a call, the same word for word as long as the same
//! changes are left out for the same reasons.
//!
//! The pages of one change's links are held together by the site's count and
//! by no link standing twice. Links that moved between two questions while
//! the count stayed can still be missed: nothing the site gives tells it.
//! Answers read to their end that give fewer links than they count are a
//! reason of their own ([`Why::Withheld`]): a link that is null, or counted
//! and in no answer.
//!
//! The pure half (R13): the questions go through the `Ask` seam, and the
//! line for the log is handed to the caller.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Passing, Unread};

use crate::answer_size::held;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_graphql;
use crate::reads_rest::issue::{Answered, Ask};
use crate::routes::{self, Call};

/// The document that gives one change's links, a page after the cursor.
pub const CHANGE_CLOSES: &str = "ChangeCloses";

/// The links a change is read with at most.
pub const LINKS_MAX: u64 = 500;

/// The questions for links one call asks at most.
pub const ASKS_MAX: usize = 5;

/// The requests after which a call asks no question for links.
pub const BEFORE_MAX: usize = 8;

/// The `first` of [`CHANGE_CLOSES`].
const PAGE: usize = 100;

/// The numbers the log names of the changes left out for one reason. Of those
/// that waited ([`InOrder::waited`]), or found no place to wait
/// ([`Why::all_told`]), it names all.
const TOLD_MAX: usize = 5;

/// The labels a list gives of a change.
const LABELS: usize = 100;

/// What a list did not give of a change.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Missing {
    /// Links its page did not give, of so many.
    Links(u64),
    /// The labels past its page.
    Labels,
}

/// The changes not whole that must not be left out, each by its number.
pub type Kept = BTreeSet<String>;

/// The note on a change that its list gave not whole: a last entry of its
/// links that names no project, which no answer of the site reads as.
/// `links` is the site's count of the links where the page did not give them
/// all, `labels` whether there are more labels, and `here` the
/// project the answer answered.
pub fn noted(
    closes: &mut Vec<wit::RefBlueprintNo>,
    links: Option<u64>,
    labels: bool,
    here: Option<u64>,
) {
    let count = match (labels, links) {
        (true, _) => "labels".to_string(),
        (false, Some(total)) => total.to_string(),
        (false, None) => return,
    };
    let here = here.map(|id| id.to_string()).unwrap_or_default();
    closes.push(wit::RefBlueprintNo::Elsewhere(
        wit::RefBlueprintNoElsewhere {
            project: String::new(),
            item: format!("{count} {here}"),
        },
    ));
}

/// The note of a change, where it has one, and the project it names.
fn note(change: &wit::ChangeDigest) -> Option<(Missing, Option<u64>)> {
    let Some(wit::RefBlueprintNo::Elsewhere(last)) = change.closes.last() else {
        return None;
    };
    if !last.project.is_empty() {
        return None;
    }
    let (count, here) = last.item.split_once(' ').unwrap_or((&last.item, ""));
    let missing = count.parse().map_or(Missing::Labels, Missing::Links);
    Some((missing, here.parse().ok()))
}

/// Whether the change is noted as not whole.
pub fn marked(change: &wit::ChangeDigest) -> bool {
    note(change).is_some()
}

/// Whether the change has labels its list did not give.
pub fn labels_missing(change: &wit::ChangeDigest) -> bool {
    matches!(note(change), Some((Missing::Labels, _)))
}

/// Whether a list never leaves the change out: its branch is in the
/// repository. The site's word on the branch decides alone, and it says that
/// the branch is elsewhere also where the fork is gone. An answer without
/// that word is not read at all.
fn kept(change: &wit::ChangeDigest) -> bool {
    !change.from_fork
}

/// Whether the change is left out of a list if it stays as it is: it is not
/// whole and comes from a fork. It takes no place in the bound or the window
/// of the caller then. One that is made whole takes its place after that.
pub fn left_out(change: &wit::ChangeDigest) -> bool {
    marked(change) && !kept(change)
}

/// An asker that counts the requests of its call.
pub struct Counting<'a, A> {
    inner: &'a mut A,
    /// The requests made.
    pub asked: usize,
}

impl<'a, A> Counting<'a, A> {
    /// The asker `inner`, with nothing asked.
    pub fn of(inner: &'a mut A) -> Self {
        Counting { inner, asked: 0 }
    }
}

impl<A: Ask> Ask for Counting<'_, A> {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.asked += 1;
        self.inner.ask(operation, call)
    }

    fn ask_told(&mut self, operation: &str, call: Call) -> (Result<Answered, Outcome>, bool) {
        self.asked += 1;
        self.inner.ask_told(operation, call)
    }
}

/// The read whose changes [`read_links`] settles.
pub struct Read {
    /// The requests of the call before the first question.
    pub before: usize,
    /// Whether the caller named the changes by their numbers.
    pub named: bool,
    /// Whether the read asks for every blueprint its changes close. Then it
    /// takes no more links than its list gave.
    pub each_asked: bool,
    /// The bytes the answer has room for beside what it holds.
    pub room: usize,
    /// How often the answer may give one change, where that is more than it
    /// stands among the changes settled.
    pub copies: usize,
    /// The questions the call has left, [`ASKS_MAX`] at most.
    pub asks: usize,
}

/// What the settling came to: the line for the log, the failure of the
/// read, if it has one, and the changes not whole that must not be left out.
#[derive(Default)]
pub struct Settled {
    pub told: Option<String>,
    pub failed: Option<Outcome>,
    pub cut: Kept,
}

/// Why a change was not read whole.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Why {
    Links,
    Labels,
    EachAsked,
    LongList,
    Spent,
    Time,
    Refused,
    Fault,
    Room,
    /// The site counts more links than it gives.
    Withheld,
    /// The cursor has no room to keep the change.
    Cursor,
    /// As many changes wait as a place keeps.
    Places,
    /// Call after call had no question for it.
    Passed,
}

/// What became of a change that is not whole.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Left {
    /// It is left out.
    Out,
    /// It is not left out: the list ends before it, or the read is cut.
    Stands,
    /// The list goes on, and a later call asks for it.
    Later,
}

impl Why {
    /// Whether the log names every change left out for this. They are at most
    /// the ones one call lists, twelve pages of a hundred, and the ones that
    /// waited before it, so the line stays under twenty thousand bytes.
    fn all_told(self) -> bool {
        matches!(self, Why::Places | Why::Cursor | Why::Passed)
    }

    fn words(self) -> String {
        match self {
            Why::Links => format!("more than {LINKS_MAX} links"),
            Why::Labels => format!("more than {LABELS} labels"),
            Why::EachAsked => "not all links in the list, and this read asks for each".to_string(),
            Why::LongList => {
                format!("no links are asked for after a list of more than {BEFORE_MAX} pages")
            }
            Why::Spent => "the call had no question left for the links".to_string(),
            Why::Time => "the call had no time left for the links".to_string(),
            Why::Refused => "the question for the links was refused".to_string(),
            Why::Fault => "the links could not be read this time".to_string(),
            Why::Room => "the answer has no room for the links".to_string(),
            Why::Withheld => "GitHub counts more links than it gives".to_string(),
            Why::Cursor => "the place of the read has no room to keep them".to_string(),
            Why::Places => "as many from forks wait as the read keeps".to_string(),
            Why::Passed => "no call had a question left for their links".to_string(),
        }
    }
}

/// The changes not whole, by what became of them and by why, in one line:
/// how many, and of each reason the first numbers. Of those left out it names
/// every one that `waited`, beside the first of the others.
fn told(short: &BTreeMap<(Left, Why), Vec<u64>>, waited: &BTreeSet<u64>) -> Option<String> {
    let of = |left: Left| {
        let groups: Vec<_> = short
            .iter()
            .filter(|((l, _), numbers)| *l == left && !numbers.is_empty())
            .collect();
        let count: usize = groups.iter().map(|(_, numbers)| numbers.len()).sum();
        let words: Vec<String> = groups
            .iter()
            .map(|((_, why), numbers)| {
                let most = if why.all_told() {
                    numbers.len()
                } else {
                    TOLD_MAX
                };
                let mut others = 0;
                let named = numbers.iter().filter(|number| {
                    let always = left == Left::Out && waited.contains(number);
                    others += usize::from(!always);
                    always || others <= most
                });
                let first: Vec<String> = named.map(|number| format!("#{number}")).collect();
                let rest = match numbers.len().saturating_sub(first.len()) {
                    0 => String::new(),
                    rest => format!(" and {rest} more"),
                };
                format!("{}: {}{rest}", why.words(), first.join(", "))
            })
            .collect();
        let what = match left {
            Left::Out => "changes left out",
            Left::Stands => "changes not whole, and not left out",
            Left::Later => "changes to be asked for again",
        };
        (count > 0).then(|| format!("{what}: {count} ({})", words.join("; ")))
    };
    let all = [Left::Out, Left::Stands, Left::Later];
    let parts: Vec<String> = all.into_iter().filter_map(of).collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// What became of a change of a list given in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It is whole.
    Whole,
    /// It is left out, and the log names it.
    Out,
    /// It stays as it is, and the list ends before it.
    Waits,
    /// It is from a fork and its question had no answer. The list goes on
    /// without it, and a later call asks for it by its number.
    Later,
}

/// The changes of a list given oldest first, settled one after another. The
/// list may end before one and begin at it the next time, so a change waits
/// where a later call can still make it whole:
///
/// - one past [`LINKS_MAX`] or with more labels than a list gives is never
///   read whole. It is left out, whoever opened it and wherever its branch is;
/// - one that the call has no question for waits. The caller asks for those of
///   the repository first, so one from a fork waits for a later call;
/// - one of the repository that the site counts more links of than it gives
///   ([`Why::Withheld`]) waits as long as the call can move on without it.
///   Then it is asked for twice, since a link can be counted a moment before
///   it is given, and is left out where both answers are the same;
/// - one whose question got no answer waits where its branch is in the
///   repository. One from a fork holds no other: a later call asks for it,
///   as often as the caller lets it, and then it is left out. So it is with
///   one behind a question that ended those of the call.
///
/// A call asks [`ASKS_MAX`] questions at most, which is what one change takes
/// at most, so the first change of a list always has enough of them. The
/// second reading of one withheld alone may take as many again.
pub struct InOrder {
    asks: usize,
    /// Why the last question had no answer, where that ended the questions.
    ended: Option<Why>,
    /// Whether that answer was of no change.
    limited: bool,
    short: BTreeMap<(Left, Why), Vec<u64>>,
    /// The changes that waited before this call.
    waited: BTreeSet<u64>,
}

impl Default for InOrder {
    fn default() -> Self {
        InOrder {
            asks: ASKS_MAX,
            ended: None,
            limited: false,
            short: BTreeMap::new(),
            waited: BTreeSet::new(),
        }
    }
}

impl InOrder {
    /// Notes the changes that waited before this call. The log names each of
    /// them that is left out, whatever the reason.
    pub(crate) fn waited(&mut self, numbers: impl Iterator<Item = u64>) {
        self.waited.extend(numbers);
    }

    /// The questions a change needs to be whole, none where it is whole or
    /// never will be.
    pub fn asks(change: &wit::ChangeDigest) -> usize {
        match One::of(change) {
            Some((_, one)) if one.open() => one.needs(),
            _ => 0,
        }
    }

    /// The questions for links the call has left, none after one that had no
    /// answer for any change.
    pub fn left(&self) -> usize {
        self.asks
    }

    /// Whether the questions ended with an answer that is of no change.
    pub(crate) fn limited(&self) -> bool {
        self.limited
    }

    /// Why no question is left, where an answer ended them all.
    pub(crate) fn ended(&self) -> Option<Why> {
        self.ended
    }

    /// Settles one change. `beside` is the count of questions the call has
    /// room for where it moves on without this change, and None where it
    /// does not: then the change is asked for whatever the call took. `later`
    /// says whether a later call may ask for it again, where it is from a
    /// fork.
    pub fn settle_in_order<A: Ask>(
        &mut self,
        host: &mut A,
        change: &mut wit::ChangeDigest,
        beside: Option<usize>,
        later: bool,
    ) -> Result<Fate, Outcome> {
        let Some((number, mut one)) = One::of(change) else {
            return Ok(match marked(change) {
                true => Fate::Waits,
                false => Fate::Whole,
            });
        };
        if one.open() && one.needs() > beside.unwrap_or(ASKS_MAX).min(self.asks) {
            // Behind a question that ended them all, one from a fork is as one
            // that had no answer itself, and holds the list no more than that.
            return Ok(match self.ended.filter(|_| later && !kept(change)) {
                Some(why) => self.short(number, why, Fate::Later),
                None => self.short(number, Why::Spent, Fate::Waits),
            });
        }
        self.ask_all(host, number, &mut one)?;
        let mut withheld = !kept(change);
        if one.why == Some(Why::Withheld) && kept(change) && beside.is_none() {
            if let Some((_, again)) = One::of(change) {
                let first = std::mem::replace(&mut one, again);
                self.asks = self.asks.max(one.needs());
                self.ask_all(host, number, &mut one)?;
                withheld = first.total == one.total && first.given == one.given;
            }
        }
        let Some(why) = one.why else {
            change.closes = one.closes;
            return Ok(Fate::Whole);
        };
        let fate = match why {
            Why::Links | Why::Labels => Fate::Out,
            Why::Withheld if withheld => Fate::Out,
            _ if kept(change) => Fate::Waits,
            _ if later => Fate::Later,
            _ => Fate::Out,
        };
        Ok(self.short(number, why, fate))
    }

    /// Asks the questions of one change until it is whole or has its reason.
    fn ask_all<A: Ask>(&mut self, host: &mut A, number: u64, one: &mut One) -> Result<(), Outcome> {
        while one.open() {
            if self.asks == 0 {
                one.why = Some(Why::Spent);
                break;
            }
            self.asks -= 1;
            if one.ask_links(host, number)? {
                self.asks = 0;
                self.ended = one.why.or(Some(Why::Spent));
                one.why = self.ended;
            }
        }
        Ok(())
    }

    /// Notes for the log why a change is not whole, and what became of it.
    pub(crate) fn short(&mut self, number: u64, why: Why, fate: Fate) -> Fate {
        let left = match fate {
            Fate::Waits => Left::Stands,
            Fate::Later => Left::Later,
            Fate::Out | Fate::Whole => Left::Out,
        };
        if left == Left::Out {
            // One of an earlier word of this call is not to come any more.
            let later = |(left, _): &(Left, Why)| *left == Left::Later;
            for (_, numbers) in self.short.iter_mut().filter(|(of, _)| later(of)) {
                numbers.retain(|one| *one != number);
            }
        }
        let of = self.short.entry((left, why)).or_default();
        if !of.contains(&number) {
            of.push(number);
        }
        fate
    }

    /// Why a question for a change has no answer, and None where that says
    /// nothing of the change: its site tells no one, or no one now. Past that,
    /// and past an answer that is the last of the call, there is no question
    /// left.
    pub(crate) fn unasked(&mut self, outcome: &Outcome) -> Option<Why> {
        let of_all = matches!(outcome, Outcome::SignedOut | Outcome::Spent { .. });
        let (why, last) = unanswered(outcome);
        if last || of_all {
            (self.asks, self.ended) = (0, Some(why));
        }
        self.limited |= of_all;
        (!of_all).then_some(why)
    }

    /// The line for the log.
    pub fn told(&self) -> Option<String> {
        told(&self.short, &self.waited)
    }
}

/// One change on its way to be whole.
struct One {
    change: wit::ChangeDigest,
    here: Option<u64>,
    copies: usize,
    /// The site's count: the list's, and past the first answer that one's.
    total: u64,
    closes: Vec<wit::RefBlueprintNo>,
    /// The links that were null.
    nulls: u64,
    /// The links given, each by its project and number.
    given: BTreeSet<(String, String)>,
    cursors: BTreeSet<String>,
    cursor: Option<String>,
    asked: bool,
    whole: bool,
    why: Option<Why>,
}

impl One {
    /// The change with its number, None where it is whole. One too large to
    /// be read whole has its reason already.
    fn of(change: &wit::ChangeDigest) -> Option<(u64, One)> {
        let (missing, here) = note(change)?;
        let number = change.no.parse::<u64>().ok()?;
        let (total, why) = match missing {
            Missing::Labels => (0, Some(Why::Labels)),
            Missing::Links(total) if total > LINKS_MAX => (total, Some(Why::Links)),
            Missing::Links(total) => (total, None),
        };
        let one = One {
            change: change.clone(),
            here,
            copies: 0,
            total,
            closes: Vec::new(),
            nulls: 0,
            given: BTreeSet::new(),
            cursors: BTreeSet::new(),
            cursor: None,
            asked: false,
            whole: false,
            why,
        };
        Some((number, one))
    }

    /// Asks its next question, and says whether that is the last one of the
    /// call. An answer that makes it not whole is its reason; a sign-in that
    /// is gone and a limit that names its time are the failure of the read.
    fn ask_links<A: Ask>(&mut self, host: &mut A, number: u64) -> Result<bool, Outcome> {
        let (took, last) = match host.ask(CHANGE_CLOSES, question(number, self.cursor.as_deref())) {
            Ok(answer) => {
                let page = page_of(&answer.body).ok_or(Why::Fault);
                (page.and_then(|page| self.take(number, page)), false)
            }
            Err(outcome @ (Outcome::SignedOut | Outcome::Spent { .. })) => return Err(outcome),
            Err(outcome) => {
                let (why, last) = unanswered(&outcome);
                (Err(why), last)
            }
        };
        if let Err(why) = took {
            self.why = Some(why);
        }
        Ok(last)
    }

    /// Whether its links are still to be asked.
    fn open(&self) -> bool {
        !self.whole && self.why.is_none()
    }

    /// The links its answers held, the null ones among them.
    fn held(&self) -> u64 {
        self.closes.len() as u64 + self.nulls
    }

    /// The questions it still needs.
    fn needs(&self) -> usize {
        let left = self.total.saturating_sub(self.held());
        usize::try_from(left.div_ceil(PAGE as u64)).unwrap_or(usize::MAX)
    }

    /// Takes one answer in: more to ask, whole, or why it will not be.
    fn take(&mut self, number: u64, page: Page) -> Result<(), Why> {
        let same = self.here.is_none_or(|here| here == page.here) && page.number == number;
        if !same || (self.asked && self.total != page.total) {
            return Err(Why::Fault);
        }
        (self.asked, self.total) = (true, page.total);
        if self.total > LINKS_MAX {
            return Err(Why::Links);
        }
        let empty = page.closes.is_empty() && page.nulls == 0;
        for link in &page.closes {
            if !self.given.insert(named_link(link)) {
                return Err(Why::Fault);
            }
        }
        self.closes.extend(page.closes);
        self.nulls += page.nulls;
        if !page.more {
            self.whole = self.closes.len() as u64 == self.total;
            return match self.held() <= self.total {
                _ if self.whole => Ok(()),
                true => Err(Why::Withheld),
                false => Err(Why::Fault),
            };
        }
        let next = page.cursor.ok_or(Why::Fault)?;
        if empty
            || self.held() >= self.total
            || routes::check_value("cursor", &next).is_err()
            || !self.cursors.insert(next.clone())
        {
            return Err(Why::Fault);
        }
        self.cursor = Some(next);
        Ok(())
    }
}

/// The project and the number of a link; one of this project names none.
fn named_link(link: &wit::RefBlueprintNo) -> (String, String) {
    match link {
        wit::RefBlueprintNo::Here(number) => (String::new(), number.clone()),
        wit::RefBlueprintNo::Elsewhere(other) => (other.project.clone(), other.item.clone()),
    }
}

/// Reads the links the lists did not give of `changes`, which are all the
/// changes the answer would give, one that stands in several places in each
/// of them. A change made whole has its links and no note; every other
/// keeps its note. The order of the questions is the module's own word.
pub fn read_links<A: Ask>(
    host: &mut A,
    changes: Vec<&mut wit::ChangeDigest>,
    read: Read,
) -> Settled {
    let mut settled = Settled::default();
    let mut all: BTreeMap<u64, One> = BTreeMap::new();
    for change in &changes {
        let Some((number, mut one)) = One::of(change) else {
            continue;
        };
        one.why = one.why.or(match read.each_asked {
            true => Some(Why::EachAsked),
            false => (read.before > BEFORE_MAX).then_some(Why::LongList),
        });
        all.entry(number).or_insert(one).copies += 1;
    }
    if all.is_empty() {
        return settled;
    }
    let kept = |one: &One| read.named || kept(&one.change);
    let mut room = read.room;
    let mut asks = read.asks.min(ASKS_MAX);
    // Why the changes still open at the end were not read.
    let mut ended = Why::Spent;
    while asks > 0 {
        let next = all
            .iter_mut()
            .filter(|(_, one)| one.open())
            .min_by_key(|(number, one)| (!kept(one), one.needs(), **number));
        let Some((number, one)) = next else {
            break;
        };
        if one.needs() > asks {
            one.why = Some(Why::Spent);
            continue;
        }
        asks -= 1;
        match one.ask_links(host, *number) {
            Ok(true) => (asks, ended) = (0, one.why.unwrap_or(ended)),
            Ok(false) => {}
            Err(outcome) => {
                settled.failed = Some(outcome);
                return settled;
            }
        }
        if one.whole {
            let before = held(&one.change);
            one.change.closes = std::mem::take(&mut one.closes);
            let more = held(&one.change).saturating_sub(before);
            let more = more.saturating_mul(one.copies.max(read.copies));
            match room.checked_sub(more) {
                Some(left) => room = left,
                None => (one.whole, one.why) = (false, Some(Why::Room)),
            }
        }
    }
    let mut short: BTreeMap<(Left, Why), Vec<u64>> = BTreeMap::new();
    for (number, one) in all.iter().filter(|(_, one)| !one.whole) {
        let kept = kept(one);
        let why = one.why.unwrap_or(ended);
        let left = if kept { Left::Stands } else { Left::Out };
        short.entry((left, why)).or_default().push(*number);
        if kept {
            settled.cut.insert(one.change.no.clone());
        }
    }
    settled.told = told(&short, &BTreeSet::new());
    for change in changes {
        let one = change.no.parse::<u64>().ok().and_then(|no| all.get(&no));
        if let Some(one) = one.filter(|one| one.whole) {
            change.closes.clone_from(&one.change.closes);
        }
    }
    settled
}

/// Why a question for links has no answer, and whether it is the last one
/// of the call: the host's count or time at its end, a host that does not
/// know the question, and a site that is not there or past a limit that
/// names no time. Every other answer is of the one change alone.
pub(crate) fn unanswered(outcome: &Outcome) -> (Why, bool) {
    match outcome {
        Outcome::Unread(Unread::Cut) => (Why::Spent, true),
        Outcome::Unavailable {
            why: Passing::Timeout,
            ..
        } => (Why::Time, true),
        Outcome::Refused(_) | Outcome::Forbidden => (Why::Refused, true),
        Outcome::Unavailable { .. } => (Why::Fault, true),
        _ => (Why::Fault, false),
    }
}

/// The words of one question: the number, and past the first page the
/// cursor the page before answered.
fn question(number: u64, cursor: Option<&str>) -> Call {
    let mut variables = vec![("number".to_string(), number.to_string())];
    if let Some(cursor) = cursor {
        variables.push(("after".to_string(), cursor.to_string()));
    }
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    }
}

/// One answer of [`CHANGE_CLOSES`].
struct Page {
    here: u64,
    number: u64,
    total: u64,
    more: bool,
    cursor: Option<String>,
    closes: Vec<wit::RefBlueprintNo>,
    /// The links of the page that were null.
    nulls: u64,
}

/// The answer read, None where it does not parse as its document.
fn page_of(body: &[u8]) -> Option<Page> {
    let answer = reads_graphql::data(body)?;
    let id = |of: &Value| of.get("databaseId").and_then(Value::as_u64);
    let repository = answer.get("repository")?;
    let here = id(repository)?;
    let change = repository.get("pullRequest")?;
    let links = change.get("closingIssuesReferences")?;
    let info = links.get("pageInfo")?;
    let nodes = links.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > PAGE {
        return None;
    }
    let given = nodes.iter().filter(|node| !node.is_null());
    let closes: Vec<_> = given
        .map(|node| reads_graphql::closes_of(node, Some(here)))
        .collect::<Option<_>>()?;
    Some(Page {
        here,
        number: change.get("number").and_then(Value::as_u64)?,
        total: links.get("totalCount").and_then(Value::as_u64)?,
        more: info.get("hasNextPage").and_then(Value::as_bool)?,
        cursor: match info.get("endCursor") {
            None | Some(Value::Null) => None,
            Some(cursor) => Some(cursor.as_str()?.to_string()),
        },
        nulls: (nodes.len() - closes.len()) as u64,
        closes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Change `number` from a fork, noted as of `total` links.
    fn short(number: u64, total: u64) -> wit::ChangeDigest {
        let mut closes = vec![wit::RefBlueprintNo::Here("1".to_string())];
        noted(&mut closes, Some(total), false, Some(7));
        wit::ChangeDigest {
            no: number.to_string(),
            title: "Change".to_string(),
            state: wit::ChangeState::Open,
            head: "h".to_string(),
            head_commit: String::new(),
            base: "main".to_string(),
            base_commit: String::new(),
            author: None,
            author_relation: None,
            from_fork: true,
            draft: false,
            merge_state: wit::Mergeable::Unknown,
            marks: Vec::new(),
            closes,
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

    /// The site's answer of sixty links of the change asked.
    fn sixty(_: &str, call: Call) -> Result<Answered, Outcome> {
        let number: u64 = call.variables[0].1.parse().expect("a number");
        let nodes: Vec<_> = (1..=60)
            .map(|n| {
                serde_json::json!({"number": 1000 + n,
                    "repository": {"databaseId": 7, "nameWithOwner": "acme/widget"}})
            })
            .collect();
        let body = serde_json::json!({"data": {"repository":
            {"databaseId": 7, "pullRequest": {"number": number, "closingIssuesReferences": {
                "totalCount": 60, "nodes": nodes,
                "pageInfo": {"hasNextPage": false, "endCursor": null}}}}}});
        Ok(Answered {
            headers: Vec::new(),
            body: body.to_string().into_bytes(),
        })
    }

    /// The links are given as far as the answer has room for them, in every
    /// place a change stands in: past it the change is left out, and the
    /// others keep theirs.
    #[test]
    fn the_links_take_the_room_the_answer_has_left() {
        let mut one = short(1, 60);
        let before = held(&one);
        let read = |room, copies| Read {
            before: 1,
            named: false,
            each_asked: false,
            room,
            copies,
            asks: ASKS_MAX,
        };
        read_links(&mut sixty, vec![&mut one], read(LINKS, 1));
        assert_eq!((one.closes.len(), marked(&one)), (60, false));
        let takes = held(&one) - before;
        for (places, copies, room, whole) in [
            (1, 1, takes, true),
            (1, 1, takes - 1, false),
            (3, 1, 3 * takes, true),
            (3, 1, 3 * takes - 1, false),
            (1, 3, 3 * takes - 1, false),
        ] {
            let mut changes = vec![short(1, 60); places];
            let settled = read_links(&mut sixty, changes.iter_mut().collect(), read(room, copies));
            assert!(changes.iter().all(|change| marked(change) != whole));
            assert_eq!(
                (settled.told.is_some(), settled.failed, settled.cut),
                (!whole, None, Kept::new())
            );
        }
        // The second of two has no room beside the first.
        let mut two = [short(1, 60), short(2, 60)];
        read_links(&mut sixty, two.iter_mut().collect(), read(takes, 1));
        assert_eq!([marked(&two[0]), marked(&two[1])], [false, true]);
    }

    /// A change not whole is told as not to be left out where its branch is in
    /// the repository or it was named by its number, in every state and
    /// whoever opened it; and only there.
    #[test]
    fn a_change_of_the_repository_and_a_named_one_are_never_left_out() {
        let states = [
            wit::ChangeState::Open,
            wit::ChangeState::Closed(wit::ChangeStateClosed { at: 1 }),
            wit::ChangeState::Merged(wit::ChangeStateMerged {
                at: 1,
                by: None,
                commit: None,
            }),
        ];
        for state in states {
            for (from_fork, named) in [(true, false), (true, true), (false, false), (false, true)] {
                let mut one = short(1, LINKS_MAX + 1);
                (one.from_fork, one.state) = (from_fork, state.clone());
                let read = Read {
                    before: 1,
                    named,
                    each_asked: false,
                    room: LINKS,
                    copies: 1,
                    asks: ASKS_MAX,
                };
                let settled = read_links(&mut sixty, vec![&mut one], read);
                let kept = !from_fork || named;
                assert_eq!(settled.cut.contains("1"), kept, "{from_fork}, {named}");
            }
        }
    }

    /// The same changes in another order, and read a second time, give the
    /// same line: the numbers rise and the reasons keep their order.
    #[test]
    fn the_line_for_the_log_is_the_same_in_every_order() {
        let of = |order: &[u64]| {
            let mut changes: Vec<_> = order
                .iter()
                .map(|n| {
                    let links = if n % 2 == 0 { LINKS_MAX + 1 } else { 60 };
                    let mut change = short(*n, links);
                    change.from_fork = n % 3 != 0;
                    change
                })
                .collect();
            let read = Read {
                before: 1,
                named: false,
                each_asked: false,
                room: LINKS,
                copies: 1,
                asks: ASKS_MAX,
            };
            read_links(&mut sixty, changes.iter_mut().collect(), read).told
        };
        let rising: Vec<u64> = (1..=18).collect();
        let falling: Vec<u64> = rising.iter().rev().copied().collect();
        let turned: Vec<u64> = (0..18).map(|n| 1 + (7 * n + 5) % 18).collect();
        let line = of(&rising).expect("a line");
        assert_eq!(
            line,
            "changes left out: 10 (more than 500 links: #2, #4, #8, #10, #14 and 1 more; \
             the call had no question left for the links: #7, #11, #13, #17); \
             changes not whole, and not left out: 3 (more than 500 links: #6, #12, #18)"
        );
        for order in [&rising, &falling, &turned] {
            assert_eq!(of(order).as_ref(), Some(&line), "{order:?}");
        }
    }

    /// Room enough for any links.
    const LINKS: usize = 1_000_000;
}
