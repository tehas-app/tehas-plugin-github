use super::super::wit_site::{
    GuestBlueprints, GuestBoard, GuestCodeHost, GuestTicketWrites, GuestTickets,
};
use super::status;
use super::Answer;
use super::*;
use crate::transport::failure;

/// A mark gives its label as GitHub spells it, a pure function of the
/// typed mark by the code's one table, so a write may name the label
/// in its path; a project's own mark names itself; a mark that is no
/// word gives none.
#[test]
fn a_mark_gives_its_label_as_the_calls_word() {
    use crate::bindings::tehas::adapter::outcome::{Act, State};
    assert_eq!(
        mark_words(&wit_site::Mark::State(State::Running)),
        ["tehas:running"]
    );
    assert_eq!(
        mark_words(&wit_site::Mark::State(State::NeedsPerson)),
        ["needs-human-attention"]
    );
    assert_eq!(
        mark_words(&wit_site::Mark::Act(Act::Approve)),
        ["tehas:ready"]
    );
    assert_eq!(mark_words(&wit_site::Mark::Epic), ["epic"]);
    assert_eq!(
        mark_words(&wit_site::Mark::Project("area-x".to_string())),
        ["area-x"]
    );
    assert!(mark_words(&wit_site::Mark::Unknown).is_empty());
    assert!(mark_words(&wit_site::Mark::Act(Act::Unknown)).is_empty());
}

/// A call's markers join its words through the render, each marker
/// one word after the call's own; the export's render is the one
/// render of the markers table, and a marker it cannot write gives
/// none.
#[test]
fn a_calls_markers_join_its_words_through_the_render() {
    fn render(marker: &wit_site::Marker) -> Option<String> {
        match marker {
            wit_site::Marker::HoldCleared => Some("<!-- tehas:hold-cleared -->".to_string()),
            _ => None,
        }
    }
    let markers = [wit_site::Marker::HoldCleared, wit_site::Marker::Unknown];
    assert_eq!(
        marked_with(vec!["7".to_string()], &markers, render),
        ["7", "<!-- tehas:hold-cleared -->"]
    );
    assert_eq!(
        marked(vec!["7".to_string()], &markers),
        ["7", "<!-- tehas:hold-cleared -->"]
    );
    let unwritable = [wit_site::Marker::Unknown];
    assert_eq!(marked(vec!["7".to_string()], &unwritable), ["7"]);
    let edit = wit_site::MarkerEdit {
        set: vec![wit_site::Marker::HoldCleared],
        drop: Vec::new(),
    };
    assert_eq!(
        marked_with(Vec::new(), &edit.set, render),
        ["<!-- tehas:hold-cleared -->"]
    );
}

/// A single read's answer: a null at `repository.<field>` beside the
/// errors given.
fn null_at(field: &str, errors: &str) -> Vec<u8> {
    format!(r#"{{"data":{{"repository":{{"databaseId":1,"{field}":null}}}},"errors":{errors}}}"#)
        .into_bytes()
}

/// One error of the given type, scoped to `repository.<field>`.
fn error_at(kind: &str, field: &str) -> String {
    format!(r#"[{{"type":"{kind}","path":["repository","{field}"],"message":"x"}}]"#)
}

/// One single read run through its handle: its failure, if it fails.
type SingleRead = Box<dyn Fn() -> Option<wit_site::Outcome>>;

/// The single keyed graphql reads, each beside the field its document
/// asks the one item at, run through its handle.
fn single_reads() -> Vec<(&'static str, &'static str, SingleRead)> {
    let key = || wit_site::TicketKey::Number("999999".to_string());
    vec![
        (
            "history",
            "issue",
            Box::new(move || {
                Tickets::default()
                    .history(key(), wit_site::Window::Whole(10), None)
                    .err()
            }),
        ),
        (
            "blockers",
            "issue",
            Box::new(move || Tickets::default().blockers(key()).err()),
        ),
        (
            "parts",
            "issue",
            Box::new(move || Tickets::default().parts(key()).err()),
        ),
        (
            "changed-files",
            "pullRequest",
            Box::new(|| {
                CodeHost::default()
                    .changed_files("999999".to_string(), 10)
                    .err()
            }),
        ),
        (
            "activity",
            "pullRequest",
            Box::new(|| {
                CodeHost::default()
                    .activity("999999".to_string(), wit_site::Window::Whole(10))
                    .err()
            }),
        ),
        (
            "body-edits",
            "s0",
            Box::new(|| {
                Blueprints::default()
                    .body_edits("999999".to_string(), 10)
                    .err()
            }),
        ),
    ]
}

/// A single keyed graphql read answers the ports' `NotFound` where the
/// site holds nothing under the key: a null at the asked field that a
/// NOT_FOUND error scoped to that same field vouches for, the rule the
/// aliased batch reads hold for one alias. Every other error beside
/// the null (another type, or a NOT_FOUND scoped elsewhere), and a null
/// no error vouches for, stays `Unread(Malformed)`. The tag resolve read
/// asks a ref, which the site answers null with no error when it holds
/// none: that null is its `NotFound`.
#[test]
fn a_single_read_of_a_key_the_site_holds_not_is_not_found() {
    let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
    let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Malformed,
    )));
    for (name, field, read) in single_reads() {
        let cases = [
            (null_at(field, &error_at("NOT_FOUND", field)), &not_found),
            (null_at(field, &error_at("FORBIDDEN", field)), &malformed),
            (
                null_at(field, &error_at("NOT_FOUND", "elsewhere")),
                &malformed,
            ),
            (null_at(field, "null"), &malformed),
        ];
        for (body, want) in cases {
            let (got, asked) = through(vec![answered(200, &[], &body)], &read);
            assert_eq!(asked.len(), 1, "{name}");
            let got = got.map(|outcome| word(&outcome));
            assert_eq!(
                got.as_ref(),
                Some(want),
                "{name}: {}",
                String::from_utf8_lossy(&body)
            );
        }
    }
    let (got, _) = through(vec![answered(200, &[], &null_at("ref", "null"))], || {
        CodeHost::default().resolve_tag("v9.9.9".to_string())
    });
    assert_eq!(
        got.err().map(|outcome| word(&outcome)).as_ref(),
        Some(&not_found),
        "resolve-tag of a ref the site holds not"
    );
    let (got, _) = through(
        vec![answered(
            200,
            &[],
            &null_at("ref", &error_at("FORBIDDEN", "ref")),
        )],
        || CodeHost::default().resolve_tag("v9.9.9".to_string()),
    );
    assert_eq!(
        got.err().map(|outcome| word(&outcome)).as_ref(),
        Some(&malformed)
    );
    // The NotFound reaches the handle's tally as the read met it.
    let handle = Tickets::default();
    let body = null_at("issue", &error_at("NOT_FOUND", "issue"));
    let _ = through(vec![answered(200, &[], &body)], || {
        handle.parts(wit_site::TicketKey::Number("999999".to_string()))
    });
    let rows = Tickets::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(word(&rows[0].outcome), not_found);
}

/// A single keyed read answers the ports' `NotFound` where the site
/// holds no project at all: `data.repository` null beside a NOT_FOUND
/// scoped to `["repository"]` holds nothing under any key asked below
/// it. A repository null with no error, with a FORBIDDEN, or with a
/// NOT_FOUND scoped to the asked field below it stays
/// `Unread(Malformed)`. The tag resolve read holds the same rule, and
/// the NotFound reaches the handle's tally.
#[test]
fn a_single_read_of_a_project_the_site_holds_not_is_not_found() {
    let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
    let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Malformed,
    )));
    let gone = |errors: &str| {
        format!(r#"{{"data":{{"repository":null}},"errors":{errors}}}"#).into_bytes()
    };
    let at_repository =
        |kind: &str| format!(r#"[{{"type":"{kind}","path":["repository"],"message":"x"}}]"#);
    let mut reads: Vec<(&str, &str, SingleRead)> = single_reads();
    reads.push((
        "resolve-tag",
        "ref",
        Box::new(|| CodeHost::default().resolve_tag("v9.9.9".to_string()).err()),
    ));
    for (name, field, read) in reads {
        let cases = [
            (gone(&at_repository("NOT_FOUND")), &not_found),
            (gone(&at_repository("FORBIDDEN")), &malformed),
            (gone("null"), &malformed),
            (gone(&error_at("NOT_FOUND", field)), &malformed),
        ];
        for (body, want) in cases {
            let (got, asked) = through(vec![answered(200, &[], &body)], &read);
            assert_eq!(asked.len(), 1, "{name}");
            let got = got.map(|outcome| word(&outcome));
            assert_eq!(
                got.as_ref(),
                Some(want),
                "{name}: {}",
                String::from_utf8_lossy(&body)
            );
        }
    }
    let handle = Tickets::default();
    let _ = through(
        vec![answered(200, &[], &gone(&at_repository("NOT_FOUND")))],
        || handle.parts(wit_site::TicketKey::Number("1".to_string())),
    );
    let rows = Tickets::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(word(&rows[0].outcome), not_found);
}

/// A single keyed read checks its key before any request, as a batch
/// read checks each of its keys: a ticket named by its key text names
/// no number the document can ask, `Refused(Unsupported)`; a number
/// that breaks the mapping's number rule is `Refused(Invalid)`; each
/// recorded once and no host asked. After the answer, the item the
/// site answered must be the one asked: an issue or a pull request of
/// another number disagrees with the asking, `Unread(Inconsistent)`,
/// recorded. The asked number itself answers. The changed files'
/// document selects no number of its change, so that read checks its
/// key alone.
#[test]
fn a_keyed_read_asks_only_a_number_and_answers_only_that_number() {
    let unsupported = word(&crate::bindings::outcome_to_world(Outcome::Refused(
        Refusal::Unsupported,
    )));
    let invalid = word(&crate::bindings::outcome_to_world(Outcome::Refused(
        Refusal::Invalid,
    )));
    let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Inconsistent,
    )));
    let seven = String::from_utf8(
        include_bytes!("../../../tests/recorded/edits/site/issue-7.json").to_vec(),
    )
    .expect("utf-8");
    let blockers = br#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"issueDependenciesSummary":{"blockedBy":0},"blockedBy":{"totalCount":0,"nodes":[]}}}}}"#.to_vec();
    let parts = br#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"subIssuesSummary":{"total":0,"completed":0},"subIssues":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec();
    let activity = br#"{"data":{"repository":{"pullRequest":{"number":7,"events":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}}}"#.to_vec();
    let files = br#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec();
    // Each read by the word it asks: a ticket key text, or a number
    // word; its failure's word, or "ok".
    type KeyedRead = Box<dyn Fn(Key) -> String>;
    enum Key {
        Text,
        Number(&'static str),
    }
    fn ticket(key: Key) -> wit_site::TicketKey {
        match key {
            Key::Text => wit_site::TicketKey::Key("elsewhere/7".to_string()),
            Key::Number(n) => wit_site::TicketKey::Number(n.to_string()),
        }
    }
    fn number(key: Key) -> String {
        match key {
            Key::Text => "elsewhere/7".to_string(),
            Key::Number(n) => n.to_string(),
        }
    }
    fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
        got.err().map_or("ok".to_string(), |o| word(&o))
    }
    let reads: Vec<(&str, Vec<u8>, bool, KeyedRead)> = vec![
        (
            "history",
            history_answer(1, false),
            true,
            Box::new(|key| {
                failed(Tickets::default().history(ticket(key), wit_site::Window::Whole(10), None))
            }),
        ),
        (
            "blockers",
            blockers,
            true,
            Box::new(|key| failed(Tickets::default().blockers(ticket(key)))),
        ),
        (
            "parts",
            parts,
            true,
            Box::new(|key| failed(Tickets::default().parts(ticket(key)))),
        ),
        (
            "activity",
            activity,
            true,
            Box::new(|key| {
                failed(CodeHost::default().activity(number(key), wit_site::Window::Whole(10)))
            }),
        ),
        (
            "body-edits",
            aliased_answer(&[("s0", seven)], "[]"),
            true,
            Box::new(|key| failed(Blueprints::default().body_edits(number(key), 10))),
        ),
        (
            "changed-files",
            files,
            false,
            Box::new(|key| failed(CodeHost::default().changed_files(number(key), 10))),
        ),
    ];
    for (name, body, numbered, read) in reads {
        let tickets = matches!(name, "history" | "blockers" | "parts");
        let text_word = if tickets { &unsupported } else { &invalid };
        let before = [
            (Key::Text, text_word),
            (Key::Number("abc"), &invalid),
            (Key::Number("-7"), &invalid),
            (Key::Number(""), &invalid),
        ];
        for (key, want) in before {
            let (got, asked) = through(vec![answered(200, &[], &body)], || read(key));
            assert_eq!(&got, want, "{name}");
            assert!(asked.is_empty(), "{name} asked the host");
        }
        let (got, asked) = through(vec![answered(200, &[], &body)], || read(Key::Number("7")));
        assert_eq!(got, "ok", "{name} of the number asked");
        assert_eq!(asked.len(), 1, "{name}");
        if numbered {
            let (got, asked) = through(vec![answered(200, &[], &body)], || read(Key::Number("8")));
            assert_eq!(got, inconsistent, "{name} answered for another number");
            assert_eq!(asked.len(), 1, "{name}");
        }
    }
    // Each refusal and each answer of another number is recorded once.
    let handle = Tickets::default();
    let _ = through(Vec::new(), || {
        handle.blockers(wit_site::TicketKey::Key("elsewhere/7".to_string()))
    });
    let _ = through(Vec::new(), || {
        handle.parts(wit_site::TicketKey::Number("abc".to_string()))
    });
    let _ = through(vec![answered(200, &[], &history_answer(1, false))], || {
        handle.history(
            wit_site::TicketKey::Number("8".to_string()),
            wit_site::Window::Whole(10),
            None,
        )
    });
    let rows: Vec<(String, u32)> = Tickets::take_reports(&handle)
        .iter()
        .map(|row| (word(&row.outcome), row.calls))
        .collect();
    assert_eq!(rows, [(unsupported, 1), (invalid, 1), (inconsistent, 1)]);
}

