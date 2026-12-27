//! Who wrote a comment and who last edited it, as each read that gives the
//! comment tells it. GitHub is held here as one comment, which every route and
//! document gives in its own shape; it is built here and recorded from nowhere.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use super::super::wit_site::GuestBlueprints;
use super::*;

const ID: u64 = 2_501_250_001;
const NO: &str = "7";
const TEXT: &str = "Said once.";
const MADE: &str = "2026-11-20T10:00:00Z";
const EDITED: &str = "2026-11-20T11:30:00Z";
const HEAD: &str = "0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8";

/// Who submitted the review that the note on the file stands in: never the
/// writer of that note.
const REVIEWER: Someone = ("kim", 44, "User");

/// An account as this file holds it: its login, its number and its type.
type Someone = (&'static str, u64, &'static str);

/// The comment: who wrote it and who edited it last, None for an account
/// that is gone.
#[derive(Clone, Copy)]
struct Said {
    writer: Option<Someone>,
    editor: Option<Someone>,
    /// When it was last edited. REST has it changed at [`EDITED`].
    at: &'static str,
    /// Whether REST shows a writer who is gone by the login it has for them
    /// all, with the number of that one, or as nobody.
    shown: bool,
}

impl Said {
    /// The `user` of a REST answer.
    fn user(&self) -> Value {
        match (self.writer, self.shown) {
            (Some((login, id, kind)), _) => {
                json!({"login": login, "id": id, "node_id": format!("U_{id}"), "type": kind})
            }
            (None, true) => {
                json!({"login": "ghost", "id": 1, "node_id": "U_1", "type": "User"})
            }
            (None, false) => Value::Null,
        }
    }

    /// The comment as REST gives it, its page link on `page`.
    fn row(&self, page: &str) -> Value {
        json!({"id": ID,
            "url": format!("https://api.github.com/repos/acme/widget/issues/comments/{ID}"),
            "html_url": format!("https://github.com/acme/widget/{page}/{NO}#issuecomment-{ID}"),
            "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{NO}"),
            "body": TEXT, "user": self.user(), "created_at": MADE, "updated_at": EDITED})
    }

    /// The comment as a document gives it.
    fn node(&self) -> Value {
        let by = actor(self.editor);
        let version = json!({"editedAt": self.at, "deletedAt": null, "diff": TEXT, "editor": by});
        json!({"databaseId": ID, "body": TEXT, "createdAt": MADE, "lastEditedAt": self.at,
            "author": actor(self.writer), "editor": by,
            "userContentEdits": {"totalCount": 1, "nodes": [version]}})
    }

    /// The answer to one request, by its path or its document. `page` is the
    /// kind of item the comment stands on.
    fn answer(&self, page: &str, request: &Outbound) -> Result<Answer, Error> {
        let answer = match request.path.as_str() {
            "/graphql" => self.document(&question(request).0),
            "/repos/{owner}/{repo}/pulls/{number}" => {
                let side = |branch: &str| json!({"ref": branch, "sha": HEAD});
                json!({"number": 7, "title": "Seven", "body": "", "state": "open", "user": null,
                    "url": format!("https://api.github.com/repos/acme/widget/pulls/{NO}"),
                    "html_url": format!("https://github.com/acme/widget/pull/{NO}"),
                    "head": side("work"), "base": side("main"), "draft": false, "labels": [],
                    "comments": 1, "review_comments": 1, "changed_files": 0,
                    "created_at": MADE, "updated_at": MADE})
            }
            "/repos/{owner}/{repo}/pulls/{number}/reviews" => {
                let reviewer = Said {
                    writer: Some(REVIEWER),
                    ..*self
                };
                json!([{"id": 1, "state": "COMMENTED", "body": "", "submitted_at": MADE,
                    "pull_request_url":
                        format!("https://api.github.com/repos/acme/widget/pulls/{NO}"),
                    "html_url":
                        format!("https://github.com/acme/widget/pull/{NO}#pullrequestreview-1"),
                    "user": reviewer.user()}])
            }
            "/repos/{owner}/{repo}/issues/{number}" => {
                json!({"number": 7, "title": "Seven", "body": "A text.", "state": "open",
                    "html_url": format!("https://github.com/acme/widget/issues/{NO}"),
                    "user": null, "comments": 1, "created_at": MADE, "updated_at": MADE})
            }
            "/repos/{owner}/{repo}/issues/{number}/comments" => json!([self.row(page)]),
            "/repos/{owner}/{repo}/pulls/{number}/comments" => {
                json!([{"id": ID, "pull_request_review_id": 1, "path": "a.rs",
                    "line": 1, "original_line": 1, "body": TEXT,
                    "url": format!("https://api.github.com/repos/acme/widget/pulls/comments/{ID}"),
                    "pull_request_url":
                        format!("https://api.github.com/repos/acme/widget/pulls/{NO}"),
                    "html_url":
                        format!("https://github.com/acme/widget/pull/{NO}#discussion_r{ID}"),
                    "created_at": MADE, "updated_at": EDITED, "user": self.user()}])
            }
            path => {
                let one = path.contains("/issues/comments/{");
                assert!(one, "{path} is asked by no read here");
                self.row(page)
            }
        };
        answered(200, &[], answer.to_string().as_bytes())
    }

    /// The answer of the document of this name.
    fn document(&self, name: &str) -> Value {
        let end = json!({"hasNextPage": false, "endCursor": null});
        let pull = match name {
            "IssueCommentEdits" => {
                return json!({"data": {"repository": {"issueOrPullRequest": {"comments": {
                    "totalCount": 1, "nodes": [self.node()], "pageInfo": end}}}}});
            }
            "BoardMoreFiles" => {
                json!({"number": 7, "files": {"totalCount": 0, "nodes": [], "pageInfo": end}})
            }
            "ChangeEdits" => {
                json!({"number": 7, "headRefOid": HEAD, "updatedAt": MADE,
                    "isCrossRepository": false, "mergeable": null, "mergeStateStatus": null,
                    "closingIssuesReferences": {"totalCount": 0, "nodes": [], "pageInfo": end}})
            }
            _ => {
                assert!(name.starts_with("PullEvents"), "{name} is asked by no read");
                let node = json!({"__typename": "IssueComment", "createdAt": MADE,
                    "author": actor(self.writer)});
                let ends = json!({"hasNextPage": false, "endCursor": null,
                    "hasPreviousPage": false, "startCursor": null});
                json!({"number": 7, "events": {"pageInfo": ends, "nodes": [node]}})
            }
        };
        json!({"data": {"repository": {"databaseId": 7, "pullRequest": pull}}})
    }

    /// What `read` gives with this comment on a `page`.
    fn told<R>(self, page: &'static str, read: impl FnOnce() -> R) -> R {
        let site = move |request: &Outbound| self.answer(page, request);
        ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
        let (got, _) = through(Vec::new(), read);
        ANSWERING.with(|held| held.borrow_mut().take());
        got
    }
}

