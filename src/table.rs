//! The word table (R1, R2): tehas's words of the closed set, each as
//! GitHub spells it with its label, and the rule a project's own mark
//! name keeps. The plugin is the one owner of these words (decision
//! 178); the host reads them at the site open and inverts them, and
//! the two directions are the one table below. The rows are the
//! factory's `console/github/src/table.rs` words, carried at the
//! revision `crates/PROVENANCE` names; the reasons are in
//! `docs/architecture.md`, section 8.
//!
//! The twenty words of the closed set, each mark with the label GitHub
//! spells it by: the six acts, the eleven states, the two choices and
//! the epic. [`mark_name`] and [`word`] are the two directions of the one
//! table, never a second copy of the words.

use crate::bindings::exports::tehas::adapter::site::Mark;
use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};

/// `Site::mark_name`: a mark as GitHub spells it, its label, for
/// terminal, log and MCP text. The closed set's acts, states, choices
/// and the epic each name their label; a project names itself when its
/// name keeps the rule; a mark that is no word, and every unknown
/// case, name `""`, which is never written.
pub fn mark_name(mark: &Mark) -> String {
    let label = match mark {
        Mark::Act(act) => match act {
            Act::Approve => "tehas:ready",
            Act::Plan => "tehas:plan",
            Act::Refine => "tehas:refine",
            Act::Finish => "tehas:finish",
            Act::Block => "tehas:blocked",
            Act::Pause => "tehas:pause",
            Act::Unknown => "",
        },
        Mark::State(state) => match state {
            State::Running => "tehas:running",
            State::Planning => "tehas:planning",
            State::Refreshing => "tehas:refreshing",
            State::AwaitingMerge => "tehas:awaiting-merge",
            State::Shipped => "tehas:shipped",
            State::Question => "tehas:question",
            State::NeedsPerson => "needs-human-attention",
            State::Replaced => "tehas:replaced",
            State::Refined => "tehas:refined",
            State::Escalated => "tehas:millwright-escalated",
            State::Proposal => "tehas:improvement",
            State::Unknown => "",
        },
        Mark::Choice(choice) => match choice {
            Choice::Lean => "tehas:lean",
            Choice::Classic => "tehas:classic",
            Choice::Unknown => "",
        },
        Mark::Epic => "epic",
        Mark::Project(name) => {
            return if is_mark_name(name) {
                name.clone()
            } else {
                String::new()
            }
        }
        Mark::Unknown => "",
    };
    label.to_string()
}

/// The mark a label spells: one of the twenty words of the closed set,
/// or nothing. The inverse of [`mark_name`] and its own arm for every
/// word; the unit law below holds the two together, so a word added to
/// one direction and not the other fails the gate. A label that is no
/// word names no mark here: a project's own mark is read from the name
/// by the caller, beside [`is_mark_name`], and a label that keeps
/// neither names nothing.
pub fn word(label: &str) -> Option<Mark> {
    let mark = match label {
        "tehas:ready" => Mark::Act(Act::Approve),
        "tehas:plan" => Mark::Act(Act::Plan),
        "tehas:refine" => Mark::Act(Act::Refine),
        "tehas:finish" => Mark::Act(Act::Finish),
        "tehas:blocked" => Mark::Act(Act::Block),
        "tehas:pause" => Mark::Act(Act::Pause),
        "tehas:running" => Mark::State(State::Running),
        "tehas:planning" => Mark::State(State::Planning),
        "tehas:refreshing" => Mark::State(State::Refreshing),
        "tehas:awaiting-merge" => Mark::State(State::AwaitingMerge),
        "tehas:shipped" => Mark::State(State::Shipped),
        "tehas:question" => Mark::State(State::Question),
        "needs-human-attention" => Mark::State(State::NeedsPerson),
        "tehas:replaced" => Mark::State(State::Replaced),
        "tehas:refined" => Mark::State(State::Refined),
        "tehas:millwright-escalated" => Mark::State(State::Escalated),
        "tehas:improvement" => Mark::State(State::Proposal),
        "tehas:lean" => Mark::Choice(Choice::Lean),
        "tehas:classic" => Mark::Choice(Choice::Classic),
        "epic" => Mark::Epic,
        _ => return None,
    };
    Some(mark)
}