/// The hold comes first: a keyed read answered for another item than
/// the one asked is `Unread(Inconsistent)`, recorded once, whatever
/// word that item's own nodes would give (a page that says more, a
/// count the nodes do not reach, a node that does not read). No word
/// read from another item's nodes answers for the item asked. The
/// same answer for the item asked gives its own word.
#[test]
fn a_keyed_read_holds_the_item_asked_before_the_word_of_its_nodes() {
    let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Inconsistent,
    )));
    let cut = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Cut,
    )));
    let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Malformed,
    )));
    let oid = "0123456789abcdef0123456789abcdef01234567";
    fn rows(reports: Vec<wit_site::Report>) -> Vec<(String, u32)> {
        reports
            .iter()
            .map(|row| (word(&row.outcome), row.calls))
            .collect()
    }
    fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
        got.err().map_or("ok".to_string(), |o| word(&o))
    }
    let parts = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"subIssuesSummary":{{"total":0,"completed":0}},"subIssues":{{"totalCount":0,"pageInfo":{{"hasNextPage":true}},"nodes":[]}}}}}}}}}}"#
            )
            .into_bytes()
    };
    let blocker = r#"{"number":23,"state":"OPEN","repository":{"databaseId":1,"nameWithOwner":"acme/widget"}}"#;
    let hundred = vec![blocker; 100].join(",");
    let blockers = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"issueDependenciesSummary":{{"blockedBy":150}},"blockedBy":{{"totalCount":150,"nodes":[{hundred}]}}}}}}}}}}"#
            )
            .into_bytes()
    };
    let body_edits = |n: &str| {
        aliased_answer(
            &[(
                "s0",
                format!(
                    r#"{{"number":{n},"createdAt":"2026-11-20T09:00:00Z","userContentEdits":{{"totalCount":5,"nodes":[]}}}}"#
                ),
            )],
            "[]",
        )
    };
    let history = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[1]}}}}}}}}}}"#
            )
            .into_bytes()
    };
    let activity = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"pullRequest":{{"number":{n},"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[1]}}}}}}}}}}"#
            )
            .into_bytes()
    };
    let branch = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","prefix":"refs/heads/","target":{{"__typename":"Tree","oid":"{oid}"}}}}}}}}}}"#
            )
            .into_bytes()
    };
    let suites = vec!["{}"; 100].join(",");
    let branch_checks = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}","checkSuites":{{"totalCount":1001,"nodes":[{suites}]}},"status":{{"contexts":[]}}}}}}}}}}}}"#
            )
            .into_bytes()
    };
    let tag = |n: &str| {
        format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","target":{{"__typename":"Tree","oid":"{oid}"}}}}}}}}}}"#
            )
            .into_bytes()
    };
    // Each read: its name, the item asked, another item, the answer
    // for an item, the word of that answer for the item asked, and
    // the read of the item asked with its tally.
    type HeldRead = Box<dyn Fn() -> (String, Vec<(String, u32)>)>;
    type HeldRow<'a> = (
        &'a str,
        &'a str,
        &'a str,
        Vec<u8>,
        Vec<u8>,
        &'a String,
        HeldRead,
    );
    let ticket = || wit_site::TicketKey::Number("7".to_string());
    let reads: Vec<HeldRow> = vec![
        (
            "parts",
            "7",
            "8",
            parts("8"),
            parts("7"),
            // The walked read meets a page that says more and names no
            // mark to continue from: the wordless page is malformed.
            &malformed,
            Box::new(move || {
                let handle = Tickets::default();
                let got = failed(handle.parts(ticket()));
                (got, rows(Tickets::take_reports(&handle)))
            }),
        ),
        (
            "blockers",
            "7",
            "8",
            blockers("8"),
            blockers("7"),
            &cut,
            Box::new(move || {
                let handle = Tickets::default();
                let got = failed(handle.blockers(ticket()));
                (got, rows(Tickets::take_reports(&handle)))
            }),
        ),
        (
            "body-edits",
            "7",
            "8",
            body_edits("8"),
            body_edits("7"),
            &cut,
            Box::new(|| {
                let handle = Blueprints::default();
                let got = failed(handle.body_edits("7".to_string(), 10));
                (got, rows(Blueprints::take_reports(&handle)))
            }),
        ),
        (
            "history",
            "7",
            "8",
            history("8"),
            history("7"),
            &malformed,
            Box::new(move || {
                let handle = Tickets::default();
                let got = failed(handle.history(ticket(), wit_site::Window::Whole(10), None));
                (got, rows(Tickets::take_reports(&handle)))
            }),
        ),
        (
            "activity",
            "7",
            "8",
            activity("8"),
            activity("7"),
            &malformed,
            Box::new(|| {
                let handle = CodeHost::default();
                let got = failed(handle.activity("7".to_string(), wit_site::Window::Whole(10)));
                (got, rows(CodeHost::take_reports(&handle)))
            }),
        ),
        (
            "branch",
            "main",
            "other",
            branch("other"),
            branch("main"),
            &malformed,
            Box::new(|| {
                let handle = CodeHost::default();
                let got = failed(handle.branch("main".to_string()));
                (got, rows(CodeHost::take_reports(&handle)))
            }),
        ),
        (
            "branch-checks",
            "main",
            "other",
            branch_checks("other"),
            branch_checks("main"),
            &cut,
            Box::new(|| {
                let handle = CodeHost::default();
                let got =
                    failed(handle.branch_checks("main".to_string(), Some("build".to_string())));
                (got, rows(CodeHost::take_reports(&handle)))
            }),
        ),
        (
            "resolve-tag",
            "v1",
            "v2",
            tag("v2"),
            tag("v1"),
            &malformed,
            Box::new(|| {
                let handle = CodeHost::default();
                let got = failed(handle.resolve_tag("v1".to_string()));
                (got, rows(CodeHost::take_reports(&handle)))
            }),
        ),
    ];
    let mut wrong = Vec::new();
    for (name, asked_item, other, other_body, own_body, own_word, read) in reads {
        let ((got, tally), asked) = through(vec![answered(200, &[], &other_body)], &read);
        if got != inconsistent || tally != [(inconsistent.clone(), 1)] || asked.len() != 1 {
            wrong.push(format!(
                "{name} of {asked_item} answered for {other}: {got}, {tally:?}, {} asked",
                asked.len()
            ));
        }
        let ((got, tally), asked) = through(vec![answered(200, &[], &own_body)], &read);
        if &got != own_word || tally != [(own_word.clone(), 1)] || asked.len() != 1 {
            wrong.push(format!(
                "{name} of {asked_item} answered for itself: {got}, {tally:?}, {} asked",
                asked.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The aliased batch reads fail the read `NotFound` where the site
/// holds no project at all: `data.repository` null beside a
/// NOT_FOUND scoped to `["repository"]`, as the single keyed reads
/// do, and a status 404 or 410. The reads that answer a list give it
/// to every key asked, as a failed read always gave each key; the
/// together read of body edits fails the whole read `NotFound` at
/// both, for neither names one number. A repository
/// null with no error, with a FORBIDDEN, or with a NOT_FOUND scoped
/// to an alias below it stays `Unread(Malformed)`, and the NotFound
/// reaches the handle's tally.
#[test]
fn a_batch_read_of_a_project_the_site_holds_not_fails_not_found() {
    let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
    let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Malformed,
    )));
    let gone = |errors: &str| {
        format!(r#"{{"data":{{"repository":null}},"errors":{errors}}}"#).into_bytes()
    };
    let at =
        |kind: &str, path: &str| format!(r#"[{{"type":"{kind}","path":{path},"message":"x"}}]"#);
    fn numbers() -> Vec<String> {
        vec!["1".to_string(), "2".to_string()]
    }
    fn tickets() -> Vec<wit_site::TicketKey> {
        numbers()
            .into_iter()
            .map(wit_site::TicketKey::Number)
            .collect()
    }
    // Each read's answer, a word per key asked: the outcome's word, or
    // "ok"; a failed together read is its word for the whole.
    fn words<K, V>(answers: Vec<(K, Result<V, wit_site::Outcome>)>) -> Vec<String> {
        answers
            .into_iter()
            .map(|(_, got)| got.err().map_or("ok".to_string(), |o| word(&o)))
            .collect()
    }
    type BatchRead = Box<dyn Fn() -> Result<Vec<String>, String>>;
    let reads: Vec<(&str, BatchRead)> = vec![
        (
            "several",
            Box::new(move || Ok(words(Tickets::default().several(tickets())))),
        ),
        (
            "several-with-closers",
            Box::new(move || Ok(words(Tickets::default().several_with_closers(tickets())))),
        ),
        (
            "body-edits-of",
            Box::new(move || Ok(words(Blueprints::default().body_edits_of(numbers(), 10)))),
        ),
        (
            "body-edits-together",
            Box::new(move || {
                Blueprints::default()
                    .body_edits_together(numbers(), 10)
                    .map(words)
                    .map_err(|o| word(&o))
            }),
        ),
        (
            "as-blockers",
            Box::new(move || Ok(words(Board::default().as_blockers(numbers())))),
        ),
    ];
    for (name, read) in reads {
        let together = name == "body-edits-together";
        let unread = if together {
            Err(malformed.clone())
        } else {
            Ok(vec![malformed.clone(), malformed.clone()])
        };
        let none = if together {
            Err(not_found.clone())
        } else {
            Ok(vec![not_found.clone(), not_found.clone()])
        };
        let ok = |body: Vec<u8>| (200, body);
        let cases = [
            (
                ok(gone(&at("NOT_FOUND", r#"["repository"]"#))),
                none.clone(),
            ),
            ((404, Vec::new()), none.clone()),
            ((410, Vec::new()), none),
            (
                ok(gone(&at("FORBIDDEN", r#"["repository"]"#))),
                unread.clone(),
            ),
            (ok(gone("null")), unread.clone()),
            (ok(gone(&at("NOT_FOUND", r#"["repository","s0"]"#))), unread),
        ];
        for ((status, body), want) in cases {
            let (got, asked) = through(vec![answered(status, &[], &body)], &read);
            assert_eq!(asked.len(), 1, "{name}");
            assert_eq!(
                got,
                want,
                "{name}: {status} {}",
                String::from_utf8_lossy(&body)
            );
        }
    }
    let handle = Tickets::default();
    let _ = through(
        vec![answered(
            200,
            &[],
            &gone(&at("NOT_FOUND", r#"["repository"]"#)),
        )],
        || handle.several(tickets()),
    );
    let rows = Tickets::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(word(&rows[0].outcome), not_found);
}

/// The search reads hold the raw nodes of the search to the `first`
/// the host filled the document with, before a null or a node that is
/// no issue is dropped: one issue beside ten nodes that are none is
/// eleven nodes, more than a `first` of one gives, and no answer the
/// document can give, `Unread(Malformed)`, recorded.
#[test]
fn a_search_of_more_raw_nodes_than_its_first_reads_malformed() {
    // The search reads compose their own string under the named
    // instance's repository: without a naming they refuse before any
    // ask, so the law names one.
    name_the_project();
    let padded = String::from_utf8(search_answer("null"))
        .expect("utf-8")
        .replacen(
            r#""nodes":[{"#,
            r#""nodes":[null,null,null,null,null,{},{},{},{},{},{"#,
            1,
        );
    let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Malformed,
    )));
    let reply = || vec![answered(200, &[], padded.as_bytes())];
    let handle = Tickets::default();
    let (got, _) = through(reply(), || handle.recent(any_filter(), 1));
    assert_eq!(word(&got.expect_err("recent")), malformed);
    let rows = Tickets::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (got, _) = through(reply(), || {
        Tickets::default().search("x".to_string(), world::Within::Everything, None, 1)
    });
    assert_eq!(word(&got.expect_err("tickets search")), malformed);
    let (got, _) = through(reply(), || {
        Blueprints::default().search("x".to_string(), world::Within::Everything, None, 1)
    });
    assert_eq!(word(&got.expect_err("blueprints search")), malformed);
    // Eleven raw nodes are within a `first` of eleven.
    let (got, _) = through(reply(), || Tickets::default().recent(any_filter(), 11));
    assert_eq!(got.expect("eleven within eleven").items.len(), 1);
}

/// A read's answer names why it is no value, through the funnel and
/// on the handle's tally: a page that says more follows, or a full
/// page under a larger count, is `Unread(Cut)`; a count that
/// disagrees with the nodes the answer gives, or an answer that names
/// one thing twice, is `Unread(Inconsistent)`; and only an answer that
/// does not parse as its document is `Unread(Malformed)`.
#[test]
fn an_unread_answer_names_its_word_through_the_funnel() {
    let reply = |body: &str| vec![answered(200, &[], body.as_bytes())];
    let filter = || any_filter();
    let key = || wit_site::TicketKey::Number("7".to_string());
    type Case = (
        &'static str,
        Unread,
        Box<dyn Fn() -> Option<wit_site::Outcome>>,
    );
    let cases: Vec<Case> = vec![
        (
            r#"{"data":{"repository":{"databaseId":1,"issues":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
            Unread::Cut,
            Box::new(move || Tickets::default().list(filter(), 50).err()),
        ),
        (
            r#"{"data":{"repository":{"databaseId":1,"issues":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
            Unread::Cut,
            Box::new(move || {
                Tickets::default()
                    .closed_since(filter(), 1_770_000_000, 50)
                    .err()
            }),
        ),
        (
            r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
            Unread::Cut,
            Box::new(|| Tickets::default().kinds().err()),
        ),
        (
            r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":false},"nodes":[{"name":"Bug"},{"name":"Bug"}]}}}}"#,
            Unread::Inconsistent,
            Box::new(|| Tickets::default().kinds().err()),
        ),
        (
            r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
            Unread::Cut,
            Box::new(|| Tickets::default().marks(50).err()),
        ),
        (
            r#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"subIssuesSummary":{"total":3,"completed":0},"subIssues":{"totalCount":3,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#,
            Unread::Inconsistent,
            Box::new(move || Tickets::default().parts(key()).err()),
        ),
        (
            r#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"issueDependenciesSummary":{"blockedBy":2},"blockedBy":{"totalCount":2,"nodes":[]}}}}}"#,
            Unread::Inconsistent,
            Box::new(move || Tickets::default().blockers(key()).err()),
        ),
        (
            r#"{"data":{"repository":{"refs":{"totalCount":3,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"v1","target":{"__typename":"Commit","oid":"0123456789abcdef0123456789abcdef01234567"}},{"name":"v2","target":{"__typename":"Commit","oid":"0123456789abcdef0123456789abcdef01234567"}},{"name":"v3","target":{"__typename":"Commit","oid":"0123456789abcdef0123456789abcdef01234567"}}]}}}}"#,
            Unread::Cut,
            Box::new(|| CodeHost::default().tags(2).err()),
        ),
        (
            r#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"v1","target":{"__typename":"Commit","oid":"0123456789abcdef0123456789abcdef01234567"}},{"name":"v1","target":{"__typename":"Commit","oid":"0123456789abcdef0123456789abcdef01234567"}}]}}}}"#,
            Unread::Inconsistent,
            Box::new(|| CodeHost::default().tags(500).err()),
        ),
        (
            r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":true},"nodes":[]}}}}}"#,
            Unread::Cut,
            Box::new(|| CodeHost::default().changed_files("5".to_string(), 50).err()),
        ),
        (
            r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#,
            Unread::Inconsistent,
            Box::new(|| CodeHost::default().changed_files("5".to_string(), 50).err()),
        ),
        (
            "this is no json at all",
            Unread::Malformed,
            Box::new(move || Tickets::default().list(filter(), 50).err()),
        ),
    ];
    for (body, want, read) in cases {
        let (got, asked) = through(reply(body), &read);
        assert_eq!(asked.len(), 1, "{body}");
        assert!(got.is_some(), "a value for {body}");
        let got = got.expect("an unread answer");
        assert!(unread_as(&got, want), "{body}: {got:?}, want {want:?}");
    }
    // The word reaches the handle's tally as the read met it.
    let handle = Tickets::default();
    let body =
        r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#;
    let _ = through(reply(body), || handle.kinds());
    let rows = Tickets::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(unread_as(&rows[0].outcome, Unread::Cut), "{rows:?}");
}

/// A history answer of `n` events, the page info saying `more`.
fn history_answer(n: usize, more: bool) -> Vec<u8> {
    let events = vec![
        r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null}"#;
        n
    ];
    format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
}

/// An activity answer of `n` events, the page info saying `more`.
fn activity_answer(n: usize, more: bool) -> Vec<u8> {
    let events = vec![r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z"}"#; n];
    format!(
            r#"{{"data":{{"repository":{{"pullRequest":{{"number":5,"events":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
}

/// The window whole answers every page, within its bound: the history
/// and the activity read the forward document on under the cursor the
/// page before gave, to the page that says nothing follows. More events
/// than the bound are `Unread(Cut)`, and no page is asked past them; a
/// cursor given twice is `Unread(Inconsistent)`.
#[test]
fn a_window_whole_answers_within_its_bound_or_is_cut() {
    let key = || wit_site::TicketKey::Number("7".to_string());
    let whole = wit_site::Window::Whole;
    let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
    let (got, _) = through(reply(history_answer(2, false)), || {
        Tickets::default().history(key(), whole(10), None)
    });
    let took = got.expect("the whole history");
    assert_eq!(took.items.len(), 2);
    assert!(!took.more);
    let two = |read: fn(usize, bool) -> Vec<u8>| {
        vec![
            answered(200, &[], &read(100, true)),
            answered(200, &[], &read(2, false)),
        ]
    };
    let (got, asked) = through(two(history_answer), || {
        Tickets::default().history(key(), whole(102), None)
    });
    let took = got.expect("both pages of the history");
    assert_eq!((took.items.len(), took.more), (102, false));
    let on: Vec<serde_json::Value> = asked
        .iter()
        .map(|ask| serde_json::from_slice(ask.body.as_deref().expect("a body")).expect("json"))
        .collect();
    assert_eq!(
        on,
        [
            serde_json::json!({"operation": "IssueEvents", "variables": {}}),
            serde_json::json!({"operation": "IssueEvents", "variables": {"cursor": "c"}}),
        ]
    );
    for (replies, bound, asks, want) in [
        (two(history_answer), 101, 2, Unread::Cut),
        (two(history_answer), 99, 1, Unread::Cut),
        (reply(history_answer(2, true)), 10, 2, Unread::Inconsistent),
    ] {
        let (got, asked) = through(replies, || {
            Tickets::default().history(key(), whole(bound), None)
        });
        assert!(unread_as(&got.expect_err("no whole history"), want));
        assert_eq!(asked.len(), asks);
    }
    let (got, _) = through(reply(activity_answer(2, false)), || {
        CodeHost::default().activity("5".to_string(), whole(10))
    });
    let took = got.expect("the whole activity");
    assert_eq!(took.items.len(), 2);
    assert!(!took.more);
    let (got, asked) = through(two(activity_answer), || {
        CodeHost::default().activity("5".to_string(), whole(102))
    });
    let took = got.expect("both pages of the activity");
    assert_eq!((took.items.len(), took.more), (102, false));
    let on: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_deref().expect("a body")).expect("json");
    assert_eq!(
        on,
        serde_json::json!({"operation": "PullEvents",
            "variables": {"number": "5", "cursor": "c"}})
    );
    for (replies, bound, asks, want) in [
        (two(activity_answer), 101, 2, Unread::Cut),
        (two(activity_answer), 99, 1, Unread::Cut),
        (reply(activity_answer(2, true)), 10, 2, Unread::Inconsistent),
    ] {
        let (got, asked) = through(replies, || {
            CodeHost::default().activity("5".to_string(), whole(bound))
        });
        assert!(unread_as(&got.expect_err("no whole activity"), want));
        assert_eq!(asked.len(), asks);
    }
}

/// The notes read its one page whole: a Link that names a next page,
/// or more items than the bound, is `Unread(Cut)`, never a page passed
/// off as the whole list; a page within its bound answers whole. The
/// releases read walks its pages under its own laws; a list longer
/// than the bound is the cut here too. No page size of zero is ever
/// asked: a bound of zero asks a page of one, so an item past it is
/// seen and cut.
#[test]
fn the_rest_lists_answer_whole_or_cut_and_never_ask_a_page_of_zero() {
    let key = || wit_site::TicketKey::Number("7".to_string());
    let whole = wit_site::Window::Whole;
    let (got, _) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
        Tickets::default().notes(key(), whole(5))
    });
    let took = got.expect("the whole notes");
    assert_eq!(took.items.len(), 2);
    assert!(!took.more);
    let (got, _) = through(
        vec![
            answered(200, &[NEXT], TWO_COMMENTS),
            answered(200, &[], b"[]"),
        ],
        || Tickets::default().notes(key(), whole(5)),
    );
    let took = got.expect("the page that says nothing ends the walk");
    assert_eq!(took.items.len(), 2);
    let (got, asked) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
        Tickets::default().notes(key(), whole(0))
    });
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    assert_eq!(
        asked[0].query[0],
        ("per_page".to_string(), "100".to_string()),
        "the route's own fixed page of a hundred, never a page of zero"
    );
    let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
        CodeHost::default().releases(5)
    });
    assert_eq!(got.expect("the whole releases").len(), 3);
    let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
        CodeHost::default().releases(2)
    });
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    let (got, asked) = through(vec![answered(200, &[], THREE_RELEASES)], || {
        CodeHost::default().releases(0)
    });
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
}

/// One page of the planted notes world: `count` notes with ids from
/// `from`, untouched, one author, the list as the rest answers it.
fn notes_page_body(from: u64, count: u64) -> Vec<u8> {
    let items: Vec<String> = (0..count)
        .map(|i| {
            let id = from + i;
            format!(
                r#"{{"id":{id},"node_id":"IC_{id}","html_url":"https://github.com/acme/widget/issues/7#issuecomment-{id}","body":"Word {id}.","created_at":"2026-11-20T10:00:00Z","updated_at":"2026-11-20T10:00:00Z","user":{{"login":"Lee","id":5,"type":"User"}}}}"#
            )
        })
        .collect();
    format!("[{}]", items.join(",")).into_bytes()
}

/// The whole notes read walks its pages: the route's own fixed hundred
/// a page, the page numbers rising, until a page says nothing follows.
/// Two pages answer a hundred and fifty notes whole in two requests; a
/// note the pages tell twice is `Unread(Inconsistent)`; more taken than
/// the caller's bound is the cut, never a short list; and a list still
/// saying more at the walk's own page cap is the cut, the walk turning
/// no page past it.
#[test]
fn the_whole_notes_walk_turns_its_pages_and_cuts_where_the_walk_stops() {
    let key = || wit_site::TicketKey::Number("7".to_string());
    let q = |p: usize| {
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), p.to_string()),
        ]
    };
    let (got, asked) = through(
        vec![
            answered(200, &[NEXT], &notes_page_body(1, 100)),
            answered(200, &[], &notes_page_body(101, 50)),
        ],
        || Tickets::default().notes(key(), wit_site::Window::Whole(200)),
    );
    let took = got.expect("the two pages answer whole");
    assert_eq!(took.items.len(), 150, "every note of both pages held");
    assert!(!took.more);
    assert_eq!(asked.len(), 2, "one request a page");
    assert_eq!(asked[0].query, q(1));
    assert_eq!(asked[1].query, q(2));
    let (got, asked) = through(
        vec![
            answered(200, &[NEXT], &notes_page_body(1, 100)),
            answered(200, &[NEXT], &notes_page_body(101, 100)),
        ],
        || Tickets::default().notes(key(), wit_site::Window::Whole(150)),
    );
    assert!(unread_as(&got.expect_err("over the bound"), Unread::Cut));
    assert_eq!(
        asked.len(),
        2,
        "the bound cuts during the walk, never a part as the whole"
    );
    let (got, asked) = through(
        vec![
            answered(200, &[NEXT], &notes_page_body(1, 100)),
            answered(200, &[], &notes_page_body(1, 100)),
            answered(200, &[NEXT], &notes_page_body(1, 100)),
            answered(200, &[], &notes_page_body(1, 100)),
        ],
        || Tickets::default().notes(key(), wit_site::Window::Whole(200)),
    );
    assert!(
        unread_as(&got.expect_err("a note told twice"), Unread::Inconsistent),
        "the walk holds every note once, once more told"
    );
    assert_eq!(asked.len(), 4, "the whole walk is asked once more");
    let running: Vec<_> = (0..50u64)
        .map(|p| answered(200, &[NEXT], &notes_page_body(p * 100 + 1, 100)))
        .collect();
    let (got, asked) = through(running, || {
        Tickets::default().notes(key(), wit_site::Window::Whole(6000))
    });
    assert!(
        unread_as(&got.expect_err("still running at the cap"), Unread::Cut),
        "a list still saying more at the cap is the cut, not a part"
    );
    assert_eq!(asked.len(), 50, "the walk turns no page past the cap");
}

/// Notes stand oldest first, so a note published between two pages
/// lands at the end and pushes nothing: it is a note deleted in between
/// that shifts the pages, the last one of page one sliding onto page
/// two, so that the walk would see it twice and refuse. As the tags
/// walk does, the whole walk is asked once more: the settled pages
/// answer whole in four requests. A note the pages keep telling twice
/// leaves the second `Unread(Inconsistent)` standing, the walk asking
/// its pages once more and no more.
#[test]
fn a_note_published_between_the_pages_is_walked_once_more() {
    let key = || wit_site::TicketKey::Number("7".to_string());
    let (got, asked) = through(
        vec![
            answered(200, &[NEXT], &notes_page_body(1, 3)),
            answered(200, &[], &notes_page_body(3, 3)),
            answered(200, &[NEXT], &notes_page_body(2, 3)),
            answered(200, &[], &notes_page_body(5, 3)),
        ],
        || Tickets::default().notes(key(), wit_site::Window::Whole(200)),
    );
    let took = got.expect("the once more answers the shifting list whole");
    assert_eq!(took.items.len(), 6, "the six notes of the settled pages");
    assert!(!took.more);
    assert_eq!(asked.len(), 4, "two pages, the whole walk once more");
    let (got, asked) = through(
        vec![
            answered(200, &[NEXT], &notes_page_body(1, 3)),
            answered(200, &[], &notes_page_body(3, 3)),
            answered(200, &[NEXT], &notes_page_body(1, 3)),
            answered(200, &[], &notes_page_body(3, 3)),
        ],
        || Tickets::default().notes(key(), wit_site::Window::Whole(200)),
    );
    assert!(
        unread_as(
            &got.expect_err("the second word stands"),
            Unread::Inconsistent
        ),
        "a note told twice in both readings is no answer"
    );
    assert_eq!(asked.len(), 4, "the walk asks its pages once more, no more");
}

/// A method answers `Unread(Cut)` past its bound: a list the one
/// answer gives whole but longer than the caller takes is cut, never
/// handed over longer than the bound. And a search answer of more
/// hits than the `first` its document was filled with does not parse
/// as it: `Unread(Malformed)`.
#[test]
fn a_whole_list_past_its_bound_is_cut() {
    let reply = |body: &str| vec![answered(200, &[], body.as_bytes())];
    let two_types = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":false},"nodes":[{"id":"LA_1","name":"area1"},{"id":"LA_2","name":"area2"}]}}}}"#;
    let (got, _) = through(reply(two_types), || Tickets::default().marks(1));
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    let (got, _) = through(reply(two_types), || Tickets::default().marks(2));
    assert_eq!(got.expect("whole").len(), 2);
    let files = r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false},"nodes":[{"path":"a","additions":1,"deletions":0},{"path":"b","additions":1,"deletions":0}]}}}}}"#;
    let (got, _) = through(reply(files), || {
        CodeHost::default().changed_files("5".to_string(), 1)
    });
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    let tags = r#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}},{"name":"b","target":{"__typename":"Commit","oid":"bbbbbbb"}}]}}}}"#;
    let (got, _) = through(reply(tags), || CodeHost::default().tags(1));
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    let node = |n: u32| {
        format!(
            r#"{{"number":{n},"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{n}","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null}}"#
        )
    };
    let list = format!(
        r#"{{"data":{{"repository":{{"databaseId":1,"issues":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{},{}]}}}}}}}}"#,
        node(1),
        node(2)
    );
    let (got, _) = through(reply(&list), || Tickets::default().list(any_filter(), 1));
    assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
    let hits = format!(
        r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{},{}]}}}}}}"#,
        node(1),
        node(2)
    );
    let (got, _) = through(reply(&hits), || Tickets::default().recent(any_filter(), 1));
    assert!(unread_as(&got.expect_err("malformed"), Unread::Malformed));
}

