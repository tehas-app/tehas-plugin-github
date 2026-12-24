use super::tests::{by, change, through};
use super::*;
use wit_site::GuestCodeHostWrites;

/// The four change writes the release now serves: each goes through
/// the handle and its realm function, asks the host the routes its
/// method entry names (the read before, then the one write), and
/// answers with the realm's outcome; a failure of the write answers
/// its named outcome and writes one row on the handle's tally.
#[test]
fn the_five_served_change_writes_ask_and_answer_through_the_handle() {
    let handle = CodeHostWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let json = |status: u16, body: &str| {
        Ok(crate::transport::Answer {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    };
    let pull = include_str!("../../tests/recorded/writes_change/pull-8-open.json");
    let edited = include_str!("../../tests/recorded/writes_change/pull-8-edited.json");
    let closed = include_str!("../../tests/recorded/writes_change/pull-8-closed.json");
    let merged = include_str!("../../tests/recorded/writes_change/merge-8-done.json");
    let made = include_str!("../../tests/recorded/writes_change/refs-created-v1.json");
    let at = "e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1";
    let body_of = |request: &crate::transport::Outbound| {
        let bytes = request.body.as_deref().expect("a body");
        serde_json::from_slice::<serde_json::Value>(bytes).expect("json")
    };

    let new_title = {
        let v: serde_json::Value = serde_json::from_str(edited).expect("json");
        v["title"].as_str().expect("a title").to_string()
    };
    let (got, asked) = through(vec![json(200, pull), json(200, edited)], || {
        handle.edit_change("8".to_string(), Some(new_title.clone()), None, edit_none())
    });
    assert_eq!(
        got.ok().as_deref(),
        Some("https://github.com/acme/widget/pull/8")
    );
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[1].method, "PATCH");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/pulls/{no}");
    assert_eq!(
        body_of(&asked[1]),
        serde_json::json!({ "title": new_title })
    );

    let (got, asked) = through(vec![json(200, pull), json(200, closed)], || {
        handle.close_change("8".to_string())
    });
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[1].method, "PATCH");
    assert_eq!(body_of(&asked[1]), serde_json::json!({ "state": "closed" }));

    let (got, asked) = through(vec![json(200, pull), json(200, merged)], || {
        handle.merge("8".to_string(), at.to_string(), wit_site::MergeHow::Rebase)
    });
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[1].method, "PUT");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/pulls/{no}/merge");
    assert_eq!(
        body_of(&asked[1]),
        serde_json::json!({ "sha": at, "merge_method": "rebase" })
    );

    // The merge with a subject carries the call's own words, the subject
    // among them. The branch it was asked to drop reaches the caller, and
    // no call that names one is counted as stopped.
    let whole = {
        let mut v: serde_json::Value = serde_json::from_str(pull).expect("json");
        v["base"]["repo"]["default_branch"] = "main".into();
        v.to_string()
    };
    for (drop_head, want) in [(false, None), (true, Some("tehas/issue-7".to_string()))] {
        let (got, asked) = through(vec![json(200, &whole), json(200, merged)], || {
            handle.merge_as(
                "8".to_string(),
                at.to_string(),
                "main".to_string(),
                wit_site::MergeHow::Squash,
                Some("Land the work".to_string()),
                drop_head,
            )
        });
        assert_eq!(got.expect("merged"), want);
        assert_eq!(asked.len(), 2, "{asked:?}");
        assert_eq!(asked[1].method, "PUT");
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}/pulls/{no}/merge");
        assert_eq!(
            body_of(&asked[1]),
            serde_json::json!({
                "sha": at, "merge_method": "squash", "commit_title": "Land the work"
            })
        );
    }

    let (got, asked) = through(vec![json(404, "{}"), json(201, made)], || {
        handle.tag("v1".to_string(), at.to_string())
    });
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/git/ref/tags/{name}");
    assert_eq!(asked[1].method, "POST");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/git/refs");
    assert_eq!(
        body_of(&asked[1]),
        serde_json::json!({ "ref": "refs/tags/v1", "sha": at })
    );

    // A failure of the write answers its named outcome and fills the
    // handle's tally: GitHub's 403 to the close is `Forbidden`, one
    // row of the write's port, the one call counted.
    let forbidden = {
        let h = CodeHostWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let (got, asked) = through(vec![json(200, pull), json(403, "{}")], || {
            h.close_change("8".to_string())
        });
        assert!(matches!(got, Err(wit_site::Outcome::Forbidden)), "{got:?}");
        assert_eq!(asked.len(), 2, "{asked:?}");
        CodeHostWrites::take_reports(&h)
    };
    assert_eq!(forbidden.len(), 1, "{forbidden:?}");
    assert_eq!(
        forbidden[0].port,
        world::PortName::CodeHost,
        "a write names the port of the realm it writes"
    );
    assert!(matches!(forbidden[0].outcome, wit_site::Outcome::Forbidden));
    assert_eq!(forbidden[0].calls, 1, "{forbidden:?}");
}

