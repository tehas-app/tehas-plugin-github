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
//! table, never a second copy of the words; [`label`] is the table's
//! word of a closed-set mark, which [`mark_name`] gives beside a
//! project's own name.
//!
//! The labels the factory makes of nineteen of those marks, each its
//! colour and its text, are [`LABEL_SPECS`], keyed by the mark and held
//! to the factory's `host/labels.tsv` row by row; [`spec`] finds one by
//! its mark.

use crate::bindings::exports::tehas::adapter::site::Mark;
use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};

/// `Site::mark_name`: a mark as GitHub spells it, its label, for
/// terminal, log and MCP text. The closed set's acts, states, choices
/// and the epic each name their label; a project names itself when its
/// name keeps the rule; a mark that is no word, and every unknown
/// case, name `""`, which is never written.
pub fn mark_name(mark: &Mark) -> String {
    match mark {
        Mark::Project(name) if is_mark_name(name) => name.clone(),
        other => label(other).unwrap_or_default().to_string(),
    }
}

/// The label of a mark of the closed set, as a word of the table: the
/// acts, the states, the choices and the epic each name theirs. A
/// project's own mark is the call's word, not the table's, and has none
/// here; so has every unknown case. [`mark_name`] is this, with the
/// project's name beside it.
pub fn label(mark: &Mark) -> Option<&'static str> {
    let label = match mark {
        Mark::Act(act) => match act {
            Act::Approve => "tehas:ready",
            Act::Plan => "tehas:plan",
            Act::Refine => "tehas:refine",
            Act::Finish => "tehas:finish",
            Act::Block => "tehas:blocked",
            Act::Pause => "tehas:pause",
            Act::Unknown => return None,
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
            State::Unknown => return None,
        },
        Mark::Choice(choice) => match choice {
            Choice::Lean => "tehas:lean",
            Choice::Classic => "tehas:classic",
            Choice::Unknown => return None,
        },
        Mark::Epic => "epic",
        Mark::Project(_) | Mark::Unknown => return None,
    };
    Some(label)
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
/// them, and every part between two slashes stands whole: none empty,
/// none the lone dot nor its double, the rule of one path segment of
/// the host (#305). A name outside the rule names nothing: it is no
/// word of the site, and a read of it is no label; the road that takes
/// a label off refuses the very same broken names.
pub fn is_mark_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 50
        && name.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.' | b'/' | b' ')
        })
        && name
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// One label the factory makes of a mark: the mark, keyed, and the
/// colour and the text the label takes. Its name is [`label`]'s, never a
/// second copy.
#[derive(Clone, Debug)]
pub struct LabelSpec {
    /// The mark the label spells.
    pub mark: Mark,
    /// The label's colour, six lowercase hex digits.
    pub colour: &'static str,
    /// The label's text, its description.
    pub text: &'static str,
}

/// The labels the factory makes, keyed by the mark, in the order of
/// its `host/labels.tsv` (tehas-app/tehas-factory, at main): the one
/// home of each label's colour and text in this repository. The pause
/// is a word of the table and no label the factory makes, so it has no
/// spec. The law `the_label_specs_are_the_factorys_labels_row_by_row`
/// holds them to the factory's file, copied under tests/recorded/labels.
pub static LABEL_SPECS: [LabelSpec; 19] = [
    LabelSpec {
        mark: Mark::Act(Act::Approve),
        colour: "0e8a16",
        text: "Tehas: eligible for dispatch (apply by hand to authorize a cycle)",
    },
    LabelSpec {
        mark: Mark::State(State::Running),
        colour: "1d76db",
        text: "Tehas: a /work cycle owns this issue",
    },
    LabelSpec {
        mark: Mark::State(State::AwaitingMerge),
        colour: "fbca04",
        text: "Tehas: PR open, only the merge left to a human",
    },
    LabelSpec {
        mark: Mark::State(State::Shipped),
        colour: "8250df",
        text: "Tehas: closed by a merged pull request (given by the bot)",
    },
    LabelSpec {
        mark: Mark::State(State::NeedsPerson),
        colour: "b60205",
        text: "Cycle parked; the handoff comment says what to do",
    },
    LabelSpec {
        mark: Mark::State(State::Question),
        colour: "5319e7",
        text: "Tehas: a question on this issue waits for an answer",
    },
    LabelSpec {
        mark: Mark::Act(Act::Plan),
        colour: "0e8a16",
        text: "Tehas: start a planning session on this issue (apply by hand)",
    },
    LabelSpec {
        mark: Mark::Act(Act::Refine),
        colour: "0e8a16",
        text: "Tehas: plan this request into one issue sized for one cycle (apply by hand)",
    },
    LabelSpec {
        mark: Mark::State(State::Planning),
        colour: "1d76db",
        text: "Tehas: a planning turn is running for this issue",
    },
    LabelSpec {
        mark: Mark::State(State::Replaced),
        colour: "c5def5",
        text: "Tehas: replaced by the issue a refine filed",
    },
    LabelSpec {
        mark: Mark::State(State::Refined),
        colour: "c5def5",
        text: "Tehas: refined; later parts are planned by hand",
    },
    LabelSpec {
        mark: Mark::State(State::Escalated),
        colour: "c5def5",
        text: "Tehas: the millwright left this issue to a person",
    },
    LabelSpec {
        mark: Mark::Choice(Choice::Lean),
        colour: "d4c5f9",
        text:
            "Tehas: run this issue on the lean driver (apply by hand; tehas:ready still starts it)",
    },
    LabelSpec {
        mark: Mark::Choice(Choice::Classic),
        colour: "d4c5f9",
        text: "Tehas: run this issue on the classic driver where TEHAS_DRIVER=lean (apply by hand)",
    },
    LabelSpec {
        mark: Mark::Act(Act::Block),
        colour: "e4e669",
        text: "Tehas: started once every issue it names is closed",
    },
    LabelSpec {
        mark: Mark::State(State::Refreshing),
        colour: "1d76db",
        text: "Tehas: a cycle is refreshing this pull request; do not merge or push now",
    },
    LabelSpec {
        mark: Mark::Epic,
        colour: "3e4b9e",
        text:
            "Tehas: an epic; its parts are its sub-issues (added to a title that starts with Epic)",
    },
    LabelSpec {
        mark: Mark::Act(Act::Finish),
        colour: "c5def5",
        text: "Tehas: open the draft PR of a stopped cycle; a marked comment gives the reason",
    },
    LabelSpec {
        mark: Mark::State(State::Proposal),
        colour: "5319e7",
        text: "Tehas: filed by the factory, a proposal",
    },
];