// The site's refusal of a whole persisted answer: an answer of 200 whose
// errors stand at the top level with no data is GitHub's word that it
// ran nothing, and the read is refused for it, never read as an answer
// that does not parse. The world's refusal holds no word, so the error's
// type goes to the log's line, and its message nowhere.

/// The recorded answers of `tests/recorded/refused/graphql`.
pub(crate) mod refused_answers {
    pub(crate) const EXCESSIVE_PAGINATION: &[u8] =
        include_bytes!("../../../tests/recorded/refused/graphql/excessive-pagination.json");
    pub(crate) const RESOURCE_LIMITS: &[u8] =
        include_bytes!("../../../tests/recorded/refused/graphql/resource-limits.json");
    pub(crate) const UNKNOWN_KIND: &[u8] =
        include_bytes!("../../../tests/recorded/refused/graphql/unknown-kind.json");
    pub(crate) const NO_PLAIN_TYPE: &[u8] =
        include_bytes!("../../../tests/recorded/refused/graphql/no-plain-type.json");
    pub(crate) const PARTIAL: &[u8] =
        include_bytes!("../../../tests/recorded/refused/graphql/partial.json");
}

/// The recent tickets read answered `body` once, on a named instance:
/// the world's outcome as one word, the lines the log was told, and the
/// rows the handle recorded.
fn recent_answered(body: &[u8]) -> (String, Vec<String>, usize) {
    name_the_project();
    let _ = crate::wit_shell::told_lines();
    let handle = Tickets::default();
    let (got, asked) = through(vec![answered(200, &[], body)], || {
        handle.recent(any_filter(), 1)
    });
    assert_eq!(asked.len(), 1, "one ask, never asked again");
    let got = word(&got.expect_err("no value"));
    let rows = Tickets::take_reports(&handle).len();
    (got, crate::wit_shell::told_lines(), rows)
}

