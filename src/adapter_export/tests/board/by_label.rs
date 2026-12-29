//! The open work asked by its labels: an ask that names marks it takes any
//! of is answered with the issues that carry one, against one site that
//! narrows its list by the labels a question names, as GitHub does.

use super::*;
use crate::bindings::tehas::adapter::outcome::{Act, State};
use wit_site::{HappenedKind as K, Mark, Window};

const PAGE: &str = "OpenWorkEventsChangesCountedMarked";
const SIZED: &str = "OpenWorkEventsChangesNotesCountedMarked";

/// The dispatcher's ask of the open work, of the issues that carry any of
/// `marks`.
fn polled(marks: Vec<Mark>) -> wit_site::BoardAsk {
    wit_site::BoardAsk {
        history_by_kind: vec![
            (K::Marked, Window::Whole(1000)),
            (K::Unmarked, Window::Whole(1000)),
            (K::Retitled, Window::Last(1)),
            (K::Reopened, Window::Whole(1000)),
        ],
        changes: Some((world::ChangeStates::Open, Window::Last(20))),
        marks_not_read: vec![Mark::State(State::Running)],
        ..board_ask(filter_of(None, Vec::new(), marks, None, None))
    }
}

fn three_marks() -> Vec<Mark> {
    vec![
        Mark::Act(Act::Approve),
        Mark::State(State::NeedsPerson),
        Mark::Act(Act::Plan),
    ]
}

/// The labels a question gives the site for its list of issues: the words
/// of the variables the document's text names there. None where the text
/// names no labels.
fn labels_given(request: &Outbound) -> Option<Vec<String>> {
    let (name, words) = question_of(request);
    let text = &crate::corpus::document(&name).expect("a document").text;
    let issues = &text[text.find(" issues(").expect("a list of issues")..];
    let asked = &issues[..issues.find(" {").expect("the arguments end")];
    let list = asked.split_once("labels: [")?.1;
    let list = list.split_once(']').expect("the list ends").0;
    let given = list.split(", ").map(|variable| {
        let variable = variable.strip_prefix('$').expect("a variable");
        let word = words.get(variable).expect("each variable has its word");
        word.as_str().expect("a label").to_string()
    });
    Some(given.collect())
}

/// The labels a question names, each once.
fn named(request: &Outbound) -> BTreeSet<String> {
    labels_given(request).into_iter().flatten().collect()
}

/// A site of `open` open issues, numbered from 1, each with the label that
/// `label` gives it: its newest hundred events and its notes are few. A
/// page `too_large` tells by its document, its cursor and its size has no
/// answer.
fn site(
    open: u64,
    label: fn(u64) -> Option<&'static str>,
    too_large: fn(&str, u64, &str) -> bool,
) -> impl FnMut(&Outbound) -> Result<Answer, Error> {
    move |request| {
        let (name, words) = question_of(request);
        let word = |key: &str| words.get(key).and_then(|word| word.as_str());
        let from: u64 = word("cursor").map_or(0, |mark| mark[1..].parse().expect("a mark"));
        let size = word("first").unwrap_or("25");
        if too_large(&name, from, size) {
            return Err(Error::TooLarge);
        }
        let asked = labels_given(request);
        let takes = |no: &u64| match &asked {
            None => true,
            Some(asked) => label(*no)
                .is_some_and(|held| asked.iter().any(|name| name.eq_ignore_ascii_case(held))),
        };
        let listed: Vec<u64> = (1..=open).filter(takes).collect();
        let to = listed
            .len()
            .min(from as usize + size.parse::<usize>().expect("a size"));
        let nodes: Vec<serde_json::Value> = listed[from as usize..to]
            .iter()
            .map(|no| labelled(*no, label(*no)))
            .collect();
        let mark = format!("c{to}");
        reply(queue_marked(
            &nodes,
            listed.len() as u64,
            to < listed.len(),
            Some(&mark),
        ))
    }
}

/// A quiet issue that carries `label`, with the event that put it on.
fn labelled(no: u64, label: Option<&str>) -> serde_json::Value {
    let mut node = quiet_pages(no, 1).remove(0);
    if let Some(label) = label {
        node["labels"] = labels_of(&[(label, "L1")]);
        node["events"] = events_of(vec![at(label, "2026-01-04T00:00:00Z", false)]);
    }
    node
}

