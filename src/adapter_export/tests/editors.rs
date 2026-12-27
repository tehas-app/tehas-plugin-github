//! The editor of a text and the text itself come from two answers. Here they
//! are of two moments: the text of one edit and the account of another.

use serde_json::{json, Value};

use super::*;

const NO: &str = "7";
const MADE: &str = "2026-11-20T10:00:00Z";
const FIRST: Edit = (Some(41), "2026-11-20T11:00:00Z", "Octo's words.");
const SECOND: Edit = (Some(42), "2026-11-20T11:30:00Z", "Lee's words.");

/// One edit of a text: the number of who made it, when, and what it wrote.
type Edit = (Option<u64>, &'static str, &'static str);

/// The edit of another note.
const OTHER: Edit = (Some(43), "2026-11-20T11:10:00Z", "Kim's words.");

/// An edit of [`SECOND`]'s time that wrote something else.
const BESIDE: Edit = (Some(41), SECOND.1, FIRST.2);

fn account(id: Option<u64>) -> Value {
    id.map_or(
        Value::Null,
        |id| json!({"__typename": "User", "login": format!("dev-{id}"), "databaseId": id}),
    )
}

/// The issue as REST gives it, with `body` and its last change.
fn issue(comments: usize, (_, at, body): Edit) -> Value {
    json!({"number": 7, "title": "Seven", "body": body, "state": "open",
        "html_url": format!("https://github.com/acme/widget/issues/{NO}"),
        "user": null, "comments": comments, "created_at": MADE, "updated_at": at})
}

/// A page of the notes: one that was never edited, and one for each edit.
fn notes(edits: &[Edit]) -> Value {
    let row = |n: usize, at: &str, body: &str| {
        json!({"id": 900 + n, "body": body, "created_at": MADE, "updated_at": at,
            "user": {"login": "writer", "id": 51, "node_id": "U_51", "type": "User"},
            "url": format!("https://api.github.com/repos/acme/widget/issues/comments/{}", 900 + n),
            "html_url":
                format!("https://github.com/acme/widget/issues/{NO}#issuecomment-{}", 900 + n),
            "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{NO}")})
    };
    let edited = edits.iter().enumerate();
    let edited = edited.map(|(n, (_, at, body))| row(n + 1, at, body));
    std::iter::once(row(0, MADE, "Never edited."))
        .chain(edited)
        .collect()
}

/// The last edits of the same notes, as the document gives them.
fn last_edits(edits: &[Edit]) -> Value {
    let node = |n: usize, edit: Option<&Edit>| {
        let versions: Vec<Value> = edit
            .iter()
            .map(|(by, at, body)| {
                json!({"editedAt": at, "deletedAt": null, "diff": body, "editor": account(*by)})
            })
            .collect();
        json!({"databaseId": 900 + n, "author": null, "createdAt": MADE,
            "lastEditedAt": edit.map(|(_, at, _)| at),
            "editor": edit.map_or(Value::Null, |(by, _, _)| account(*by)),
            "userContentEdits": {"totalCount": versions.len(), "nodes": versions}})
    };
    let edited = edits.iter().enumerate().map(|(n, e)| node(n + 1, Some(e)));
    let nodes: Vec<Value> = std::iter::once(node(0, None)).chain(edited).collect();
    json!({"data": {"repository": {"issueOrPullRequest": {"comments": {
        "totalCount": nodes.len(), "nodes": nodes,
        "pageInfo": {"hasNextPage": false, "endCursor": null}}}}}})
}

/// What a read gave, and how often it asked for a page of the notes and for
/// their edits.
type Told = (Vec<(Option<String>, Option<i64>, String)>, [usize; 2]);

/// The notes in `window`: the n-th time the site is asked for a page or for
/// the edits it gives the n-th of `pages` or `edits`, the last one from then on.
fn told(window: wit_site::Window, pages: &[&[Edit]], edits: &[Option<&[Edit]>]) -> Told {
    let nth = |n: usize, all: usize| n.min(all) - 1;
    let pages: Vec<Vec<Edit>> = pages.iter().map(|page| page.to_vec()).collect();
    let edits: Vec<Option<Vec<Edit>>> = edits.iter().map(|e| e.map(<[Edit]>::to_vec)).collect();
    let count = pages[0].len();
    told_by(window, count, move |_, paged, asked| match asked {
        0 => given(&notes(&pages[nth(paged, pages.len())])),
        _ => match &edits[nth(asked, edits.len())] {
            Some(edits) => given(&last_edits(edits)),
            None => answered(502, &[], b"{}"),
        },
    })
}