/// The world's word of a refusal.
fn refused_word(refusal: Refusal) -> String {
    word(&crate::bindings::outcome_to_world(Outcome::Refused(
        refusal,
    )))
}

/// A page past the site's `first` limit: GitHub's EXCESSIVE_PAGINATION
/// with no data is the read refused as invalid, the type told once on
/// the log beside the operation, and recorded once.
#[test]
fn an_excessive_pagination_answer_of_recent_tickets_is_refused_invalid() {
    let (got, told, rows) = recent_answered(refused_answers::EXCESSIVE_PAGINATION);
    assert_eq!(got, refused_word(Refusal::Invalid));
    assert_eq!(
        told,
        ["SearchIssues refused by GitHub: EXCESSIVE_PAGINATION"]
    );
    assert_eq!(rows, 1, "recorded once");
}

/// A cost past the site's limits, with a null data beside it, is the
/// same refusal, its own type told.
#[test]
fn a_resource_limits_answer_of_recent_tickets_is_refused_invalid() {
    let (got, told, rows) = recent_answered(refused_answers::RESOURCE_LIMITS);
    assert_eq!(got, refused_word(Refusal::Invalid));
    assert_eq!(
        told,
        ["SearchIssues refused by GitHub: RESOURCE_LIMITS_EXCEEDED"]
    );
    assert_eq!(rows, 1, "recorded once");
}

/// A type this copy does not know is a refusal it does not know, its
/// plain word told all the same.
#[test]
fn an_unknown_type_of_recent_tickets_is_an_unknown_refusal() {
    let (got, told, _) = recent_answered(refused_answers::UNKNOWN_KIND);
    assert_eq!(got, refused_word(Refusal::Unknown));
    assert_eq!(told, ["SearchIssues refused by GitHub: UNKNOWN_KIND"]);
}

/// A type that is no plain word is a refusal of no named type: the
/// line names no type, and nothing of the type or the message, which
/// may carry names, reaches the log.
#[test]
fn a_type_that_is_no_plain_word_is_an_unnamed_refusal() {
    let (got, told, _) = recent_answered(refused_answers::NO_PLAIN_TYPE);
    assert_eq!(got, refused_word(Refusal::Unknown));
    assert_eq!(
        told,
        ["SearchIssues refused by GitHub: an error of no named type"]
    );
    assert!(told.iter().all(|line| !line.contains("acme")), "{told:?}");
}

/// The spent-budget word stays the priced pool spent until the reset,
/// though no data stands beside it, and no refusal is told.
#[test]
fn a_rate_limited_answer_of_recent_tickets_stays_spent() {
    name_the_project();
    let _ = crate::wit_shell::told_lines();
    let body =
        br#"{"data":null,"errors":[{"type":"RATE_LIMITED","message":"API rate limit exceeded"}]}"#;
    let headers = [
        ("x-ratelimit-remaining", "0"),
        ("x-ratelimit-reset", "1797500000"),
    ];
    let (got, _) = through(vec![answered(200, &headers, body)], || {
        Tickets::default().recent(any_filter(), 1)
    });
    let spent = word(&crate::bindings::outcome_to_world(Outcome::Spent {
        pool: Pool::Priced,
        until: tehas_ports::At::new(1797500000),
    }));
    assert_eq!(word(&got.expect_err("spent")), spent);
    assert!(crate::wit_shell::told_lines().is_empty(), "no refusal told");
}

/// An answer with data beside its errors is no refusal of the site: it
/// reads as it always read, the answer that does not parse, and no
/// refusal is told.
#[test]
fn a_partial_answer_of_recent_tickets_reads_as_before() {
    let (got, told, _) = recent_answered(refused_answers::PARTIAL);
    assert!(
        got == word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed
        ))),
        "{got}"
    );
    assert!(told.is_empty(), "{told:?}");
}

/// The batch reads answer the keys asked: alias i is the i-th asked
/// key, and each asked key has exactly one answer, in the order asked.
/// A null alias that carries a NOT_FOUND error scoped to its own path
/// is `NotFound` for that key alone; any other error, an answer that
/// leaves an asked key out, one that names a number not asked, and
/// one with an alias past the keys, each fail the read, and every key
/// then answers the read's outcome, as it does when the host fails.
/// More than ten keys, the aliases a document holds, are refused,
/// `Refused(Invalid)` for each, and a key that is no number cannot be
/// asked by number, `Refused(Unsupported)` for each; neither asks the
/// host. No key is ever dropped, and none is made up.
#[test]
fn a_batch_answers_each_asked_key_once_in_the_order_asked() {
    let n = |k: &str| wit_site::TicketKey::Number(k.to_string());
    let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
    let found = || {
        aliased_answer(
            &[("s0", ticket_node(7)), ("s1", "null".to_string())],
            &format!("[{}]", not_found_at("s1")),
        )
    };
    let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
    let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Malformed,
    )));
    let (got, asked) = through(reply(found()), || {
        Tickets::default().several(vec![n("7"), n("31")])
    });
    assert_eq!(asked.len(), 1);
    assert_eq!(
        batch_words(&got),
        [
            format!("{:?} ok", n("7")),
            format!("{:?} {not_found}", n("31"))
        ]
    );
    let (got, _) = through(reply(found()), || {
        Tickets::default().several_with_closers(vec![n("7"), n("31")])
    });
    assert_eq!(
        batch_words(&got),
        [
            format!("{:?} ok", n("7")),
            format!("{:?} {not_found}", n("31"))
        ]
    );
    let blockers = || {
        aliased_answer(
            &[
                (
                    "s0",
                    r#"{"__typename":"Issue","number":3,"state":"OPEN"}"#.to_string(),
                ),
                ("s1", "null".to_string()),
            ],
            &format!("[{}]", not_found_at("s1")),
        )
    };
    let (got, _) = through(reply(blockers()), || {
        Board::default().as_blockers(vec!["3".to_string(), "999999".to_string()])
    });
    assert_eq!(
        batch_words(&got),
        ["\"3\" ok".to_string(), format!("\"999999\" {not_found}")]
    );
    let (got, _) = through(reply(found()), || {
        Blueprints::default().body_edits_of(vec!["7".to_string(), "31".to_string()], 10)
    });
    assert_eq!(
        batch_words(&got),
        ["\"7\" ok".to_string(), format!("\"31\" {not_found}")]
    );
    // What fails the read gives every asked key the read's outcome.
    let failing = [
        aliased_answer(
            &[("s0", ticket_node(7)), ("s1", "null".to_string())],
            r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
        ),
        aliased_answer(
            &[("s0", ticket_node(7)), ("s1", ticket_node(31))],
            &format!("[{}]", not_found_at("s1")),
        ),
        aliased_answer(
            &[("s0", ticket_node(7)), ("s1", "null".to_string())],
            "null",
        ),
        aliased_answer(&[("s0", ticket_node(7))], "null"),
        aliased_answer(
            &[
                ("s0", ticket_node(7)),
                ("s1", ticket_node(31)),
                ("s2", ticket_node(5)),
            ],
            "null",
        ),
    ];
    for body in failing {
        let (got, _) = through(reply(body.clone()), || {
            Tickets::default().several(vec![n("7"), n("31")])
        });
        assert_eq!(
            batch_words(&got),
            [
                format!("{:?} {malformed}", n("7")),
                format!("{:?} {malformed}", n("31"))
            ],
            "{}",
            String::from_utf8_lossy(&body)
        );
    }
    let (got, _) = through(vec![answered(503, &[], b"")], || {
        Tickets::default().several(vec![n("7"), n("31")])
    });
    assert_eq!(got.len(), 2, "a failed read still answers each key");
    assert!(got.iter().all(|(_, a)| a.is_err()));
    // More than ten keys, and a key that is no number, ask no host.
    let eleven: Vec<wit_site::TicketKey> = (1..=11).map(|i| n(&i.to_string())).collect();
    let (got, asked) = through(reply(found()), || {
        Tickets::default().several(eleven.clone())
    });
    assert!(asked.is_empty());
    assert_eq!(got.len(), 11);
    assert!(got.iter().all(|(_, a)| a.as_ref().is_err_and(invalid)));
    let keyed = vec![n("7"), wit_site::TicketKey::Key("elsewhere/7".to_string())];
    let (got, asked) = through(reply(found()), || Tickets::default().several(keyed.clone()));
    assert!(asked.is_empty());
    assert_eq!(got.len(), 2);
    for (answer, key) in got.iter().zip(&keyed) {
        assert_eq!(format!("{:?}", answer.0), format!("{key:?}"));
        refused(answer.1.as_ref().expect_err("refused"));
    }
    let numbers: Vec<String> = (1..=11).map(|i| i.to_string()).collect();
    let (got, asked) = through(reply(blockers()), || {
        Board::default().as_blockers(numbers.clone())
    });
    assert!(asked.is_empty());
    assert_eq!(got.len(), 11);
    let (got, asked) = through(reply(found()), || Tickets::default().several(Vec::new()));
    assert!(asked.is_empty());
    assert!(got.is_empty());
}

/// A node that names another number is that key's `Unread(Inconsistent)`,
/// not a malformed answer for every key. Structural failures still fail the
/// whole read: an asked key left out, an alias past the keys, and a node whose
/// number does not parse.
#[test]
fn a_batch_node_of_another_number_is_inconsistent_for_its_key_only() {
    let key = |number: &str| wit_site::TicketKey::Number(number.to_string());
    let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Inconsistent,
    )));
    let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
    let wrong = || aliased_answer(&[("s0", ticket_node(7)), ("s1", ticket_node(40))], "null");

    let (got, asked) = through(reply(wrong()), || {
        Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
    });
    assert_eq!(asked.len(), 1);
    assert_eq!(
        batch_words(&got),
        ["\"7\" ok".to_string(), format!("\"31\" {inconsistent}")]
    );

    let (got, _) = through(
        reply(aliased_answer(&[("s0", ticket_node(40))], "null")),
        || Tickets::default().what_is("7".to_string()),
    );
    assert_eq!(
        word(&got.expect_err("another number is inconsistent")),
        inconsistent
    );

    let (got, _) = through(reply(wrong()), || {
        Tickets::default().several(vec![key("7"), key("31")])
    });
    assert_eq!(
        batch_words(&got),
        [
            format!("{:?} ok", key("7")),
            format!("{:?} {inconsistent}", key("31"))
        ]
    );

    let (got, _) = through(reply(wrong()), || {
        Tickets::default().several_with_closers(vec![key("7"), key("31")])
    });
    assert_eq!(
        batch_words(&got),
        [
            format!("{:?} ok", key("7")),
            format!("{:?} {inconsistent}", key("31"))
        ]
    );

    let (got, _) = through(reply(wrong()), || {
        Board::default().as_blockers(vec!["7".to_string(), "31".to_string()])
    });
    assert_eq!(
        batch_words(&got),
        ["\"7\" ok".to_string(), format!("\"31\" {inconsistent}")]
    );

    let (got, _) = through(reply(wrong()), || {
        Blueprints::default().body_edits_of(vec!["7".to_string(), "31".to_string()], 10)
    });
    assert_eq!(
        batch_words(&got),
        ["\"7\" ok".to_string(), format!("\"31\" {inconsistent}")]
    );

    let (got, _) = through(reply(wrong()), || {
        Blueprints::default()
            .body_edits_together(vec!["7".to_string(), "31".to_string()], 10)
            .map(|answers| batch_words(&answers))
    });
    assert_eq!(
        got.expect("the read answers"),
        ["\"7\" ok".to_string(), format!("\"31\" {inconsistent}")]
    );

    // A shared TooLarge answer makes each body read alone. The wrong node
    // in the first alone read is inconsistent for that body alone too.
    let (got, asked) = through(
        vec![
            Err(Error::TooLarge),
            answered(
                200,
                &[],
                &aliased_answer(&[("s0", ticket_node(40))], "null"),
            ),
            answered(
                200,
                &[],
                &aliased_answer(&[("s0", ticket_node(31))], "null"),
            ),
        ],
        || Blueprints::default().body_edits_of(vec!["7".to_string(), "31".to_string()], 10),
    );
    assert_eq!(asked.len(), 3);
    assert_eq!(
        batch_words(&got),
        [format!("\"7\" {inconsistent}"), "\"31\" ok".to_string()]
    );
}

