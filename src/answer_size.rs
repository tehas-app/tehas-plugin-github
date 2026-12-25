//! The room an answer takes where the host reads it and writes it on, and
//! what of a list it has no room for. The host writes a value as its
//! fields by name, each text whole and as often as it stands in the value,
//! so every field counts here: its name, its texts and its lists. The
//! count is never under what the host writes; a field added to a counted
//! record does not compile until it is counted.

use std::cmp::Reverse;

use crate::bindings::tehas::adapter::outcome as w;

/// The room of the edit histories asked together, in bytes. Every socket
/// that serves the blueprints can ask them, the MCP server's and the
/// agent's too, and those take an answer in one frame of 1,048,576. The
/// difference is left to the words the host puts around the answer. A
/// history that has no room is the cut of its own item ([`outgrown`]).
pub const ANSWER_ROOM: usize = 1_000_000;

/// The room of the open work and of a list of changes, in bytes. The host
/// gives the dispatcher, a cycle and the console a whole answer of
/// 16,777,216, and it lifts 22,369,621 of one, its texts and the places of
/// its lists ([`held`]). The room is under both, and the difference is
/// left to the words the host puts around the answer. In the open work an
/// issue that has no room is the cut of its own item ([`outgrown`]); a
/// list of changes past it is cut.
pub const LIST_ROOM: usize = 16_000_000;

/// The room of an item that is its own cut: its number and that word.
pub const CUT_ROOM: usize = 64;

/// The room of a value of the world as the host writes it.
pub trait Room {
    /// Its bytes, never too few.
    fn room(&self) -> usize;

    /// What the host counts of it as it lifts it, beside the value itself:
    /// the bytes of its texts, and a place for every item of its lists.
    fn lifted(&self) -> usize {
        0
    }
}

/// The bytes of one place of a list in the host, whose words are of eight
/// bytes: never more than twice what the place takes in the component.
const fn place<T>() -> usize {
    size_of::<T>() * (8 / size_of::<usize>())
}

/// The room an item of a list is held to: the bytes the host writes, or
/// four fifths of what it lifts where that is more, as it is for an item of
/// many short parts. So a list inside [`LIST_ROOM`] is inside what the
/// host lifts of an answer too.
pub fn held<T: Room>(item: &T) -> usize {
    item.room().max((place::<T>() + item.lifted()) / 5 * 4)
}

/// The head of a number, or of a text or a list by its length.
fn head(of: u64) -> usize {
    match of {
        0..=23 => 1,
        24..=0xff => 2,
        0x100..=0xffff => 3,
        0x1_0000..=0xffff_ffff => 5,
        _ => 9,
    }
}

/// One word of an enumeration.
const WORD: usize = 18;

/// A word with a value of its own beside it, both named.
const TAGGED: usize = WORD + 12;

impl Room for String {
    fn room(&self) -> usize {
        head(self.len() as u64) + self.len()
    }

    fn lifted(&self) -> usize {
        self.len()
    }
}

impl Room for bool {
    fn room(&self) -> usize {
        1
    }
}

impl Room for u32 {
    fn room(&self) -> usize {
        head(u64::from(*self))
    }
}

impl Room for i64 {
    fn room(&self) -> usize {
        head(self.unsigned_abs())
    }
}

impl<T: Room> Room for Option<T> {
    fn room(&self) -> usize {
        self.as_ref().map_or(1, Room::room)
    }

    fn lifted(&self) -> usize {
        self.as_ref().map_or(0, Room::lifted)
    }
}

impl<T: Room> Room for Vec<T> {
    fn room(&self) -> usize {
        head(self.len() as u64) + self.iter().map(Room::room).sum::<usize>()
    }

    fn lifted(&self) -> usize {
        self.len() * place::<T>() + self.iter().map(Room::lifted).sum::<usize>()
    }
}

impl Room for (String, String) {
    fn room(&self) -> usize {
        1 + self.0.room() + self.1.room()
    }

    fn lifted(&self) -> usize {
        self.0.lifted() + self.1.lifted()
    }
}

/// A record is its fields, each after its name.
macro_rules! records {
    ($($record:ident { $($field:ident),* $(,)? })*) => {$(
        impl Room for w::$record {
            fn room(&self) -> usize {
                let Self { $($field),* } = self;
                2 $(+ 1 + stringify!($field).len() + $field.room())*
            }

            fn lifted(&self) -> usize {
                let Self { $($field),* } = self;
                0 $(+ $field.lifted())*
            }
        }
    )*};
}

/// A choice is its word, and beside it what the word holds.
macro_rules! choices {
    ($($choice:ident { $($holding:ident),* } or { $($bare:ident),* })*) => {$(
        impl Room for w::$choice {
            fn room(&self) -> usize {
                match self {
                    $(Self::$holding(held) => TAGGED + held.room(),)*
                    $(Self::$bare => WORD,)*
                }
            }

            fn lifted(&self) -> usize {
                match self {
                    $(Self::$holding(held) => held.lifted(),)*
                    $(Self::$bare => 0,)*
                }
            }
        }
    )*};
}