/// An account as a document gives it, null for one that is gone.
fn actor(of: Option<Someone>) -> Value {
    of.map_or(
        Value::Null,
        |(login, id, kind)| json!({"__typename": kind, "login": login, "databaseId": id}),
    )
}

/// The login and the number of an account, as every read is to give them.
fn named(of: Option<Someone>) -> Option<(String, String)> {
    let login = |login: &str| login.to_lowercase().trim_end_matches("[bot]").to_string();
    of.map(|(name, id, _)| (login(name), id.to_string()))
}

/// The same of what a read gave: None for no account, and for one of no
/// number, which counts as nobody.
fn given_by(of: Option<&wit_site::Account>) -> Option<(String, String)> {
    of.and_then(|account| Some((account.login.clone(), account.id.clone()?)))
}

/// One comment, read in each way there is, names its writer and its last
/// editor by the number of the account and by one login, whatever kind of
/// account they are. A read that GitHub tells no editor names none, and never
/// the writer in that place; and an account that is gone has no number. An
/// edit in the second of the writing, by whomever, never looks like none: it
/// has another time than the writing, or an editor.
#[test]
fn every_read_of_a_comment_names_its_writer_and_editor_by_their_numbers() {
    const PERSON: Option<Someone> = Some(("Octo-Dev", 41, "User"));
    const OTHER: Option<Someone> = Some(("lee", 42, "User"));
    const APP: Option<Someone> = Some(("Tehas-Factory[bot]", 43, "Bot"));
    for (writer, editor) in [
        (PERSON, OTHER),
        (PERSON, PERSON),
        (APP, PERSON),
        (OTHER, APP),
        (PERSON, None),
        (None, OTHER),
        (None, None),
    ] {
        for (shown, at) in [(true, EDITED), (false, EDITED), (true, MADE)] {
            let said = Said {
                writer,
                editor,
                at,
                shown,
            };
            every_way(said);
            beside_the_comments(said);
        }
    }
}

/// The reads of the board that give comments: each has them from the one
/// reader of a page of notes, `reads_open_work::notes_window`.
const BY_A_PAGE_OF_NOTES: [&str; 3] = ["board.open-work", "board.work-item", "board.work-items"];

/// The reads whose answer has a place for comments and which give none.
const GIVE_NONE: [&str; 4] = [
    "tickets.delta",
    "board.closed-work",
    "board.target-work",
    "board.open-changes",
];