/// Thirty numbers are more than the ten a document holds. Asked in one
/// call they are refused and nothing is sent. Asked in parts of ten, as
/// the factory's host asks them, each part is one request, so three in
/// all, and the parts joined answer every number once in the order
/// asked. The host fills in the numbers of a part from its call, so the
/// request names none of them.
#[test]
fn thirty_numbers_asked_in_parts_of_ten_cost_three_requests() {
    type Read<'a> = &'a dyn Fn(Vec<String>) -> Vec<String>;
    let keys = |nos: Vec<String>| nos.into_iter().map(wit_site::TicketKey::Number).collect();
    let reads: [(&str, Read); 6] = [
        ("what they are", &|nos| {
            batch_words(&Tickets::default().what_are(nos))
        }),
        ("several", &|nos| {
            batch_words(&Tickets::default().several(keys(nos)))
        }),
        ("several with closers", &|nos| {
            batch_words(&Tickets::default().several_with_closers(keys(nos)))
        }),
        ("as blockers", &|nos| {
            batch_words(&Board::default().as_blockers(nos))
        }),
        ("body edits of", &|nos| {
            batch_words(&Blueprints::default().body_edits_of(nos, 10))
        }),
        ("body edits together", &|nos| {
            let got = Blueprints::default().body_edits_together(nos, 10);
            batch_words(&got.unwrap_or_default())
        }),
    ];
    let thirty: Vec<String> = (1..=30).map(|no| no.to_string()).collect();
    let places = ["s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9"];
    for (name, read) in reads {
        let answers: Vec<_> = [0u64, 10, 20]
            .map(|past| {
                let nodes: Vec<_> = places
                    .into_iter()
                    .zip((past + 1..).map(ticket_node))
                    .collect();
                answered(200, &[], &aliased_answer(&nodes, "null"))
            })
            .to_vec();
        let (got, asked) = through(answers.clone(), || read(thirty.clone()));
        assert!(asked.is_empty(), "{name}: thirty in one call send nothing");
        assert!(!got.iter().any(|said| said.ends_with(" ok")), "{name}");
        let (got, asked) = through(answers, || {
            let parts = thirty.chunks(10).map(|part| read(part.to_vec()));
            parts.flatten().collect::<Vec<String>>()
        });
        assert_eq!(asked.len(), 3, "{name}: one request for each part of ten");
        assert_eq!(got.len(), 30, "{name}: each number has its one answer");
        for (no, said) in thirty.iter().zip(&got) {
            let whole = said.contains(&format!("\"{no}\"")) && said.ends_with(" ok");
            assert!(whole, "{name}: {no} in the order asked: {said}");
        }
    }
}

/// The read of a note's history asks the site by the comment's
/// global id, which names no repository: the answer could be a
/// comment of any repository the credential reads. Until the
/// factory's document selects the comment's repository, it answers
/// the ports' `Refused(Unsupported)` through its handle and asks no
/// host.
#[test]
fn the_comment_history_reads_refuse_before_any_request() {
    let body = br#"{"data":{"repository":{"id":"R_kgDOV9AT5Q"},"nodes":[]}}"#;
    let ok = || answered(200, &[], body);
    let (got, asked) = through(vec![ok()], || {
        Tickets::default().note_edits("IC_kwDOV9AT5c8AAAABrNMQ6A".to_string(), 10)
    });
    refused(&got.expect_err("refused"));
    assert!(asked.is_empty(), "note-edits asked the host");
}

/// The three realms, in the order the manifest names them, so the
/// host's realm of the instance meets the one the supplier answers.
#[test]
fn the_realms_are_the_manifests_three_in_order() {
    assert_eq!(
        <Site as wit_site::Guest>::realms(),
        vec![
            wit_site::Realm::CodeHost,
            wit_site::Realm::Issues,
            wit_site::Realm::Tickets,
        ]
    );
}

/// The committed mapping reads: the component can answer from it
/// without a file, a network or a clock (10.2: the core is pure,
/// these bytes are its whole knowledge of the routes).
#[test]
fn the_committed_mapping_reads() {
    assert!(mapping().is_some(), "the component cannot read its mapping");
}

/// The operations that answer through the shell are exactly the
/// served reads of the mapping, and the registration word counts
/// them: an operation joins `readable` and raises `SERVED` together,
/// never one without the other.
#[test]
fn the_served_reads_are_registered_together_with_the_count() {
    let want: BTreeSet<String> = SERVED_READS
        .iter()
        .map(|read| read.operation.to_string())
        .collect();
    assert_eq!(*readable(), want);
    assert_eq!(
        SERVED.load(std::sync::atomic::Ordering::SeqCst),
        readable().len(),
        "the count and the set disagree"
    );
}

/// The gates open for each served read: the mapping names its route,
/// something is served, and it is readable, so the funnel asks the
/// shell for it rather than refusing. A served read that is not
/// named `port.method` is a graphql read: its document must stand in
/// the persisted corpus, or it is not served at all.
#[test]
fn the_served_reads_open_the_gates() {
    let m = mapping().expect("the committed mapping");
    for read in SERVED_READS {
        assert!(
            matches!(serving(read.port, read.method), Serving::Ask { .. }),
            "{}.{} is a served read and must ask, not refuse",
            read.port,
            read.method
        );
        assert!(
            m.route(read.operation).is_some(),
            "no route for {}",
            read.operation
        );
        if !read.operation.contains('.') {
            assert!(
                crate::corpus::document(read.operation).is_some(),
                "{} is served without a persisted document",
                read.operation
            );
        }
    }
}

/// A graphql operation the corpus does not hold reaches no host: the
/// funnel reads its unbuildable call as its invalid input, fail
/// closed, before any request (the route-level law is
/// `tests/operations_laws.rs`).
#[test]
fn an_operation_with_no_document_refuses_before_any_request() {
    let m = routes::Mapping {
        mapping: routes::MAPPING,
        origins: vec![routes::Origin {
            id: "api".to_string(),
            host: String::new(),
            credential: "factory".to_string(),
        }],
        routes: vec![routes::Route {
            operation: "Ghost".to_string(),
            kind: routes::Kind::Graphql,
            method: Some("POST".to_string()),
            path: Some("/graphql".to_string()),
            origin: "api".to_string(),
            keys: Vec::new(),
            pools: vec!["calls".to_string()],
            credential: "factory".to_string(),
            accept: None,
            expect_size: None,
            limit: None,
            when: None,
            variables: Vec::new(),
        }],
        methods: Default::default(),
    };
    let mut host = fake(status(200));
    let got = ask(&mut host, &m, "Ghost", &no_words());
    assert!(host.asked.is_empty(), "a ghost operation asked the host");
    assert!(
        matches!(
            got,
            wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
        ),
        "{got:?}"
    );
}

/// An operation the component does not register answers as the trait
/// says, the ports' `Refused(Unsupported)`, whether or not the
/// mapping happens to hold its route: fail closed, never fail open.
#[test]
fn an_unregistered_operation_refuses() {
    // Reads of a realm that opens but whose route the mapping
    // does not hold, so no word can be given for them:
    refused(&answer("code_host", "compare"));
    refused(&answer("tickets", "members"));
    // Routes the mapping holds that this round does not register:
    // the attachments' sinks ride an origin of their own, and the
    // writes wait for their realm to open at all.
    refused(&answer("code_host", "release_download"));
    refused(&answer("labels", "create"));
    refused(&answer("labels", "update"));
}

/// Each served read carries the caller's own words to the funnel:
/// the number of the ticket and the page number of the walk for the
/// notes read, the page size there the route's own fixed word of a
/// hundred, the size of the list for the releases read, and nothing
/// else. A ticket named by a key and not a number gives no word for
/// the route's `number`: no host is asked and the answer is the ports'
/// invalid input, fail closed.
#[test]
fn the_served_reads_carry_their_words() {
    let m = mapping().expect("the committed mapping");
    let key = wit_site::TicketKey::Number("12".to_string());
    let mut host = fake(status(200));
    let _ = ask(&mut host, m, "tickets.notes", &notes_page_words(&key, 1));
    assert_eq!(host.asked.len(), 1);
    let asked = &host.asked[0];
    assert_eq!(asked.origin, "api");
    assert_eq!(asked.method, "GET");
    assert_eq!(asked.path, "/repos/{owner}/{repo}/issues/{number}/comments");
    assert_eq!(asked.args, vec![("number".to_string(), "12".to_string())]);
    assert_eq!(
        asked.query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string()),
        ]
    );
    assert!(asked.headers.is_empty());
    assert!(asked.body.is_none());

    // The walk carries the page number and no other word of its own:
    // the second page rides the same fixed hundred, named two.
    let mut host = fake(status(200));
    let _ = ask(&mut host, m, "tickets.notes", &notes_page_words(&key, 2));
    assert_eq!(
        host.asked[0].query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "2".to_string()),
        ]
    );
    let mut host = fake(status(200));
    let _ = ask(&mut host, m, "tickets.notes", &notes_page_words(&key, 3));
    assert_eq!(
        host.asked[0].query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "3".to_string()),
        ]
    );
    let mut host = fake(status(200));
    let _ = ask(&mut host, m, "code_host.releases", &releases_words(100, 1));
    let asked = &host.asked[0];
    assert_eq!(asked.origin, "api");
    assert_eq!(asked.method, "GET");
    assert_eq!(asked.path, "/repos/{owner}/{repo}/releases");
    assert!(asked.args.is_empty());
    assert_eq!(
        asked.query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string()),
        ]
    );
    let mut host = fake(status(200));
    let _ = ask(
        &mut host,
        m,
        "code_host.releases",
        &releases_words(u32::MAX.clamp(1, PAGE_SIZE_MAX), 1),
    );
    assert_eq!(
        host.asked[0].query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string()),
        ]
    );

    // A keyed ticket has no number for the route: the words build
    // nothing, no host is asked, and the answer is invalid.
    let mut host = fake(status(200));
    let got = ask(
        &mut host,
        m,
        "tickets.notes",
        &notes_page_words(&wit_site::TicketKey::Key("somewhere/else".to_string()), 1),
    );
    assert!(host.asked.is_empty(), "a request left on no number");
    assert!(
        matches!(
            got,
            wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
        ),
        "{got:?}"
    );
}

/// A served read whose answer the tables cannot decode fails closed
/// and is never answered as data: a 2xx body the core cannot read
/// comes back as the ports' unread word, a failure status as its
/// named outcome, and neither ever as a value made up here.
#[test]
fn a_served_read_that_cannot_be_decoded_fails_closed() {
    let m = mapping().expect("the committed mapping");
    let handle = Tickets::default();
    let got = handle.answered_by(
        &mut fake(answered(200, &[], b"no answer of the port")),
        m,
        "tickets.notes",
        &notes_call(),
    );
    assert!(
        matches!(got, wit_site::Outcome::Unread(_)),
        "an undecodable 2xx must read as unread, never as data: {got:?}"
    );
    let got = handle.answered_by(&mut fake(status(404)), m, "tickets.notes", &notes_call());
    assert!(
        matches!(got, wit_site::Outcome::NotFound),
        "a missing item reads as its named outcome: {got:?}"
    );
}

/// The registration names the shell's own answerer: the function
/// that carries a request to the world's `http.request` is the
/// shell's `Gate`, held where the host always reaches (the realms).
#[test]
fn the_shell_answers_with_the_gate() {
    let ask: Ask = *SHELL.get_or_init(|| <Gate as Transport>::request);
    let want: Ask = <Gate as Transport>::request;
    assert!(std::ptr::fn_addr_eq(ask, want));
}

/// A method the mapping does not name at all answers as the trait
/// says: the ports' `Refused(Unsupported)`.
#[test]
fn a_method_outside_the_mapping_refuses() {
    refused(&answer("identity", "account"));
    refused(&answer("code_host", "compare"));
}