fn read(
    ask: wit_site::BoardAsk,
    site: impl FnMut(&Outbound) -> Result<Answer, Error> + 'static,
) -> (wit_site::OpenWork, Vec<Outbound>) {
    let law = || Board::default().open_work(ask, u32::MAX);
    let (got, asked) = answering("board.open_work", site, law);
    let got = got.map_err(|why| word(&why)).expect("the queue answers");
    assert!(got.items.iter().all(|(_, item)| item.is_ok()));
    (got, asked)
}

fn no_page(_: &str, _: u64, _: &str) -> bool {
    false
}

/// Of a thousand open issues ten carry one of the labels: the site is
/// given the labels and one request brings the ten. Forty that carry one
/// take two, the second under the mark of the first and with the same
/// labels. The issues that carry a label not asked, or none, cost nothing.
#[test]
fn an_ask_by_marks_costs_a_request_for_25_issues_that_carry_one() {
    let few = |no: u64| match no {
        no if no.is_multiple_of(100) => Some("tehas:ready"),
        no if no.is_multiple_of(7) => Some("bug"),
        _ => None,
    };
    let (got, asked) = read(polled(three_marks()), site(1000, few, no_page));
    assert_eq!(asked.len(), 1, "one request");
    assert_eq!(operation_of(&asked[0]), PAGE);
    let labels = ["needs-human-attention", "tehas:plan", "tehas:ready"].map(String::from);
    assert_eq!(named(&asked[0]), BTreeSet::from(labels.clone()));
    let want: Vec<String> = (1..=10u64).map(|n| (n * 100).to_string()).collect();
    assert_eq!(keys_of(&got.items), want);

    let more = |no: u64| no.is_multiple_of(25).then_some("needs-human-attention");
    let (got, asked) = read(polled(three_marks()), site(1000, more, no_page));
    assert_eq!(got.items.len(), 40);
    assert_eq!(asked.len(), 2, "one request for 25 that carry a label");
    for (request, cursor) in asked.iter().zip([None, Some("c25")]) {
        let (name, words) = question_of(request);
        assert_eq!(name, PAGE);
        assert_eq!(words.get("cursor").and_then(|c| c.as_str()), cursor);
        assert_eq!(named(request), BTreeSet::from(labels.clone()));
    }
}

/// An ask that names no mark it takes any of sends what it always sent:
/// the same document, the page's mark alone after the first page, and no
/// label. So does one of marks where the document has no twin by label,
/// and one that names more marks than the twin has places.
#[test]
fn an_ask_without_marks_to_take_any_of_sends_what_it_sent() {
    let ready = |_: u64| Some("tehas:ready");
    let mut every_one = polled(Vec::new());
    every_one.filter.carrying = vec![Mark::Act(Act::Approve)];
    let mut noted = polled(Vec::new());
    noted.depth = world::Depth::Last(world::DepthLast { notes: 50 });
    let mut moved = polled(three_marks());
    moved.history_by_kind.push((K::Unknown, Window::Last(1)));
    let plain = board_ask(filter_of(None, Vec::new(), three_marks(), None, None));
    let mut many: Vec<Mark> = (0..20).map(|n| Mark::Project(format!("own-{n}"))).collect();
    many.push(Mark::Act(Act::Approve));
    let sized = || vec![("first", "25"), ("notes", "100")];
    for (ask, document, given) in [
        (polled(Vec::new()), "OpenWorkEventsChangesCounted", vec![]),
        (every_one, "OpenWorkEventsChangesCounted", vec![]),
        (noted, "OpenWorkEventsChangesNotesCounted", sized()),
        (moved, "OpenWorkEventsChangesMovedCounted", vec![]),
        (plain, "OpenWorkCounted", vec![]),
        (polled(many), "OpenWorkEventsChangesCounted", vec![]),
    ] {
        let (got, asked) = read(ask, site(30, ready, no_page));
        assert_eq!(got.items.len(), 30, "{document}");
        assert_eq!(asked.len(), 2, "{document}");
        for (request, cursor) in asked.iter().zip([None, Some("c25")]) {
            let given: Vec<_> = given
                .iter()
                .copied()
                .chain(cursor.map(|mark| ("cursor", mark)))
                .collect();
            assert_eq!(
                question_of(request),
                (document.to_string(), words(&given)),
                "{document}"
            );
        }
    }
}