/// Issues write alone (tehas-app/tehas-factory#5661): GitHub refuses
/// `pulls.update` with its 403 of an integration, and the edit and the
/// close go once more by `issues.update`, through the handle, under the
/// cap and the routes of their own method entry, which names that route
/// and a cap of two writes (the unit laws' host holds each request to a
/// route the entry of the call in flight lists). The
/// answers are hand-made, in the form GitHub documents, to be replaced
/// by recordings with tehas-app/tehas-plugin-github#347; they are kept
/// here and out of tests/recorded.
#[test]
fn with_issues_write_alone_the_edit_and_the_close_go_by_the_issues_route_under_their_entry() {
    let json = |status: u16, body: &str| {
        Ok(crate::transport::Answer {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    };
    let pull = include_str!("../../tests/recorded/writes_change/pull-8-open.json");
    // Hand-made: GitHub's 403 to an installation token without pull
    // requests write.
    let refused = r#"{"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/pulls/pulls#update-a-pull-request","status":"403"}"#;
    // Hand-made: GitHub's issue answer of pull request 8, edited, then
    // closed.
    let issue = |title: &str, state: &str| {
        serde_json::json!({
            "url": "https://api.github.com/repos/acme/widget/issues/8",
            "html_url": "https://github.com/acme/widget/pull/8",
            "number": 8,
            "title": title,
            "body": "The settings page, as the plan says.\n\nCloses #7",
            "state": state,
            "pull_request": {
                "url": "https://api.github.com/repos/acme/widget/pulls/8",
                "html_url": "https://github.com/acme/widget/pull/8",
                "merged_at": null
            }
        })
        .to_string()
    };
    let handle = CodeHostWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let title = "The settings page, in the new frame";
    let (got, asked) = through(
        vec![
            json(200, pull),
            json(403, refused),
            json(200, &issue(title, "open")),
        ],
        || handle.edit_change("8".to_string(), Some(title.to_string()), None, edit_none()),
    );
    assert_eq!(
        got.as_deref().ok(),
        Some("https://github.com/acme/widget/pull/8"),
        "{got:?} {asked:?}"
    );
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/pulls/{no}");
    assert_eq!(asked[2].method, "PATCH");
    assert_eq!(asked[2].path, "/repos/{owner}/{repo}/issues/{no}");
    assert_eq!(asked[2].body, asked[1].body);
    let (got, asked) = through(
        vec![
            json(200, pull),
            json(403, refused),
            json(200, &issue("Settings page", "closed")),
        ],
        || handle.close_change("8".to_string()),
    );
    assert!(got.is_ok(), "{got:?} {asked:?}");
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert_eq!(asked[2].path, "/repos/{owner}/{repo}/issues/{no}");
    assert_eq!(asked[2].body, asked[1].body);
    assert!(CodeHostWrites::take_reports(&handle).is_empty());
}

/// The marker edit of a call that sets and drops nothing.
fn edit_none() -> wit_site::MarkerEdit {
    wit_site::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    }
}

// ------------------------------------------------------- the proposal
//
// The files' bytes come through the world's `blobs.read`: the handle
// hands the realm the shell's blobs gate, and the gate is the one
// answerer the component has. The laws below answer its reads from
// the thread's own bytes, as the fake host answers the shell, and
// hold what the gate was asked by sum and place.

const P_BASE: &str = "d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4";
const P_BRANCH: &str = "tehas/finish-7";
const P_PATH: &str = "src/widget.rs";
const P_FILE_SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const P_FILE_BYTES: &[u8] = b"Widget.\n";
const P_TREE_SHA: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
const P_COMMIT_SHA: &str = "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3";
const P_HEAD_SHA: &str = "e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7";

/// The proposal the laws press: the one file of the sum's bytes, the
/// change of this branch at `main`, opened as a draft.
fn proposal() -> wit_site::Proposal {
    wit_site::Proposal {
        base: P_BASE.to_string(),
        branch: P_BRANCH.to_string(),
        files: vec![(
            P_PATH.to_string(),
            world::Sum {
                sha256: P_FILE_SHA.to_string(),
                len: "8".to_string(),
            },
        )],
        message: "Propose finish 7".to_string(),
        change: {
            // The shared change of the handle laws, at this branch,
            // of this title, opened as a draft and closing nothing.
            let mut new = change();
            new.head = P_BRANCH.to_string();
            new.title = "Finish issue #7 from a stopped cycle".to_string();
            new.body = world::Body::Text("B".to_string());
            new.draft = true;
            new.closes.clear();
            new
        },
        takeover: world::Takeover::Never,
    }
}

/// The file's bytes, at the sum the proposal names.
fn give_file() {
    blobs::give(P_FILE_SHA, P_FILE_BYTES.to_vec());
}

/// The proposal made whole: the reads first, then the tree carrying
/// the file as its own text, never its base64, the commit, the branch and the
/// open: nine requests in the realm's order, the blobs gate asked for
/// the sum's bytes once, and the answer names the change and the head
/// it opened at. No blob stands in the call: the one body carries the
/// file. A call that brought the proposal about writes nothing on the
/// tally.
#[test]
fn the_proposal_asks_the_routes_and_the_blobs_gate_and_answers_through_the_handle() {
    give_file();
    let handle = CodeHostWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let json = |status: u16, body: &str| {
        Ok(crate::transport::Answer {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    };
    let repo = include_str!("../../tests/recorded/writes_propose/repos-get-widget.json");
    let tree = include_str!("../../tests/recorded/writes_propose/tree-created.json");
    let made = include_str!("../../tests/recorded/writes_propose/commit-created.json");
    let placed = include_str!("../../tests/recorded/writes_propose/ref-at-commit.json");
    let opened = include_str!("../../tests/recorded/writes_propose/pull-41-created.json");
    let (got, asked) = through(
        vec![
            json(200, repo),
            json(200, "[]"),
            json(404, "{\"message\":\"Not Found\"}"),
            json(201, tree),
            json(201, made),
            json(201, placed),
            json(200, repo),
            json(200, "[]"),
            json(201, opened),
        ],
        || handle.propose(proposal()),
    );
    let proposed = got.expect("the proposal made");
    assert_eq!(proposed.change.id, "41");
    assert_eq!(
        proposed.change.link,
        "https://github.com/acme/widget/pull/41"
    );
    assert_eq!(proposed.head, P_COMMIT_SHA);
    assert_eq!(asked.len(), 9, "{asked:?}");
    let body_of = |request: &crate::transport::Outbound| {
        let bytes = request.body.as_deref().expect("a body");
        serde_json::from_slice::<serde_json::Value>(bytes).expect("json")
    };
    assert_eq!(asked[3].method, "POST");
    assert_eq!(asked[3].path, "/repos/{owner}/{repo}/git/trees");
    assert_eq!(
        body_of(&asked[3]),
        serde_json::json!({
            "base_tree": P_BASE,
            "tree": [{ "path": P_PATH, "mode": "100644", "type": "blob", "content": "Widget.\n" }]
        })
    );
    assert_eq!(asked[4].path, "/repos/{owner}/{repo}/git/commits");
    assert_eq!(
        body_of(&asked[4]),
        serde_json::json!({
            "message": "Propose finish 7\n",
            "tree": P_TREE_SHA,
            "parents": [P_BASE]
        })
    );
    assert_eq!(asked[5].method, "POST");
    assert_eq!(asked[5].path, "/repos/{owner}/{repo}/git/refs");
    assert_eq!(
        body_of(&asked[5]),
        serde_json::json!({ "ref": format!("refs/heads/{P_BRANCH}"), "sha": P_COMMIT_SHA })
    );
    assert_eq!(asked[8].method, "POST");
    assert_eq!(asked[8].path, "/repos/{owner}/{repo}/pulls");
    assert_eq!(
        body_of(&asked[8]),
        serde_json::json!({
            "title": "Finish issue #7 from a stopped cycle",
            "head": P_BRANCH,
            "base": "main",
            "body": "B",
            "draft": true
        })
    );
    assert_eq!(blobs::asked(), vec![(P_FILE_SHA.to_string(), 0, 8)]);
    assert!(
        CodeHostWrites::take_reports(&handle).is_empty(),
        "a proposal brought about wrote on the tally"
    );
}

/// A standing open change that differs of its title alone answers the
/// standing change — success, at the head the site holds it at, with
/// nothing sent — and the host is told on the tally: one row of the
/// write's port, the conflict of `changed`, the one call counted.
#[test]
fn a_proposal_whose_standing_change_differs_answers_with_a_report_row() {
    give_file();
    let handle = CodeHostWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let json = |status: u16, body: &str| {
        Ok(crate::transport::Answer {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    };
    let repo = include_str!("../../tests/recorded/writes_propose/repos-get-widget.json");
    let standing = include_str!("../../tests/recorded/writes_propose/pull-41-renamed.json");
    let (got, asked) = through(vec![json(200, repo), json(200, standing)], || {
        handle.propose(proposal())
    });
    let proposed = got.expect("the standing change answers");
    assert_eq!(proposed.change.id, "41");
    assert_eq!(proposed.head, P_HEAD_SHA);
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(
        asked.iter().all(|r| r.method == "GET"),
        "a write went past a standing change: {asked:?}"
    );
    let rows = CodeHostWrites::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        rows[0].port,
        world::PortName::CodeHost,
        "a write names the port of the realm it writes"
    );
    assert!(
        matches!(
            rows[0].outcome,
            world::Outcome::Conflict(world::Lost::Changed)
        ),
        "{:?}",
        rows[0].outcome
    );
    assert_eq!(rows[0].calls, 1, "{rows:?}");
    assert!(blobs::asked().is_empty(), "a file was read for nothing");
}

/// A standing open change of another base is no proposal of the ask:
/// the call stops at the branch with nothing done, answering
/// `conflict` of `changed` — the same word on the handle's answer as
/// on its tally — and nothing goes to the site past the two reads.
#[test]
fn a_proposal_whose_standing_change_is_of_another_base_is_a_conflict() {
    give_file();
    let handle = CodeHostWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let json = |status: u16, body: &str| {
        Ok(crate::transport::Answer {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    };
    let repo = include_str!("../../tests/recorded/writes_propose/repos-get-widget.json");
    let standing = include_str!("../../tests/recorded/writes_propose/pull-41-of-other-base.json");
    let (got, asked) = through(vec![json(200, repo), json(200, standing)], || {
        handle.propose(proposal())
    });
    let stopped = got.expect_err("a change of another base is no answer to this ask");
    assert!(stopped.done.is_empty(), "{stopped:?}");
    let (part, outcome) = stopped.stopped.expect("a part that stopped");
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(
        matches!(outcome, world::Outcome::Conflict(world::Lost::Changed)),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(
        asked.iter().all(|r| r.method == "GET"),
        "a write went past the conflict: {asked:?}"
    );
    let rows = CodeHostWrites::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(
        matches!(
            rows[0].outcome,
            world::Outcome::Conflict(world::Lost::Changed)
        ),
        "{:?}",
        rows[0].outcome
    );
    assert!(blobs::asked().is_empty(), "a file was read for nothing");
}

/// The fake files of the propose laws: the device beside the fake
/// host (the handle's `through`), set by the law for its thread. The
/// gate answers its reads from here under the laws and never reaches
/// the world's import; a sum the thread holds nothing for is the
/// ports' `refused` of `invalid`, as a file the host does not hold
/// is (wit/blobs.wit).
pub(crate) mod blobs {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use super::world;
    use super::Did;
    use super::{Outcome, Refusal};

    thread_local! {
        static FILES: RefCell<BTreeMap<String, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        static ASKED: RefCell<Vec<(String, u32, u32)>> = const { RefCell::new(Vec::new()) };
    }

    /// The file `sha` holds `bytes` for this thread's calls.
    pub(super) fn give(sha: &str, bytes: Vec<u8>) {
        FILES.with(|files| files.borrow_mut().insert(sha.to_string(), bytes));
        ASKED.with(|asked| asked.borrow_mut().clear());
    }

    /// The reads the gate made: sum, place, and length asked.
    pub(super) fn asked() -> Vec<(String, u32, u32)> {
        ASKED.with(|asked| asked.borrow().clone())
    }

    /// The read the gate makes under the laws: at most `len` bytes
    /// of the sum `file` from byte `at`, of the thread's files.
    pub(crate) fn faked(file: &world::Sum, at: u32, len: u32) -> Did<Vec<u8>> {
        ASKED.with(|asked| asked.borrow_mut().push((file.sha256.clone(), at, len)));
        let Some(all) = FILES.with(|files| files.borrow().get(&file.sha256).cloned()) else {
            return Err(Outcome::Refused(Refusal::Invalid));
        };
        let to = all.len().min(
            usize::try_from(at)
                .unwrap_or(usize::MAX)
                .saturating_add(usize::try_from(len).unwrap_or(usize::MAX)),
        );
        let from = usize::try_from(at).unwrap_or(usize::MAX).min(to);
        Ok(all[from..to].to_vec())
    }
}
