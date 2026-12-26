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
    let nth = |n: usize, all: usize| n.min(all - 1);
    let pages: Vec<Vec<Edit>> = pages.iter().map(|page| page.to_vec()).collect();
    let edits: Vec<Option<Vec<Edit>>> = edits.iter().map(|e| e.map(<[Edit]>::to_vec)).collect();
    let (mut paged, mut asked) = (0, 0);
    let site = move |request: &Outbound| {
        let answer = match request.path.as_str() {
            "/graphql" => {
                asked += 1;
                match &edits[nth(asked - 1, edits.len())] {
                    Some(edits) => last_edits(edits),
                    None => return answered(502, &[], b"{}"),
                }
            }
            path if path.ends_with("/comments") => {
                paged += 1;
                notes(&pages[nth(paged - 1, pages.len())])
            }
            _ => issue(1 + pages[0].len(), SECOND),
        };
        answered(200, &[], answer.to_string().as_bytes())
    };
    ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
    let read = || Tickets::default().notes(wit_site::TicketKey::Number(NO.into()), window);
    let (got, sent) = through(Vec::new(), read);
    ANSWERING.with(|held| held.borrow_mut().take());
    let of = |end: &str| sent.iter().filter(|r| r.path.ends_with(end)).count();
    let one = |c: wit_site::Comment| (c.editor.and_then(|e| e.id), c.edited, c.body);
    let items = got.expect("the notes").items;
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
    let other = (Some(43), "2026-11-20T11:10:00Z", "Kim's words.");
    for window in WINDOWS {
        for wrong in [FIRST, BESIDE] {
            let (got, asked) = told(window, &[&[SECOND, other]], &[Some(&[wrong, other])]);
            let want = [note(SECOND, false), note(other, true)];
            assert_eq!(got[1..], want, "{window:?} {wrong:?}");
            assert_eq!(got[0].0, None);
            assert_eq!(asked, [2, 2], "asked once more, and no more than that");
        }
        // The page is the older one, and stays so.
        let (got, _) = told(window, &[&[FIRST, other]], &[Some(&[SECOND, other])]);
        assert_eq!(got[1..], [note(FIRST, false), note(other, true)]);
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

/// Where the edits have no answer when they are asked once more, the notes
/// stay as the first asking gave them.
#[test]
fn a_second_asking_without_an_answer_leaves_the_first_one() {
    let other = (Some(43), "2026-11-20T11:10:00Z", "Kim's words.");
    for window in WINDOWS {
        let edits: [Option<&[Edit]>; 2] = [Some(&[FIRST, other]), None];
        let (got, _) = told(window, &[&[SECOND, other]], &edits);
        assert_eq!(got[1..], [note(SECOND, false), note(other, true)]);
    }
}
