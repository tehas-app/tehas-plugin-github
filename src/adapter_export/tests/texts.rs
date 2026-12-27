//! The text of a ticket and its last edit come from one answer. Here the
//! issue's own read gives the text of another moment.

use serde_json::{json, Value};

use super::*;
use wit_site::GuestBlueprints as _;

const NO: &str = "7";
const MADE: &str = "2026-11-20T10:00:00Z";

/// The text of a ticket or of a note from one edit on: its title, its body,
/// when it was written and the number of the account that wrote it. Without
/// a time it was never edited.
type Text = (&'static str, &'static str, Option<(&'static str, u64)>);

const OLDER: Text = (
    "Octo's title",
    "Octo's words.\n\n<!-- tehas:finish issue=7 result=opened -->",
    Some(("2026-11-20T11:00:00Z", 41)),
);
const NEWER: Text = (
    "Lee's title",
    "Lee's words, https://github.com/user-attachments/files/3/log.txt",
    Some(("2026-11-20T11:30:00Z", 42)),
);
const NEVER: Text = ("The first title", "The first words.", None);

/// An account by its number: 43 is a bot, any other a person.
fn account(id: u64) -> Value {
    let (kind, end) = match id {
        43 => ("Bot", "[bot]"),
        _ => ("User", ""),
    };
    json!({"__typename": kind, "login": format!("dev-{id}{end}"), "databaseId": id})
}

/// The issue as its own read gives it, changed since it was opened, and
/// opened by our bot.
fn issue(no: &str, (title, body, _): Text) -> Value {
    json!({"number": no.parse::<u64>().unwrap_or_default(), "title": title, "body": body,
        "state": "open", "comments": 0, "created_at": MADE, "updated_at": "2026-11-20T12:00:00Z",
        "html_url": format!("https://github.com/acme/widget/issues/{no}"),
        "user": {"login": "dev-43[bot]", "id": 43, "type": "Bot"}})
}

/// The answer that gives a text and its last edit.
fn text(no: u64, (title, body, edit): Text) -> Value {
    json!({"data": {"repository": {"issue": {"number": no, "title": title, "body": body,
        "lastEditedAt": edit.map(|(at, _)| at),
        "editor": edit.map_or(Value::Null, |(_, id)| account(id))}}}})
}

/// What `read` gives where `site` answers, and every request it sent.
fn on<R>(
    site: impl FnMut(&Outbound) -> Result<Answer, Error> + 'static,
    read: impl FnOnce() -> R,
) -> (R, Vec<Outbound>) {
    ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
    let got = through(Vec::new(), read);
    ANSWERING.with(|held| held.borrow_mut().take());
    got
}

fn whole(value: &Value) -> Result<Answer, Error> {
    answered(200, &[], value.to_string().as_bytes())
}

/// A site whose issues have the text `rest`, and which answers the question
/// for a text and its last edit by `texts`.
fn site(
    rest: Text,
    texts: impl Fn(u64) -> Result<Answer, Error> + 'static,
) -> impl FnMut(&Outbound) -> Result<Answer, Error> {
    move |request| match request.path.as_str() {
        "/graphql" => {
            let (document, words) = question(request);
            if document == "IssueText" {
                let no = words["number"].as_str().and_then(|n| n.parse().ok());
                return texts(no.expect("a number"));
            }
            assert_eq!(document, "IssueFirstCounted", "no other question is asked");
            let none = json!({"totalCount": 0, "pageInfo": {"hasNextPage": false}, "nodes": []});
            whole(
                &json!({"data": {"repository": {"databaseId": 7001, "issue": {
                "number": 7, "parent": null, "closes": {"nodes": []}, "blockedBy": none,
                "issueDependenciesSummary": {"blockedBy": 0},
                "subIssuesSummary": {"total": 0, "completed": 0},
                "subIssues": none, "mentions": none}}}}),
            )
        }
        path if path.ends_with("/comments") => whole(&json!([])),
        _ => whole(&issue(&request.args[0].1, rest)),
    }
}

/// The documents of these requests, in order.
fn documents(asked: &[Outbound]) -> Vec<String> {
    let questions = asked.iter().filter(|r| r.path == "/graphql");
    questions.map(|r| question(r).0).collect()
}

type ABlueprint = Result<wit_site::Blueprint, wit_site::Outcome>;
type Read = Box<dyn Fn() -> ABlueprint>;

/// Each read that gives a ticket's text with its last edit, but the one of
/// the board, by its name.
fn blueprints() -> Vec<(&'static str, Read)> {
    let cut = |notes| wit_site::Depth::Cut(world::DepthCut { notes });
    let one = |depth: wit_site::Depth| -> Read {
        Box::new(move || Blueprints::default().blueprint(NO.into(), depth))
    };
    let last = wit_site::Depth::Last(world::DepthLast { notes: 5 });
    vec![
        ("blueprint, no note", one(cut(0))),
        ("blueprint, five notes", one(cut(5))),
        ("blueprint, the last five", one(last)),
        ("blueprint, whole", one(wit_site::Depth::All)),
        (
            "several",
            Box::new(move || {
                let mut all = Blueprints::default().several(vec![NO.into()], cut(0));
                all.remove(0).1
            }),
        ),
    ]
}

fn work_item() -> Result<wit_site::WorkItem, wit_site::Outcome> {
    Board::default().work_item(
        wit_site::TicketKey::Number(NO.into()),
        board_ask(any_filter()),
    )
}

/// A blueprint gives every part of `of`, and nothing of another text.
fn is_of(got: &wit_site::Blueprint, of: Text, word: &str) {
    let (title, raw, edit) = of;
    let (body, markers) = crate::reads_rest::read_markers_of(raw, Some(7));
    assert_eq!(got.title, title, "{word}");
    assert_eq!(got.raw.as_deref(), Some(raw), "{word}");
    assert_eq!(got.body, body, "{word}");
    assert_eq!(
        format!("{:?}", got.markers),
        format!("{markers:?}"),
        "{word}"
    );
    let revision = crate::reads_graphql::revision_of(title, raw);
    assert_eq!(got.revision, revision, "{word}");
    let at = edit.and_then(|(at, _)| crate::reads_rest::epoch(at));
    assert_eq!(got.edited, at, "{word}");
    let id = got.editor.as_ref().and_then(|editor| editor.id.clone());
    assert_eq!(id, edit.map(|(_, id)| id.to_string()), "{word}");
}

/// A changed ticket is given with the title, the body, the time and the
/// editor of one answer, and with the markers and the revision of that body,
/// whatever text the issue's own read has; nothing else is asked for the
/// edit.
#[test]
fn a_tickets_text_and_its_last_edit_are_of_one_moment() {
    for (rest, of) in [
        (OLDER, NEWER),
        (NEWER, OLDER),
        (OLDER, NEVER),
        (NEVER, OLDER),
        (NEWER, NEWER),
    ] {
        let site = || site(rest, move |no| whole(&text(no, of)));
        for (name, read) in blueprints() {
            let word = format!("{name}: {} beside {}", rest.0, of.0);
            let (got, asked) = on(site(), read);
            is_of(&got.expect("the blueprint"), of, &word);
            assert_eq!(documents(&asked), ["IssueText"], "{word}");
        }
        let (got, asked) = on(site(), work_item);
        let got = got.expect("the work item");
        is_of(&got.blueprints[0], of, "work item");
        let (ticket, blueprint) = (&got.ticket, &got.blueprints[0]);
        assert_eq!(ticket.digest.title, of.0);
        assert_eq!(ticket.digest.revision, blueprint.revision);
        assert_eq!(ticket.raw.as_deref(), Some(of.1));
        assert_eq!(ticket.text, blueprint.body);
        assert_eq!(
            format!("{:?}", ticket.markers),
            format!("{:?}", blueprint.markers)
        );
        assert_eq!(documents(&asked), ["IssueFirstCounted", "IssueText"]);
        let files = || Blueprints::default().attachments(NO.into());
        let (got, asked) = on(site(), files);
        assert_eq!(
            got.expect("the files").len(),
            usize::from(of.0 == NEWER.0),
            "the files are the ones of the text of {}",
            of.0
        );
        assert_eq!(documents(&asked), ["IssueText"]);
    }
}

/// Where the question for the text and its edit has no answer, the read has
/// none: the text of the issue's own read is not given in its place.
#[test]
fn a_text_question_without_an_answer_fails_the_read() {
    type Fault = fn(u64) -> Result<Answer, Error>;
    let faults: [(Fault, &str); 5] = [
        (|_| Err(Error::Refused(Rule::Route)), "Refused"),
        (|_| answered(502, &[], b""), "Unavailable"),
        (|_| whole(&text(8, NEWER)), "Inconsistent"),
        (|_| whole(&json!({"data": {"repository": null}})), "Unread"),
        (
            |no| {
                let mut answer = text(no, NEWER);
                answer["data"]["repository"]["issue"]["body"] = Value::Null;
                whole(&answer)
            },
            "Malformed",
        ),
    ];
    for (fault, word) in faults {
        let is = |got: String, name: &str| assert!(got.contains(word), "{name}: {got}");
        for (name, read) in blueprints() {
            let (got, _) = on(site(OLDER, fault), read);
            is(format!("{:?}", got.expect_err("no text")), name);
        }
        let (got, _) = on(site(OLDER, fault), work_item);
        is(format!("{:?}", got.expect_err("no text")), "work item");
        let files = || Blueprints::default().attachments(NO.into());
        let (got, _) = on(site(OLDER, fault), files);
        is(format!("{:?}", got.expect_err("no text")), "attachments");
    }
}

/// Of several tickets the one whose text has no answer fails in its own
/// place, and the others are given.
#[test]
fn a_ticket_whose_text_has_no_answer_takes_no_other_with_it() {
    let nos = || ["6", "7", "8"].map(String::from).to_vec();
    let depth = wit_site::Depth::Cut(world::DepthCut { notes: 0 });
    let texts = |no| match no {
        7 => answered(502, &[], b""),
        no => whole(&text(no, NEWER)),
    };
    let several = || Blueprints::default().several(nos(), depth);
    let (got, _) = on(site(OLDER, texts), several);
    let keys: Vec<String> = got.iter().map(|(no, _)| no.clone()).collect();
    assert_eq!(keys, nos());
    for (no, got) in &got {
        match no.as_str() {
            NO => assert!(got.is_err(), "{got:?}"),
            _ => is_of(got.as_ref().expect("the blueprint"), NEWER, no),
        }
    }
}

/// The longest text there is, in the widest letters and in those the answer
/// has to escape, is given whole. The line ends an answer has make no other
/// revision.
#[test]
fn the_longest_text_is_given_whole_and_line_ends_move_no_revision() {
    for long in [full_text(), "\u{1}".repeat(65_536)] {
        let mut answer = text(7, NEWER);
        answer["data"]["repository"]["issue"]["body"] = long.clone().into();
        let site = || {
            let answer = answer.clone();
            site(OLDER, move |_| whole(&answer))
        };
        for (name, read) in blueprints() {
            let (got, _) = on(site(), read);
            let raw = got.expect("the blueprint").raw;
            assert!(raw.as_deref() == Some(long.as_str()), "{name}");
        }
        let item = on(site(), work_item).0.expect("the work item");
        assert!(item.ticket.raw.as_deref() == Some(long.as_str()));
    }
    const LINES: Text = ("Lines", "one\ntwo", NEWER.2);
    const RETURNS: Text = ("Lines", "one\r\ntwo", NEWER.2);
    let mut revisions = [LINES, RETURNS].map(|of| {
        let (_, read) = blueprints().remove(0);
        let (got, _) = on(site(LINES, move |no| whole(&text(no, of))), read);
        let got = got.expect("the blueprint");
        assert_eq!(got.raw.as_deref(), Some(of.1), "the text as it is given");
        got.revision
    });
    revisions.sort();
    assert_eq!(revisions[0], revisions[1]);
}

const MARKER: &str = "<!-- tehas:question kind=plan issue=7 turn=1 -->";
/// Who may edit here, and who may not.
const MAINTAINER: u64 = 41;
const STRANGER: u64 = 42;
const BOT: u64 = 43;

/// The tickets the search for [`MARKER`] finds, or the word of its failure.
fn marked() -> Result<usize, String> {
    let kind = wit_site::MarkerKind::Question;
    let key = "blueprint=7.turn=1".to_string();
    Tickets::default()
        .find_marked(
            wit_site::Mark::Project("needs-rework".into()),
            kind,
            key,
            None,
        )
        .map(|found| found.len())
        .map_err(|why| format!("{why:?}"))
}

/// The answer to every request of the search but those for notes and edits:
/// one ticket with `notes` of them, its own text `rest`.
fn searched(request: &Outbound, rest: Text, notes: usize) -> Value {
    match request.path.as_str() {
        "/repos/{owner}/{repo}/issues" => json!([issue(NO, rest)]),
        path if path.ends_with("/permission") => {
            let login = &request.args[0].1;
            let id: u64 = login[4..].parse().unwrap_or_default();
            let role = if id == MAINTAINER { "triage" } else { "read" };
            json!({"user": {"id": id}, "role_name": role})
        }
        _ => {
            let mut issue = issue(NO, rest);
            issue["comments"] = notes.into();
            issue
        }
    }
}

/// A ticket is marked by the text its last edit left: a marker only the
/// issue's own read shows does not count, and one in the text counts by the
/// account of that text's edit.
#[test]
fn a_ticket_is_marked_by_the_text_of_its_last_edit() {
    const AT: &str = "2026-11-20T11:30:00Z";
    let rest: Text = ("Seven", MARKER, None);
    for (of, found) in [
        (("Seven", MARKER, Some((AT, MAINTAINER))), 1),
        (("Seven", MARKER, Some((AT, BOT))), 1),
        (("Seven", MARKER, None), 1),
        (("Seven", MARKER, Some((AT, STRANGER))), 0),
        (("Seven", "No marker.", Some((AT, MAINTAINER))), 0),
        (("Seven", "No marker.", Some((AT, BOT))), 0),
        (("Seven", "No marker.", None), 0),
    ] {
        let site = move |request: &Outbound| match request.path.as_str() {
            "/graphql" => whole(&text(7, of)),
            path if path.ends_with("/comments") => whole(&json!([])),
            _ => whole(&searched(request, rest, 0)),
        };
        let (got, asked) = on(site, marked);
        assert_eq!(got, Ok(found), "{of:?}");
        assert_eq!(documents(&asked), ["IssueText"]);
    }
}

/// One edit of a note: when, by whom, and the text it wrote, None where its
/// version is deleted.
type Edit = (&'static str, u64, Option<&'static str>);

const FIRST: &str = "2026-11-20T11:00:00Z";
const SECOND: &str = "2026-11-20T11:30:00Z";

/// The search over one note that `writer` wrote: the n-th page of the notes
/// has the n-th of `pages`, a time and a text, and the n-th answer for the
/// edits the n-th of `edits`, the last ones from then on. Beside what it
/// finds, how often a page and the edits were asked for.
fn over_a_note(
    writer: u64,
    pages: &[(&'static str, &'static str)],
    edits: &[Option<Edit>],
) -> (Result<usize, String>, [usize; 2]) {
    let (pages, edits) = (pages.to_vec(), edits.to_vec());
    let (mut paged, mut asked) = (0, 0);
    let site = move |request: &Outbound| match request.path.as_str() {
        "/graphql" => {
            asked += 1;
            let edit = edits[(asked - 1).min(edits.len() - 1)];
            let by = edit.map_or(Value::Null, |(_, id, _)| account(id));
            let versions: Vec<Value> = edit
                .iter()
                .map(|(at, _, wrote)| {
                    let deleted = wrote.is_none().then_some("2026-11-20T11:40:00Z");
                    json!({"editedAt": at, "deletedAt": deleted, "diff": wrote, "editor": by})
                })
                .collect();
            let node = json!({"databaseId": 900, "lastEditedAt": edit.map(|(at, _, _)| at),
                "editor": by,
                "userContentEdits": {"totalCount": versions.len(), "nodes": versions}});
            whole(
                &json!({"data": {"repository": {"issueOrPullRequest": {"comments": {
                "totalCount": 1, "nodes": [node],
                "pageInfo": {"hasNextPage": false, "endCursor": null}}}}}}),
            )
        }
        path if path.ends_with("/comments") => {
            paged += 1;
            let (at, body) = pages[(paged - 1).min(pages.len() - 1)];
            let kind = if writer == BOT { "Bot" } else { "User" };
            whole(
                &json!([{"id": 900, "body": body, "created_at": MADE, "updated_at": at,
                "user": {"login": format!("dev-{writer}"), "id": writer, "type": kind},
                "html_url": "https://github.com/acme/widget/issues/7#issuecomment-900"}]),
            )
        }
        _ => whole(&searched(request, NEVER, 1)),
    };
    let (got, sent) = on(site, marked);
    let of = |end: &str| sent.iter().filter(|r| r.path.ends_with(end)).count();
    (got, [of("/comments"), of("/graphql")])
}

/// A marker in an edited note counts by the account that wrote the note's
/// text. Where the page's text and the last edit are of two moments, both
/// are asked once more; if they still are, the search has no answer.
#[test]
fn a_note_marks_only_where_its_text_is_the_one_of_its_last_edit() {
    let by = |at, id| Some((at, id, Some(MARKER)));
    let beside = Some((SECOND, MAINTAINER, Some("No marker.")));
    // Of one moment: asked once.
    for (id, found) in [(MAINTAINER, 1), (BOT, 1), (STRANGER, 0)] {
        let got = over_a_note(BOT, &[(SECOND, MARKER)], &[by(SECOND, id)]);
        assert_eq!(got, (Ok(found), [1, 1]), "{id}");
    }
    // Of two moments, and so again: no answer, whoever is named.
    for id in [MAINTAINER, BOT, STRANGER] {
        let other = |at| Some((at, id, Some("No marker.")));
        for (at, edit) in [
            (SECOND, other(FIRST)),
            (SECOND, other(SECOND)),
            (FIRST, by(SECOND, id)),
        ] {
            let (got, asked) = over_a_note(BOT, &[(at, MARKER)], &[edit]);
            let why = got.expect_err("text and edit do not agree");
            assert!(why.contains("Inconsistent"), "{why}");
            assert_eq!(asked, [2, 2], "asked once more, and no more than that");
        }
    }
    // An edit between the two questions: the second asking has its text and
    // its account.
    for (id, found) in [(MAINTAINER, 1), (STRANGER, 0)] {
        let pages = [(FIRST, MARKER), (SECOND, MARKER)];
        let got = over_a_note(BOT, &pages, &[by(SECOND, id)]);
        assert_eq!(got, (Ok(found), [2, 2]), "{id}");
        let got = over_a_note(BOT, &[(SECOND, MARKER)], &[beside, by(SECOND, id)]);
        assert_eq!(got, (Ok(found), [2, 2]), "{id}");
    }
    // The marker is gone from the text the second asking gives.
    let pages = [(FIRST, MARKER), (SECOND, "No marker.")];
    let got = over_a_note(BOT, &pages, &[by(SECOND, STRANGER)]);
    assert_eq!(got, (Ok(0), [2, 1]));
}

/// A note whose last edit has no text to hold, its version deleted, refuses
/// the search only where the account of that edit could vouch. A note whose
/// edit is not told refuses it, and so does one whose page is of a later
/// time than the edit. A note our bot did not write is passed by, and
/// nothing is asked about its edits.
#[test]
fn a_note_without_the_text_of_its_last_edit_refuses_where_its_editor_could_vouch() {
    let page = [(SECOND, MARKER)];
    let gone = |at, id| Some((at, id, None));
    let got = over_a_note(BOT, &page, &[gone(SECOND, STRANGER)]);
    assert_eq!(got, (Ok(0), [1, 1]), "it could not vouch");
    for edit in [
        gone(SECOND, MAINTAINER),
        gone(SECOND, BOT),
        gone(FIRST, STRANGER),
        None,
    ] {
        let (got, asked) = over_a_note(BOT, &page, &[edit]);
        let why = got.expect_err("no text is held");
        assert!(why.contains("Unsupported"), "{edit:?}: {why}");
        assert_eq!(asked, [1, 1], "{edit:?}");
    }
    for edit in [
        gone(SECOND, STRANGER),
        gone(FIRST, STRANGER),
        Some((SECOND, STRANGER, Some(MARKER))),
        None,
    ] {
        let got = over_a_note(STRANGER, &page, &[edit]);
        assert_eq!(got, (Ok(0), [1, 0]), "a stranger's own note, {edit:?}");
    }
}