macro_rules! words {
    ($($word:ident),* $(,)?) => {$(
        impl Room for w::$word {
            fn room(&self) -> usize {
                WORD
            }
        }
    )*};
}

records! {
    Account { realm, login, id, kind }
    Blocker { on, state }
    Blueprint {
        no, title, body, raw, open, author, author_relation, editor, created, edited,
        revision, markers, comments, link
    }
    ChangeDigest {
        no, title, state, head, head_commit, base, base_commit, author, author_relation,
        from_fork, draft, merge_state, marks, closes, says_closes, size, body, created,
        updated, edited, editor, link
    }
    ChangeStateClosed { at }
    ChangeStateMerged { at, by, commit }
    CloserChange { no, merged }
    CloserChangeElsewhere { project, item, link }
    Comment { id, author, editor, created, edited, body, markers, revision, raw, link }
    Edit { by, at, after, markers }
    FinishMarker { blueprint, result, by_poll }
    HappenedClosed { reason, closer }
    HappenedRetitled { from, to }
    LastAttemptMarker { base, note }
    MarkHeld { mark, id, created }
    MarkerBare { kind, read }
    MarkerBlocked { by }
    MarkerDeclined { question }
    MarkerLink { blueprint, remove }
    MarkerProject { name, key, fields }
    MarkerQuestion { kind, blueprint, turn }
    MarkerUnreadable { kind }
    MillwrightMarker { blueprint, action }
    ParkMarker { blueprint, step, kind, provider, sig }
    Part { key, open, title, link }
    RefBlueprintNoElsewhere { project, item }
    RefChangeNoElsewhere { project, item }
    RefItemElsewhere { project, item }
    RefTicketKeyElsewhere { project, item }
    Size { files, added, deleted }
    TargetName { id, title, open, due }
    Ticket {
        digest, text, raw, closed, closer, parts, blockers, assignees, markers,
        mentioned_by, history
    }
    TicketDigest {
        key, title, state, kind, priority, marks, labels, marks_held, target, author,
        author_relation, parent, stable_id, url, parent_stable_id, created, updated,
        revision, link
    }
    TicketEvent { what, by, at, mark_id, event_id }
    TookChangeDigest { items, more }
    TookComment { items, more }
    TookTicketEvent { items, more }
    WorkItem { ticket, notes, blueprints, changes }
}

choices! {
    ChangeState { Merged, Closed } or { Open }
    CloseReason { Duplicate } or { Done, NotPlanned }
    Closer { Change, Commit, Account, ChangeElsewhere } or { Unknown }
    Happened {
        Marked, Unmarked, Kind, Priority, BlockerAdded, BlockerRemoved, Assigned,
        Unassigned, Targeted, Retitled, Closed
    } or { Reopened, Unknown }
    Item { Ticket, Change } or {}
    Kind { Other } or { Feature, Bug, Task, Epic, Unknown }
    Mark { Act, State, Choice, Project } or { Epic, Unknown }
    Marker {
        Question, Blocked, Park, Finish, LastAttempt, Millwright, TicketOf, Link,
        Declined, Project, Unreadable, Bare
    } or { HoldCleared, Unknown }
    MarkerInner {
        Question, Blocked, Park, Finish, LastAttempt, Millwright, TicketOf, Link,
        Declined, Project, Unreadable
    } or { HoldCleared, Unknown }
    MarkerKind {
        Project
    } or { Question, Blocked, HoldCleared, Park, Finish, LastAttempt, Millwright, TicketOf, Link, Declined, Unknown }
    Mergeable { No } or { Yes, Unknown }
    RefBlueprintNo { Here, Elsewhere } or {}
    RefChangeNo { Here, Elsewhere } or {}
    RefItem { Here, Elsewhere } or {}
    RefTicketKey { Here, Elsewhere } or {}
    TicketKey { Number, Key } or {}
    TicketState { Closed } or { Open }
}

words! {
    AccountKind, Act, BlockerState, Choice, FinishResult, MillwrightAction,
    NotMergeable, Priority, QuestionKind, Realm, Relation, State,
}

/// The places in a list, each with its room and whether it is kept before
/// the others, that have no room under `most` together: the ones not kept
/// first, and of those the greatest first, so the short ones stay, and of
/// two alike the later one. Each leaves [`CUT_ROOM`] in its place. A list
/// read page by page can be asked after each page: what has no room then
/// has none at the end.
pub fn outgrown(items: &[(bool, usize)], most: usize) -> Vec<usize> {
    let mut all: usize = items.iter().map(|(_, room)| room).sum();
    let mut order: Vec<usize> = (0..items.len())
        .filter(|at| items[*at].1 > CUT_ROOM)
        .collect();
    order.sort_by_key(|at| (items[*at].0, Reverse(items[*at].1), Reverse(*at)));
    let mut out = Vec::new();
    for at in order {
        if all <= most {
            break;
        }
        all = all - items[at].1 + CUT_ROOM;
        out.push(at);
    }
    out
}