/// Every comment there is, by the method that gave it and how it was read.
fn every_way(said: Said) -> Vec<(&'static str, &'static str, wit_site::Comment)> {
    let notes = |window| {
        let read = || Tickets::default().notes(wit_site::TicketKey::Number(NO.into()), window);
        said.told("issues", read)
            .expect("the notes")
            .items
            .remove(0)
    };
    let cut = || wit_site::Depth::Cut(world::DepthCut { notes: 5 });
    let last = || wit_site::Depth::Last(world::DepthLast { notes: 5 });
    let blueprint = |depth| {
        let read = || Blueprints::default().blueprint(NO.into(), depth);
        let blueprint = said.told("issues", read).expect("the blueprint");
        blueprint.comments.items[0].clone()
    };
    let several = said.told("issues", || {
        Blueprints::default().several(vec![NO.to_string()], cut())
    });
    let several = several[0].1.as_ref().expect("the blueprint");
    let change = said.told("pull", || CodeHost::default().change(NO.into(), 5));
    let comments = said.told("issues", || Blueprints::default().comments(NO.into(), 5));
    let by_id = said.told("issues", || {
        Blueprints::default().comments_by_id(vec![ID.to_string()])
    });
    let by_id = by_id[0].1.as_ref().expect("the comment");
    let conversation = said.told("pull", || CodeHost::default().conversation(NO.into(), 5));
    let page = json!({"data": {"repository": {"issue": {"number": 7, "comments": {
        "totalCount": 1, "nodes": [said.node()],
        "pageInfo": {"hasPreviousPage": false, "startCursor": null}}}}}});
    let page = page.to_string().into_bytes();
    let link = "https://github.com/acme/widget/issues/7";
    let board = crate::reads_open_work::notes_page(&page, 7, link).expect("the board's notes");

    let mut given = vec![
        ("tickets.notes", "last", notes(wit_site::Window::Last(5))),
        ("tickets.notes", "whole", notes(wit_site::Window::Whole(5))),
        ("blueprints.blueprint", "cut", blueprint(cut())),
        ("blueprints.blueprint", "last", blueprint(last())),
        (
            "blueprints.blueprint",
            "all",
            blueprint(wit_site::Depth::All),
        ),
        (
            "blueprints.several",
            "cut",
            several.comments.items[0].clone(),
        ),
        (
            "blueprints.comments",
            "whole",
            comments.expect("the comments").remove(0),
        ),
        ("blueprints.comments-by-id", "one", by_id.clone()),
        (
            "code-host.change",
            "whole",
            change.expect("the change").comments.remove(0),
        ),
        (
            "code-host.conversation",
            "whole",
            conversation.expect("the conversation").remove(0),
        ),
    ];
    let page = |method| (method, "a page of notes", board.items[0].clone());
    given.extend(BY_A_PAGE_OF_NOTES.map(page));
    for (method, _, comment) in &given {
        let word = format!("{method}, edited by {:?}", said.editor);
        assert_eq!(
            given_by(comment.editor.as_ref()),
            named(said.editor),
            "{word}"
        );
        assert!(comment.edited.is_some(), "{word}");
    }
    // These are told no editor by GitHub.
    for (way, comment) in super::deltas::comment_by(9, &said.user()) {
        assert!(comment.editor.is_none(), "{way}");
        given.push((way, "a page", comment));
    }
    for (method, how, comment) in &given {
        let word = format!("{method}, {how}, by {:?}", said.writer);
        let as_never = comment.editor.is_none() && comment.edited == Some(comment.created);
        assert!(!as_never, "{word}: an edit looks like none");
        assert_eq!(
            given_by(comment.author.as_ref()),
            named(said.writer),
            "{word}"
        );
    }
    given
}

/// The names of a text of the contract.
fn names(text: &str) -> BTreeSet<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|name| !name.is_empty())
        .collect()
}