/// A page the site cannot answer whole is asked smaller from the same mark
/// and with the same labels, in both forms of the read: the one that takes
/// no notes, and the one that does, down to the page without them.
#[test]
fn a_smaller_page_keeps_the_labels_and_the_mark() {
    let ready = |no: u64| no.is_multiple_of(2).then_some("tehas:ready");
    let steps = |asked: &[Outbound]| -> Vec<(String, String, String)> {
        let labels = named(&asked[0]);
        assert_eq!(labels.len(), 3);
        asked
            .iter()
            .filter(|request| operation_of(request) != "OneTicketNotes")
            .map(|request| {
                assert_eq!(named(request), labels, "the labels of the first page");
                let (name, words) = question_of(request);
                let word = |key: &str| words.get(key).and_then(|word| word.as_str());
                let (size, mark) = (word("first").unwrap_or("25"), word("cursor").unwrap_or(""));
                (name, size.to_string(), mark.to_string())
            })
            .collect()
    };
    let owned = |steps: &[(&str, &str, &str)]| -> Vec<(String, String, String)> {
        let own = |(name, size, mark): &(&str, &str, &str)| {
            (name.to_string(), size.to_string(), mark.to_string())
        };
        steps.iter().map(own).collect()
    };

    // The page after the first is too large at 25 and at 12.
    let large = |_: &str, from: u64, size: &str| from == 25 && size != "6";
    let (got, asked) = read(polled(three_marks()), site(70, ready, large));
    assert_eq!(got.items.len(), 35);
    let want = [
        (PAGE, "25", ""),
        (PAGE, "25", "c25"),
        (SIZED, "12", "c25"),
        (SIZED, "6", "c25"),
        (SIZED, "12", "c31"),
    ];
    assert_eq!(steps(&asked), owned(&want));

    // With notes: too large at every size, so the page goes without them.
    let mut noted = polled(three_marks());
    noted.depth = world::Depth::Last(world::DepthLast { notes: 50 });
    let large = |name: &str, _: u64, _: &str| name == SIZED;
    let mut list = site(6, ready, large);
    let with_notes = move |request: &Outbound| match question_of(request) {
        (name, words) if name == "OneTicketNotes" => {
            let no = words["number"].as_str().expect("a number");
            let no = no.parse().expect("a number");
            reply(twin_answer(no, notes_conn(Vec::new(), 0, false, None)))
        }
        _ => list(request),
    };
    let (got, asked) = read(noted, with_notes);
    assert_eq!(keys_of(&got.items), ["2", "4", "6"]);
    let want = [
        (SIZED, "25", ""),
        (SIZED, "12", ""),
        (SIZED, "6", ""),
        (SIZED, "5", ""),
        (PAGE, "25", ""),
    ];
    assert_eq!(steps(&asked), owned(&want));
}

/// The site narrows and the component checks: an issue of the answer that
/// carries none of the labels, or one like them in other letters, which
/// GitHub takes for the same, is counted and not given.
#[test]
fn an_issue_of_the_answer_without_a_label_asked_is_left_out() {
    let nodes = [
        labelled(1, Some("tehas:ready")),
        labelled(2, Some("bug")),
        labelled(3, None),
        labelled(4, Some("Tehas:Ready")),
        labelled(5, Some("tehas:plan")),
    ];
    let site = move |_: &Outbound| reply(queue_body(&nodes, 5, false));
    let (got, asked) = read(polled(three_marks()), site);
    assert_eq!(operation_of(&asked[0]), PAGE);
    assert_eq!(keys_of(&got.items), ["1", "5"]);
}

/// Every mark of the closed set has its place in one question, and a mark
/// named twice takes one place.
#[test]
fn an_ask_of_every_mark_of_the_factory_goes_by_label() {
    let specs = crate::table::LABEL_SPECS.iter();
    let mut marks: Vec<Mark> = specs.map(|spec| spec.mark.clone()).collect();
    marks.push(Mark::Act(Act::Pause));
    let twice = [marks.clone(), marks.clone()].concat();
    let ready = |no: u64| (no == 1).then_some("tehas:ready");
    let (got, asked) = read(polled(twice), site(1000, ready, no_page));
    assert_eq!(keys_of(&got.items), ["1"]);
    assert_eq!(asked.len(), 1);
    assert_eq!(named(&asked[0]).len(), marks.len());
}