/// Whether `name` is a mark name a project may give its own mark: ASCII
/// letters, digits, `-`, `_`, `:`, `.`, `/` and spaces, one to fifty of
/// them. A name outside the rule names nothing: it is no word of the
/// site, and a read of it is no label.
pub fn is_mark_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 50
        && name.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.' | b'/' | b' ')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The word table holds the twenty words of the closed set: the
    /// six acts, the eleven states, the two choices and the epic, each
    /// with the label the factory's `console/github/src/table.rs` gives
    /// it.
    #[test]
    fn the_word_table_holds_the_twenty_words() {
        let cases = [
            (Mark::Act(Act::Approve), "tehas:ready"),
            (Mark::State(State::Running), "tehas:running"),
            (Mark::State(State::AwaitingMerge), "tehas:awaiting-merge"),
            (Mark::State(State::Shipped), "tehas:shipped"),
            (Mark::Act(Act::Pause), "tehas:pause"),
            (Mark::State(State::NeedsPerson), "needs-human-attention"),
            (Mark::State(State::Question), "tehas:question"),
            (Mark::Act(Act::Plan), "tehas:plan"),
            (Mark::Act(Act::Refine), "tehas:refine"),
            (Mark::State(State::Planning), "tehas:planning"),
            (Mark::State(State::Replaced), "tehas:replaced"),
            (Mark::State(State::Refined), "tehas:refined"),
            (Mark::State(State::Escalated), "tehas:millwright-escalated"),
            (Mark::Choice(Choice::Lean), "tehas:lean"),
            (Mark::Choice(Choice::Classic), "tehas:classic"),
            (Mark::Act(Act::Block), "tehas:blocked"),
            (Mark::State(State::Refreshing), "tehas:refreshing"),
            (Mark::Epic, "epic"),
            (Mark::Act(Act::Finish), "tehas:finish"),
            (Mark::State(State::Proposal), "tehas:improvement"),
        ];
        assert_eq!(cases.len(), 20, "the closed set is twenty words");
        for (mark, want) in cases {
            assert_eq!(mark_name(&mark), want, "{mark:?}");
        }
    }

    /// A mark that is no word, and every unknown case the world can
    /// carry, name nothing: the empty word, which is never written.
    #[test]
    fn the_unknown_cases_name_nothing() {
        assert_eq!(mark_name(&Mark::Unknown), "");
        assert_eq!(mark_name(&Mark::Act(Act::Unknown)), "");
        assert_eq!(mark_name(&Mark::State(State::Unknown)), "");
        assert_eq!(mark_name(&Mark::Choice(Choice::Unknown)), "");
    }

    /// A project names itself when its name keeps the rule: letters,
    /// digits, `-`, `_`, `:`, `.`, `/` and spaces, one to fifty. Outside
    /// the rule it names nothing, and a name of fifty still names.
    #[test]
    fn the_project_arm_reads_only_the_rule() {
        for name in ["area/ui", "tehas: ok 1/A_B.C", "a", &"x".repeat(50)] {
            assert_eq!(mark_name(&Mark::Project(name.to_string())), name);
        }
        for name in [
            "",
            &"x".repeat(51),
            "bad*name",
            "new\nline",
            "ünïcode",
            "%n",
            "a\tb",
        ] {
            assert_eq!(mark_name(&Mark::Project(name.to_string())), "", "{name:?}");
        }
    }

    /// The inverse of the word table: a label of the closed set reads
    /// back the very mark it was spelled from, and no other label
    /// names one. Twenty words invert, and a name close to a word but
    /// not one names nothing.
    #[test]
    fn the_word_table_inverts_itself() {
        let cases = [
            ("tehas:ready", Mark::Act(Act::Approve)),
            ("tehas:plan", Mark::Act(Act::Plan)),
            ("tehas:refine", Mark::Act(Act::Refine)),
            ("tehas:finish", Mark::Act(Act::Finish)),
            ("tehas:blocked", Mark::Act(Act::Block)),
            ("tehas:pause", Mark::Act(Act::Pause)),
            ("tehas:running", Mark::State(State::Running)),
            ("tehas:planning", Mark::State(State::Planning)),
            ("tehas:refreshing", Mark::State(State::Refreshing)),
            ("tehas:awaiting-merge", Mark::State(State::AwaitingMerge)),
            ("tehas:shipped", Mark::State(State::Shipped)),
            ("tehas:question", Mark::State(State::Question)),
            ("needs-human-attention", Mark::State(State::NeedsPerson)),
            ("tehas:replaced", Mark::State(State::Replaced)),
            ("tehas:refined", Mark::State(State::Refined)),
            ("tehas:millwright-escalated", Mark::State(State::Escalated)),
            ("tehas:improvement", Mark::State(State::Proposal)),
            ("tehas:lean", Mark::Choice(Choice::Lean)),
            ("tehas:classic", Mark::Choice(Choice::Classic)),
            ("epic", Mark::Epic),
        ];
        assert_eq!(cases.len(), 20, "the closed set is twenty words");
        for (label, mark) in cases {
            // The label reads as the very mark, variant and words, not
            // only as some mark that names the same label.
            assert_eq!(
                word(label).map(|read| format!("{read:?}")),
                Some(format!("{mark:?}")),
                "{label}"
            );
            assert_eq!(
                word(label).map(|read| mark_name(&read)),
                Some(label.to_string()),
                "{label}"
            );
            assert_eq!(mark_name(&mark), label, "{label}");
        }
        assert!(word("bug").is_none());
        assert!(word("tehas:blocking").is_none());
        assert!(word("").is_none());
        assert!(
            word("TEHAS:READY").is_none(),
            "the word is the site's, byte for byte"
        );
    }

    /// The name rule, held apart from the mark arm: it is the rule of
    /// the world's `mark-name` type, and the project arm reads nothing
    /// else.
    #[test]
    fn the_name_rule_is_the_worlds() {
        assert!(is_mark_name("epic 2: part/A-B_c.d"));
        assert!(!is_mark_name(""));
        assert!(!is_mark_name("has?question"));
        assert!(!is_mark_name(&"x".repeat(51)));
    }
}