/// The methods whose answer has a place for a comment, by the contract: each
/// type is read with the types it is made of.
fn with_a_comment(contract: &str) -> BTreeSet<String> {
    let lines = contract.lines().map(|l| l.split("//").next().unwrap_or(""));
    let (mut made_of, mut methods) = (BTreeMap::new(), Vec::new());
    let (mut inside, mut resource) = (String::new(), String::new());
    for line in lines.map(str::trim) {
        let words: Vec<&str> = line.split([' ', '{']).collect();
        match words[0] {
            "record" | "variant" => inside = words[1].trim_start_matches('%').to_string(),
            "resource" => resource = words[1].to_string(),
            "type" => {
                let (name, of) = line[5..].split_once('=').unwrap_or_default();
                made_of.insert(name.trim().to_string(), names(of));
            }
            _ => {}
        }
        // A field is `name: type`, a case `name(type)`.
        let of = line.split_once([':', '(']).map(|(_, of)| names(of));
        match (line.split_once(": func("), of) {
            (Some((name, rest)), _) => {
                let answer = rest.split_once("->").map_or("", |(_, answer)| answer);
                let name = name.trim_start_matches('%');
                methods.push((format!("{resource}.{name}"), names(answer)));
            }
            (None, Some(of)) => made_of.entry(inside.clone()).or_default().extend(of),
            (None, None) => {}
        }
    }
    let mut hold = BTreeSet::from(["comment".to_string()]);
    let holds = |hold: &BTreeSet<String>, of: &BTreeSet<&str>| of.iter().any(|t| hold.contains(*t));
    loop {
        let more: Vec<String> = made_of
            .iter()
            .filter(|(name, of)| !hold.contains(*name) && holds(&hold, of))
            .map(|(name, _)| name.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        hold.extend(more);
    }
    methods.retain(|(_, of)| holds(&hold, of));
    methods.into_iter().map(|(name, _)| name).collect()
}

/// The law above holds every read that the contract has a comment in: one
/// that is new there is to be read by [`every_way`] too.
#[test]
fn no_read_with_a_comment_is_left_out_of_the_law_of_the_writers() {
    let said = Said {
        writer: Some(("lee", 42, "User")),
        editor: Some(("Octo-Dev", 41, "User")),
        at: EDITED,
        shown: true,
    };
    let given = every_way(said);
    let held: BTreeSet<String> = given
        .iter()
        .map(|(method, _, _)| *method)
        .chain(GIVE_NONE)
        .map(str::to_string)
        .collect();
    let contract = include_str!("../../../wit/adapter.wit");
    assert_eq!(with_a_comment(contract), held);
}

/// The review of a change, the note in it and the change's events name who
/// wrote each by the number of the account.
#[test]
fn a_review_its_note_and_an_event_name_their_own_writers() {
    let person: Option<Someone> = Some(("Octo-Dev", 41, "User"));
    let app: Option<Someone> = Some(("Tehas-Factory[bot]", 43, "Bot"));
    for writer in [person, app, None] {
        let said = Said {
            writer,
            editor: None,
            at: EDITED,
            shown: true,
        };
        let reviews = said.told("pull", || CodeHost::default().reviews(NO.into(), 5));
        let review = reviews.expect("the reviews").remove(0);
        assert_eq!(given_by(review.by.as_ref()), named(Some(REVIEWER)));

        let change = said.told("pull", || CodeHost::default().change(NO.into(), 5));
        let review = change.expect("the change").reviews.remove(0);
        assert_eq!(given_by(review.by.as_ref()), named(Some(REVIEWER)));
        let note = &review.notes[0];
        assert_eq!(given_by(note.by.as_ref()), named(writer), "{writer:?}");

        for window in [wit_site::Window::Last(5), wit_site::Window::Whole(5)] {
            let events = said.told("pull", || CodeHost::default().activity(NO.into(), window));
            let event = events.expect("the events").items.remove(0);
            assert_eq!(given_by(event.by.as_ref()), named(writer), "{writer:?}");
        }
    }
}

/// The texts beside the comments: a note on a file, and the edits of a note.
fn beside_the_comments(said: Said) {
    let on_files = said.told("pull", || CodeHost::default().review_comments(NO.into(), 5));
    let on_files = on_files.expect("the notes on the files").remove(0);
    assert_eq!(given_by(on_files.by.as_ref()), named(said.writer));

    let edits = said.told("issues", || {
        Tickets::default().note_edits(ID.to_string(), 5)
    });
    let edit = edits.expect("the edits").remove(0);
    assert_eq!(given_by(edit.by.as_ref()), named(said.editor), "the edits");
}

/// A number of an account that does not read is no account without one: the
/// read says that the answer does not read.
#[test]
fn a_comment_by_an_account_whose_number_does_not_read_is_no_answer() {
    let said = Said {
        writer: Some(("lee", 42, "User")),
        editor: None,
        at: EDITED,
        shown: true,
    };
    let read_as = |id: Value| {
        let mut row = said.row("issues");
        row["user"]["id"] = id;
        let site = move |request: &Outbound| match request.path.ends_with("/comments") {
            true => answered(200, &[], json!([row]).to_string().as_bytes()),
            false => said.answer("issues", request),
        };
        ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
        let read = || Blueprints::default().comments(NO.into(), 5);
        let (got, _) = through(Vec::new(), read);
        ANSWERING.with(|held| held.borrow_mut().take());
        got.map(|comments| given_by(comments[0].author.as_ref()))
    };
    let good = read_as(json!(42)).expect("the comment");
    assert_eq!(good, named(said.writer));
    for id in [json!("42"), json!(-1), json!(4.5), json!({})] {
        let word = format!("{:?}", read_as(id.clone()).expect_err("no answer"));
        assert_eq!(word, "Outcome::Unread(Unread::Malformed)", "{id}");
    }
}