/// The caller's words of one notes read.
fn notes_call() -> Call {
    Call {
        arguments: vec![("number".to_string(), "12".to_string())],
        query: vec![("per_page".to_string(), "100".to_string())],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// Every field of the request reaches the host whole: the shell adds,
/// drops and rewrites nothing on the way.
#[test]
fn every_outbound_field_crosses_whole() {
    let request = Outbound {
        origin: "api".to_string(),
        method: "PATCH".to_string(),
        path: "/repos/{owner}/{repo}/labels/{name}".to_string(),
        args: vec![("name".to_string(), "a/b c".to_string())],
        query: vec![("page".to_string(), "2".to_string())],
        headers: vec![("accept".to_string(), "application/json".to_string())],
        body: Some(b"{}".to_vec()),
    };
    let mut host = fake(status(200));
    let _ = send(&mut host, &request, Pool::Calls);
    assert_eq!(host.asked.len(), 1);
    let asked = &host.asked[0];
    assert_eq!(asked.origin, request.origin);
    assert_eq!(asked.method, request.method);
    assert_eq!(asked.path, request.path);
    assert_eq!(asked.args, request.args);
    assert_eq!(asked.query, request.query);
    assert_eq!(asked.headers, request.headers);
    assert_eq!(asked.body, request.body);
}

/// The request the mapping builds is the one the host is asked.
#[test]
fn the_mapping_s_request_reaches_the_host_unchanged() {
    let m = mapping().expect("the committed mapping");
    let mut host = fake(status(200));
    let _ = ask(&mut host, m, "tickets.notes", &notes_call());
    assert_eq!(host.asked.len(), 1);
    let asked = &host.asked[0];
    assert_eq!(asked.origin, "api");
    assert_eq!(asked.method, "GET");
    assert_eq!(asked.path, "/repos/{owner}/{repo}/issues/{number}/comments");
    assert_eq!(asked.args, vec![("number".to_string(), "12".to_string())]);
    assert_eq!(
        asked.query,
        vec![("per_page".to_string(), "100".to_string())]
    );
    assert!(asked.headers.is_empty());
    assert!(asked.body.is_none());
}

/// Every status reads through the one table into the ports' named
/// outcome: the signed-out credential, the denial, the missing item,
/// the moved item, the server's own failure, the site's refusal of
/// the content it was sent, and every other non-2xx failing closed
/// as an unread answer. A 2xx passes to the body arm, which reads as
/// bytes the component cannot read until a reader is served
/// (tehas-factory#3325); a failure status is never that arm.
#[test]
fn a_status_answer_decodes_to_its_named_outcome() {
    let m = mapping().expect("the committed mapping");
    let want = |outcome: tehas_ports::Outcome| word(&crate::bindings::outcome_to_world(outcome));
    let server = || {
        want(tehas_ports::Outcome::Unavailable {
            why: tehas_ports::Passing::Server,
            sent: tehas_ports::Sent::Maybe,
        })
    };
    let cases = [
        (401, want(tehas_ports::Outcome::SignedOut)),
        (403, want(tehas_ports::Outcome::Forbidden)),
        (404, want(tehas_ports::Outcome::NotFound)),
        (410, want(tehas_ports::Outcome::NotFound)),
        (500, server()),
        (503, server()),
        (
            301,
            want(tehas_ports::Outcome::Conflict(tehas_ports::Lost::Elsewhere)),
        ),
        (304, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
        (
            422,
            want(tehas_ports::Outcome::Refused(tehas_ports::Refusal::Invalid)),
        ),
        (200, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
    ];
    for (code, want) in cases {
        let got = ask(&mut fake(status(code)), m, "tickets.notes", &notes_call());
        assert_eq!(word(&got), want, "{code}");
    }
}

/// A limit reads as the pool spent until the reset GitHub itself
/// gave, uncapped: 429, and a 403 whose headers say no budget left or
/// whose body says GitHub's limit words, each with a readable reset.
/// The pool is the route's first pool, and the time is the header's
/// own, in GitHub's words.
#[test]
fn a_rate_limit_is_spent_until_the_reset_github_gave() {
    let m = mapping().expect("the committed mapping");
    let want = word(&crate::bindings::outcome_to_world(
        tehas_ports::Outcome::Spent {
            pool: tehas_ports::Pool::Calls,
            until: tehas_ports::At::new(12345),
        },
    ));
    let cases = [
        (
            429u16,
            &[
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "12345"),
            ][..],
            &b"{}"[..],
        ),
        (
            403,
            &[
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "12345"),
            ][..],
            &b"{}"[..],
        ),
        (
            403,
            &[("x-ratelimit-reset", "12345")][..],
            &b"API Rate Limit exceeded"[..],
        ),
        (429, &[("x-ratelimit-reset", "12345")][..], &b"{}"[..]),
    ];
    for (code, headers, body) in cases {
        let reply = answered(code, headers, body);
        let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
        assert_eq!(word(&got), want, "{code} {headers:?}");
    }
}

/// A limit with no readable reset is a passing failure, never a
/// guessed time: 429 with the rate-limit headers absent (the host's
/// default answer carries none until tehas-factory#3345 grants the
/// extra), and a reset that is not a decimal of digits.
#[test]
fn a_rate_limit_with_no_reset_is_a_passing_failure() {
    let m = mapping().expect("the committed mapping");
    let want = word(&crate::bindings::outcome_to_world(
        tehas_ports::Outcome::Unavailable {
            why: tehas_ports::Passing::Server,
            sent: tehas_ports::Sent::Maybe,
        },
    ));
    let cases = [
        (429u16, &[][..], &b"{}"[..]),
        (429, &[("x-ratelimit-remaining", "0")][..], &b"{}"[..]),
        (403, &[("x-ratelimit-remaining", "0")][..], &b"{}"[..]),
        (
            403,
            &[("x-ratelimit-reset", "not a time")][..],
            &b"secondary rate limit"[..],
        ),
        (429, &[("x-ratelimit-reset", "-5")][..], &b"{}"[..]),
        (429, &[("etag", "\"a\"")][..], &b"API RATE LIMIT"[..]),
    ];
    for (code, headers, body) in cases {
        let reply = answered(code, headers, body);
        let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
        assert_eq!(word(&got), want, "{code} {headers:?}");
    }
}

/// A 403 that is no limit is the plain denial: no zero remaining, no
/// limit words, no reset to read.
#[test]
fn a_403_that_is_no_limit_is_forbidden() {
    let m = mapping().expect("the committed mapping");
    let want = word(&crate::bindings::outcome_to_world(
        tehas_ports::Outcome::Forbidden,
    ));
    let cases = [
        (&[][..], &b"{}"[..]),
        (&[("x-ratelimit-remaining", "5")][..], &b"{}"[..]),
        (&[("etag", "\"a\"")][..], &b"no words of a limit here"[..]),
    ];
    for (headers, body) in cases {
        let reply = answered(403, headers, body);
        let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
        assert_eq!(word(&got), want, "{headers:?}");
    }
}

/// An answer header is read whatever case the host let it through in:
/// the rate-limit words spelled as the spec names them still find the
/// reset and the zero.
#[test]
fn an_answer_header_is_read_whatever_its_case() {
    let m = mapping().expect("the committed mapping");
    let want = word(&crate::bindings::outcome_to_world(
        tehas_ports::Outcome::Spent {
            pool: tehas_ports::Pool::Calls,
            until: tehas_ports::At::new(12345),
        },
    ));
    let reply = answered(
        429,
        &[
            ("X-RateLimit-Remaining", "0"),
            ("X-RateLimit-Reset", "12345"),
        ],
        b"{}",
    );
    let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
    assert_eq!(word(&got), want);
}

/// A failed call on a handle is counted once per outcome it met, and
/// taken once: the first take reads one row per port and outcome,
/// with the calls it met, and the second reads only what the calls
/// met since. Every row comes through the one recorder production
/// uses: the status and error rows through [`Handle::answered_by`]
/// with a fake host, the refusal through a served method's answer.
#[test]
fn each_failed_call_is_counted_once_and_taken_once() {
    let m = mapping().expect("the committed mapping");
    let handle = Tickets::default();
    for _ in 0..3 {
        let _ = handle.answered_by(&mut fake(status(404)), m, "tickets.notes", &notes_call());
    }
    let _ = handle.answered_by(
        &mut fake(Err(Error::Cut)),
        m,
        "tickets.notes",
        &notes_call(),
    );
    // A method the mapping does not serve yet answers through the
    // funnel too, and its refusal is a met outcome.
    let _ = handle.delta(None, 100);
    let rows = Tickets::take_reports(&handle);
    let got: Vec<(world::PortName, String, u32)> = rows
        .iter()
        .map(|row| (row.port, word(&row.outcome), row.calls))
        .collect();
    let name = |outcome: tehas_ports::Outcome| word(&crate::bindings::outcome_to_world(outcome));
    assert_eq!(
        got,
        vec![
            (
                world::PortName::Tickets,
                name(tehas_ports::Outcome::NotFound),
                3,
            ),
            (
                world::PortName::Tickets,
                name(tehas_ports::Outcome::Unread(Unread::Cut)),
                1,
            ),
            (
                world::PortName::Tickets,
                name(tehas_ports::Outcome::Refused(Refusal::Unsupported)),
                1,
            ),
        ],
        "{got:?}"
    );
    assert!(
        Tickets::take_reports(&handle).is_empty(),
        "a second take read rows that were already taken"
    );

    // A write resource's row names the port of the realm it writes:
    // the tickets handle's tally is the tickets port's own word.
    let writes = TicketWrites::default();
    let _ = writes.mark(
        wit_site::TicketKey::Number(String::new()),
        wit_site::Mark::Unknown,
    );
    let rows = TicketWrites::take_reports(&writes);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1);
}

/// Each error of the host answers as its named outcome, and the
/// adapter asks once: it never sends a request again on its own.
#[test]
fn an_error_answers_as_its_named_outcome_and_is_never_retried() {
    use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
    let m = mapping().expect("the committed mapping");
    for error in [
        Error::Refused(Rule::Route),
        Error::RefusedAfterSend(Rule::Writes),
        Error::Timeout(WorldSent::Maybe),
        Error::Unavailable(WorldSent::No),
        Error::TooLarge,
        Error::Cut,
        Error::Spent,
    ] {
        let mut host = fake(Err(error));
        let got = ask(&mut host, m, "tickets.notes", &notes_call());
        let want = crate::bindings::outcome_to_world(failure(error).outcome);
        assert_eq!(word(&got), word(&want), "{error:?}");
        assert_eq!(host.asked.len(), 1, "{error:?} was asked again");
    }
}

/// The plugin's own bad input reaches no host: it answers as an
/// invalid input, never as a port not served.
#[test]
fn the_plugins_own_bad_input_is_refused_as_invalid() {
    let m = mapping().expect("the committed mapping");
    let mut host = fake(status(200));
    let mut bad = notes_call();
    bad.arguments.clear();
    let got = ask(&mut host, m, "tickets.notes", &bad);
    assert!(host.asked.is_empty());
    assert!(
        matches!(
            got,
            wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
        ),
        "{got:?}"
    );
}

/// A handle made now has met no call, so its reports are the empty
/// list, and the three unwired web words answer as unwired, never as
/// a refusal. The new ticket link is a web link, which the world's
/// rule holds whole: the component knows no owner or name, so it
/// answers a reserved link (`.invalid`, RFC 6761) that keeps the rule
/// and opens nothing, whatever the title and text.
#[test]
fn reports_and_web_words_answer_as_unwired() {
    assert!(Tickets::take_reports(&Tickets::default()).is_empty());
    assert!(CodeHost::take_reports(&CodeHost::default()).is_empty());
    for (title, text) in [("", ""), ("A b", "c&d")] {
        let link =
            Tickets::new_ticket_link(&Tickets::default(), title.to_string(), text.to_string());
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(link, "https://adapter.invalid/");
    }
}

/// The ticket named by its number, as a body cites it.
fn ticket_cite(number: &str) -> wit_site::Cite {
    wit_site::Cite::Ticket(world::RefTicketKey::Here(wit_site::TicketKey::Number(
        number.to_string(),
    )))
}

/// The ticket named by its key, as a body cites it.
fn ticket_key_cite(key: &str) -> wit_site::Cite {
    wit_site::Cite::Ticket(world::RefTicketKey::Here(wit_site::TicketKey::Key(
        key.to_string(),
    )))
}

/// The ticket of another project, as a body cites it.
fn ticket_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
    wit_site::Cite::Ticket(world::RefTicketKey::Elsewhere(
        world::RefTicketKeyElsewhere {
            project: project.to_string(),
            item: item.to_string(),
        },
    ))
}

/// The blueprint named by its number, as a body cites it.
fn blueprint_cite(number: &str) -> wit_site::Cite {
    wit_site::Cite::Blueprint(world::RefBlueprintNo::Here(number.to_string()))
}

/// The blueprint of another project, as a body cites it.
fn blueprint_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
    wit_site::Cite::Blueprint(world::RefBlueprintNo::Elsewhere(
        world::RefBlueprintNoElsewhere {
            project: project.to_string(),
            item: item.to_string(),
        },
    ))
}

/// The change named by its number, as a body cites it.
fn change_cite(number: &str) -> wit_site::Cite {
    wit_site::Cite::Change(world::RefChangeNo::Here(number.to_string()))
}

/// The change of another project, as a body cites it.
fn change_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
    wit_site::Cite::Change(world::RefChangeNo::Elsewhere(world::RefChangeNoElsewhere {
        project: project.to_string(),
        item: item.to_string(),
    }))
}

/// The account, as a body cites it.
fn account_cite(login: &str) -> wit_site::Cite {
    wit_site::Cite::Account(login.to_string())
}

/// What each of the three handles that cites answers to `what`.
fn cited_by_each_handle(what: &wit_site::Cite) -> Vec<String> {
    vec![
        Tickets::cite(&Tickets::default(), what.clone()),
        CodeHost::cite(&CodeHost::default(), what.clone()),
        Blueprints::cite(&Blueprints::default(), what.clone()),
    ]
}

/// What each of the three handles that links answers to `what`.
fn linked_by_each_handle(what: &wit_site::Cite) -> Vec<Option<String>> {
    vec![
        Tickets::link(&Tickets::default(), what.clone()),
        CodeHost::link(&CodeHost::default(), what.clone()),
        Blueprints::link(&Blueprints::default(), what.clone()),
    ]
}

/// Once the host has named the project, a cite is the word GitHub
/// writes for the item: the number held by a sharp sign for an item
/// of this project, the project before the sharp sign for an item of
/// another, the at sign before an account, and the marker or the mark
/// quoted as code. A mark that is no word cites as nothing, and so
/// does a marker the table cannot write.
#[test]
fn naming_the_instance_makes_every_cite_answer_the_site_word() {
    name_the_project();
    let cases = [
        (ticket_cite("42"), "#42"),
        (ticket_key_cite("TEH-11"), "#TEH-11"),
        (ticket_elsewhere_cite("other/thang", "9"), "other/thang#9"),
        (blueprint_cite("7"), "#7"),
        (
            blueprint_elsewhere_cite("other/thang", "5"),
            "other/thang#5",
        ),
        (change_cite("8"), "#8"),
        (change_elsewhere_cite("other/thang", "6"), "other/thang#6"),
        (account_cite("octo"), "@octo"),
    ];
    for (what, want) in cases {
        for got in cited_by_each_handle(&what) {
            assert_eq!(got, want, "{what:?}");
        }
    }
}

/// A cited marker is the one render's words quoted as code, and a
/// cited mark is the word table's label quoted as code; a mark or a
/// marker the table cannot write quotes nothing.
#[test]
fn a_cited_marker_and_mark_are_the_quoted_table_words() {
    name_the_project();
    use crate::bindings::tehas::adapter::outcome::{Act, State};
    let cases = [
        (
            wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
            "`<!-- tehas:hold-cleared -->`",
        ),
        (wit_site::Cite::Marker(wit_site::Marker::Unknown), ""),
        (
            wit_site::Cite::Mark(wit_site::Mark::Act(Act::Approve)),
            "`tehas:ready`",
        ),
        (
            wit_site::Cite::Mark(wit_site::Mark::State(State::NeedsPerson)),
            "`needs-human-attention`",
        ),
        (
            wit_site::Cite::Mark(wit_site::Mark::Project("area/ui".to_string())),
            "`area/ui`",
        ),
        (wit_site::Cite::Mark(wit_site::Mark::Act(Act::Unknown)), ""),
        (
            wit_site::Cite::Mark(wit_site::Mark::Project("bad*name".to_string())),
            "",
        ),
    ];
    for (what, want) in cases {
        for got in cited_by_each_handle(&what) {
            assert_eq!(got, want, "{what:?}");
        }
    }
}

/// Without the naming, every cite answers the empty word: the web
/// words of the site come from the instance and are never guessed.
#[test]
fn every_cite_answers_unwired_until_the_instance_is_named() {
    for what in [
        ticket_cite("42"),
        ticket_key_cite("TEH-11"),
        blueprint_cite("7"),
        change_cite("8"),
        account_cite("octo"),
        wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
        wit_site::Cite::Mark(wit_site::Mark::Act(
            crate::bindings::tehas::adapter::outcome::Act::Approve,
        )),
    ] {
        for got in cited_by_each_handle(&what) {
            assert_eq!(got, "", "{what:?}");
        }
    }
}