fn given(answer: &Value) -> Result<Answer, Error> {
    answered(200, &[], answer.to_string().as_bytes())
}

/// The notes in `window` of an issue with `count` edited ones. `site` answers
/// a request for a page by how many of them there were with it, and one for
/// the edits by that and by how many of those there were. No failure is
/// reported beside the notes.
fn told_by(
    window: wit_site::Window,
    count: usize,
    mut site: impl FnMut(&Outbound, usize, usize) -> Result<Answer, Error> + 'static,
) -> Told {
    let (mut paged, mut asked) = (0, 0);
    let site = move |request: &Outbound| match request.path.as_str() {
        "/graphql" => {
            asked += 1;
            site(request, paged, asked)
        }
        path if path.ends_with("/comments") => {
            paged += 1;
            site(request, paged, 0)
        }
        _ => given(&issue(1 + count, SECOND)),
    };
    ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
    let handle = Tickets::default();
    let read = || handle.notes(wit_site::TicketKey::Number(NO.into()), window);
    let (got, sent) = through(Vec::new(), read);
    ANSWERING.with(|held| held.borrow_mut().take());
    let of = |end: &str| sent.iter().filter(|r| r.path.ends_with(end)).count();
    let one = |c: wit_site::Comment| (c.editor.and_then(|e| e.id), c.edited, c.body);
    let items = got.expect("the notes").items;
    assert_eq!(handle.take_reports().len(), 0, "no failure is reported");
    let counts = [of("/comments"), of("/graphql")];
    (items.into_iter().map(one).collect(), counts)
}

/// The note of an edit as a read is to give it, its editor named or not.
fn note((by, at, body): Edit, named: bool) -> (Option<String>, Option<i64>, String) {
    let editor = by.filter(|_| named).map(|id| id.to_string());
    (editor, crate::reads_rest::epoch(at), body.to_string())
}

const WINDOWS: [wit_site::Window; 2] = [wit_site::Window::Last(5), wit_site::Window::Whole(5)];

/// An edit that is not the one of the text its page gave names no editor, and
/// the writer is not told in that place: the note is given edited at its time,
/// and all the others are given whole.
#[test]
fn a_note_is_never_told_with_the_editor_of_another_text() {
    for window in WINDOWS {
        for wrong in [FIRST, BESIDE] {
            let (got, asked) = told(window, &[&[SECOND, OTHER]], &[Some(&[wrong, OTHER])]);
            let want = [note(SECOND, false), note(OTHER, true)];
            assert_eq!(got[1..], want, "{window:?} {wrong:?}");
            assert_eq!(got[0].0, None);
            assert_eq!(asked, [2, 2], "asked once more, and no more than that");
        }
        // The page is the older one, and stays so.
        let (got, _) = told(window, &[&[FIRST, OTHER]], &[Some(&[SECOND, OTHER])]);
        assert_eq!(got[1..], [note(FIRST, false), note(OTHER, true)]);
    }
}

/// An edit made between the two questions is told with its own editor and
/// text after the second asking; two answers that agree are asked once.
#[test]
fn a_note_edited_between_the_two_questions_is_told_with_its_editor() {
    for window in WINDOWS {
        let (got, asked) = told(window, &[&[FIRST], &[SECOND]], &[Some(&[SECOND])]);
        assert_eq!(got[1..], [note(SECOND, true)], "{window:?}");
        assert_eq!(asked, [2, 2]);
        let (got, asked) = told(window, &[&[SECOND]], &[Some(&[SECOND])]);
        assert_eq!(got[1..], [note(SECOND, true)], "{window:?}");
        assert_eq!(asked, [1, 1]);
    }
}

/// Where asking once more has no answer, for the notes, for their edits, or
/// for the smaller page of them that was asked for, the notes stay as the
/// first asking gave them.
#[test]
fn a_second_asking_without_an_answer_leaves_the_first_one() {
    const PAGE: [Edit; 2] = [SECOND, OTHER];
    let first = [note(SECOND, false), note(OTHER, true)];
    let failed = || answered(502, &[], b"{}");
    for window in WINDOWS {
        let edits: [Option<&[Edit]>; 2] = [Some(&[FIRST, OTHER]), None];
        let (got, _) = told(window, &[&PAGE], &edits);
        assert_eq!(got[1..], first, "{window:?}, the edits");
        let (got, _) = told_by(window, 2, move |_, paged, asked| match (paged, asked) {
            (1, 0) => given(&notes(&PAGE)),
            (_, 0) => failed(),
            _ => given(&last_edits(&[FIRST, OTHER])),
        });
        assert_eq!(got[1..], first, "{window:?}, the page");
        let (got, _) = told_by(window, 2, move |request, paged, asked| {
            if asked == 0 {
                return given(&notes(&PAGE));
            }
            match (question(request).0.as_str(), paged) {
                ("IssueCommentEditsPage", 1) => given(&last_edits(&[FIRST, OTHER])),
                ("IssueCommentEditsPage", _) => failed(),
                _ => Err(Error::TooLarge),
            }
        });
        assert_eq!(got[1..], first, "{window:?}, the smaller page");
    }
}