/// The factory's spec of a mark's label, found by the mark; None for a
/// mark the factory makes no label of: the pause, a project's own mark
/// and every unknown case.
pub fn spec(mark: &Mark) -> Option<&'static LabelSpec> {
    let name = label(mark)?;
    LABEL_SPECS
        .iter()
        .find(|spec| label(&spec.mark) == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The factory's labels, `host/labels.tsv` at tehas-app/tehas-factory
    /// main, copied byte for byte (tests/recorded/labels/PROVENANCE).
    const LABELS_TSV: &str = include_str!("../tests/recorded/labels/labels.tsv");

    /// The mark as the file's fourth column names it: the world's
    /// bindings print an act, a state and a choice by the enum and the
    /// case, as the file does.
    fn tsv_word(mark: &Mark) -> String {
        match mark {
            Mark::Act(act) => format!("{act:?}"),
            Mark::State(state) => format!("{state:?}"),
            Mark::Choice(choice) => format!("{choice:?}"),
            Mark::Epic => "Mark::Epic".to_string(),
            Mark::Project(name) => format!("Mark::Project({name})"),
            Mark::Unknown => "Mark::Unknown".to_string(),
        }
    }

    /// The label specs are the factory's labels, row by row in the
    /// file's order: each row's name is the label of its mark, and its
    /// colour and text are the spec's; every row has its spec and no
    /// spec is past the rows. Each spec is found by its mark, and a mark
    /// the file holds no row of (the pause, a project's own, an unknown
    /// case) has none.
    #[test]
    fn the_label_specs_are_the_factorys_labels_row_by_row() {
        let rows: Vec<Vec<&str>> = LABELS_TSV
            .lines()
            .map(|line| line.split('\t').collect())
            .collect();
        assert_eq!(rows.len(), 19, "the factory's file holds nineteen labels");
        assert_eq!(LABEL_SPECS.len(), rows.len(), "a spec for each row");
        for (row, spec) in rows.iter().zip(LABEL_SPECS.iter()) {
            assert_eq!(row.len(), 4, "{row:?} is not four columns");
            let (name, colour, text, word) = (row[0], row[1], row[2], row[3]);
            assert_eq!(label(&spec.mark), Some(name), "{row:?}");
            assert_eq!(mark_name(&spec.mark), name, "{row:?}");
            assert_eq!(spec.colour, colour, "{row:?}");
            assert_eq!(spec.text, text, "{row:?}");
            assert_eq!(tsv_word(&spec.mark), word, "{row:?}");
            let found = spec_of(name);
            assert_eq!(found.map(|s| (s.colour, s.text)), Some((colour, text)));
        }
        for mark in [
            Mark::Act(Act::Pause),
            Mark::Act(Act::Unknown),
            Mark::Project("tehas:ready".to_string()),
            Mark::Unknown,
        ] {
            assert!(spec(&mark).is_none(), "{mark:?}");
        }
    }

    /// The spec of the mark a label spells.
    fn spec_of(name: &str) -> Option<&'static LabelSpec> {
        spec(&word(name)?)
    }

    /// The static label is the table's word: for every word of the
    /// closed set it is [`mark_name`]'s, and a project's own mark and
    /// every unknown case have none.
    #[test]
    fn the_static_label_is_the_tables_word() {
        let mut named = 0;
        for line in LABELS_TSV.lines() {
            let name = line.split('\t').next().unwrap_or_default();
            let mark = word(name).expect(name);
            assert_eq!(label(&mark), Some(name));
            named += 1;
        }
        assert_eq!(named, 19);
        assert_eq!(label(&Mark::Act(Act::Pause)), Some("tehas:pause"));
        assert_eq!(label(&Mark::Project("area/ui".to_string())), None);
        assert_eq!(label(&Mark::Unknown), None);
        assert_eq!(label(&Mark::State(State::Unknown)), None);
    }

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