/// Once named, the link of an item of this project is its page on
/// the site: a ticket's and a blueprint's on the issues page of the
/// named project, a change's on its pull request page, each a web
/// link the world's rule holds whole. An item of another project, a
/// ticket no number, an account, a marker and a mark link nothing:
/// a page built from these words for another project could be
/// another project's page, a key has no page of its own, and a login
/// does not say whose page it is.
#[test]
fn naming_the_instance_opens_the_pages_of_its_items() {
    name_the_project();
    let pages = [
        (
            ticket_cite("42"),
            "https://github.com/acme/widget/issues/42",
        ),
        (
            blueprint_cite("7"),
            "https://github.com/acme/widget/issues/7",
        ),
        (change_cite("8"), "https://github.com/acme/widget/pull/8"),
    ];
    for (what, want) in pages {
        for got in linked_by_each_handle(&what) {
            let got = got.expect("a page");
            assert!(tehas_ports::WebLink::new(&got).is_ok(), "{got:?}");
            assert_eq!(got, want, "{what:?}");
        }
    }
    for what in [
        ticket_key_cite("TEH-11"),
        ticket_elsewhere_cite("other/thang", "9"),
        blueprint_elsewhere_cite("other/thang", "5"),
        change_elsewhere_cite("other/thang", "6"),
        account_cite("octo"),
        wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
    ] {
        for got in linked_by_each_handle(&what) {
            assert!(got.is_none(), "{what:?}: {got:?}");
        }
    }
}

/// Without the naming, no link answers: the component knows no owner
/// and no name to build a page from.
#[test]
fn every_link_answers_unwired_until_the_instance_is_named() {
    for what in [ticket_cite("42"), blueprint_cite("7"), change_cite("8")] {
        for got in linked_by_each_handle(&what) {
            assert!(got.is_none(), "{what:?}");
        }
    }
}

/// Once named, the new ticket link is the page that files a ticket
/// on the named project, with the title and the text filled in and
/// each held out of the query's shape. A link too long for a web
/// link leaves the text out, then the title, and never breaks the
/// rule.
#[test]
fn naming_the_instance_files_tickets_on_the_projects_page() {
    name_the_project();
    let link = Tickets::new_ticket_link(&Tickets::default(), "A b".to_string(), "c&d".to_string());
    assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
    assert_eq!(
        link,
        "https://github.com/acme/widget/issues/new?title=A%20b&body=c%26d"
    );
    let long = "x".repeat(9_000);
    let link = Tickets::new_ticket_link(&Tickets::default(), "keep me".to_string(), long.clone());
    assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
    assert_eq!(
        link,
        "https://github.com/acme/widget/issues/new?title=keep%20me"
    );
    let link = Tickets::new_ticket_link(&Tickets::default(), long.clone(), long);
    assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
    assert_eq!(link, "https://github.com/acme/widget/issues/new");
}

/// Once named, the files a text links to on the site's stores answer
/// by the stores' link shapes: a file link carries its name and an
/// asset link carries none, each once in the order the text links
/// them, its id the link as it stands in the text. The stores are the
/// site and the store of pasted images, the two origins the manifest
/// grants: a link of no store shape, a link of the image store of
/// another shape than its one number and one name, and a link of a
/// store the manifest grants no origin, name no file.
#[test]
fn naming_the_instance_names_the_files_a_text_links_to() {
    name_the_project();
    let text = "see https://github.com/acme/widget/files/12/report%20one.pdf, \
                    https://github.com/acme/widget/assets/7/deadbeef, \
                    https://github.com/user-attachments/files/3/log.txt, \
                    https://user-images.githubusercontent.com/12345/x.png, \
                    https://user-images.githubusercontent.com/assets/7/deadbeef and \
                    https://example.com/acme/widget/files/1/skip.png";
    let got = Blueprints::attachments_in(&Blueprints::default(), text.to_string());
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(
        got[0].id,
        "https://github.com/acme/widget/files/12/report%20one.pdf"
    );
    assert_eq!(got[0].link, got[0].id);
    assert_eq!(got[0].name.as_deref(), Some("report%20one.pdf"));
    assert_eq!(
        got[1].id,
        "https://github.com/acme/widget/assets/7/deadbeef"
    );
    assert_eq!(got[1].name, None);
    assert_eq!(
        got[2].id,
        "https://github.com/user-attachments/files/3/log.txt"
    );
    assert_eq!(got[2].name.as_deref(), Some("log.txt"));
    assert_eq!(
        got[3].id,
        "https://user-images.githubusercontent.com/12345/x.png"
    );
    assert_eq!(got[3].name.as_deref(), Some("x.png"));
    assert!(
        got.iter()
            .all(|a| !a.id.contains("assets/7/deadbeef") || a.id.starts_with("https://github.com/")),
        "the image store holds one number and one name alone: {got:?}"
    );
    assert!(got.iter().all(|a| a.size.is_none()));
    let twice = format!("{text} and again {text}");
    assert_eq!(
        Blueprints::attachments_in(&Blueprints::default(), twice).len(),
        4,
        "each file once"
    );
}

/// The names of the files `text` links to, once the project is named.
fn names_in(text: &str) -> Vec<Option<String>> {
    name_the_project();
    Blueprints::attachments_in(&Blueprints::default(), text.to_string())
        .into_iter()
        .map(|file| file.name)
        .collect()
}

/// GitHub cleans the name it puts into the address of a file, and the
/// words of the link hold the name the person gave it: that one is the
/// file's name, and the link stays as it stands in the text.
#[test]
fn a_file_has_the_name_the_words_of_its_link_hold() {
    let store = "https://github.com/user-attachments/files";
    for (words, address, want) in [
        ("report..txt", "report.txt", "report..txt"),
        ("tilde~name.txt", "tilde.name.txt", "tilde~name.txt"),
        ("two words.txt", "two.words.txt", "two words.txt"),
        (
            "p\u{e4}\u{e4}t\u{f6}s.md",
            "paatos.md",
            "p\u{e4}\u{e4}t\u{f6}s.md",
        ),
        ("LOG.TXT", "log.txt", "LOG.TXT"),
        ("Makefile", "Makefile", "Makefile"),
        // Brackets and the backslash markdown puts before a mark.
        ("a [1].txt", "a.1.txt", "a [1].txt"),
        (r"a\_b \[x.txt", "a_b.x.txt", "a_b [x.txt"),
    ] {
        let link = format!("{store}/7/{address}");
        for text in [
            format!("see [{words}]({link}) and more"),
            format!("[other]\n- [{words}](<{link}>)"),
            format!("[first](https://example.com/a) [{words}]({link} \"a title\")"),
        ] {
            assert_eq!(names_in(&text), [Some(want.to_string())], "{text}");
            let files = Blueprints::attachments_in(&Blueprints::default(), text.clone());
            assert_eq!((&files[0].id, &files[0].link), (&link, &link), "{text}");
        }
    }
    let image = "![my photo.png](https://user-images.githubusercontent.com/1/2-x.png)";
    assert_eq!(names_in(image), [Some("my photo.png".to_string())]);
}

/// Where the words of a link hold no name of the file, the address's
/// name stands: a link with no words, words of another ending, by which
/// a caller would take the file for another kind, and words that make no
/// name. An asset has no name, whatever its words are.
#[test]
fn a_file_whose_link_words_are_no_name_keeps_the_name_of_its_address() {
    let link = "https://github.com/user-attachments/files/7/log.txt";
    let long = format!("[{}.txt]({link})", "x".repeat(252));
    for text in [
        link.to_string(),
        format!("({link})"),
        format!("[]({link})"),
        format!("[see the log]({link})"),
        format!("[log.html]({link})"),
        format!("[log.txt\nmore.txt]({link})"),
        format!("other.txt]({link})"),
        format!(r"\[other.txt]({link})"),
        format!("[other.txt] ({link})"),
        long,
    ] {
        assert_eq!(names_in(&text), [Some("log.txt".to_string())], "{text}");
    }
    let asset = "![shot.png](https://github.com/user-attachments/assets/7-a)";
    assert_eq!(names_in(asset), [None]);
}

/// A typed name is made safe for the name of one file: nothing in it
/// leaves the folder, breaks the line, reads as an escape or hides.
#[test]
fn a_typed_name_is_made_safe_for_a_file_name() {
    for (words, want) in [
        ("../../etc/a.txt", ".._.._etc_a.txt"),
        (r"c:\\dir\\a.txt", "c:_dir_a.txt"),
        ("a%2fb.txt", "a_2fb.txt"),
        ("a.html?.txt", "a.html_.txt"),
        ("a\u{0}\tb\r.txt", "a__b_.txt"),
        ("a\u{202e}b\u{200b}.txt", "a_b_.txt"),
        ("  a.txt ", "a.txt"),
    ] {
        let text = format!("[{words}](https://github.com/acme/widget/files/7/x.txt)");
        assert_eq!(names_in(&text), [Some(want.to_string())], "{words:?}");
    }
    for words in [".", "..", " "] {
        let text = format!("[{words}](https://github.com/acme/widget/files/7/x)");
        assert_eq!(names_in(&text), [Some("x".to_string())], "{words:?}");
    }
}

/// Without the naming, no file is named: the rule of the site's own
/// store is a word of the site, and the component knows no site.
#[test]
fn attachments_in_answer_unwired_until_the_instance_is_named() {
    let text = "see https://github.com/acme/widget/files/12/report.pdf and \
                    https://github.com/user-attachments/assets/7/deadbeef";
    assert!(Blueprints::attachments_in(&Blueprints::default(), text.to_string()).is_empty());
}

/// Once named, the meter answers each request a handle made: one
/// call and one point apiece, held under the caller the handle
/// opened by, the port of the call and the pool the route names.
#[test]
fn naming_the_instance_makes_the_meter_count_each_request() {
    name_the_project();
    let handle = Tickets {
        reports: RefCell::default(),
        caller: Some("cycle.report".to_string()),
    };
    let (got, asked) = through(
        vec![Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: b"[]".to_vec(),
        })],
        || {
            handle.notes(
                wit_site::TicketKey::Number("12".to_string()),
                wit_site::Window::Whole(10),
            )
        },
    );
    got.expect("the notes read");
    assert_eq!(asked.len(), 1);
    let rows = <Site as wit_site::Guest>::meter();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].caller, "cycle.report");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].pool, world::Pool::Calls);
    assert_eq!(rows[0].calls, 1);
    assert_eq!(rows[0].points, 1);
    // A second call grows the one row of its kind, and a call of
    // another handle under another caller makes its own row.
    let other = Tickets {
        reports: RefCell::default(),
        caller: Some("dispatch.poll".to_string()),
    };
    let (got, _) = through(
        vec![
            Ok(Answer {
                status: 200,
                headers: Vec::new(),
                body: b"[]".to_vec(),
            }),
            Ok(Answer {
                status: 200,
                headers: Vec::new(),
                body: b"[]".to_vec(),
            }),
        ],
        || {
            handle
                .notes(
                    wit_site::TicketKey::Number("12".to_string()),
                    wit_site::Window::Whole(10),
                )
                .expect("the notes read");
            other
                .notes(
                    wit_site::TicketKey::Number("13".to_string()),
                    wit_site::Window::Whole(10),
                )
                .expect("the notes read");
            true
        },
    );
    assert!(got);
    let rows = <Site as wit_site::Guest>::meter();
    assert_eq!(rows.len(), 2, "{rows:?}");
    let cycle = rows
        .iter()
        .find(|r| r.caller == "cycle.report")
        .expect("the row");
    assert_eq!(cycle.calls, 2);
    assert_eq!(cycle.points, 2);
    let poll = rows
        .iter()
        .find(|r| r.caller == "dispatch.poll")
        .expect("the row");
    assert_eq!(poll.calls, 1);
}

/// Without the naming, the meter answers no row: it is the meter of
/// an instance the host never named.
#[test]
fn the_meter_answers_unwired_until_the_instance_is_named() {
    let handle = Tickets {
        reports: RefCell::default(),
        caller: Some("cycle.report".to_string()),
    };
    let (got, _) = through(
        vec![Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: b"[]".to_vec(),
        })],
        || {
            handle.notes(
                wit_site::TicketKey::Number("12".to_string()),
                wit_site::Window::Whole(10),
            )
        },
    );
    got.expect("the notes read");
    assert!(<Site as wit_site::Guest>::meter().is_empty());
}

/// The first naming holds: a later one changes no answer, and the
/// web words keep the project the component first heard.
#[test]
fn the_first_naming_of_the_instance_holds() {
    name_the_project();
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "other".to_string(),
        name: "thang".to_string(),
    });
    assert_eq!(Tickets::cite(&Tickets::default(), ticket_cite("42")), "#42");
    let link = Tickets::link(&Tickets::default(), ticket_cite("42")).expect("a page");
    assert_eq!(link, "https://github.com/acme/widget/issues/42");
}

/// Words that are no repository answer as no words: the component
/// builds no web word from a pair it cannot hold as one project, and
/// keeps every answer unwired rather than a page of a project that
/// cannot be.
#[test]
fn instance_words_that_are_no_repository_answer_as_unnamed() {
    let cases = [
        ("", "widget"),
        ("acme", ""),
        ("ac me", "widget"),
        ("acme", "wi/dget"),
        (".", "widget"),
        ("acme", ".."),
    ];
    for (owner, name) in cases {
        <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
            owner: owner.to_string(),
            name: name.to_string(),
        });
        assert!(
            Tickets::cite(&Tickets::default(), ticket_cite("42")).is_empty(),
            "{owner:?} {name:?}"
        );
        assert!(
            Tickets::link(&Tickets::default(), ticket_cite("42")).is_none(),
            "{owner:?} {name:?}"
        );
        let link = Tickets::new_ticket_link(&Tickets::default(), "a".to_string(), "b".to_string());
        assert_eq!(link, NO_TICKET_LINK, "{owner:?} {name:?}");
        assert!(
            Blueprints::attachments_in(
                &Blueprints::default(),
                "https://github.com/acme/widget/files/1/a.txt".to_string()
            )
            .is_empty(),
            "{owner:?} {name:?}"
        );
    }
}