/// What an earlier call on the same handle had to report is still there after
/// a call that asked for its notes once more, with an answer or without one.
#[test]
fn a_second_asking_keeps_the_reports_of_an_earlier_call() {
    let reports = |calls: usize, answered_again: bool| {
        let handle = Tickets::default();
        for call in 0..calls {
            let mut paged = 0;
            let site = move |request: &Outbound| match request.path.as_str() {
                "/graphql" => given(&last_edits(&[FIRST])),
                path if path.ends_with("/comments") => {
                    paged += 1;
                    match call == 1 && (paged == 1 || answered_again) {
                        true => given(&notes(&[SECOND])),
                        false => answered(502, &[], b"{}"),
                    }
                }
                _ => given(&issue(2, SECOND)),
            };
            ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
            let key = wit_site::TicketKey::Number(NO.into());
            let read = || handle.notes(key, wit_site::Window::Whole(5));
            let (got, sent) = through(Vec::new(), read);
            ANSWERING.with(|held| held.borrow_mut().take());
            assert_eq!(got.is_ok(), call == 1);
            let pages = sent.iter().filter(|r| r.path.ends_with("/comments"));
            assert!(call == 0 || pages.count() >= 2, "asked once more");
        }
        handle.take_reports().len()
    };
    let first = reports(1, false);
    assert!(first > 0, "the earlier call has something to report");
    assert_eq!([reports(2, false), reports(2, true)], [first, first]);
}

/// An edit that no version shows, or whose version is deleted or has no
/// text, names no editor, though GitHub names one beside the note: the note
/// is given with its time and its text, and the others with their editors.
#[test]
fn an_edit_without_a_version_to_hold_names_no_editor() {
    type Change = fn(&mut Value);
    let shapes: [(&str, Change); 4] = [
        ("deleted", |v| v["nodes"][0]["deletedAt"] = json!(SECOND.1)),
        ("without a text", |v| v["nodes"][0]["diff"] = Value::Null),
        ("of another time", |v| {
            v["nodes"][0]["editedAt"] = json!(FIRST.1);
        }),
        ("none", |v| *v = json!({"totalCount": 0, "nodes": []})),
    ];
    for window in WINDOWS {
        for (name, change) in shapes {
            let (got, _) = told_by(window, 2, move |_, _, asked| {
                if asked == 0 {
                    return given(&notes(&[SECOND, OTHER]));
                }
                let mut edits = last_edits(&[SECOND, OTHER]);
                let item = &mut edits["data"]["repository"]["issueOrPullRequest"];
                change(&mut item["comments"]["nodes"][1]["userContentEdits"]);
                given(&edits)
            });
            let want = [note(SECOND, false), note(OTHER, true)];
            assert_eq!(got[1..], want, "{window:?}, {name}");
        }
    }
}

/// A note has the time of the edit whose account it names, whatever later
/// time its page has, and nothing more is asked for it. A note edited in the
/// second it was written keeps the page's time: the time of its writing
/// would say that it was never edited.
#[test]
fn a_note_has_the_time_of_the_edit_it_names() {
    const EARLIER: Edit = (Some(41), FIRST.1, SECOND.2);
    const AT_ONCE: Edit = (Some(41), MADE, SECOND.2);
    for window in WINDOWS {
        let (got, asked) = told(window, &[&[SECOND]], &[Some(&[EARLIER])]);
        assert_eq!(got[1..], [note(EARLIER, true)], "{window:?}");
        assert_eq!(asked, [1, 1]);
        let (got, asked) = told(window, &[&[SECOND]], &[Some(&[AT_ONCE])]);
        let want = note((AT_ONCE.0, SECOND.1, SECOND.2), true);
        assert_eq!(got[1..], [want], "{window:?}");
        assert_eq!(asked, [1, 1]);
    }
}