/// The marks of the closed set name the labels of the word table,
/// read through the world's export: the acts, the states, the
/// choices and the epic, the twenty words, so the host can invert
/// them and a caller writes no word of its own.
#[test]
fn every_mark_of_the_closed_set_names_its_label() {
    use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};
    let cases = [
        (wit_site::Mark::Act(Act::Approve), "tehas:ready"),
        (wit_site::Mark::Act(Act::Plan), "tehas:plan"),
        (wit_site::Mark::Act(Act::Refine), "tehas:refine"),
        (wit_site::Mark::Act(Act::Finish), "tehas:finish"),
        (wit_site::Mark::Act(Act::Block), "tehas:blocked"),
        (wit_site::Mark::Act(Act::Pause), "tehas:pause"),
        (wit_site::Mark::State(State::Running), "tehas:running"),
        (wit_site::Mark::State(State::Planning), "tehas:planning"),
        (wit_site::Mark::State(State::Refreshing), "tehas:refreshing"),
        (
            wit_site::Mark::State(State::AwaitingMerge),
            "tehas:awaiting-merge",
        ),
        (wit_site::Mark::State(State::Shipped), "tehas:shipped"),
        (wit_site::Mark::State(State::Question), "tehas:question"),
        (
            wit_site::Mark::State(State::NeedsPerson),
            "needs-human-attention",
        ),
        (wit_site::Mark::State(State::Replaced), "tehas:replaced"),
        (wit_site::Mark::State(State::Refined), "tehas:refined"),
        (
            wit_site::Mark::State(State::Escalated),
            "tehas:millwright-escalated",
        ),
        (wit_site::Mark::State(State::Proposal), "tehas:improvement"),
        (wit_site::Mark::Choice(Choice::Lean), "tehas:lean"),
        (wit_site::Mark::Choice(Choice::Classic), "tehas:classic"),
        (wit_site::Mark::Epic, "epic"),
    ];
    assert_eq!(cases.len(), 20, "the closed set is twenty words");
    for (mark, want) in cases {
        let named = <Site as wit_site::Guest>::mark_name(mark.clone());
        assert_eq!(named, want, "{mark:?}");
    }
}

/// A project names itself when its name keeps the rule of the
/// world's `mark-name` word, and names nothing when it does not.
#[test]
fn a_project_mark_names_itself_only_when_valid() {
    for name in ["area/ui", "tehas ok: 1/A-B_c.d", &"x".repeat(50)] {
        assert_eq!(
            <Site as wit_site::Guest>::mark_name(wit_site::Mark::Project(name.to_string())),
            name,
            "{name:?}"
        );
    }
    for name in ["", &"x".repeat(51), "bad*name", "a\tb", "n\u{e9}me"] {
        assert_eq!(
            <Site as wit_site::Guest>::mark_name(wit_site::Mark::Project(name.to_string())),
            "",
            "{name:?}"
        );
    }
}

/// A mark that is no word, and every unknown case, name nothing:
/// they are never written.
#[test]
fn unknown_names_nothing() {
    use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};
    for mark in [
        wit_site::Mark::Unknown,
        wit_site::Mark::Act(Act::Unknown),
        wit_site::Mark::State(State::Unknown),
        wit_site::Mark::Choice(Choice::Unknown),
    ] {
        let named = <Site as wit_site::Guest>::mark_name(mark.clone());
        assert_eq!(named, "", "{mark:?}");
    }
}

/// Blueprint 7 at acme/widget, which changed after it was opened: its text
/// and last edit are of the one answer to `IssueText`.
pub(super) fn replay_edited_blueprint() -> Keys {
    let depth = wit_site::Depth::Cut(world::DepthCut { notes: 0 });
    let (got, asked) = replayed("acme", "widget", serde_json::json!({}), || {
        Blueprints::default().blueprint("7".to_string(), depth)
    });
    let blueprint = got.expect("the blueprint");
    assert_eq!(blueprint.title, "A fixture ticket");
    assert!(blueprint.comments.more);
    let editor = blueprint.editor.expect("the account of the last edit");
    assert_eq!(blueprint.edited, Some(1_797_944_279));
    assert_eq!(editor.login, "bob");
    asked
}

/// The facts, the remote and blueprint 7 at depth cut of no notes:
/// each the rest read its recorded exchange answers; the facts and the
/// remote ask no graphql, and blueprint 7, edited since it was opened,
/// asks one graphql read alone, the last edit of its body.
#[test]
fn the_rest_reads_of_the_repository_and_the_issue_replay_their_exchanges() {
    let (facts, keys) = replayed("acme", "widget", serde_json::json!({}), || {
        CodeHost::default().facts()
    });
    let facts = facts.expect("the facts");
    assert_eq!(facts.id.as_deref(), Some("7001"));
    assert_eq!(facts.name, "acme/widget");
    assert!(keys.is_empty());
    let (remote, _) = replayed("acme", "widget", serde_json::json!({}), || {
        CodeHost::default().remote(wit_site::Access::Fetch)
    });
    assert_eq!(
        remote.expect("the remote"),
        "https://github.com/acme/widget.git"
    );
    let asked: Vec<(String, serde_json::Value)> = replay_edited_blueprint()
        .iter()
        .map(|(_, _, body)| {
            (
                body["operationName"].as_str().unwrap_or_default().into(),
                body["variables"]["number"].clone(),
            )
        })
        .collect();
    assert_eq!(asked, [("IssueText".to_string(), serde_json::json!(7))]);
}

/// Every graphql exchange of `tests/replay/exchanges.json` is asked
/// by at least one replayed law, but those the book marks as booked for
/// the factory's port laws (`"laws": "factory"`), which no replayed law
/// asks; and no replayed law asks a graphql request no exchange holds
/// (the recorded host fails the law on a miss): the recordings and the
/// laws are one list. The marked rows are replayed by the replay law
/// all the same (tests/replay.rs). The replayed laws run on the host
/// that sends an optional argument with no value as null; a row of the
/// host that leaves it out (tehas-app/tehas-factory#5729) is asked by
/// the replay law on that host, never by these laws, and is held here
/// as a marked row: no replayed law asks it.
#[test]
fn every_graphql_exchange_is_asked_by_a_replayed_law() {
    let asked = replay_every_law();
    let m = super::recorded_transport::mapping();
    let mut all: Vec<_> = exchanges()
        .into_iter()
        .filter(|x| x.graphql.is_some())
        .collect();
    for x in &mut all {
        if x.host_form(&m) == super::recorded_transport::HostForm::LeftOut {
            x.factory = true;
        }
    }
    let key = |x: &super::recorded_transport::Exchange| {
        let body = x.graphql.as_ref().map(|g| g.body.clone());
        (x.owner.clone(), x.repo.clone(), body.unwrap_or_default())
    };
    let listed: Vec<(String, String, serde_json::Value)> =
        all.iter().filter(|x| !x.factory).map(key).collect();
    let unasked: Vec<&str> = all
        .iter()
        .filter(|x| !x.factory && !asked.contains(&key(x)))
        .map(|x| x.recording.as_str())
        .collect();
    assert!(unasked.is_empty(), "exchanges no law asks: {unasked:?}");
    let taken: Vec<&str> = all
        .iter()
        .filter(|x| x.factory && asked.contains(&key(x)))
        .map(|x| x.recording.as_str())
        .collect();
    assert!(
        taken.is_empty(),
        "exchanges marked for the factory's laws a replayed law asks: {taken:?}"
    );
    assert!(asked.iter().all(|x| listed.contains(x)));
}

/// Every row of the plugin's own law requests in
/// `tests/replay/NOT_SERVED.md` is asked by a law, and every request
/// those laws ask is a row: the rows and the laws are one list. A
/// graphql request of any other unit law is held where it is asked:
/// the recorded host fails it on a request no exchange and no row
/// holds, and the fake host fails a composed answer outside
/// [`COMPOSING_LAWS`].
#[test]
fn every_law_request_no_recording_answers_is_a_row_and_asked() {
    let mut asked = replay_changes_by_number();
    asked.extend(replay_time_filtered());
    let rows = super::recorded_transport::not_served_requests();
    assert!(!rows.is_empty(), "no row of the laws' requests");
    let unasked: Vec<_> = rows.iter().filter(|x| !asked.contains(x)).collect();
    assert!(unasked.is_empty(), "rows no law asks: {unasked:?}");
    let unrowed: Vec<_> = asked.iter().filter(|x| !rows.contains(x)).collect();
    assert!(unrowed.is_empty(), "asked with no row: {unrowed:?}");
}

/// A graphql read a law answers with an answer composed in code fails
/// the law, unless the law is one of [`COMPOSING_LAWS`].
#[test]
#[should_panic(expected = "a graphql request with no exchange and no row of")]
fn a_graphql_answer_composed_in_any_other_law_fails_it() {
    let tags = recording("releases/fixture/tags.json");
    let _ = through(vec![answered(200, &[], &tags)], || {
        CodeHost::default().tags(50)
    });
}

/// Every filter and ask a served read refuses, `Refused(Unsupported)`,
/// is a row of `tests/replay/NOT_SERVED.md` with its issue,
/// tehas-app/tehas-plugin-github#57, and every such row names one of
/// them. Each refused before any request is asked here; each refused
/// on what a page answers is held by the law named beside it.
#[test]
fn every_filter_or_ask_a_served_read_refuses_is_a_row() {
    let epic = || wit_site::Mark::Epic;
    let all = || change_filter(world::ChangeStates::All);
    let open = || change_filter(world::ChangeStates::Open);
    let key = || wit_site::TicketKey::Key("ABC-1".to_string());
    let before: Vec<(&str, &str, bool)> = vec![
            (
                "code_host.changes with more than ten numbers",
                "tehas-app/tehas-plugin-github#57",
                refused_unasked(|| {
                    CodeHost::default().changes(
                        wit_site::ChangeFilter {
                            numbers: (1..=11).map(|n| n.to_string()).collect(),
                            ..all()
                        },
                        100,
                    )
                }),
            ),
            (
                "board.open-changes with bodies",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                bodies: true,
                                ..open()
                            },
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with more than one mark",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    use crate::bindings::tehas::adapter::outcome::State;
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                carrying: vec![
                                    epic(),
                                    wit_site::Mark::State(State::Running),
                                ],
                                ..open()
                            },
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with a filter's closing blueprints",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                closing: vec!["7".to_string()],
                                ..open()
                            },
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with a merge or an update time",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                merged_since: Some(JAN_3),
                                ..open()
                            },
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }) && refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                updated_since: Some(JAN_5),
                                ..open()
                            },
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with the asking account as author",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                author: Some(world::Author::Me),
                                ..open()
                            },
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes of every state and no numbers",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: all(),
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with siblings beside numbers",
                "tehas-app/tehas-plugin-github#145",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: wit_site::ChangeFilter {
                                numbers: vec!["21".to_string()],
                                ..open()
                            },
                            ..changes_ask(None, Some(5))
                        },
                        50,
                    )
                }),
            ),
            (
                "tickets.history with an `only` of a kind no item type gives, or of no kind",
                "tehas-app/tehas-plugin-github#57",
                [
                    vec![wit_site::HappenedKind::Priority],
                    Vec::new(),
                ]
                .into_iter()
                .all(|only| {
                    refused_unasked(|| {
                        Tickets::default().history(
                            wit_site::TicketKey::Number("7".to_string()),
                            wit_site::Window::Whole(100),
                            Some(only),
                        )
                    })
                }),
            ),
            (
                "tickets.history, tickets.blockers, tickets.parts, tickets.several and tickets.several-with-closers by a key that is no number",
                "tehas-app/tehas-plugin-github#57",
                refused_unasked(|| {
                    Tickets::default().history(key(), wit_site::Window::Whole(100), None)
                }) && refused_unasked(|| Tickets::default().blockers(key()))
                    && refused_unasked(|| Tickets::default().parts(key()))
                    && Tickets::default()
                        .several(vec![key()])
                        .iter()
                        .all(|(_, answer)| unsupported(answer))
                    && Tickets::default()
                        .several_with_closers(vec![key()])
                        .iter()
                        .all(|(_, answer)| unsupported(answer)),
            ),
        ];
    // Refused on what a page answers; each held by the law named.
    let on_a_page = [
            // comments_of_a_touched_page_the_walk_holds_not_are_refused
            // and comments_by_id_refuses_a_touched_id_the_walk_holds_not_for_that_id_alone
            // (tests/reads_issue_laws.rs; an edit that names no editor is
            // served with the site's ghost, never a refusal, held by
            // comments_by_id_answers_a_touched_id_whose_edit_names_no_editor_with_the_ghost)
            (
                "blueprints.comments, blueprints.blueprint and blueprints.comments-by-id with a comment the edits walk holds not, or one whose newest version is deleted or names no text",
                "tehas-app/tehas-plugin-github#57",
            ),
            // a_change_whose_edited_comment_the_walk_holds_not_is_refused
            // and a_change_of_as_many_files_as_the_site_lists_is_cut
            // (tests/reads_issue_laws.rs), and
            // changed_files_past_a_bound_are_cut_and_no_page_follows
            // (src/adapter_export/tests/code_host.rs)
            (
                "code_host.change with a conversation comment the edits walk holds not, or one whose newest version is deleted or names no text",
                "tehas-app/tehas-plugin-github#57",
            ),
            (
                "code_host.change and code_host.changed-files of a change of 3000 files or more",
                "tehas-app/tehas-plugin-github#316",
            ),
        ];
    let rows = super::recorded_transport::refused_ask_rows();
    for (subject, _, refused) in &before {
        assert!(refused, "{subject}: not refused before any request");
    }
    let subjects: Vec<(&str, &str)> = before
        .iter()
        .map(|(s, i, _)| (*s, *i))
        .chain(on_a_page)
        .collect();
    for (subject, issue) in &subjects {
        let row = rows.iter().find(|(s, _)| s == subject);
        assert_eq!(
            row.map(|(_, r)| r.as_str()),
            Some(*issue),
            "{subject}: no row of NOT_SERVED.md"
        );
    }
    let unheld: Vec<_> = rows
        .iter()
        .filter(|(s, _)| !subjects.iter().any(|(subject, _)| subject == s))
        .collect();
    assert!(unheld.is_empty(), "rows no refusal holds: {unheld:?}");
}

/// A recent list or a count narrowed to a milestone walks the site's
/// milestones first, to ask the search by the title, and the walk is a
/// route of each read's own entry: the host lets a call send only the
/// routes its entry lists. A milestone the site holds not is the ports'
/// `NotFound`, told after the walk alone, the search never asked.
#[test]
fn a_target_filter_walks_the_milestones_under_its_own_entry() {
    name_the_project();
    let filter = || {
        let mut filter = any_filter();
        filter.target = Some("3".to_string());
        filter
    };
    let none = || vec![answered(200, &[], b"[]")];
    let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
    let (got, asked) = through(none(), || Tickets::default().recent(filter(), 5));
    assert_eq!(word(&got.expect_err("recent")), not_found);
    assert_eq!(
        asked.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        ["/repos/{owner}/{repo}/milestones"],
        "the recent list walks the milestones alone"
    );
    let (got, asked) = through(none(), || Tickets::default().count(filter()));
    assert_eq!(word(&got.expect_err("count")), not_found);
    assert_eq!(
        asked.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        ["/repos/{owner}/{repo}/milestones"],
        "the count walks the milestones alone"
    );
}
