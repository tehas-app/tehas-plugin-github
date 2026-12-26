//! The laws of the typed readers of the served graphql reads: each
//! read decodes its recorded answer into the port's value, an answer
//! that is not whole reads its unread word, and the honest None (no
//! such branch) reads as Ok(None). The recordings live under
//! `tests/recorded/`; bodies a document has no recording for are
//! composed from the document's own selection shape and named so.
//!
//! The world's records carry no equality of their own, so the
//! assertions compare each field by hand, and a check's status and the
//! overall word are read back as plain words.

use std::fs;

use github_adapter::bindings::exports::tehas::adapter::site::{Realm, Tag, TookTag};
use github_adapter::bindings::tehas::adapter::outcome::RefBlueprintNo;
use github_adapter::bindings::tehas::adapter::outcome::{
    AccountKind, Check, CheckStatus, Conclusion, Overall,
};
use github_adapter::reads_graphql;

/// The bytes of a recording: the whole file, or, when it carries a
/// whole http answer (status line, headers, blank line), the bytes
/// after the blank line.
fn recorded(path: &str) -> Vec<u8> {
    let bytes = fs::read(format!(
        "{}/tests/recorded/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("the recording {path} is not there: {e}"));
    if !bytes.starts_with(b"HTTP/") {
        return bytes;
    }
    let text = String::from_utf8(bytes).expect("a recording is utf-8");
    let body = text
        .find("\r\n\r\n")
        .map(|i| i + 4)
        .or_else(|| text.find("\n\n").map(|i| i + 2));
    body.map_or_else(
        || text.clone().into_bytes(),
        |i| text.as_bytes()[i..].to_vec(),
    )
}

/// The nodes of a batch answer in alias order, each with the number the
/// site names and its value or word; an alias left out, and one the site
/// holds not, take no part (the handle pairs the slots with the keys it
/// asked, in the laws of `src/adapter_export.rs`).
fn present<V>(slots: Vec<reads_graphql::Slot<V>>) -> Vec<(String, Result<V, tehas_ports::Unread>)> {
    slots
        .into_iter()
        .filter_map(|slot| match slot {
            reads_graphql::Slot::Node(number, value) => Some((number, value)),
            _ => None,
        })
        .collect()
}

/// A run's status, as one word: `queued`, `running`, or `done:` with
/// the conclusion.
fn word(status: &CheckStatus) -> String {
    match status {
        CheckStatus::Queued => "queued".to_string(),
        CheckStatus::Running => "running".to_string(),
        CheckStatus::Done(c) => format!(
            "done:{}",
            match c {
                Conclusion::Passed => "passed",
                Conclusion::Failed => "failed",
                Conclusion::Cancelled => "cancelled",
                Conclusion::Skipped => "skipped",
                Conclusion::Unknown => "unknown",
            }
        ),
    }
}

/// What the checks add up to, as one word.
fn overall_word(overall: &Overall) -> &'static str {
    match overall {
        Overall::Pass => "pass",
        Overall::Fail => "fail",
        Overall::Pending => "pending",
        Overall::None => "none",
        Overall::Unknown => "unknown",
    }
}

/// A tag, held field by field.
fn assert_tag(tag: &Tag, name: &str, commit: &str, at: Option<i64>, annotated: bool) {
    assert_eq!(tag.name, name);
    assert_eq!(tag.commit, commit);
    assert_eq!(tag.at, at);
    assert_eq!(tag.annotated, annotated);
}

/// A run, held by its name and its status word.
fn assert_run(run: &Check, name: &str, status: &str) {
    assert_eq!(run.name, name, "{run:?}");
    assert_eq!(word(&run.status), status, "{run:?}");
}

/// The answers that are no answer at all: no JSON, a non-empty errors
/// list, a null data, and a data the answer does not carry.
const UNREADABLE: [&[u8]; 4] = [
    b"this is no json at all",
    br#"{"errors":[{"type":"OOPS","message":"no"}]}"#,
    br#"{"data":null}"#,
    br#"{}"#,
];

/// Every reader refuses every unreadable answer.
#[test]
fn reads_graphql_every_reader_refuses_an_answer_that_is_no_answer() {
    for body in UNREADABLE {
        assert!(reads_graphql::viewer(body).is_err(), "viewer");
        assert!(reads_graphql::branch(body).is_err(), "branch");
        assert!(reads_graphql::one_tag(body).is_err(), "one_tag");
        assert!(reads_graphql::tags(body).is_err(), "tags");
        assert!(reads_graphql::recent_tags(body).is_err(), "recent_tags");
        assert!(reads_graphql::checks(body).is_err(), "checks");
        assert!(reads_graphql::branch_checks(body).is_err(), "branch_checks");
        assert!(reads_graphql::facts(body).is_err(), "facts");
    }
}

/// The viewer read of the viewer answer: the code host's account, its
/// login folded, and its database id. The document selects no word of
/// the kind, so it reads as the site's silence.
#[test]
fn reads_graphql_the_viewer_read_decodes_the_credential_account() {
    for file in [
        "identity/me-app-graphql.json",
        "identity/me-app.json",
        "identity/me-app-gh.json",
    ] {
        let account = reads_graphql::viewer(&recorded(file)).expect(file);
        assert!(matches!(account.realm, Realm::CodeHost), "{file}");
        assert_eq!(account.login, "tehas-bot", "{file}");
        assert_eq!(account.id.as_deref(), Some("900"), "{file}");
        assert!(
            matches!(account.kind, AccountKind::Unknown),
            "{file}: {:?}",
            account.kind
        );
    }
}

/// A viewer answer that is no whole viewer answers None: a null
/// database id, an empty login, a missing node, a rate-limited answer
/// and an answer cut off in transit.
#[test]
fn reads_graphql_a_viewer_answer_that_is_no_whole_viewer_answers_none() {
    assert!(reads_graphql::viewer(&recorded("identity/me-no-id.json")).is_err());
    assert!(reads_graphql::viewer(&recorded("identity/me-limited.json")).is_err());
    assert!(reads_graphql::viewer(&recorded("identity/me-error.json")).is_err());
    assert!(reads_graphql::viewer(&recorded("identity/me-cut.json")).is_err());
    assert!(reads_graphql::viewer(br#"{"data":{}}"#).is_err());
    assert!(reads_graphql::viewer(br#"{"data":{"viewer":{"databaseId":9}}}"#).is_err());
    assert!(reads_graphql::viewer(br#"{"data":{"viewer":{"login":"","databaseId":9}}}"#).is_err());
}

/// The branch read of a branch answer: the head the ref names.
#[test]
fn reads_graphql_the_branch_read_decodes_the_head() {
    for file in [
        "activity/branch/branch-main.json",
        "activity/branch/branch-tehas_7-1.json",
        "activity/branch/branch-other-name.json",
    ] {
        assert_eq!(
            reads_graphql::branch(&recorded(file)),
            Ok(Some("761ea6d6915b74b5479e29e25019d4d9f09e58c7".to_string())),
            "{file}"
        );
    }
}

/// The honest None: a ref the site holds not reads Ok(None).
#[test]
fn reads_graphql_a_branch_the_site_holds_not_reads_some_none() {
    assert_eq!(
        reads_graphql::branch(&recorded("activity/live/branch-no-such-branch-here.json")),
        Ok(None)
    );
}

/// A branch answer that is no whole branch answer: a ref under another
/// prefix, a target that is no commit, an oid the port cannot carry,
/// and a repository the site holds not (fail closed: the honest None
/// belongs to the ref alone).
#[test]
fn reads_graphql_a_branch_answer_that_is_no_whole_branch_answers_none() {
    for file in [
        "activity/branch/branch-tagged.json",
        "activity/branch/branch-tag-target.json",
        "activity/branch/branch-short.json",
        "activity/branch-settled/branch-null.json",
    ] {
        assert!(reads_graphql::branch(&recorded(file)).is_err(), "{file}");
    }
    assert!(reads_graphql::branch(br#"{"data":{"repository":{}}}"#).is_err());
}

/// The one tag read peels to the commit: a lightweight tag names its
/// target, an annotated tag peels through its tag objects.
#[test]
fn reads_graphql_the_one_tag_read_peels_to_its_commit() {
    for (file, commit) in [
        (
            "releases/fixture/ref-v1.0.0.json",
            "3b2bc922e522fe40d66ccf796c60593ace42d282",
        ),
        (
            "releases/fixture/ref-v1.1.0.json",
            "f703bfa5b38d4088f9235eed9fde20a16370e0ee",
        ),
        (
            "releases/fixture/ref-v0.9.0.json",
            "8291811765fd8c6bbcf77bca477ad3976046e86a",
        ),
    ] {
        assert_eq!(
            reads_graphql::one_tag(&recorded(file)),
            Ok(commit.to_string()),
            "{file}"
        );
    }
}

/// The one tag refusal: a ref the site holds not, and an answer that
/// is none.
#[test]
fn reads_graphql_the_one_tag_read_refuses_a_ref_that_is_not_there() {
    assert!(reads_graphql::one_tag(&recorded("releases/fixture/ref-v8.json")).is_err());
    assert!(reads_graphql::one_tag(br#"{"data":{"repository":{"ref":{}}}}"#).is_err());
}

/// The tags read of the whole window: the four tags, each with its
/// peeled commit, its tag's own date when annotated, and its annotated
/// word.
#[test]
fn reads_graphql_the_tags_read_holds_the_whole_window() {
    let tags = reads_graphql::tags(&recorded("releases/fixture/tags.json")).expect("tags");
    assert_eq!(tags.len(), 4);
    assert_tag(
        &tags[0],
        "v0.9.0",
        "8291811765fd8c6bbcf77bca477ad3976046e86a",
        Some(1_795_702_183),
        true,
    );
    assert_tag(
        &tags[1],
        "v1.0.0",
        "3b2bc922e522fe40d66ccf796c60593ace42d282",
        None,
        false,
    );
    assert_tag(
        &tags[2],
        "v1.1.0",
        "f703bfa5b38d4088f9235eed9fde20a16370e0ee",
        Some(1_795_702_188),
        true,
    );
    assert_tag(
        &tags[3],
        "v1.2.0",
        "e359d23e1d64c6b30b5d400efe3976b49df99a69",
        Some(1_795_702_190),
        true,
    );
}

/// A tag keeps the clock of the one who made it: GitHub's `GitTimestamp`
/// is not converted to UTC, so the offset is read and the instant is the
/// right one. A date of another form still fails the read.
#[test]
fn reads_graphql_a_tag_made_outside_utc_is_read_at_its_instant() {
    let page = |date: &str| {
        format!(
            r#"{{"data":{{"repository":{{"refs":{{"totalCount":2,"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{{"name":"a","target":{{"__typename":"Commit","oid":"aaaaaaa"}}}},{{"name":"b","target":{{"__typename":"Tag","oid":"bbbbbbb","tagger":{{"date":"{date}"}},"target":{{"__typename":"Commit","oid":"ccccccc"}}}}}}]}}}}}}}}"#
        )
    };
    for date in [
        "2026-11-26T14:09:43Z",
        "2026-11-26T14:09:43+00:00",
        "2026-11-26T16:09:43+02:00",
        "2026-11-27T01:09:43+11:00",
        "2026-11-26T08:39:43-05:30",
    ] {
        let body = page(date);
        let tags = reads_graphql::tags(body.as_bytes()).expect(date);
        assert_tag(&tags[1], "b", "ccccccc", Some(1_795_702_183), true);
        let took = reads_graphql::recent_tags(body.as_bytes()).expect(date);
        assert_eq!(took.items[1].at, Some(1_795_702_183), "{date}");
        let walked = reads_graphql::tags_page(body.as_bytes()).expect(date);
        assert_eq!(walked.tags[1].at, Some(1_795_702_183), "{date}");
    }
    for date in [
        "",
        "yesterday",
        "2026-11-26T14:09:43",
        "2026-11-26T14:09:43+2:00",
        "2026-11-26T14:09:43+0200",
        "2026-11-26T14:09:43+24:00",
        "2026-11-26T14:09:43+02:60",
        "2026-11-26T14:09:43 02:00",
        "2026-11-26T14:09:43Z+02:00",
        "2026-13-26T14:09:43+02:00",
        "2026-11-26T14:09:43+0é:0",
    ] {
        let body = page(date);
        assert!(reads_graphql::tags(body.as_bytes()).is_err(), "{date:?}");
        assert!(
            reads_graphql::recent_tags(body.as_bytes()).is_err(),
            "{date:?}"
        );
    }
}

/// A tag may name a tree or a blob, and then names no commit: it is left
/// out of the list, the others stand, and the count still holds the list
/// whole. A target that does not read fails the list as before.
#[test]
fn reads_graphql_a_tag_of_no_commit_is_left_out_of_the_list() {
    let page = |total: u64, odd: &str| {
        format!(
            r#"{{"data":{{"repository":{{"refs":{{"totalCount":{total},"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{{"name":"a","target":{{"__typename":"Commit","oid":"aaaaaaa"}}}},{{"name":"odd","target":{odd}}}]}}}}}}}}"#
        )
    };
    for odd in [
        r#"{"__typename":"Tree","oid":"bbbbbbb"}"#,
        r#"{"__typename":"Blob","oid":"bbbbbbb"}"#,
        r#"{"__typename":"Tag","oid":"bbbbbbb","tagger":null,"target":{"__typename":"Blob","oid":"ccccccc"}}"#,
    ] {
        let body = page(2, odd);
        let tags = reads_graphql::tags(body.as_bytes()).expect(odd);
        assert_eq!(tags.len(), 1, "{odd}");
        assert_tag(&tags[0], "a", "aaaaaaa", None, false);
        let took = reads_graphql::recent_tags(body.as_bytes()).expect(odd);
        assert_eq!(took.items.len(), 1, "{odd}");
        assert!(
            reads_graphql::tags(page(3, odd).as_bytes()).is_err(),
            "{odd}"
        );
    }
    for odd in [
        "null",
        r#"{"oid":"bbbbbbb"}"#,
        r#"{"__typename":"Commit","oid":"b"}"#,
        r#"{"__typename":"Tag","oid":"bbbbbbb","tagger":null,"target":null}"#,
    ] {
        let body = page(2, odd);
        assert!(reads_graphql::tags(body.as_bytes()).is_err(), "{odd}");
        assert!(
            reads_graphql::recent_tags(body.as_bytes()).is_err(),
            "{odd}"
        );
    }
}

/// A tags window the one answer cannot vouch whole is no answer: the
/// page info saying more follows, and a count not its nodes (composed
/// from the Tags document's selection shape).
#[test]
fn reads_graphql_a_tags_window_that_may_be_cut_answers_none() {
    let cut = br#"{"data":{"repository":{"refs":{"totalCount":5,"pageInfo":{"hasNextPage":true,"endCursor":"NA"},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}}]}}}}"#;
    assert!(reads_graphql::tags(cut).is_err());
    let short = br#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}}]}}}}"#;
    assert!(reads_graphql::tags(short).is_err());
}

/// The recent tags read: the first tags with the page info's word for
/// more. The whole window reads as none-more; a first page with more to
/// come is composed from the Tags document's selection shape.
#[test]
fn reads_graphql_the_recent_tags_read_gives_more_from_the_page() {
    let took = reads_graphql::recent_tags(&recorded("releases/fixture/tags.json")).expect("took");
    assert_eq!(took.items.len(), 4);
    assert!(!took.more);
    let first = br#"{"data":{"repository":{"refs":{"totalCount":3,"pageInfo":{"hasNextPage":true,"endCursor":"NA"},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}},{"name":"b","target":{"__typename":"Tag","oid":"bbbbbbb","tagger":{"date":"2026-11-26T14:09:43Z"},"target":{"__typename":"Commit","oid":"ccccccc"}}}]}}}}"#;
    let took = reads_graphql::recent_tags(first).expect("first page");
    assert_eq!(took.items.len(), 2);
    assert!(took.more);
    assert_tag(&took.items[0], "a", "aaaaaaa", None, false);
    assert_tag(&took.items[1], "b", "ccccccc", Some(1_795_702_183), true);
    let TookTag { items, more } = took;
    assert_eq!(items.len(), 2);
    assert!(more);
}

/// A recent page that says more follows but gives no cursor to read on
/// from is no answer (composed from the Tags document's selection
/// shape).
#[test]
fn reads_graphql_a_recent_page_with_more_and_no_cursor_answers_none() {
    let no_cursor = br#"{"data":{"repository":{"refs":{"totalCount":3,"pageInfo":{"hasNextPage":true,"endCursor":null},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}}]}}}}"#;
    assert!(reads_graphql::recent_tags(no_cursor).is_err());
}

/// The checks read of the live BranchChecks answer: one run of GitHub
/// Actions, done and failed, beside the two status contexts; the
/// context of the run's own name is held beside it, never collapsed,
/// and a failed one makes the whole a fail.
#[test]
fn reads_graphql_the_checks_read_folds_the_live_answer() {
    let body = recorded("branch-checks/live/question-main.json");
    let (head, checks) = reads_graphql::branch_checks(&body)
        .expect("whole")
        .expect("the branch is there");
    assert_eq!(head, "a09d79baac4a6fa80120c3dc5e599b4e4eba40ad");
    assert_eq!(checks.runs.len(), 3);
    assert_run(&checks.runs[0], "verify", "done:failed");
    assert_run(&checks.runs[1], "other", "done:failed");
    assert_run(&checks.runs[2], "verify", "done:passed");
    assert_eq!(overall_word(&checks.overall), "fail");
    let checks = reads_graphql::checks(&body).expect("checks");
    assert_eq!(checks.runs.len(), 3);
    assert_run(&checks.runs[0], "verify", "done:failed");
    assert_run(&checks.runs[2], "verify", "done:passed");
    assert_eq!(overall_word(&checks.overall), "fail");
}

/// The checks read of the first question: no suites at all, the two
/// status contexts alone.
#[test]
fn reads_graphql_the_checks_read_folds_a_status_only_answer() {
    let (head, checks) =
        reads_graphql::branch_checks(&recorded("branch-checks/live/first-question-main.json"))
            .expect("whole")
            .expect("the branch is there");
    assert_eq!(head, "a09d79baac4a6fa80120c3dc5e599b4e4eba40ad");
    assert_eq!(checks.runs.len(), 2);
    assert_run(&checks.runs[0], "other", "done:failed");
    assert_run(&checks.runs[1], "verify", "done:passed");
    assert_eq!(overall_word(&checks.overall), "fail");
}

/// The honest None of the checks read: no such ref.
#[test]
fn reads_graphql_checks_of_no_such_ref() {
    let body = recorded("branch-checks/live/question-no-such-branch-here.json");
    assert!(reads_graphql::checks(&body).is_err());
    assert!(reads_graphql::branch_checks(&body).is_ok_and(|inner| inner.is_none()));
}

/// Two Apps' runs of one name are both held, and a newer run of one
/// workflow and event supersedes the older, while another event's run
/// of the same workflow stays apart (composed from the BranchChecks
/// document's selection shape).
#[test]
fn reads_graphql_the_fold_holds_apps_apart_and_keeps_the_newest() {
    let composed = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":3,"nodes":[{"databaseId":1,"app":{"databaseId":15368,"slug":"github-actions"},"workflowRun":{"event":"push","workflow":{"databaseId":7}},"checkRuns":{"totalCount":2,"nodes":[{"databaseId":11,"name":"build","status":"COMPLETED","conclusion":"SUCCESS","startedAt":"2026-11-26T10:00:00Z"},{"databaseId":12,"name":"build","status":"COMPLETED","conclusion":"FAILURE","startedAt":"2026-11-26T11:00:00Z"}]}},{"databaseId":2,"app":{"databaseId":15368,"slug":"github-actions"},"workflowRun":{"event":"pull_request","workflow":{"databaseId":7}},"checkRuns":{"totalCount":1,"nodes":[{"databaseId":21,"name":"build","status":"IN_PROGRESS","startedAt":null}]}},{"databaseId":3,"app":{"databaseId":99,"slug":"other-app"},"workflowRun":null,"checkRuns":{"totalCount":1,"nodes":[{"databaseId":31,"name":"build","status":"QUEUED","conclusion":null,"startedAt":null}]}}]},"status":{"contexts":[]}}}}}}"#;
    let (head, checks) = reads_graphql::branch_checks(composed)
        .expect("whole")
        .expect("the branch is there");
    assert_eq!(head, "aaaaaaa");
    assert_eq!(checks.runs.len(), 3);
    // The newest push run of the workflow: the failed one.
    assert_run(&checks.runs[0], "build", "done:failed");
    // The pull_request run of the same workflow, kept apart.
    assert_run(&checks.runs[1], "build", "running");
    // Another App's run of the same name, both held.
    assert_run(&checks.runs[2], "build", "queued");
    // A failed one is a fail, whatever the others are.
    assert_eq!(overall_word(&checks.overall), "fail");
}

/// A check suite whose App no longer exists answers `"app": null`: its
/// runs are kept, held apart from every App that stands (a run of one
/// name under a standing App and under the gone one are both held),
/// and the suites, runs and statuses beside it stand; the one odd
/// suite never makes the branch's checks unread. An `app` object that
/// names no id is still no answer (composed from the BranchChecks
/// document's selection shape; tehas-app/tehas-plugin-github#314).
#[test]
fn reads_graphql_a_suite_whose_app_no_longer_exists_is_kept_and_the_checks_stand() {
    let body = |gone: &str| {
        format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{{"totalCount":2,"nodes":[{{"databaseId":1,"app":{{"databaseId":99,"slug":"other-app"}},"workflowRun":null,"checkRuns":{{"totalCount":1,"nodes":[{{"databaseId":11,"name":"build","status":"COMPLETED","conclusion":"SUCCESS","startedAt":"2026-11-26T10:00:00Z"}}]}}}},{{"databaseId":2,"app":{gone},"workflowRun":null,"checkRuns":{{"totalCount":1,"nodes":[{{"databaseId":21,"name":"build","status":"COMPLETED","conclusion":"FAILURE","startedAt":"2026-11-26T11:00:00Z"}}]}}}}]}},"status":{{"contexts":[{{"context":"lint","state":"SUCCESS"}}]}}}}}}}}}}}}"#
        )
    };
    let (head, checks) = reads_graphql::branch_checks(body("null").as_bytes())
        .expect("the odd suite is no reason to refuse the checks")
        .expect("the branch is there");
    assert_eq!(head, "aaaaaaa");
    assert_eq!(checks.runs.len(), 3, "both runs of build and the status");
    assert_run(&checks.runs[0], "build", "done:passed");
    assert_run(&checks.runs[1], "build", "done:failed");
    assert_run(&checks.runs[2], "lint", "done:passed");
    assert_eq!(
        overall_word(&checks.overall),
        "fail",
        "the gone App's failed run still counts"
    );
    assert!(
        reads_graphql::branch_checks(body(r#"{"slug":"nameless"}"#).as_bytes()).is_err(),
        "an App object that names no id is no answer"
    );
}

/// What the checks add up to: every one passed or skipped is a pass; a
/// run still open holds the whole pending; no runs is none (composed
/// from the BranchChecks document's selection shape).
#[test]
fn reads_graphql_the_overall_of_the_folded_runs() {
    let pass = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":1,"nodes":[{"databaseId":1,"app":{"databaseId":99,"slug":"other-app"},"workflowRun":null,"checkRuns":{"totalCount":1,"nodes":[{"databaseId":11,"name":"build","status":"COMPLETED","conclusion":"SKIPPED","startedAt":"2026-11-26T10:00:00Z"}]}}]},"status":{"contexts":[{"context":"lint","state":"SUCCESS"}]}}}}}}"#;
    let checks = reads_graphql::checks(pass).expect("whole");
    assert_eq!(overall_word(&checks.overall), "pass");
    let unknown = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":1,"nodes":[{"databaseId":1,"app":{"databaseId":99,"slug":"other-app"},"workflowRun":null,"checkRuns":{"totalCount":1,"nodes":[{"databaseId":11,"name":"build","status":"COMPLETED","conclusion":"UNKNOWN_WORD","startedAt":"2026-11-26T10:00:00Z"}]}}]},"status":{"contexts":[{"context":"lint","state":"PENDING"}]}}}}}}"#;
    let checks = reads_graphql::checks(unknown).expect("whole");
    assert_run(&checks.runs[0], "build", "done:unknown");
    assert_eq!(overall_word(&checks.overall), "pending");
    let none = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":0,"nodes":[]},"status":{"contexts":[]}}}}}}"#;
    let checks = reads_graphql::checks(none).expect("whole");
    assert!(checks.runs.is_empty());
    assert_eq!(overall_word(&checks.overall), "none");
}

/// A checks answer whose lists may not be whole is no answer, and so
/// is a run whose start the fold needs and cannot place (composed from
/// the BranchChecks document's selection shape).
#[test]
fn reads_graphql_a_checks_answer_that_may_not_be_whole_answers_none() {
    let short_count = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":2,"nodes":[{"databaseId":1,"app":{"databaseId":99,"slug":"other-app"},"workflowRun":null,"checkRuns":{"totalCount":0,"nodes":[]}}]},"status":{"contexts":[]}}}}}}"#;
    assert!(reads_graphql::checks(short_count).is_err());
    let bad_start = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":1,"nodes":[{"databaseId":1,"app":{"databaseId":15368,"slug":"github-actions"},"workflowRun":{"event":"push","workflow":{"databaseId":7}},"checkRuns":{"totalCount":1,"nodes":[{"databaseId":11,"name":"build","status":"COMPLETED","conclusion":"SUCCESS","startedAt":"yesterday"}]}}]},"status":{"contexts":[]}}}}}}"#;
    assert!(reads_graphql::checks(bad_start).is_err());
}

/// The facts read of the repository answer: the id the site gives and
/// the name folded. What the document does not select (public, the
/// tracker, archived, the default branch) stands as the site did not
/// say it.
#[test]
fn reads_graphql_the_facts_read_holds_the_id_and_the_name() {
    let facts = reads_graphql::facts(&recorded("repository/here/live.json")).expect("facts");
    assert_eq!(facts.id.as_deref(), Some("1411216280"));
    assert_eq!(facts.name, "tehas-app/tehas-factory");
    assert!(!facts.public);
    assert!(!facts.tracker_on);
    assert!(!facts.archived);
    assert!(facts.default_branch.is_empty());
}

/// The facts refusal: no repository node (composed from the Repository
/// document's selection shape).
#[test]
fn reads_graphql_the_facts_read_refuses_a_missing_node() {
    assert!(reads_graphql::facts(br#"{"data":{"repository":null}}"#).is_err());
    assert!(reads_graphql::facts(br#"{"data":{"repository":{"nameWithOwner":"a/b"}}}"#).is_err());
}

// ---------------------------------------------------------------------------
// The ticket realm's readers, the blueprint edits and the board's files.
//
// Bodies a document has no recording for are composed from the document's
// own selection shape and named so in the law's comment. Where a recording
// holds the node under the alias of an older question, the node is carried
// whole under the alias the committed document gives, the recording itself
// left untouched.

use github_adapter::bindings::exports::tehas::adapter::site;
use github_adapter::bindings::tehas::adapter::outcome;

/// A comment node recording is a bare node; this gives it the answer the
/// CommentsHistory document asks for: the repository with its id and the
/// one node under `nodes`. The bytes of the node come from the recording.
fn comment_answer(path: &str) -> Vec<u8> {
    let node = recorded(path);
    let node = String::from_utf8(node).expect("a recording is utf-8");
    format!(r#"{{"data":{{"repository":{{"id":"R_kgDOV9AT5Q"}},"nodes":[{node}]}}}}"#).into_bytes()
}

/// A CommentsHistory answer whose every comment node names `repository`
/// as its own: the shape the factory's document gives once it selects
/// the comment's repository. The rest of the bytes are the recording's.
fn with_comment_repository(body: &[u8], repository: &str) -> Vec<u8> {
    let mut answer: serde_json::Value = serde_json::from_slice(body).expect("a recording is json");
    for node in answer["data"]["nodes"]
        .as_array_mut()
        .expect("the nodes")
        .iter_mut()
        .filter(|n| n.is_object())
    {
        node["repository"] = serde_json::json!({ "id": repository });
    }
    serde_json::to_vec(&answer).expect("json")
}

/// One issue node of the BodiesHistory shape, carried under an alias. The
/// node's bytes come from a recording; the wrapper is composed from the
/// document's own selection shape.
fn bodies_answer(alias: &str, node: &str) -> Vec<u8> {
    format!(r#"{{"data":{{"repository":{{"{alias}":{node}}}}}}}"#).into_bytes()
}

/// The node of an IssuesWithClosers recording under a later alias: the
/// recording holds it under the alias of an older question; the node is
/// carried whole, under `to`, into a fresh answer.
fn reslot(path: &str, from: &str, to: &str) -> Vec<u8> {
    let text: serde_json::Value =
        serde_json::from_slice(&recorded(path)).expect("a recording is json");
    let mut repository = text["data"]["repository"]
        .as_object()
        .expect("a repository node")
        .clone();
    let node = repository.remove(from).expect("the alias is there");
    repository.insert(to.to_string(), node);
    serde_json::to_vec(&serde_json::json!({ "data": { "repository": repository } })).unwrap()
}

/// A mark, as one word of the law.
fn mark_word(mark: &site::Mark) -> String {
    match mark {
        site::Mark::Act(a) => format!("act:{}", act_word(a)),
        site::Mark::State(s) => format!("state:{}", mark_state_word(s)),
        site::Mark::Choice(c) => format!("choice:{}", choice_word(c)),
        site::Mark::Epic => "epic".to_string(),
        site::Mark::Project(n) => format!("project:{n}"),
        site::Mark::Unknown => "unknown".to_string(),
    }
}

/// The port's word for an act, spelled as the port's table holds it.
fn act_word(act: &outcome::Act) -> &'static str {
    match act {
        outcome::Act::Approve => "Approve",
        outcome::Act::Plan => "Plan",
        outcome::Act::Refine => "Refine",
        outcome::Act::Finish => "Finish",
        outcome::Act::Block => "Block",
        outcome::Act::Pause => "Pause",
        outcome::Act::Unknown => "Unknown",
    }
}

/// The port's word for a state mark.
fn mark_state_word(state: &outcome::State) -> &'static str {
    match state {
        outcome::State::Running => "Running",
        outcome::State::Planning => "Planning",
        outcome::State::Refreshing => "Refreshing",
        outcome::State::AwaitingMerge => "AwaitingMerge",
        outcome::State::Shipped => "Shipped",
        outcome::State::Question => "Question",
        outcome::State::NeedsPerson => "NeedsPerson",
        outcome::State::Replaced => "Replaced",
        outcome::State::Refined => "Refined",
        outcome::State::Escalated => "Escalated",
        outcome::State::Proposal => "Proposal",
        outcome::State::Unknown => "Unknown",
    }
}

/// The port's word for a choice mark.
fn choice_word(choice: &outcome::Choice) -> &'static str {
    match choice {
        outcome::Choice::Lean => "Lean",
        outcome::Choice::Classic => "Classic",
        outcome::Choice::Unknown => "Unknown",
    }
}

/// A kind, as one word of the law.
fn kind_word(kind: &site::Kind) -> String {
    match kind {
        site::Kind::Feature => "feature".to_string(),
        site::Kind::Bug => "bug".to_string(),
        site::Kind::Task => "task".to_string(),
        site::Kind::Epic => "epic".to_string(),
        site::Kind::Other(n) => format!("other:{n}"),
        site::Kind::Unknown => "unknown".to_string(),
    }
}

/// What happened, as one word of the law, its content where it has one.
fn what_word(what: &outcome::Happened) -> String {
    match what {
        outcome::Happened::Marked(m) => format!("marked:{}", mark_word(m)),
        outcome::Happened::Unmarked(m) => format!("unmarked:{}", mark_word(m)),
        outcome::Happened::Kind(k) => {
            format!(
                "kind:{}",
                k.as_ref().map_or_else(|| "none".to_string(), kind_word)
            )
        }
        outcome::Happened::Priority(_) => "priority".to_string(),
        outcome::Happened::BlockerAdded(_) => "blocker-added".to_string(),
        outcome::Happened::BlockerRemoved(_) => "blocker-removed".to_string(),
        outcome::Happened::Assigned(_) => "assigned".to_string(),
        outcome::Happened::Unassigned(_) => "unassigned".to_string(),
        outcome::Happened::Targeted(t) => {
            format!("targeted:{}", t.as_deref().unwrap_or("none"))
        }
        outcome::Happened::Retitled(r) => format!("retitled:{}>{}", r.from, r.to),
        outcome::Happened::Closed(c) => {
            let reason = match c.reason {
                outcome::CloseReason::Done => "done",
                outcome::CloseReason::NotPlanned => "not-planned",
                outcome::CloseReason::Duplicate(_) => "duplicate",
            };
            format!("closed:{reason}:{}", closer_word(c.closer.as_ref()))
        }
        outcome::Happened::Reopened => "reopened".to_string(),
        outcome::Happened::Unknown => "unknown".to_string(),
    }
}

/// A closer, as one word of the law.
fn closer_word(closer: Option<&outcome::Closer>) -> String {
    match closer {
        None => "none".to_string(),
        Some(outcome::Closer::Change(c)) => format!("change:{}:{}", c.no, c.merged),
        Some(outcome::Closer::Commit(o)) => format!("commit:{o}"),
        Some(outcome::Closer::Account(a)) => format!("account:{}", a.login),
        Some(outcome::Closer::ChangeElsewhere(c)) => {
            format!("change-elsewhere:{}:{}:{}", c.project, c.item, c.link)
        }
        Some(outcome::Closer::Unknown) => "unknown".to_string(),
    }
}

/// A ticket state, as one word.
fn state_word(state: &outcome::TicketState) -> &'static str {
    match state {
        outcome::TicketState::Open => "open",
        outcome::TicketState::Closed(outcome::CloseReason::Done) => "closed:done",
        outcome::TicketState::Closed(outcome::CloseReason::NotPlanned) => "closed:not-planned",
        outcome::TicketState::Closed(outcome::CloseReason::Duplicate(_)) => "closed:duplicate",
    }
}

/// A digest held by the few words the laws check.
fn assert_digest(digest: &site::TicketDigest, number: &str, title: &str, state: &str) {
    match &digest.key {
        site::TicketKey::Number(n) => assert_eq!(n, number),
        site::TicketKey::Key(k) => panic!("a number was expected, not {k}"),
    }
    assert_eq!(digest.title, title);
    assert_eq!(state_word(&digest.state), state);
}

/// The history read of the whole window: the thirteen events, the one
/// whose label no mark can have dropped, the twelve kept in the order the
/// site lists them with the three of one second put additions first, the
/// closed one naming its merged change of this project, and the milestoned
/// one of the other title read as the unknown happening.
#[test]
fn reads_graphql_the_history_read_orders_the_events_of_one_page() {
    let took = reads_graphql::history(&recorded("issue-20/history.json")).expect("history");
    assert!(!took.more);
    assert_eq!(
        took.items.len(),
        12,
        "{:?}",
        took.items
            .iter()
            .map(|e| what_word(&e.what))
            .collect::<Vec<_>>()
    );
    let what: Vec<String> = took.items.iter().map(|e| what_word(&e.what)).collect();
    assert_eq!(
        what,
        [
            "marked:project:bug",
            "kind:feature",
            "unknown",
            "targeted:none",
            "targeted:3",
            "assigned",
            "retitled:Ship importer>Ship the importer",
            "blocker-added",
            "marked:state:Running",
            "marked:state:Shipped",
            "closed:done:change:31:true",
            "unmarked:state:Running",
        ]
    );
    let at: Vec<Option<i64>> = took.items.iter().map(|e| e.at).collect();
    assert_eq!(
        at,
        [
            Some(1_769_936_405),
            Some(1_769_936_410),
            Some(1_769_936_460),
            Some(1_769_936_520),
            Some(1_769_936_580),
            Some(1_769_936_640),
            Some(1_769_936_700),
            Some(1_769_936_760),
            Some(1_770_019_200),
            Some(1_770_116_400),
            Some(1_770_116_400),
            Some(1_770_116_400),
        ]
    );
    let by: Vec<Option<&str>> = took
        .items
        .iter()
        .map(|e| e.by.as_ref().map(|a| a.login.as_str()))
        .collect();
    assert_eq!(
        by,
        [
            Some("alice"),
            Some("alice"),
            Some("alice"),
            Some("alice"),
            Some("alice"),
            Some("alice"),
            Some("bob"),
            Some("alice"),
            Some("tehas-bot"),
            Some("tehas-bot"),
            Some("tehas-bot"),
            Some("tehas-bot"),
        ]
    );
    // The closed event names the merged change of this project.
    let closed = &took.items[10];
    let outcome::Happened::Closed(c) = &closed.what else {
        panic!("not closed")
    };
    let Some(outcome::Closer::Change(change)) = &c.closer else {
        panic!("not a change")
    };
    assert_eq!(change.no, "31");
    assert!(change.merged);
    // The assigned event names the account the site assigned.
    let outcome::Happened::Assigned(who) = &took.items[5].what else {
        panic!("not assigned")
    };
    assert_eq!(who.login, "bob");
    assert!(matches!(who.kind, outcome::AccountKind::Person));
    // The blocker of this project is named here.
    let outcome::Happened::BlockerAdded(on) = &took.items[7].what else {
        panic!("not added")
    };
    let outcome::RefItem::Here(site::Item::Ticket(site::TicketKey::Number(n))) = on else {
        panic!("{on:?}")
    };
    assert_eq!(n, "23");
    // The mark events of the closed set carry their state; a label that is
    // no word of it is kept as the project's own.
    let outcome::Happened::Marked(site::Mark::Project(name)) = &took.items[0].what else {
        panic!("not a project mark")
    };
    assert_eq!(name, "bug");
    assert!(took.items[0].mark_id.is_none() && took.items[0].event_id.is_none());
}

/// The history refusals: a page that says more follows but gives no word
/// to read on from, a node that is no node, and a retitled event with a
/// title missing (composed from the IssueEvents document's selection
/// shape).
#[test]
fn reads_graphql_a_history_answer_that_is_not_whole_answers_none() {
    let no_cursor = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"milestone":null,"events":{"pageInfo":{"hasNextPage":true,"endCursor":null},"nodes":[]}}}}}"#;
    assert!(reads_graphql::history(no_cursor.as_bytes()).is_err());
    let bad_node = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"milestone":null,"events":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":["no node"]}}}}}"#;
    assert!(reads_graphql::history(bad_node.as_bytes()).is_err());
    let no_title = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"milestone":null,"events":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"__typename":"RenamedTitleEvent","createdAt":"2026-02-01T09:05:00Z","actor":null,"currentTitle":"New"}]}}}}}"#;
    assert!(reads_graphql::history(no_title.as_bytes()).is_err());
    let null_issue = r#"{"data":{"repository":{"databaseId":7001,"issue":null}}}"#;
    assert!(reads_graphql::history(null_issue.as_bytes()).is_err());
}

/// The note edits read of the live comment: the two versions the site
/// gives whole, oldest first, the editor folded, the text without markers.
#[test]
fn reads_graphql_the_note_edits_read_gives_the_versions_oldest_first() {
    let live = with_comment_repository(&recorded("edits/live/nodes.answer.json"), "R_kgDOV9AT5Q");
    let edits = reads_graphql::note_edits(&live).expect("the whole history");
    assert_eq!(edits.len(), 2);
    assert_eq!(edits[0].after, "Kept.");
    assert_eq!(edits[0].at, 1_795_702_471);
    assert_eq!(edits[1].after, "Kept, edited.");
    assert_eq!(edits[1].at, 1_795_702_478);
    for edit in &edits {
        let by = edit.by.as_ref().expect("the site names the editor");
        assert_eq!(by.login, "janit");
        assert_eq!(by.id.as_deref(), Some("198965"));
        assert!(matches!(by.kind, outcome::AccountKind::Person));
        assert!(matches!(by.realm, site::Realm::CodeHost));
        assert!(edit.markers.is_empty());
    }
}

/// A comment is read only as the instance's own: the global id the read
/// asks by names no repository, so a node whose repository is not the
/// answered repository, or a node that names none, reads None, whole
/// read and batch alike. A comment of another project the credential can
/// see never answers as this project's history.
#[test]
fn reads_graphql_a_comment_of_another_repository_reads_none() {
    let live = recorded("edits/live/nodes.answer.json");
    for body in [
        with_comment_repository(&live, "R_other_private"),
        with_comment_repository(&live, ""),
        live.clone(),
    ] {
        assert!(reads_graphql::note_edits(&body).is_err());
    }
    let own = with_comment_repository(&live, "R_kgDOV9AT5Q");
    assert!(reads_graphql::note_edits(&own).is_ok());
}

/// The note edits refusals, each a bare comment node of a recording held
/// under the CommentsHistory answer shape: a deleted version, a count not
/// its nodes, a node that is no comment, a null version, a history past a
/// page, no node at all and two nodes for one comment.
#[test]
fn reads_graphql_a_note_edits_answer_that_may_be_cut_answers_none() {
    for file in [
        "edits/deleted-version/issue-7.json",
        "edits/count-off/issue-7.json",
        "edits/not-a-comment/node-IC_kwDOAbCdEf6VEd0001.json",
        "edits/null-version/issue-7.json",
        "edits/too-many/issue-7.json",
    ] {
        assert!(
            reads_graphql::note_edits(&comment_answer(file)).is_err(),
            "{file}"
        );
    }
    let none = r#"{"data":{"repository":{"id":"R_x"},"nodes":[]}}"#;
    assert!(reads_graphql::note_edits(none.as_bytes()).is_err());
    let node = String::from_utf8(recorded("edits/live/nodes.answer.json")).unwrap();
    let node = &node[node
        .find(r#"{"__typename":"IssueComment""#)
        .expect("the node")..node.len() - 3];
    let two = format!(r#"{{"data":{{"repository":{{"id":"R_x"}},"nodes":[{node},{node}]}}}}"#);
    assert!(reads_graphql::note_edits(two.as_bytes()).is_err());
}

/// The blockers read of the live answer: the one change of this project
/// the ticket waits on, open.
#[test]
fn reads_graphql_the_blockers_read_holds_the_changes_of_this_project() {
    let blockers =
        reads_graphql::blockers(&recorded("counted/issue-20/blockers.json")).expect("blockers");
    assert_eq!(blockers.len(), 1);
    let outcome::RefItem::Here(site::Item::Ticket(site::TicketKey::Number(n))) = &blockers[0].on
    else {
        panic!("{:?}", blockers[0].on)
    };
    assert_eq!(n, "23");
    assert!(matches!(blockers[0].state, outcome::BlockerState::Open));
}

/// The blockers refusals: a count not its nodes and a state word the port
/// does not know (composed from the IssueBlockersCounted document's shape).
#[test]
fn reads_graphql_a_blockers_answer_that_may_be_cut_answers_none() {
    let short = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"issueDependenciesSummary":{"blockedBy":2},"blockedBy":{"totalCount":2,"nodes":[{"number":23,"state":"OPEN","repository":{"databaseId":7001,"nameWithOwner":"acme/widget"}}]}}}}}"#;
    assert!(reads_graphql::blockers(short.as_bytes()).is_err());
    let weird = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"issueDependenciesSummary":{"blockedBy":1},"blockedBy":{"totalCount":1,"nodes":[{"number":23,"state":"WEIRD","repository":{"databaseId":7001,"nameWithOwner":"acme/widget"}}]}}}}}"#;
    assert!(reads_graphql::blockers(weird.as_bytes()).is_err());
}

/// The parts read of the live answer: the three parts, two of this
/// project and one elsewhere, each with its open word.
#[test]
fn reads_graphql_the_parts_read_holds_the_parts_in_order() {
    let parts = reads_graphql::parts(&recorded("counted/issue-20/parts.json")).expect("parts");
    assert_eq!(parts.len(), 3);
    let outcome::RefTicketKey::Here(site::TicketKey::Number(first)) = &parts[0].key else {
        panic!("{:?}", parts[0].key)
    };
    assert_eq!(first, "21");
    assert!(parts[0].open);
    assert!(!parts[1].open);
    let outcome::RefTicketKey::Elsewhere(last) = &parts[2].key else {
        panic!("{:?}", parts[2].key)
    };
    assert_eq!(last.project, "octo/tools");
    assert_eq!(last.item, "5");
}

/// The parts refusal: a page info saying more follows (composed from the
/// IssuePartsCounted document's shape).
#[test]
fn reads_graphql_a_parts_page_that_may_hold_more_answers_none() {
    let more = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"subIssuesSummary":{"total":1,"completed":0},"subIssues":{"totalCount":1,"pageInfo":{"hasNextPage":true,"endCursor":"NA"},"nodes":[{"number":21,"state":"OPEN","repository":{"databaseId":7001,"nameWithOwner":"acme/widget"}}]}}}}}"#;
    assert!(reads_graphql::parts(more.as_bytes()).is_err());
}

/// The parts read of a site that gives the title and the link beside the
/// name: the parts still read whole, with those two words. The refusals: a
/// title the site spells empty, and a link that is no web link (composed
/// from the IssuePartsCounted document's shape, where the two words now stand).
#[test]
fn reads_graphql_the_parts_read_holds_a_title_and_a_link_where_the_site_gives_them() {
    let shaped = r#"{"data":{"repository":{"databaseId":7001,"issue":{"number":20,"subIssuesSummary":{"total":2,"completed":1},"subIssues":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"number":21,"title":"Ship the importer","url":"https://github.com/acme/widget/issues/21","state":"OPEN","repository":{"databaseId":7001,"nameWithOwner":"acme/widget"}},{"number":22,"title":"Second part","url":"https://github.com/acme/widget/issues/22","state":"CLOSED","repository":{"databaseId":7001,"nameWithOwner":"acme/widget"}}]}}}}}"#;
    let parts = reads_graphql::parts(shaped.as_bytes()).expect("the two parts");
    assert_eq!(parts.len(), 2);
    let outcome::RefTicketKey::Here(site::TicketKey::Number(first)) = &parts[0].key else {
        panic!("{:?}", parts[0].key)
    };
    assert_eq!(first, "21");
    assert!(parts[0].open);
    assert!(!parts[1].open);
    let empty_title = shaped.replace("\"title\":\"Second part\"", "\"title\":\"\"");
    assert!(reads_graphql::parts(empty_title.as_bytes()).is_err());
    let no_link = shaped.replace(
        "\"url\":\"https://github.com/acme/widget/issues/21\"",
        "\"url\":\"github.com/acme/widget/issues/21\"",
    );
    assert!(reads_graphql::parts(no_link.as_bytes()).is_err());
}

/// The recent and the search reads of the search answer: the digests the
/// site lists, an item that is no issue skipped, and more from the page
/// info's word (composed from the SearchIssues document's selection shape,
/// for which no recording stands).
#[test]
fn reads_graphql_the_search_read_gives_the_digests_and_the_word_for_more() {
    let body = r#"{"data":{"search":{"pageInfo":{"hasNextPage":true},"nodes":[{"number":20,"title":"Ship the importer","body":"Import the old data.","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/20","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-02T08:00:00Z","author":{"__typename":"User","login":"Alice","databaseId":101},"issueType":{"name":"Feature"},"milestone":{"number":3,"title":"v2"},"labels":{"totalCount":1,"nodes":[{"id":"LA_1","name":"tehas:ready"}]},"parent":null},{"__typename":"Discussion"},{"number":21,"title":"Part two","body":"","state":"CLOSED","stateReason":"NOT_PLANNED","url":"https://github.com/acme/widget/issues/21","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":{"number":20,"repository":{"databaseId":7101,"nameWithOwner":"octo/tools"}}}]}}}"#;
    let took = reads_graphql::recent(body.as_bytes()).expect("the first page");
    assert!(took.more);
    assert_eq!(took.items.len(), 2);
    assert_digest(&took.items[0], "20", "Ship the importer", "open");
    assert_eq!(
        took.items[0].author.as_ref().expect("the author").login,
        "alice"
    );
    assert_eq!(
        took.items[0]
            .marks
            .iter()
            .map(mark_word)
            .collect::<Vec<_>>(),
        ["act:Approve"]
    );
    assert_eq!(took.items[0].marks_held.len(), 1);
    assert_eq!(took.items[0].marks_held[0].id, "LA_1");
    assert_eq!(
        took.items[0].target.as_ref().expect("the target").title,
        "v2",
        "the target names the milestone"
    );
    assert_digest(&took.items[1], "21", "Part two", "closed:not-planned");
    let outcome::RefTicketKey::Elsewhere(parent) =
        took.items[1].parent.as_ref().expect("the parent")
    else {
        panic!("the parent of another project is named there")
    };
    assert_eq!(parent.project, "octo/tools");
    assert_eq!(parent.item, "20");
    assert!(took.items[1].author.is_none());
}

/// A parent in the hit's own repository is named here, and one of
/// another repository where it is: the search names no one project, so
/// each hit's own says which.
#[test]
fn reads_graphql_a_search_hit_names_a_parent_of_its_own_project_here() {
    let hit = |parent: u64, name: &str| {
        let body = serde_json::json!({"data": {"search": {
            "pageInfo": {"hasNextPage": false},
            "nodes": [{"number": 21, "title": "Part", "body": "", "state": "OPEN",
                "stateReason": null, "url": "https://github.com/acme/widget/issues/21",
                "createdAt": "2026-02-02T09:00:00Z", "updatedAt": "2026-02-03T09:00:00Z",
                "author": null, "issueType": null, "milestone": null,
                "labels": {"totalCount": 0, "nodes": []},
                "parent": {"number": 20,
                    "repository": {"databaseId": parent, "nameWithOwner": name}},
                "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"}}]
        }}});
        let took = reads_graphql::recent(body.to_string().as_bytes()).expect("the hit");
        took.items[0].parent.clone().expect("the parent")
    };
    assert!(matches!(
        hit(7001, "acme/widget"),
        outcome::RefTicketKey::Here(site::TicketKey::Number(number)) if number == "20"
    ));
    assert!(matches!(
        hit(7101, "octo/tools"),
        outcome::RefTicketKey::Elsewhere(at) if at.project == "octo/tools" && at.item == "20"
    ));
}

/// The search refusals: a digest that cannot be read whole and a label
/// count not its nodes (composed from the SearchIssues document's shape).
#[test]
fn reads_graphql_a_search_answer_that_cannot_be_read_answers_none() {
    let bad = r#"{"data":{"search":{"pageInfo":{"hasNextPage":false},"nodes":[{"number":0,"title":"x","body":"","state":"OPEN","stateReason":null,"url":"u","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null}]}}}"#;
    assert!(reads_graphql::recent(bad.as_bytes()).is_err());
    let marks_off = r#"{"data":{"search":{"pageInfo":{"hasNextPage":false},"nodes":[{"number":1,"title":"x","body":"","state":"OPEN","stateReason":null,"url":"u","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":2,"nodes":[{"name":"bug"}]},"parent":null}]}}}"#;
    assert!(reads_graphql::recent(marks_off.as_bytes()).is_err());
    let no_parent = r#"{"data":{"search":{"pageInfo":{"hasNextPage":false},"nodes":[{"number":1,"title":"x","body":"","state":"OPEN","stateReason":null,"url":"u","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]}}]}}}"#;
    assert!(reads_graphql::recent(no_parent.as_bytes()).is_err());
}

/// The search reads of hits that name their repository, as the document
/// now selects: a hit whose block names itself whole reads beside its
/// digest and its blueprint words, the block held for its shape alone,
/// the digest carrying no word for it. The refusals: a block whose name
/// the site spells empty, and a block that is no block (composed from the
/// SearchIssues document's selection shape, for which no recording
/// stands).
#[test]
fn reads_graphql_the_search_reads_hold_a_repository_that_names_itself() {
    let hit = r#"{"number":1,"title":"x","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/1","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null,"repository":{"databaseId":7001,"nameWithOwner":"acme/widget"}}"#;
    let body = format!(
        r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{hit}]}}}}}}"#
    );
    let took = reads_graphql::recent(body.as_bytes()).expect("the hit");
    assert_eq!(took.items.len(), 1);
    assert_digest(&took.items[0], "1", "x", "open");
    let hits = reads_graphql::blueprint_hits(body.as_bytes()).expect("the blueprint hit");
    assert_eq!(hits.items.len(), 1);
    let unnamed = body.replace(
        "\"nameWithOwner\":\"acme/widget\"",
        "\"nameWithOwner\":\"\"",
    );
    assert!(reads_graphql::recent(unnamed.as_bytes()).is_err());
    assert!(reads_graphql::blueprint_hits(unnamed.as_bytes()).is_err());
    let no_block = body.replace(
        "\"repository\":{\"databaseId\":7001,\"nameWithOwner\":\"acme/widget\"}",
        "\"repository\":\"acme/widget\"",
    );
    assert!(reads_graphql::recent(no_block.as_bytes()).is_err());
}

/// The blueprint search read: the hits the site lists, in its order
/// (composed from the SearchIssues document's selection shape, for which
/// no recording stands).
#[test]
fn reads_graphql_the_blueprint_hits_read_names_the_blueprints() {
    let body = r#"{"data":{"search":{"pageInfo":{"hasNextPage":false},"nodes":[{"number":7,"title":"The plan","body":"","state":"OPEN","stateReason":null,"url":"u","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null},{"number":8,"title":"Done","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"u","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null}]}}}"#;
    let took = reads_graphql::blueprint_hits(body.as_bytes()).expect("hits");
    assert!(!took.more);
    assert_eq!(took.items.len(), 2);
    assert_eq!(took.items[0].no, "7");
    assert_eq!(took.items[0].title, "The plan");
    assert!(took.items[0].open);
    assert!(!took.items[1].open);
}

/// The closed-since read of the whole window: the one closed report, its
/// digest, its closing time, the hand that closed it and no merged change.
#[test]
fn reads_graphql_the_closed_since_read_holds_the_closed_window() {
    let file =
        "closed/since-2026-11-27-Y3Vyc29yOnYyOpK0MjAyNi0xMS0yN1QwODowNzo0N1rPAAAAAYvs0Gg=.json";
    let closed = reads_graphql::closed_since(&recorded(file)).expect("the whole window");
    assert_eq!(closed.len(), 1);
    assert_digest(&closed[0].digest, "61", "report 051", "closed:done");
    assert_eq!(closed[0].closed, 1_795_767_120);
    assert_eq!(closed[0].digest.created, 1_795_766_869);
    assert_eq!(closer_word(closed[0].closer.as_ref()), "account:janit");
    assert_eq!(closed[0].part_count, 0);
    assert!(closed[0].merged.is_empty());
    assert_eq!(
        closed[0].digest.revision.len(),
        129,
        "two sums joined by a colon"
    );
}

/// The closed-since refusals: a page saying more follows, a ticket that
/// is not closed, a missing closing time, and a changes count not its
/// nodes (composed from the ClosedSince document's shape).
#[test]
fn reads_graphql_a_closed_since_answer_that_may_be_cut_answers_none() {
    let node = r#"{"number":61,"title":"r","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"u","createdAt":"2026-11-27T08:07:49Z","updatedAt":"2026-11-27T08:12:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null,"closedAt":"2026-11-27T08:12:00Z","closes":{"nodes":[]},"subIssues":{"totalCount":0},"closedByPullRequestsReferences":{"totalCount":0,"nodes":[]}}"#;
    let open = node.replace("\"CLOSED\"", "\"OPEN\"");
    assert!(reads_graphql::closed_since(&closed_body(&[&open], false)).is_err());
    let no_at = node.replace("\"closedAt\":\"2026-11-27T08:12:00Z\",", "");
    assert!(reads_graphql::closed_since(&closed_body(&[&no_at], false)).is_err());
    let cut = node.replace(
        "\"closedByPullRequestsReferences\":{\"totalCount\":0,\"nodes\":[]}",
        "\"closedByPullRequestsReferences\":{\"totalCount\":1,\"nodes\":[]}",
    );
    assert!(reads_graphql::closed_since(&closed_body(&[&cut], false)).is_err());
    let more = closed_body(&[node], true);
    assert!(reads_graphql::closed_since(&more).is_err());
    let refs_null = node.replace(
        "\"closedByPullRequestsReferences\":{\"totalCount\":0,\"nodes\":[]}",
        "\"closedByPullRequestsReferences\":null",
    );
    assert!(reads_graphql::closed_since(&closed_body(&[&refs_null], false)).is_err());
}

/// One ClosedSince answer of the given nodes.
fn closed_body(nodes: &[&str], has_next: bool) -> Vec<u8> {
    let joined = nodes.join(",");
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"pageInfo":{{"hasNextPage":{has_next},"endCursor":"NA"}},"nodes":[{joined}]}}}}}}}}"#
    )
    .into_bytes()
}

/// The kinds read of the live repository: the three types the site holds,
/// in its order.
#[test]
fn reads_graphql_the_kinds_read_holds_the_types_of_the_site() {
    let kinds = reads_graphql::kinds(&recorded("vocabulary/live/types-first.json")).expect("kinds");
    let words: Vec<String> = kinds.iter().map(kind_word).collect();
    assert_eq!(words, ["task", "bug", "feature"]);
}

/// The kinds refusals: a page saying more follows and one type counted
/// twice (composed from the IssueTypes document's shape).
#[test]
fn reads_graphql_a_kinds_answer_that_may_be_cut_answers_none() {
    let more = r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true,"endCursor":"NA"},"nodes":[{"name":"Task"}]}}}}"#;
    assert!(reads_graphql::kinds(more.as_bytes()).is_err());
    let twice = r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"Task"},{"name":"Task"}]}}}}"#;
    assert!(reads_graphql::kinds(twice.as_bytes()).is_err());
}

/// The first page of the marks walk of the live repository: the
/// thirty-seven labels, in the site's order, each with the id the board
/// read saw; the closed set's words and the project's own names held
/// apart; the page saying nothing follows.
#[test]
fn reads_graphql_the_marks_read_holds_the_labels_with_their_ids() {
    let page = reads_graphql::marks_page(&recorded("vocabulary/live/labels-first.json"))
        .expect("the marks page");
    assert!(!page.page.more, "the live page says nothing follows");
    let marks: Vec<site::MarkHeld> = page.nodes.into_iter().flatten().collect();
    assert_eq!(marks.len(), 37);
    assert_eq!(mark_word(&marks[0].mark), "project:accessibility");
    assert_eq!(marks[0].id, "LA_kwDOVB1zmM8AAAAC72ed4g");
    let epic = marks
        .iter()
        .find(|m| matches!(m.mark, site::Mark::Epic))
        .expect("the epic");
    assert!(!epic.id.is_empty());
    let ready = marks
        .iter()
        .find(|m| mark_word(&m.mark) == "act:Approve")
        .expect("tehas:ready");
    assert!(!ready.id.is_empty(), "every held mark carries its id");
    assert!(marks.iter().all(|m| !m.id.is_empty()));
}

/// The marks refusals, page by page: a page saying more follows reads
/// whole, for the walk to continue under its mark; a label with no id
/// is no answer (the walk's page law); one mark twice and one id twice
/// stand until the walk holds them to once (its own laws), the page
/// giving them as it found them (composed from the LabelsWithIds
/// document's shape).
#[test]
fn reads_graphql_a_marks_answer_that_cannot_be_vouched_answers_none() {
    let more = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":true,"endCursor":"Y3Vyc29y"},"nodes":[{"id":"LA_1","name":"bug"}]}}}}"#;
    let page = reads_graphql::marks_page(more.as_bytes()).expect("the page says more");
    assert!(
        page.page.more,
        "the word that more follows stands for the walk"
    );
    assert_eq!(page.page.cursor.as_deref(), Some("Y3Vyc29y"));
    let twice = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"id":"LA_1","name":"bug"},{"id":"LA_2","name":"bug"}]}}}}"#;
    let page = reads_graphql::marks_page(twice.as_bytes()).expect("the page gives both");
    assert_eq!(
        page.nodes.len(),
        2,
        "the page does not hold the marks to once"
    );
    let same_id = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"id":"LA_1","name":"bug"},{"id":"LA_1","name":"tehas:ready"}]}}}}"#;
    let page = reads_graphql::marks_page(same_id.as_bytes()).expect("the page gives both");
    assert_eq!(
        page.nodes.len(),
        2,
        "the page does not hold the ids to once"
    );
}

/// The marks read when the site gives the coming time beside the id, as
/// the document now selects: a mark whose time stands in the shape
/// GitHub writes reads whole, a null time is the site's silence and
/// reads too, and the world's held mark carries no word for the time, so
/// it is read for its shape alone. The refusals: a coming time in no
/// shape GitHub writes, and one that is no word at all (composed from
/// the LabelsWithIds document's shape).
#[test]
fn reads_graphql_the_marks_read_holds_a_come_time_where_the_site_gives_one() {
    let shaped = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"id":"LA_1","createdAt":"2026-01-05T10:00:00Z","name":"bug"},{"id":"LA_2","createdAt":null,"name":"tehas:ready"}]}}}}"#;
    let page = reads_graphql::marks_page(shaped.as_bytes()).expect("the two marks");
    let marks: Vec<site::MarkHeld> = page.nodes.into_iter().flatten().collect();
    assert_eq!(marks.len(), 2);
    assert_eq!(marks[0].id, "LA_1");
    assert_eq!(marks[1].id, "LA_2");
    let late = shaped.replace(
        "\"createdAt\":\"2026-01-05T10:00:00Z\"",
        "\"createdAt\":\"05/01/2026 10:00\"",
    );
    assert!(reads_graphql::marks_page(late.as_bytes()).is_err());
    let counted = shaped.replace(
        "\"createdAt\":\"2026-01-05T10:00:00Z\"",
        "\"createdAt\":1767614400",
    );
    assert!(reads_graphql::marks_page(counted.as_bytes()).is_err());
}

/// One page of the walked marks: the walked connection's own words, the
/// whole count the walk pins its pages to, the word that more follows
/// and the mark to continue from, beside the nodes: a node whose name
/// no mark can have holds none of ours and stands as none, a node with
/// no id is no answer at all, and a page giving more nodes than the
/// document's own hundred is no answer it can give (composed from the
/// LabelsWithIds document's shape).
#[test]
fn reads_graphql_one_marks_page_gives_the_connection_words_and_its_nodes() {
    let shaped = r#"{"data":{"repository":{"labels":{"totalCount":3,"pageInfo":{"hasNextPage":true,"endCursor":"Y3Vyc29yLW9uZQ"},"nodes":[{"id":"LA_1","createdAt":"2026-01-05T10:00:00Z","name":"bug"},{"id":"LA_2","name":"no#mark#here"},{"id":"LA_3","name":"tehas:ready"}]}}}}"#;
    let page = reads_graphql::marks_page(shaped.as_bytes()).expect("one page");
    assert_eq!(page.page.total, Some(3));
    assert!(page.page.more, "the page says more follows");
    assert_eq!(page.page.cursor.as_deref(), Some("Y3Vyc29yLW9uZQ"));
    assert_eq!(page.nodes.len(), 3);
    let first = page.nodes[0].as_ref().expect("the held mark");
    assert_eq!(first.id, "LA_1");
    assert!(
        page.nodes[1].is_none(),
        "a name no mark can have holds none of ours"
    );
    assert_eq!(page.nodes[2].as_ref().expect("the third mark").id, "LA_3");
    let late = shaped.replace(
        "\"createdAt\":\"2026-01-05T10:00:00Z\"",
        "\"createdAt\":\"05/01/2026 10:00\"",
    );
    assert!(
        reads_graphql::marks_page(late.as_bytes()).is_err(),
        "a time in no shape GitHub writes is no answer"
    );
    let no_id = shaped.replace(
        "{\"id\":\"LA_3\",\"name\":\"tehas:ready\"}",
        "{\"name\":\"tehas:ready\"}",
    );
    assert!(
        reads_graphql::marks_page(no_id.as_bytes()).is_err(),
        "a label with no id is no answer"
    );
    let past: Vec<String> = (0..101)
        .map(|i| format!(r#"{{"id":"LA_{i}","name":"area{i}"}}"#))
        .collect();
    let crowded = format!(
        r#"{{"data":{{"repository":{{"labels":{{"totalCount":101,"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{}]}}}}}}}}"#,
        past.join(",")
    );
    assert!(
        reads_graphql::marks_page(crowded.as_bytes()).is_err(),
        "a page of 101 nodes is no answer the document can give"
    );
}

/// The list read of the five tickets: every digest whole, the marks of
/// the closed set beside the site's own names, the bot author folded.
#[test]
fn reads_graphql_the_list_read_holds_the_whole_list() {
    let list = reads_graphql::list(&recorded("five/list.json")).expect("the whole list");
    assert_eq!(list.len(), 5);
    assert_digest(&list[0], "20", list[0].title.as_str(), "closed:done");
    assert_digest(&list[1], "21", list[1].title.as_str(), "open");
    assert_digest(&list[4], "25", list[4].title.as_str(), "open");
    let bot = &list[3];
    assert_digest(bot, "23", bot.title.as_str(), "open");
    let author = bot.author.as_ref().expect("the author");
    assert_eq!(author.login, "tehas-bot");
    assert!(matches!(author.kind, outcome::AccountKind::Bot));
    assert_eq!(author.id.as_deref(), Some("900"));
    let words: Vec<String> = list[0].marks.iter().map(mark_word).collect();
    assert!(words.contains(&"project:bug".to_string()));
    assert_eq!(list[0].labels.len(), 3, "every label of the site is kept");
    assert!(
        list[0].marks_held.is_empty(),
        "the list gives no ids, so none is held"
    );
    assert_eq!(list[0].target.as_ref().expect("the milestone").id, "3");
    assert!(
        list.iter().all(|d| d.parent.is_none()),
        "none of the five is a part"
    );
    // The whole window of thirty: a part of this project is named here.
    let list = reads_graphql::list(&recorded("list/list.json")).expect("the whole window");
    assert_eq!(list.len(), 30);
    let part = &list[2];
    assert_digest(part, "3", part.title.as_str(), "closed:done");
    let outcome::RefTicketKey::Here(site::TicketKey::Number(parent)) =
        part.parent.as_ref().expect("a part of this project")
    else {
        panic!("the part of this project is named here")
    };
    assert_eq!(parent, "2");
    assert!(
        list.iter().any(|d| d
            .marks
            .iter()
            .any(|m| mark_word(m).starts_with("project:history-075"))),
        "a hundred labels read whole beside the answer"
    );
}

/// The list refusal: a page info saying more follows (composed from the
/// IssueList document's shape).
#[test]
fn reads_graphql_a_list_page_that_may_hold_more_answers_none() {
    let more = r#"{"data":{"repository":{"databaseId":7001,"issues":{"pageInfo":{"hasNextPage":true,"endCursor":"NA"},"nodes":[]}}}}"#;
    assert!(reads_graphql::list(more.as_bytes()).is_err());
}

/// The count read: the number the site gives, as a plain decimal word
/// (composed from the SearchCount document's shape, for which no
/// recording stands).
#[test]
fn reads_graphql_the_count_read_gives_the_sites_number() {
    assert_eq!(
        reads_graphql::count(br#"{"data":{"search":{"issueCount":42}}}"#).as_deref(),
        Ok("42")
    );
    assert_eq!(
        reads_graphql::count(br#"{"data":{"search":{"issueCount":0}}}"#).as_deref(),
        Ok("0")
    );
}

/// The count refusals: no issue count, and one that is no number
/// (composed from the SearchCount document's shape).
#[test]
fn reads_graphql_a_count_without_a_number_answers_none() {
    assert!(reads_graphql::count(br#"{"data":{"search":{}}}"#).is_err());
    assert!(reads_graphql::count(br#"{"data":{"search":{"issueCount":"42"}}}"#).is_err());
    assert!(reads_graphql::count(br#"{"data":{"search":{"issueCount":null}}}"#).is_err());
    assert!(reads_graphql::count(br#"{"data":{"search":null}}"#).is_err());
}

/// The several-with-closers read of the closed ticket: the node of the
/// live closers recording, carried under the alias the committed document
/// gives, with the commit that closed it and the merged change of this
/// project beside its digest.
#[test]
fn reads_graphql_the_closers_read_holds_the_digest_the_closer_and_the_changes() {
    let body = reslot("closers/b52-several-947.json", "i947", "s0");
    let got = present(reads_graphql::several_with_closers(&body).expect("the closers"));
    assert_eq!(got.len(), 1);
    let (number, with) = &got[0];
    let with = with.as_ref().expect("the node reads whole");
    assert_eq!(number, "947");
    assert_digest(
        &with.digest,
        "947",
        with.digest.title.as_str(),
        "closed:done",
    );
    assert_eq!(
        closer_word(with.closer.as_ref()),
        "commit:b9bd2e108c28c40bd77090bdeb9668b828e6b8aa"
    );
    assert_eq!(with.merged.len(), 1, "the merged change of this project");
    assert_eq!(with.merged[0].no, "950");
    let outcome::ChangeState::Merged(merged) = &with.merged[0].state else {
        panic!("merged")
    };
    assert_eq!(
        merged.commit.as_deref(),
        Some("e17fce8a248496ba22182c25d028a81607b0c1dd")
    );
}

/// The several-with-closers read of an open ticket: no closer and no
/// merged change (composed from the IssuesWithClosers document's shape);
/// an alias left out is not asked; a present null that no NOT_FOUND error
/// vouches for fails the read; and a node that does not read whole is
/// unread for its number alone.
#[test]
fn reads_graphql_the_closers_read_fails_closed_on_a_node_it_cannot_name() {
    let open = r#"{"number":951,"title":"Open","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/1","createdAt":"2026-10-28T18:24:27Z","updatedAt":"2026-10-29T06:24:50Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null,"closes":{"nodes":[]},"closedByPullRequestsReferences":{"totalCount":0,"nodes":[]}}"#;
    let body = format!(r#"{{"data":{{"repository":{{"databaseId":1411216280,"s0":{open}}}}}}}"#);
    let got = present(reads_graphql::several_with_closers(body.as_bytes()).expect("open"));
    assert_eq!(got.len(), 1);
    let with = got[0].1.as_ref().expect("whole");
    assert!(with.closer.is_none());
    assert!(with.merged.is_empty());
    let empty = r#"{"data":{"repository":{"databaseId":1411216280}}}"#;
    assert_eq!(
        present(reads_graphql::several_with_closers(empty.as_bytes()).expect("none asked")).len(),
        0
    );
    let null = r#"{"data":{"repository":{"databaseId":1411216280,"s0":null}}}"#;
    assert!(reads_graphql::several_with_closers(null.as_bytes()).is_err());
    let bad = r#"{"data":{"repository":{"databaseId":1411216280,"s0":{"number":1}}}}"#;
    let got = present(reads_graphql::several_with_closers(bad.as_bytes()).expect("one node"));
    assert_eq!(got.len(), 1);
    assert!(got[0].1.is_err(), "the node is unread alone");
}

/// The several-with-closers read of tickets closed by the board and by
/// no hand at all: a closer of a kind the document does not ask about
/// (a `ProjectV2`, the shape a board close answers) reads as the ports'
/// `Closer::Unknown`, and a null closer with a null actor as none —
/// both closed, both entries whole, the list never refused for the odd
/// entry (composed from the IssuesWithClosers document's shape).
#[test]
fn reads_graphql_a_board_close_reads_as_the_ports_unknown_closer_and_the_list_stands() {
    let closed = |number: u64, closer: &str| {
        format!(
            r#"{{"number":{number},"title":"Closed","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"https://github.com/acme/widget/issues/{number}","createdAt":"2026-10-28T18:24:27Z","updatedAt":"2026-10-29T06:24:50Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"closedAt":"2026-10-29T06:24:50Z","closes":{{"nodes":[{{"__typename":"ClosedEvent","createdAt":"2026-10-29T06:24:50Z","actor":null,"stateReason":"COMPLETED","closer":{closer}}}]}},"subIssues":{{"totalCount":0}},"closedByPullRequestsReferences":{{"totalCount":0,"nodes":[]}}}}"#
        )
    };
    let board = closed(947, r#"{"__typename":"ProjectV2"}"#);
    let nohand = closed(951, "null");
    let body = format!(
        r#"{{"data":{{"repository":{{"databaseId":1411216280,"s0":{board},"s2":{nohand}}}}}}}"#
    );
    let got = present(reads_graphql::several_with_closers(body.as_bytes()).expect("the closers"));
    assert_eq!(
        got.len(),
        2,
        "the odd entry is no reason to refuse the list"
    );
    let board = got[0].1.as_ref().expect("the board close reads whole");
    assert_eq!(closer_word(board.closer.as_ref()), "unknown");
    assert_eq!(state_word(&board.digest.state), "closed:done");
    let nohand = got[1].1.as_ref().expect("the handless close reads whole");
    assert_eq!(closer_word(nohand.closer.as_ref()), "none");
    assert_eq!(state_word(&nohand.digest.state), "closed:done");
}

/// The by-number comment edits page of a deleted last editor: an
/// answer that names the last edit and withholds the editor reads as
/// the site's ghost (the account a gone editor leaves behind), the
/// ghost node itself reads as ghost, and the page stands. The reverse
/// shape — an editor named under no edit stamp — stays the
/// disagreement it always was, `Unread(Inconsistent)`
/// (composed from the IssueCommentEdits document's shape).
#[test]
fn reads_graphql_the_edits_page_takes_a_deleted_editor_as_the_sites_ghost() {
    let node = |id: u64, at: serde_json::Value, editor: serde_json::Value| {
        serde_json::json!({
            "databaseId": id,
            "lastEditedAt": at,
            "editor": editor,
            "userContentEdits": {"totalCount": 0, "nodes": []},
        })
    };
    let page_body = |nodes: Vec<serde_json::Value>| {
        serde_json::to_vec(&serde_json::json!({
            "data": {
                "repository": {
                    "issueOrPullRequest": {
                        "__typename": "Issue",
                        "comments": {
                            "totalCount": nodes.len(),
                            "pageInfo": {"hasNextPage": false, "endCursor": null},
                            "nodes": nodes,
                        },
                    },
                },
            },
        }))
        .unwrap()
    };
    let gone = node(
        900,
        serde_json::json!("2026-11-20T00:20:00Z"),
        serde_json::Value::Null,
    );
    let ghosted = node(
        901,
        serde_json::json!("2026-11-20T00:25:00Z"),
        serde_json::json!({"__typename": "Ghost", "login": "ghost"}),
    );
    let page = reads_graphql::edits_page(&page_body(vec![gone, ghosted]))
        .expect("the page reads")
        .expect("the issue answers");
    assert_eq!(
        page.nodes.len(),
        2,
        "the odd node is no reason to lose the page"
    );
    let gone = page
        .nodes
        .iter()
        .find(|n| n.id == 900)
        .expect("the gone node");
    let editor = gone
        .editor
        .as_ref()
        .expect("a deleted editor reads as the site's ghost");
    assert_eq!(editor.login, "ghost");
    assert!(editor.id.is_none(), "the ghost is of no id to ask by");
    assert_eq!(editor.kind, outcome::AccountKind::Unknown);
    assert!(
        gone.last_edited.is_some(),
        "the last edit stands beside the ghost"
    );
    let ghosted = page
        .nodes
        .iter()
        .find(|n| n.id == 901)
        .expect("the ghost node");
    assert_eq!(
        ghosted
            .editor
            .as_ref()
            .expect("the ghost node names itself")
            .login,
        "ghost"
    );
    let reverse = node(
        902,
        serde_json::Value::Null,
        serde_json::json!({"__typename": "User", "login": "octo", "databaseId": 9}),
    );
    assert_eq!(
        reads_graphql::edits_page(&page_body(vec![reverse])).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "an editor under no edit stamp still disagrees with itself"
    );
}

/// The several read of the two asked tickets: each number with its
/// digest whole, the marks of the site kept beside the answer. The read
/// asks nothing of closers or merged changes, so a node that carries
/// neither still answers (composed from the IssuesWithClosers document's
/// shape, without the closer fields); an alias left out was not asked; a
/// present null no NOT_FOUND error vouches for fails the read; and a node
/// that does not read whole is unread for its number alone.
#[test]
fn reads_graphql_the_several_read_holds_the_digests_and_their_marks() {
    let marked = r#"{"number":947,"title":"Marked","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"https://github.com/acme/widget/issues/1","createdAt":"2026-10-28T18:24:27Z","updatedAt":"2026-10-29T06:24:50Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":1,"nodes":[{"name":"tehas:shipped"}]},"parent":null,"closes":{"nodes":[]}}"#;
    let open = r#"{"number":951,"title":"Open","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/951","createdAt":"2026-10-28T18:24:27Z","updatedAt":"2026-10-29T06:24:50Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null,"closes":{"nodes":[]}}"#;
    let body = format!(
        r#"{{"data":{{"repository":{{"databaseId":1411216280,"s0":{marked},"s2":{open}}}}}}}"#
    );
    let got = present(reads_graphql::several(body.as_bytes()).expect("the digests"));
    assert_eq!(got.len(), 2, "the two numbers asked");
    assert_eq!(got[0].0, "947");
    let first = got[0].1.as_ref().expect("whole");
    assert_digest(first, "947", "Marked", "closed:done");
    let words: Vec<String> = first.marks.iter().map(mark_word).collect();
    assert_eq!(words, ["state:Shipped".to_string()]);
    assert_eq!(first.labels, ["tehas:shipped".to_string()]);
    assert_eq!(got[1].0, "951");
    assert_digest(got[1].1.as_ref().expect("whole"), "951", "Open", "open");
    assert!(
        first.marks_held.is_empty(),
        "the document gives no ids, so none is held"
    );
    let empty = r#"{"data":{"repository":{"databaseId":1411216280}}}"#;
    assert_eq!(
        present(reads_graphql::several(empty.as_bytes()).expect("none asked")).len(),
        0
    );
    let null = r#"{"data":{"repository":{"databaseId":1411216280,"s0":null}}}"#;
    assert!(reads_graphql::several(null.as_bytes()).is_err());
    let bad = r#"{"data":{"repository":{"databaseId":1411216280,"s0":{"number":1}}}}"#;
    let got = present(reads_graphql::several(bad.as_bytes()).expect("one node"));
    assert!(got[0].1.is_err(), "the node is unread alone");
}

/// The body edits read of the never-edited issue: the three versions the
/// site gives whole, oldest first, under the one alias asked (the node of
/// a recording carried under the alias the committed document gives).
#[test]
fn reads_graphql_the_body_edits_read_gives_the_versions_oldest_first() {
    let node = String::from_utf8(recorded("edits/never-edited/issue-7.json")).unwrap();
    let edits = reads_graphql::body_edits(&bodies_answer("s0", &node)).expect("the history");
    assert_eq!(edits.len(), 3);
    assert_eq!(edits[0].after, "Do it.");
    assert_eq!(edits[0].at, 1_795_165_200);
    assert_eq!(
        edits[2].after,
        "Do it today.\r\n\r\nThe page shows the defaults."
    );
    assert_eq!(edits[2].by.as_ref().expect("the editor").login, "octo-dev");
    assert_eq!(edits[1].by.as_ref().expect("the bot").login, "tehas-bot");
    assert!(matches!(
        edits[1].by.as_ref().expect("the bot").kind,
        outcome::AccountKind::Bot
    ));
}

/// The body edits refusals: a deleted version, a count not its nodes, two
/// aliases asked where one number was, no alias at all, and a null node
/// the read cannot name (the nodes of recordings carried under the alias
/// the committed document gives).
#[test]
fn reads_graphql_a_body_edits_answer_that_may_be_cut_answers_none() {
    for file in [
        "edits/deleted-version/issue-7.json",
        "edits/count-off/issue-7.json",
        "edits/too-many/issue-7.json",
        "edits/no-login/issue-7.json",
    ] {
        let node = String::from_utf8(recorded(file)).unwrap();
        assert!(
            reads_graphql::body_edits(&bodies_answer("s0", &node)).is_err(),
            "{file}"
        );
    }
    let good = String::from_utf8(recorded("edits/never-edited/issue-7.json")).unwrap();
    assert!(reads_graphql::body_edits(&bodies_answer("s0", &good)).is_ok());
    let two = format!(r#"{{"data":{{"repository":{{"s0":{good},"s2":{good}}}}}}}"#);
    assert!(reads_graphql::body_edits(two.as_bytes()).is_err());
    let none = r#"{"data":{"repository":{}}}"#;
    assert!(reads_graphql::body_edits(none.as_bytes()).is_err());
    let null = r#"{"data":{"repository":{"s0":null}}}"#;
    assert!(reads_graphql::body_edits(null.as_bytes()).is_err());
}

/// The batch body edits read: two numbers asked, one reading whole and
/// one that does not, each with its own answer; the nodes of recordings
/// carried under the aliases the committed document gives.
#[test]
fn reads_graphql_the_body_edits_of_read_answers_each_number_it_owns() {
    let good = String::from_utf8(recorded("edits/never-edited/issue-7.json")).unwrap();
    let bad = String::from_utf8(recorded("edits/count-off/issue-7.json")).unwrap();
    let body = format!(r#"{{"data":{{"repository":{{"s0":{good},"s3":{bad}}}}}}}"#);
    let got = present(reads_graphql::body_edits_of(body.as_bytes()).expect("the batch"));
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].0, "7");
    assert_eq!(got[0].1.as_ref().expect("whole").len(), 3);
    assert_eq!(
        got[1].0, "7",
        "both nodes are of one number as the site answered it"
    );
    assert!(
        got[1].1.is_err(),
        "the one that does not read whole answers none"
    );
}

/// A body whose last editor deleted their account: the site answers the
/// version's editor null. The version reads as made by the site's ghost,
/// of no id, and the history stands; in the batch the other number's
/// history beside it stands too. The body's own last edit (`IssueText`)
/// with its editor null reads as the ghost alike, never as unedited
/// (the recorded history with its newest editor made null; composed
/// from the IssueText document's shape; tehas-app/tehas-plugin-github#314).
#[test]
fn reads_graphql_a_body_whose_last_editor_is_gone_reads_as_the_ghost_and_the_list_stands() {
    let good = String::from_utf8(recorded("edits/never-edited/issue-7.json")).unwrap();
    let mut gone: serde_json::Value = serde_json::from_str(&good).expect("json");
    gone["number"] = 8.into();
    gone["userContentEdits"]["nodes"][0]["editor"] = serde_json::Value::Null;
    let body = format!(r#"{{"data":{{"repository":{{"s0":{good},"s1":{gone}}}}}}}"#);
    let got = present(
        reads_graphql::body_edits_of(body.as_bytes())
            .expect("a gone editor is no reason to refuse the batch"),
    );
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].1.as_ref().expect("the other stands").len(), 3);
    assert_eq!(got[1].0, "8");
    let edits = got[1].1.as_ref().expect("the gone editor's history reads");
    assert_eq!(edits.len(), 3);
    let newest = edits[2].by.as_ref().expect("the ghost, never no one");
    assert_eq!(newest.login, "ghost");
    assert!(newest.id.is_none(), "the ghost is of no id");
    assert_eq!(
        edits[1].by.as_ref().expect("the bot").login,
        "tehas-bot",
        "the other versions keep their editors"
    );

    let edit = br#"{"data":{"repository":{"issue":{"number":8,"title":"t","body":"b","lastEditedAt":"2026-11-21T08:00:00Z","editor":null}}}}"#;
    let text = reads_graphql::issue_text(edit).expect("the text reads");
    assert!(text.edited.is_some(), "the body was edited");
    let editor = text.editor.expect("the ghost, never no one");
    assert_eq!(editor.login, "ghost");
    assert!(editor.id.is_none());
}

/// A body that no edit time stands beside was never edited: no editor is told
/// for it, also where the answer names an account in that place.
#[test]
fn reads_graphql_a_text_without_an_edit_time_names_no_editor() {
    let text = |edited: serde_json::Value| {
        let answer = serde_json::json!({"data": {"repository": {"issue": {
            "number": 8, "title": "t", "body": "b", "lastEditedAt": edited,
            "editor": {"__typename": "User", "login": "dev-41", "databaseId": 41}}}}});
        reads_graphql::issue_text(answer.to_string().as_bytes()).expect("the text reads")
    };
    let never = text(serde_json::Value::Null);
    assert!(never.edited.is_none() && never.editor.is_none());
    let editor = text("2026-11-21T08:00:00Z".into()).editor;
    assert_eq!(editor.expect("an editor").id.as_deref(), Some("41"));
}

/// The files page of a whole list: the files the change carries, with
/// their counts (composed from the BoardMoreFiles document's selection
/// shape, for which no whole recording stands).
#[test]
fn reads_graphql_the_files_page_holds_the_files() {
    let body = r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"path":"src/a.rs","additions":3,"deletions":1},{"path":"docs/b.md","additions":0,"deletions":7}]}}}}}"#;
    let files = reads_graphql::board_more_files(body.as_bytes())
        .expect("the page reads")
        .expect("the change stands")
        .files;
    assert_eq!(files.len(), 2);
    assert_eq!(files[0].path, "src/a.rs");
    assert_eq!(files[0].added, 3);
    assert_eq!(files[0].deleted, 1);
    assert_eq!(files[1].path, "docs/b.md");
}

/// The recorded last page of a change of a hundred and one files: its
/// one file beside the count of them all, and no page after it. The walk
/// holds the count against the pages (`reads_issue`).
#[test]
fn reads_graphql_a_last_files_page_says_the_count_of_them_all() {
    let last = reads_graphql::board_more_files(&recorded(
        "board/files-paged/files-40-Y3Vyc29yOnYyOpHOAAAAZA==.json",
    ))
    .expect("the page reads")
    .expect("the change stands");
    assert_eq!((last.total, last.more, last.files.len()), (101, false, 1));
}

// The board's reads: the queue page, the aliased blockers and the open
// changes.

/// One open issue node of the OpenWork shape for a composed answer.
fn work_node(number: u64) -> String {
    format!(
        r#"{{"number":{number},"title":"t","body":"b","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{number}","createdAt":"2026-01-02T00:00:00Z","updatedAt":"2026-01-03T00:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"lastEditedAt":null,"editor":null,"comments":{{"totalCount":0}},"assignees":{{"totalCount":0,"nodes":[]}},"issueDependenciesSummary":{{"blockedBy":0}},"blockedBy":{{"totalCount":0,"nodes":[]}},"subIssuesSummary":{{"total":0,"completed":0}},"subIssues":{{"totalCount":0,"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[]}},"mentions":{{"totalCount":0,"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[]}}}}"#
    )
}

/// One OpenWork answer of the given nodes.
fn work_body(nodes: &[String], total: u64, has_next: bool) -> Vec<u8> {
    let joined = nodes.join(",");
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"totalCount":{total},"pageInfo":{{"hasNextPage":{has_next},"endCursor":"NA"}},"nodes":[{joined}]}}}}}}}}"#
    )
    .into_bytes()
}

/// The open work read of the queue page: the ten open issues of the
/// recording, in the site's order, the one whose parts page says more
/// follows failing its item alone, and the one whose blocker count is not
/// its nodes failing its item alone. The page's notes, history and closing
/// changes are what the document does not ask: empty, with the word for
/// more.
#[test]
fn reads_graphql_the_open_work_read_holds_the_queue_page() {
    let got = reads_graphql::open_work(&recorded("counted/work/queue/work-first.json"))
        .expect("the page");
    let numbers: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        numbers,
        ["7", "3", "1", "8", "9", "11", "12", "14", "16", "18"]
    );
    assert!(
        got[3].1.is_err(),
        "the parts page that says more follows fails its item alone"
    );
    assert!(
        got[7].1.is_err(),
        "the blocker count that is not its nodes fails its item alone"
    );
    let seven = got[0].1.as_ref().expect("the first item reads whole");
    // The issue's notes are its blueprint's comments: not read, so
    // empty, with the issue's count of none for more.
    let comments = &seven.blueprints[0].comments;
    assert_eq!(seven.blueprints[0].no, "7", "the issue's own blueprint");
    assert!(
        comments.items.is_empty() && !comments.more,
        "the notes are not read"
    );
    assert!(seven.notes.items.is_empty() && !seven.notes.more);
    assert!(
        seven.ticket.history.items.is_empty() && seven.ticket.history.more,
        "the history is not read"
    );
    assert!(
        seven.changes.items.is_empty() && seven.changes.more,
        "the closing changes are not read"
    );
    assert!(seven.ticket.closed.is_none() && seven.ticket.closer.is_none());
    assert_eq!(seven.blueprints.len(), 1, "the issue is its own blueprint");
    let blueprint = &seven.blueprints[0];
    assert_eq!(blueprint.no, "7");
    assert!(blueprint.open);
    assert_eq!(
        blueprint.author.as_ref().expect("the author").login,
        "alice"
    );
    assert!(
        !blueprint.body.contains("<!--"),
        "the body stands without the markers"
    );
    assert!(blueprint
        .raw
        .as_ref()
        .expect("the raw body")
        .contains("<!-- tehas:blocked by=3 -->"));
    assert_eq!(blueprint.markers.len(), 1, "the blocked marker is read");
    assert!(!blueprint.comments.more, "no comment stands on the page");
    assert_eq!(
        seven.ticket.text.chars().count(),
        200,
        "the text is cut as the queue asks"
    );
    assert_eq!(
        seven.ticket.markers.len(),
        1,
        "the markers stand apart from the text"
    );
    assert_eq!(
        seven.ticket.mentioned_by.len(),
        2,
        "an issue that names the ticket is no change"
    );
    let outcome::RefChangeNo::Here(first) = &seven.ticket.mentioned_by[0] else {
        panic!(
            "the change of this project is named here: {:?}",
            seven.ticket.mentioned_by[0]
        )
    };
    assert_eq!(first, "21");
    let outcome::RefChangeNo::Elsewhere(last) = &seven.ticket.mentioned_by[1] else {
        panic!("the change of another project is named there")
    };
    assert_eq!(last.project, "other/lib");
    assert_eq!(last.item, "4");
    // The marks of the first item, and the assignee the site names on 9.
    assert_eq!(
        seven
            .ticket
            .digest
            .marks
            .iter()
            .map(mark_word)
            .collect::<Vec<_>>(),
        ["project:bug", "act:Approve"]
    );
    let nine = got[4].1.as_ref().expect("the assigned issue reads whole");
    assert_eq!(nine.ticket.assignees.len(), 1);
    assert_eq!(nine.ticket.assignees[0].login, "alice");
    assert!(matches!(
        nine.ticket.assignees[0].kind,
        outcome::AccountKind::Person
    ));
}

/// The open work refusals: a page info saying more follows, a count that
/// is not its nodes, a null node and a node without a number, none of
/// which leaves the read a whole page or an honest name; a label without
/// the id the board reads fails its item alone (composed from the OpenWork
/// document's selection shape).
#[test]
fn reads_graphql_an_open_work_answer_that_is_no_page_answers_none() {
    let node = work_node(7);
    assert!(reads_graphql::open_work(&work_body(std::slice::from_ref(&node), 1, true)).is_err());
    assert!(reads_graphql::open_work(&work_body(std::slice::from_ref(&node), 2, false)).is_err());
    assert!(
        reads_graphql::open_work(br#"{"data":{"repository":{"databaseId":7001,"issues":{"totalCount":1,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[null]}}}}"#).is_err()
    );
    let no_number = node.replace(r#""number":7,"#, "");
    assert!(reads_graphql::open_work(&work_body(&[no_number], 1, false)).is_err());
    assert!(reads_graphql::open_work(&work_body(&[node.clone(), node.clone()], 2, false)).is_err());
    // The board reads the label ids, so a label without one fails the item.
    let no_id = node.replace(
        r#""labels":{"totalCount":0,"nodes":[]}"#,
        r#""labels":{"totalCount":1,"nodes":[{"name":"tehas:ready"}]}"#,
    );
    let got = reads_graphql::open_work(&work_body(&[no_id], 1, false)).expect("the page");
    assert_eq!(got.len(), 1);
    assert!(
        got[0].1.is_err(),
        "a label the board cannot hold fails its item"
    );
    // A ticket the site answers closed is no open work.
    let closed = node.replace(
        r#""state":"OPEN","stateReason":null"#,
        r#""state":"CLOSED","stateReason":"COMPLETED""#,
    );
    let got = reads_graphql::open_work(&work_body(&[closed], 1, false)).expect("the page");
    assert!(got[0].1.is_err(), "closed work is not open work");
}

/// The as-blockers read of the aliased question: each number the site
/// names beside its state, an issue and a change, an entry whose type or
/// state the port cannot carry answering none, alone (composed from the
/// ItemsWithState document's selection shape, for which no whole
/// recording stands).
#[test]
fn reads_graphql_the_as_blockers_read_names_each_number_it_owns() {
    let body = r#"{"data":{"repository":{"s0":{"__typename":"Issue","number":3,"state":"OPEN"},"s3":{"__typename":"PullRequest","number":7,"pullState":"MERGED"},"s5":{"__typename":"Discussion","number":8,"state":"OPEN"},"s7":{"__typename":"Issue","number":9,"state":"WEIRD"}}}}"#;
    let got = present(reads_graphql::as_blockers(body.as_bytes()).expect("the batch"));
    assert_eq!(got.len(), 4);
    assert_eq!(got[0].0, "3");
    let blocker = got[0].1.as_ref().expect("the issue reads");
    let outcome::RefItem::Here(site::Item::Ticket(site::TicketKey::Number(n))) = &blocker.on else {
        panic!("{:?}", blocker.on)
    };
    assert_eq!(n, "3");
    assert!(matches!(blocker.state, outcome::BlockerState::Open));
    assert_eq!(got[1].0, "7");
    let merged = got[1].1.as_ref().expect("the change reads");
    let outcome::RefItem::Here(site::Item::Change(no)) = &merged.on else {
        panic!("{:?}", merged.on)
    };
    assert_eq!(no, "7");
    assert!(matches!(merged.state, outcome::BlockerState::Merged));
    assert!(
        got[2].1.is_err(),
        "a node of another type answers none for its number alone"
    );
    assert!(
        got[3].1.is_err(),
        "a state word the port does not know answers none, alone"
    );
}

/// The as-blockers refusals: a present alias the site holds not cannot be
/// named and fails the read whole, as does an aliased node the read cannot
/// key, and a repository node that is no object (composed from the
/// ItemsWithState document's shape).
#[test]
fn reads_graphql_the_as_blockers_read_fails_closed_on_a_node_it_cannot_name() {
    let null = r#"{"data":{"repository":{"s0":{"__typename":"Issue","number":3,"state":"OPEN"},"s1":null}}}"#;
    assert!(reads_graphql::as_blockers(null.as_bytes()).is_err());
    let no_number = r#"{"data":{"repository":{"s0":{"__typename":"Issue","state":"OPEN"}}}}"#;
    assert!(reads_graphql::as_blockers(no_number.as_bytes()).is_err());
    let no_repository = r#"{"data":{"repository":null}}"#;
    assert!(reads_graphql::as_blockers(no_repository.as_bytes()).is_err());
    // An alias the answer leaves out was not asked: it takes no part.
    let got = present(
        reads_graphql::as_blockers(
            br#"{"data":{"repository":{"s4":{"__typename":"Issue","number":12,"state":"CLOSED"}}}}"#,
        )
        .expect("the one asked"),
    );
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, "12");
    assert!(matches!(
        got[0].1.as_ref().expect("the issue reads").state,
        outcome::BlockerState::Closed
    ));
    // A merged state is the change's word alone.
    let got = present(
        reads_graphql::as_blockers(
            br#"{"data":{"repository":{"s0":{"__typename":"Issue","number":5,"state":"MERGED"}}}}"#,
        )
        .expect("the one asked"),
    );
    assert!(got[0].1.is_err(), "an issue is never merged");
    // Each kind answers its state under its own word: a change's state
    // under the ticket's, and a ticket's under the change's, is no answer
    // of the document.
    for node in [
        r#"{"__typename":"PullRequest","number":5,"state":"OPEN"}"#,
        r#"{"__typename":"Issue","number":5,"pullState":"OPEN"}"#,
    ] {
        let body = format!(r#"{{"data":{{"repository":{{"s0":{node}}}}}}}"#);
        let got = present(reads_graphql::as_blockers(body.as_bytes()).expect("the one asked"));
        assert!(got[0].1.is_err(), "{node}");
    }
}

/// The walked search page counts its hits by the search connection's own
/// word, `issueCount`: the document asks it, so an answer without it, or
/// with the `totalCount` of the other connections in its place, is no
/// answer of this document.
#[test]
fn reads_graphql_the_walked_search_page_counts_by_the_issue_count() {
    let page = |count: &str| {
        format!(
            r#"{{"data":{{"search":{{{count}"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[]}}}}}}"#
        )
    };
    let read = reads_graphql::search_page(page(r#""issueCount":42,"#).as_bytes()).expect("a page");
    assert_eq!(read.page.total, Some(42));
    for other in ["", r#""totalCount":42,"#, r#""issueCount":null,"#] {
        assert!(
            reads_graphql::search_page(page(other).as_bytes()).is_err(),
            "{other:?} is no count of a search"
        );
    }
}

/// One pull request node of the BoardPulls shape for a composed answer.
fn pull_node(number: u64) -> String {
    format!(
        r#"{{"number":{number},"title":"Change {number}","url":"https://github.com/acme/widget/pull/{number}","state":"OPEN","isDraft":false,"isCrossRepository":false,"headRefName":"feature/{number}","headRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8","baseRefName":"main","baseRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f9","mergeable":"MERGEABLE","mergeStateStatus":"CLEAN","createdAt":"2026-01-04T00:00:00Z","updatedAt":"2026-01-05T00:00:00Z","lastEditedAt":null,"mergedAt":null,"closedAt":null,"additions":2,"deletions":1,"changedFiles":1,"author":null,"editor":null,"mergedBy":null,"mergeCommit":null,"renames":{{"nodes":[]}},"labels":{{"totalCount":0,"nodes":[]}},"closingIssuesReferences":{{"totalCount":0,"nodes":[]}}}}"#
    )
}

/// One BoardPulls answer of the given nodes.
fn pulls_body(nodes: &[String], total: u64, has_next: bool) -> Vec<u8> {
    let joined = nodes.join(",");
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"pullRequests":{{"totalCount":{total},"pageInfo":{{"hasNextPage":{has_next},"endCursor":"NA"}},"nodes":[{joined}]}}}}}}}}"#
    )
    .into_bytes()
}

/// The board page read of the two walk documents: the three open
/// changes in number order, each a digest read whole, on the files
/// document with the first page of each change's files riding the node
/// (two, one, none) and on the bare document with no files at all —
/// that one asks none — and the page's own count and word on whether
/// more follows beside them (the live pages of three open changes).
#[test]
fn reads_graphql_the_open_changes_read_holds_the_list_in_number_order() {
    let page = reads_graphql::board_page(&recorded("board/three-open/pulls-first.json"))
        .expect("the page");
    let items = page.items;
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].0.no, "21");
    assert_eq!(items[1].0.no, "22");
    assert_eq!(items[2].0.no, "24");
    let counts: Vec<usize> = items
        .iter()
        .map(|(_, files)| {
            files
                .as_ref()
                .expect("the first page rides the node")
                .files
                .len()
        })
        .collect();
    assert_eq!(counts, [2, 1, 0], "the files pages the document selects");
    let bare = reads_graphql::board_page(&recorded("board/three-open-bare/pulls-first.json"))
        .expect("the bare page");
    assert_eq!(bare.items.len(), 3);
    for (_, files) in &bare.items {
        assert!(files.is_none(), "the bare document asks no files");
    }
    let first = &items[0].0;
    assert_eq!(first.title, "Change 21");
    assert!(matches!(first.state, outcome::ChangeState::Open));
    assert_eq!(first.head, "feature/issue-21");
    assert!(!first.from_fork);
    assert_eq!(
        first.marks.iter().map(mark_word).collect::<Vec<_>>(),
        ["state:Refreshing"]
    );
    assert!(
        matches!(&first.closes[..], [outcome::RefBlueprintNo::Here(no)] if no == "7"),
        "{:?}",
        first.closes
    );
    let size = first.size.as_ref().expect("the size the page gives");
    assert_eq!((size.files, size.added, size.deleted), (2, 52, 3));
    // The second change comes from a fork and was retitled after its edit:
    // the newest of the two is the retitle.
    let second = &items[1].0;
    assert!(second.from_fork);
    assert_eq!(second.edited, Some(1_767_524_400));
    assert_eq!(second.editor.as_ref().expect("the retitler").login, "dave");
    // The third cannot merge: a conflict stands before every other reason.
    let third = &items[2].0;
    assert!(matches!(
        third.merge_state,
        outcome::Mergeable::No(outcome::NotMergeable::Conflict)
    ));
    assert_eq!(third.editor.as_ref().expect("the editor").login, "alice");
}

/// The open changes are in the order of their numbers as numbers, never
/// as text: 9 before 10, and 10 before 100.
#[test]
fn reads_graphql_the_open_changes_are_ordered_by_number_as_a_number() {
    let nodes = [pull_node(100), pull_node(10), pull_node(9)];
    let page = reads_graphql::board_page(&pulls_body(&nodes, 3, false)).expect("the page");
    let order: Vec<&str> = page
        .items
        .iter()
        .map(|(change, _)| change.no.as_str())
        .collect();
    assert_eq!(order, ["9", "10", "100"]);
}

/// The board page refusals: a null node, a change that does not read
/// whole and a number given twice (composed from the BoardPulls
/// document's selection shape). A page that says more follows is no
/// refusal of the reader — the walk of the list reads on under the mark
/// it names — and the count of a page answers beside the pages around
/// it, held by the walk, not here.
#[test]
fn reads_graphql_an_open_changes_answer_that_is_no_answer_reads_none() {
    let node = pull_node(21);
    let page = reads_graphql::board_page(&pulls_body(std::slice::from_ref(&node), 1, true))
        .expect("a page that says more follows is no refusal of the reader");
    assert!(page.more, "the word on whether more follows");
    assert_eq!(
        page.cursor.as_deref(),
        Some("NA"),
        "the mark to read on under"
    );
    assert!(reads_graphql::board_page(
        br#"{"data":{"repository":{"databaseId":7001,"pullRequests":{"totalCount":1,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[null]}}}}"#
    ).is_err());
    let no_head = node.replace(
        r#""headRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8","#,
        "",
    );
    assert!(reads_graphql::board_page(&pulls_body(&[no_head], 1, false)).is_err());
    assert!(
        reads_graphql::board_page(&pulls_body(&[node.clone(), node], 2, false)).is_err(),
        "a number given twice does not add up"
    );
}

/// The files document (`BoardMoreFiles`) reads its page beside the
/// change: the count, the word on whether more pages follow and the
/// mark to read on under, the pages of one change summed by the walk.
/// A change the site answers null is `Ok(None)`, its own word, and a
/// page that says no page follows while its count names more files than
/// it gives is no refusal here — the walk holds the count against the
/// pages, not the reader of one.
#[test]
fn reads_graphql_the_files_document_reads_its_page_beside_the_change() {
    let files = |total: u64, more: bool, nodes: &str| {
        format!(
            r#"{{"data":{{"repository":{{"pullRequest":{{"files":{{"totalCount":{total},"pageInfo":{{"hasNextPage":{more},"endCursor":"FC"}},"nodes":[{nodes}]}}}}}}}}}}"#
        )
        .into_bytes()
    };
    let node = r#"{"path":"src/a.rs","additions":2,"deletions":1}"#;
    let page = reads_graphql::board_more_files(&files(3, true, node))
        .expect("a page of the files walk")
        .expect("the change stands");
    assert_eq!(page.total, 3);
    assert!(page.more);
    assert_eq!(page.cursor.as_deref(), Some("FC"));
    assert_eq!(page.files.len(), 1);
    // A page that says none follows while its count names more is read
    // whole here: the walk of the pages holds that law, not this reader.
    let last = reads_graphql::board_more_files(&files(3, false, node))
        .expect("the last page reads")
        .expect("the change stands");
    assert_eq!((last.total, last.more, last.files.len()), (3, false, 1));
    assert!(
        reads_graphql::board_more_files(br#"{"data":{"repository":{"pullRequest":null}}}"#)
            .expect("a null change is the site's word, not a refusal")
            .is_none(),
        "a change gone from the site answers none, its own word"
    );
    assert!(reads_graphql::board_more_files(
        br#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":1,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"path":"","additions":1,"deletions":0}]}}}}}}"#
    )
    .is_err());
}

/// The one-change document (`BoardOnePull`) reads its change as the
/// list reads one: whole, or no answer; a number the site knows no
/// change for is `Ok(None)`, the site's own word beside the read.
#[test]
fn reads_graphql_the_one_change_document_reads_its_change_or_none() {
    let body = |node: &str| {
        let mut text = String::from(r#"{"data":{"repository":{"databaseId":7001,"pullRequest":"#);
        text.push_str(node);
        text.push_str("}}}");
        text.into_bytes()
    };
    let change = reads_graphql::board_one_pull(&body(&pull_node(21)))
        .expect("the change reads")
        .expect("the site knows it");
    assert_eq!(change.no, "21");
    assert!(matches!(change.state, outcome::ChangeState::Open));
    assert!(
        reads_graphql::board_one_pull(&body("null"))
            .expect("a null change is the site's word, not a refusal")
            .is_none(),
        "a number the site knows no change for answers none"
    );
    let no_head = pull_node(21).replace(
        r#""headRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8","#,
        "",
    );
    assert!(reads_graphql::board_one_pull(&body(&no_head)).is_err());
}

/// Every new reader refuses every answer that is no answer at all.
#[test]
fn reads_graphql_every_ticket_reader_refuses_an_answer_that_is_no_answer() {
    for body in UNREADABLE {
        assert!(reads_graphql::history(body).is_err(), "history");
        assert!(reads_graphql::note_edits(body).is_err(), "note_edits");
        assert!(reads_graphql::blockers(body).is_err(), "blockers");
        assert!(reads_graphql::parts(body).is_err(), "parts");
        assert!(reads_graphql::recent(body).is_err(), "recent");
        assert!(
            reads_graphql::blueprint_hits(body).is_err(),
            "blueprint_hits"
        );
        assert!(reads_graphql::closed_since(body).is_err(), "closed_since");
        assert!(reads_graphql::kinds(body).is_err(), "kinds");
        assert!(reads_graphql::marks_page(body).is_err(), "marks_page");
        assert!(reads_graphql::list(body).is_err(), "list");
        assert!(reads_graphql::count(body).is_err(), "count");
        assert!(
            reads_graphql::several_with_closers(body).is_err(),
            "several_with_closers"
        );
        assert!(reads_graphql::several(body).is_err(), "several");
        assert!(reads_graphql::body_edits(body).is_err(), "body_edits");
        assert!(reads_graphql::body_edits_of(body).is_err(), "body_edits_of");
        assert!(reads_graphql::open_work(body).is_err(), "open_work");
        assert!(reads_graphql::as_blockers(body).is_err(), "as_blockers");
        assert!(reads_graphql::board_page(body).is_err(), "board_page");
        assert!(
            reads_graphql::board_more_files(body).is_err(),
            "board_more_files"
        );
        assert!(
            reads_graphql::board_one_pull(body).is_err(),
            "board_one_pull"
        );
    }
}

// The code host realm's readers: the changes page and the change's
// timeline. The words of the values are the factory's, held in its
// GitHub port; these readers read them the same way (R1).

/// The changes read of the filtered page: the open changes of the one
/// page, in the site's order, each a digest read whole, none with a
/// body, which this read does not ask (the recorded page of five open
/// changes).
#[test]
fn reads_graphql_the_changes_read_holds_the_filtered_list() {
    let items =
        reads_graphql::changes(&recorded("code-host/widget/changes-OPEN.json")).expect("the page");
    assert_eq!(items.len(), 5);
    assert_eq!(
        items.iter().map(|d| d.no.clone()).collect::<Vec<_>>(),
        ["20", "23", "24", "25", "26"]
    );
    let first = &items[0];
    assert_eq!(first.title, "Make it so (#7)");
    assert!(matches!(first.state, outcome::ChangeState::Open));
    assert_eq!(first.head, "tehas/issue-7");
    assert_eq!(first.base, "main");
    assert!(!first.draft);
    assert!(!first.from_fork);
    assert!(first.body.is_none(), "this read asks no body");
    assert_eq!(
        first.marks.iter().map(mark_word).collect::<Vec<_>>(),
        ["state:Refreshing"]
    );
    assert!(
        matches!(&first.closes[..], [outcome::RefBlueprintNo::Here(no)] if no == "7"),
        "{:?}",
        first.closes
    );
    let author = first.author.as_ref().expect("the author the page gives");
    assert_eq!(author.login, "tehas-bot");
    assert_eq!(author.id.as_deref(), Some("900"));
    assert!(matches!(author.kind, outcome::AccountKind::Bot));
    assert_eq!(
        first.editor.as_ref().expect("the editor").login,
        "tehas-bot"
    );
    assert!(matches!(
        first.merge_state,
        outcome::Mergeable::No(outcome::NotMergeable::Blocked)
    ));
    let size = first.size.as_ref().expect("the size the page gives");
    assert_eq!((size.files, size.added, size.deleted), (3, 40, 2));
    assert!(items[1].draft, "the draft carries its word");
    assert!(
        items.iter().all(|digest| digest.body.is_none()),
        "this read asks no body"
    );
}

/// The changes read of the merged page: the one merged change, its merged
/// state holding the merge time, the merger and the merge commit, and its
/// closers named here and there (the recorded page of one merged change).
#[test]
fn reads_graphql_the_changes_read_holds_the_merged_state() {
    let items = reads_graphql::changes(&recorded("code-host/widget/changes-MERGED.json"))
        .expect("the page");
    assert_eq!(items.len(), 1);
    let merged = &items[0];
    assert_eq!(merged.no, "21");
    let outcome::ChangeState::Merged(at) = &merged.state else {
        panic!("the change is merged: {:?}", merged.state)
    };
    assert_eq!(at.at, 1_767_452_400);
    assert_eq!(at.by.as_ref().expect("the merger").login, "alice");
    assert_eq!(
        at.commit.as_deref(),
        Some("c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1")
    );
    assert!(
        matches!(&merged.closes[..], [outcome::RefBlueprintNo::Here(one), outcome::RefBlueprintNo::Elsewhere(other)]
            if one == "8" && other.project == "acme/docs" && other.item == "3"),
        "{:?}",
        merged.closes
    );
    let size = merged.size.as_ref().expect("the size the page gives");
    assert_eq!((size.files, size.added, size.deleted), (5, 120, 30));
}

/// The changes refusals: a page info saying more follows, a count that is
/// not its nodes, a null node, a change that does not read whole and a
/// number given twice (composed from the PullsList document's selection
/// shape, beside the board's pull node).
#[test]
fn reads_graphql_a_changes_answer_that_may_be_cut_answers_none() {
    let node = pull_node(21);
    assert!(reads_graphql::changes(&pulls_body(std::slice::from_ref(&node), 1, true)).is_err());
    assert!(reads_graphql::changes(&pulls_body(std::slice::from_ref(&node), 2, false)).is_err());
    assert!(reads_graphql::changes(
        br#"{"data":{"repository":{"databaseId":7001,"pullRequests":{"totalCount":1,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[null]}}}}"#
    ).is_err());
    let no_base = node.replace(
        r#""baseRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f9","#,
        "",
    );
    assert!(reads_graphql::changes(&pulls_body(&[no_base], 1, false)).is_err());
    assert!(
        reads_graphql::changes(&pulls_body(&[node.clone(), node], 2, false)).is_err(),
        "a number given twice does not add up"
    );
    assert!(
        reads_graphql::changes(br#"{"data":{"repository":null}}"#).is_err(),
        "no project answers nothing"
    );
}

/// One PullEvents answer of the given timeline nodes.
fn timeline_body(nodes: &[String], has_next: bool, end: Option<&str>) -> Vec<u8> {
    let cursor = end.map_or_else(|| "null".to_string(), |c| format!("\"{c}\""));
    format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"number":21,"events":{{"pageInfo":{{"hasNextPage":{has_next},"endCursor":{cursor}}},"nodes":[{}]}}}}}}}}}}"#,
        nodes.join(",")
    )
    .into_bytes()
}

/// One change event's kind, as one word: the mark's word beside a
/// marking.
fn happened_word(what: &outcome::ChangeHappened) -> String {
    match what {
        outcome::ChangeHappened::Pushed => "pushed".to_string(),
        outcome::ChangeHappened::Commented => "commented".to_string(),
        outcome::ChangeHappened::Reviewed => "reviewed".to_string(),
        outcome::ChangeHappened::Marked(mark) => format!("marked:{}", mark_word(mark)),
        outcome::ChangeHappened::Unmarked(mark) => format!("unmarked:{}", mark_word(mark)),
        outcome::ChangeHappened::Merged => "merged".to_string(),
        outcome::ChangeHappened::Closed => "closed".to_string(),
        outcome::ChangeHappened::Reopened => "reopened".to_string(),
        outcome::ChangeHappened::Unknown => "unknown".to_string(),
    }
}

/// The activity read of the composed timeline: every kind the ports name
/// in the site's order, the push timed by its own commit, a review not
/// yet submitted not listed, a label no mark can have dropped, and the
/// actor the site names beside each event it records one.
#[test]
fn reads_graphql_the_activity_read_keeps_the_kinds_it_names() {
    let nodes = vec![
        r#"{"__typename":"PullRequestCommit","commit":{"committedDate":"2026-01-04T09:00:00Z"}}"#
            .to_string(),
        r#"{"__typename":"IssueComment","createdAt":"2026-01-04T09:10:00Z","author":{"__typename":"User","login":"alice","databaseId":5001}}"#.to_string(),
        r#"{"__typename":"PullRequestReview","state":"PENDING","submittedAt":null,"author":{"__typename":"User","login":"alice","databaseId":5001}}"#.to_string(),
        r#"{"__typename":"PullRequestReview","state":"APPROVED","submittedAt":"2026-01-04T09:20:00Z","author":{"__typename":"User","login":"bob","databaseId":5002}}"#.to_string(),
        r#"{"__typename":"LabeledEvent","createdAt":"2026-01-04T09:30:00Z","actor":{"__typename":"Bot","login":"tehas-bot","databaseId":900},"label":{"name":"tehas:refreshing"}}"#.to_string(),
        r#"{"__typename":"LabeledEvent","createdAt":"2026-01-04T09:35:00Z","actor":{"__typename":"User","login":"alice","databaseId":5001},"label":{"name":"not a label?"}}"#.to_string(),
        r#"{"__typename":"UnlabeledEvent","createdAt":"2026-01-04T09:40:00Z","actor":null,"label":{"name":"tehas:refreshing"}}"#.to_string(),
        r#"{"__typename":"MergedEvent","createdAt":"2026-01-04T09:50:00Z","actor":{"__typename":"User","login":"alice","databaseId":5001}}"#.to_string(),
        r#"{"__typename":"ClosedEvent","createdAt":"2026-01-04T10:00:00Z","actor":null}"#
            .to_string(),
        r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-04T10:10:00Z","actor":{"__typename":"User","login":"alice","databaseId":5001}}"#.to_string(),
        r#"{"__typename":"HeadRefForcePushedEvent","createdAt":"2026-01-04T10:20:00Z","actor":{"__typename":"Bot","login":"tehas-bot","databaseId":900},"afterCommit":null}"#.to_string(),
    ];
    let got = reads_graphql::activity(&timeline_body(&nodes, false, None)).expect("the timeline");
    assert_eq!(
        got.items
            .iter()
            .map(|e| happened_word(&e.what))
            .collect::<Vec<_>>(),
        [
            "pushed",
            "commented",
            "reviewed",
            "marked:state:Refreshing",
            "unmarked:state:Refreshing",
            "merged",
            "closed",
            "reopened",
            "pushed",
        ]
    );
    assert!(!got.more, "the page says nothing follows");
    // The push is timed by its commit, which may be long before.
    let push = &got.items[0];
    assert_eq!(push.at, 1_767_517_200);
    assert_eq!(push.committed, Some(1_767_517_200));
    assert!(push.by.is_none(), "the push names nobody");
    let comment = &got.items[1];
    assert_eq!(comment.by.as_ref().expect("the commenter").login, "alice");
    assert!(comment.committed.is_none(), "a comment is no push");
    let unmark = got
        .items
        .iter()
        .find(|e| happened_word(&e.what).starts_with("unmarked"))
        .expect("the unmarking");
    assert!(
        unmark.by.is_none(),
        "an actor the site names not names nobody"
    );
    let force = got.items.last().expect("the last push");
    assert!(
        force.committed.is_none(),
        "a force push with no commit names none"
    );
    assert_eq!(
        force.by.as_ref().expect("the force pusher").login,
        "tehas-bot"
    );
}

/// The activity read's other arms: a kind the copy knows not standing as
/// unknown when the node carries its time, and failing the read whole
/// when it does not (the document names no time word for a kind it
/// selects not); the list's order standing over the times; the more word
/// and the cursor it must give; and a known kind the site cannot time
/// being no answer at all.
#[test]
fn reads_graphql_the_activity_read_keeps_the_site_order_and_fails_closed() {
    let timed =
        r#"{"__typename":"ReviewDismissedEvent","createdAt":"2026-01-04T09:00:00Z"}"#.to_string();
    let got = reads_graphql::activity(&timeline_body(std::slice::from_ref(&timed), false, None))
        .expect("the unknown event");
    assert_eq!(got.items.len(), 1);
    assert_eq!(happened_word(&got.items[0].what), "unknown");
    assert!(got.items[0].by.is_none());
    let untimed = r#"{"__typename":"ReviewDismissedEvent"}"#.to_string();
    assert!(
        reads_graphql::activity(&timeline_body(std::slice::from_ref(&untimed), false, None))
            .is_err(),
        "an event the read cannot time is none left out, fail closed"
    );
    // The list's order, not the times, is the order (Decided 126).
    let late =
        r#"{"__typename":"PullRequestCommit","commit":{"committedDate":"2026-01-04T09:00:00Z"}}"#
            .to_string();
    let early = r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-04T08:00:00Z","actor":null}"#
        .to_string();
    let got =
        reads_graphql::activity(&timeline_body(&[late, early.clone()], false, None)).expect("two");
    assert_eq!(happened_word(&got.items[0].what), "pushed");
    assert_eq!(happened_word(&got.items[1].what), "reopened");
    // The page info's more word, with the cursor to read on from.
    let got = reads_graphql::activity(&timeline_body(
        std::slice::from_ref(&early),
        true,
        Some("NA"),
    ))
    .expect("one");
    assert!(got.more, "the site holds more than the page");
    assert!(
        reads_graphql::activity(&timeline_body(&[early], true, None)).is_err(),
        "more without a cursor to read on from is no answer"
    );
    // A known kind the site cannot time fails the read whole.
    assert!(reads_graphql::activity(&timeline_body(
        &[r#"{"__typename":"PullRequestCommit","commit":null}"#.to_string()],
        false,
        None
    ))
    .is_err());
    assert!(reads_graphql::activity(&timeline_body(
        &[r#"{"__typename":"IssueComment","createdAt":null,"author":null}"#.to_string()],
        false,
        None
    ))
    .is_err());
    assert!(
        reads_graphql::activity(br#"{"data":{"repository":null}}"#).is_err(),
        "no pull request answers nothing"
    );
}

/// The live timeline of one merged pull request, recorded with every kind
/// it holds: what GitHub sends for the kinds the documents ask for reads
/// whole, in its order, on both pages. The requested reviews, the deleted
/// branch and the cross reference come back bare when nobody names their
/// kind: the documents leave them out of the question, and a page that
/// holds one all the same is no answer of the question, refused.
#[test]
fn reads_graphql_the_live_activity_reads_in_the_kinds_the_documents_ask() {
    let list = github_adapter::corpus::persisted().expect("the persisted list validates");
    for (file, name) in [
        ("activity/live/events-whole-first.json", "PullEvents"),
        ("activity/live/events-last-first.json", "PullEventsLast"),
    ] {
        let read = |body: &[u8]| match name {
            "PullEvents" => reads_graphql::activity(body).map(|took| took.items),
            _ => github_adapter::reads_windows::pull_page(body).map(|page| page.events),
        };
        let text = &list
            .iter()
            .find(|o| o.name == name)
            .expect("the document")
            .text;
        let kinds = text
            .split_once("itemTypes: [")
            .and_then(|(_, rest)| rest.split_once(']'))
            .map_or("", |(kinds, _)| kinds);
        let asked = |node: &serde_json::Value| {
            let kind = node["__typename"].as_str().expect("a kind");
            kinds.is_empty()
                || kinds
                    .split(", ")
                    .any(|k| k.replace('_', "").eq_ignore_ascii_case(kind))
        };
        let mut body: serde_json::Value = serde_json::from_slice(&recorded(file)).expect("json");
        assert!(
            read(body.to_string().as_bytes()).is_err(),
            "{file}: a kind nobody asked for"
        );
        body["data"]["repository"]["pullRequest"]["events"]["nodes"]
            .as_array_mut()
            .expect("the nodes")
            .retain(asked);
        let events =
            read(body.to_string().as_bytes()).unwrap_or_else(|why| panic!("{file}: {why:?}"));
        assert_eq!(
            events
                .iter()
                .map(|e| happened_word(&e.what))
                .collect::<Vec<_>>(),
            [
                "pushed",
                "marked:project:dependencies",
                "marked:project:go",
                "reviewed",
                "commented",
                "reviewed",
                "merged",
                "closed",
            ],
            "{file}"
        );
    }
}

/// The new code host readers refuse every answer that is no answer at all.
#[test]
fn reads_graphql_every_code_host_reader_refuses_an_answer_that_is_no_answer() {
    for body in UNREADABLE {
        assert!(reads_graphql::changes(body).is_err(), "changes");
        assert!(reads_graphql::activity(body).is_err(), "activity");
    }
}

/// Every reader refuses an answer that gives more nodes than its
/// document's `first` asks: such an answer is none its document can give,
/// so it does not parse as it, `Unread(Malformed)`, never a list longer
/// than one page read as whole (composed from each document's own
/// selection shape). A page of exactly `first` that its count holds whole
/// still reads.
#[test]
fn reads_graphql_more_nodes_than_the_documents_first_is_malformed() {
    use tehas_ports::Unread;
    let malformed = |got: Result<usize, Unread>, what: &str| {
        assert_eq!(got, Err(Unread::Malformed), "{what}");
    };
    // OpenWork asks issues(first: 25).
    let work: Vec<String> = (1..=26).map(work_node).collect();
    malformed(
        reads_graphql::open_work(&work_body(&work, 26, false)).map(|v| v.len()),
        "open work of 26",
    );
    let page: Vec<String> = (1..=25).map(work_node).collect();
    assert_eq!(
        reads_graphql::open_work(&work_body(&page, 25, false)).map(|v| v.len()),
        Ok(25),
        "a whole page of 25"
    );
    // IssueList asks issues(first: 100).
    let issues: Vec<String> = (1..=101).map(work_node).collect();
    let list = format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{}]}}}}}}}}"#,
        issues.join(",")
    );
    malformed(
        reads_graphql::list(list.as_bytes()).map(|v| v.len()),
        "list of 101",
    );
    // BoardPulls and PullsList ask pullRequests(first: 100).
    let pulls: Vec<String> = (1..=101).map(pull_node).collect();
    malformed(
        reads_graphql::board_page(&pulls_body(&pulls, 101, false)).map(|p| p.items.len()),
        "open changes of 101",
    );
    malformed(
        reads_graphql::changes(&pulls_body(&pulls, 101, false)).map(|v| v.len()),
        "changes of 101",
    );
    // PullEvents and IssueEvents ask timelineItems(first: 100).
    let reopened: Vec<String> = (0..101)
        .map(|_| {
            r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null}"#
                .to_string()
        })
        .collect();
    malformed(
        reads_graphql::activity(&timeline_body(&reopened, false, None)).map(|t| t.items.len()),
        "activity of 101",
    );
    let history = format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{}]}}}}}}}}}}"#,
        reopened.join(",")
    );
    malformed(
        reads_graphql::history(history.as_bytes()).map(|t| t.items.len()),
        "history of 101",
    );
    // IssueTypes, LabelsWithIds, Tags, BoardMoreFiles and IssueParts
    // each ask their connection's first 100.
    let types: Vec<String> = (0..101)
        .map(|i| format!(r#"{{"name":"Type{i}"}}"#))
        .collect();
    let kinds = format!(
        r#"{{"data":{{"repository":{{"issueTypes":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{}]}}}}}}}}"#,
        types.join(",")
    );
    malformed(
        reads_graphql::kinds(kinds.as_bytes()).map(|v| v.len()),
        "kinds of 101",
    );
    let labels: Vec<String> = (0..101)
        .map(|i| format!(r#"{{"id":"LA_{i}","name":"area{i}"}}"#))
        .collect();
    let marks = format!(
        r#"{{"data":{{"repository":{{"labels":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{}]}}}}}}}}"#,
        labels.join(",")
    );
    malformed(
        reads_graphql::marks_page(marks.as_bytes()).map(|v| v.nodes.len()),
        "marks of 101",
    );
    let refs: Vec<String> = (0..101)
        .map(|i| {
            format!(r#"{{"name":"v{i}","target":{{"__typename":"Commit","oid":"aaaaaaaa"}}}}"#)
        })
        .collect();
    let tags = format!(
        r#"{{"data":{{"repository":{{"refs":{{"totalCount":101,"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{}]}}}}}}}}"#,
        refs.join(",")
    );
    malformed(
        reads_graphql::tags(tags.as_bytes()).map(|v| v.len()),
        "tags of 101",
    );
    let files: Vec<String> = (0..101)
        .map(|i| format!(r#"{{"path":"f{i}","additions":1,"deletions":1}}"#))
        .collect();
    let changed = format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"files":{{"totalCount":101,"pageInfo":{{"hasNextPage":false}},"nodes":[{}]}}}}}}}}}}"#,
        files.join(",")
    );
    malformed(
        reads_graphql::board_more_files(changed.as_bytes())
            .map(|page| page.map_or(0, |page| page.files.len())),
        "files of 101",
    );
    let subs: Vec<String> = (1..=101)
        .map(|i| format!(r#"{{"number":{i},"state":"OPEN","repository":{{"databaseId":7001,"nameWithOwner":"acme/widget"}}}}"#))
        .collect();
    let parts = format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issue":{{"number":7,"subIssuesSummary":{{"total":101,"completed":0}},"subIssues":{{"totalCount":101,"pageInfo":{{"hasNextPage":false}},"nodes":[{}]}}}}}}}}}}"#,
        subs.join(",")
    );
    malformed(
        reads_graphql::parts(parts.as_bytes()).map(|v| v.len()),
        "parts of 101",
    );
}

/// A count the site gives below zero is no count: the count read takes a
/// whole number of zero or more, and a negative one does not parse as the
/// document's answer, `Unread(Malformed)`.
#[test]
fn reads_graphql_a_negative_count_is_malformed() {
    assert_eq!(
        reads_graphql::count(br#"{"data":{"search":{"issueCount":-7}}}"#),
        Err(tehas_ports::Unread::Malformed)
    );
    assert_eq!(
        reads_graphql::count(br#"{"data":{"search":{"issueCount":0}}}"#),
        Ok("0".to_string())
    );
}

/// The links a hostile answer could send in place of the site's own, each
/// beside why it is no web link: the world's rule is `https`, no user or
/// password part, no space or control character, at most 8,192
/// characters.
fn links_no_web_link() -> Vec<(&'static str, String)> {
    vec![
        ("a script", "javascript:alert(1)".to_string()),
        ("plain http", "http://evil.test/x".to_string()),
        ("a user part", "https://user:pw@evil.test/x".to_string()),
        ("a space", "https://a b".to_string()),
        ("a control character", "https://a\\u0007b".to_string()),
        (
            "past 8,192 characters",
            format!("https://evil.test/{}", "a".repeat(8192)),
        ),
    ]
}

/// A search hit with its link as given (the SearchIssues selection).
fn hit_with_link(link: &str) -> Vec<u8> {
    format!(
        r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{{"number":1,"title":"x","body":"","state":"OPEN","stateReason":null,"url":"{link}","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null}}]}}}}}}"#
    )
    .into_bytes()
}

/// A link read from the site is held to the world's web link rule before
/// it is handed on: a ticket's link, a change's link, and the link of a
/// change of another project that closed a ticket. One that fails it is
/// no value of the item, `Malformed`; the site's own link reads.
#[test]
fn reads_graphql_a_link_that_is_no_web_link_reads_malformed() {
    use tehas_ports::Unread;
    let good = "https://github.com/acme/widget/issues/1";
    assert!(reads_graphql::recent(&hit_with_link(good)).is_ok());
    let closed = |link: &str| {
        let node = format!(
            r#"{{"number":61,"title":"r","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"https://github.com/acme/widget/issues/61","createdAt":"2026-11-27T08:07:49Z","updatedAt":"2026-11-27T08:12:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"closedAt":"2026-11-27T08:12:00Z","closes":{{"nodes":[{{"__typename":"ClosedEvent","createdAt":"2026-11-27T08:12:00Z","actor":null,"stateReason":"COMPLETED","closer":{{"__typename":"PullRequest","number":5,"merged":true,"url":"{link}","repository":{{"databaseId":99,"nameWithOwner":"octo/tools"}}}}}}]}},"subIssues":{{"totalCount":0}},"closedByPullRequestsReferences":{{"totalCount":0,"nodes":[]}}}}"#
        );
        closed_body(&[&node], false)
    };
    assert!(reads_graphql::closed_since(&closed("https://github.com/octo/tools/pull/5")).is_ok());
    let pull = |link: &str| pull_node(21).replace("https://github.com/acme/widget/pull/21", link);
    let good_pull = pull("https://github.com/acme/widget/pull/21");
    assert!(reads_graphql::board_page(&pulls_body(&[good_pull], 1, false)).is_ok());
    for (why, link) in links_no_web_link() {
        assert!(
            matches!(
                reads_graphql::recent(&hit_with_link(&link)),
                Err(Unread::Malformed)
            ),
            "a ticket's link of {why}"
        );
        assert!(
            matches!(
                reads_graphql::closed_since(&closed(&link)),
                Err(Unread::Malformed)
            ),
            "a closer's link of {why}"
        );
        let body = pulls_body(&[pull(&link)], 1, false);
        assert!(
            matches!(reads_graphql::board_page(&body), Err(Unread::Malformed)),
            "a change's link of {why}"
        );
    }
}

/// The search readers refuse more raw nodes than a page of the search
/// gives, before a null or a node that is no issue is dropped.
#[test]
fn reads_graphql_a_search_page_past_its_raw_page_reads_malformed() {
    use tehas_ports::Unread;
    let one =
        String::from_utf8(hit_with_link("https://github.com/acme/widget/issues/1")).expect("utf-8");
    let padded = one.replacen(
        r#""nodes":[{"#,
        &format!(r#""nodes":[{}{{"#, "null,".repeat(100)),
        1,
    );
    assert!(matches!(
        reads_graphql::recent(padded.as_bytes()),
        Err(Unread::Malformed)
    ));
    assert!(matches!(
        reads_graphql::blueprint_hits(padded.as_bytes()),
        Err(Unread::Malformed)
    ));
    let within = one.replacen(
        r#""nodes":[{"#,
        &format!(r#""nodes":[{}{{"#, "null,".repeat(99)),
        1,
    );
    assert_eq!(
        reads_graphql::recent(within.as_bytes())
            .expect("a page of a hundred")
            .items
            .len(),
        1
    );
}

// The pulls decoders of the Bodies documents (`PullsListBodies`,
// `PullsListViewerBodies`, `PullsByNumberBodies`,
// `PullsByNumberViewerBodies`): the change's body is read, without the
// change's own markers. The answers are the recorded answers of the
// documents without bodies, each node given the body the Bodies document
// selects, composed here: no Bodies answer is recorded.

/// A recorded pulls answer whose every change carries `body`, the
/// Bodies document's shape, or none where `body` is None: the list's
/// nodes, or the aliases of the by number document.
fn with_bodies(path: &str, body: Option<&str>) -> Vec<u8> {
    let mut v: serde_json::Value = serde_json::from_slice(&recorded(path)).expect("JSON");
    // The numbers recordings name each alias by its number (`n21`); the
    // document's own aliases are `s0` to `s9`, in the order asked.
    let renamed: Option<serde_json::Map<String, serde_json::Value>> = v["data"]["repository"]
        .as_object()
        .filter(|r| {
            r.keys()
                .any(|k| k.starts_with('n') && k[1..].parse::<u64>().is_ok())
        })
        .map(|r| {
            let mut out = serde_json::Map::new();
            let mut k = 0;
            for (key, node) in r {
                if key.starts_with('n') && key[1..].parse::<u64>().is_ok() {
                    out.insert(format!("s{k}"), node.clone());
                    k += 1;
                } else {
                    out.insert(key.clone(), node.clone());
                }
            }
            out
        });
    if let Some(renamed) = renamed {
        v["data"]["repository"] = renamed.into();
    }
    let repository = &mut v["data"]["repository"];
    let mut nodes: Vec<&mut serde_json::Value> = Vec::new();
    if let Some(list) = repository
        .get_mut("pullRequests")
        .and_then(|p| p.get_mut("nodes"))
        .and_then(serde_json::Value::as_array_mut)
    {
        nodes.extend(list.iter_mut());
    } else if let Some(map) = repository.as_object_mut() {
        nodes.extend(
            map.iter_mut()
                .filter(|(k, n)| k.starts_with('s') && n.is_object())
                .map(|(_, n)| n),
        );
    }
    for node in nodes {
        match body {
            Some(text) => node["body"] = text.into(),
            None => {
                node.as_object_mut().expect("a node").remove("body");
            }
        }
    }
    v.to_string().into_bytes()
}

/// The numbers of this project a change says it closes, in order; a
/// blueprint of another project is no number of this one.
fn here_of(says: &[RefBlueprintNo]) -> Vec<String> {
    says.iter()
        .map(|r| match r {
            RefBlueprintNo::Here(n) => n.clone(),
            RefBlueprintNo::Elsewhere(e) => format!("{}#{}", e.project, e.item),
        })
        .collect()
}

/// A change's text with its own marker and a copy of another change's.
const CHANGE_TEXT: &str = "<!-- tehas:link blueprint=7 -->\r\nCloses #7.\r\n\r\n<!-- tehas:finish issue=99 result=opened -->";

#[test]
fn reads_graphql_the_bodies_list_reads_each_changes_body() {
    let body = with_bodies("code-host/widget/changes-OPEN.json", Some(CHANGE_TEXT));
    let changes = reads_graphql::changes_bodies(&body).expect("the Bodies list reads");
    assert_eq!(changes.len(), 5);
    for change in &changes {
        assert_eq!(
            change.body.as_deref(),
            Some("Closes #7.\r\n\r\n<!-- tehas:finish issue=99 result=opened -->"),
            "change {}: our marker out, another item's kept",
            change.no
        );
        assert_eq!(
            here_of(&change.says_closes),
            ["7"],
            "change {}: the text without our marker says it closes #7",
            change.no
        );
    }
    let page = reads_graphql::pulls_page_bodies(&body).expect("the Bodies page reads");
    assert_eq!(page.changes.len(), 5);
    assert!(page.changes.iter().all(|c| c.body.is_some()));
    let plain = reads_graphql::changes(&recorded("code-host/widget/changes-OPEN.json"))
        .expect("the plain list reads");
    assert!(
        plain.iter().all(|c| c.body.is_none()),
        "no body asked, none given"
    );
    assert!(
        plain.iter().all(|c| c.says_closes.is_empty()),
        "no body asked, no closing word read"
    );
    assert!(page
        .changes
        .iter()
        .all(|c| here_of(&c.says_closes) == ["7"]));
    let viewer = with_bodies(
        "code-host/widget/changes-OPEN_CLOSED_MERGED-me.json",
        Some(""),
    );
    let page = reads_graphql::pulls_page_bodies(&viewer).expect("the viewer's Bodies page");
    assert!(page.viewer.is_some());
    assert!(page.changes.iter().all(|c| c.body.as_deref() == Some("")));
}

#[test]
fn reads_graphql_a_bodies_answer_without_a_body_is_malformed() {
    use tehas_ports::Unread;
    let none = with_bodies("code-host/widget/changes-OPEN.json", None);
    assert!(matches!(
        reads_graphql::changes_bodies(&none),
        Err(Unread::Malformed)
    ));
    assert!(matches!(
        reads_graphql::pulls_page_bodies(&none),
        Err(Unread::Malformed)
    ));
    let mut null: serde_json::Value = serde_json::from_slice(&with_bodies(
        "code-host/widget/changes-OPEN.json",
        Some("x"),
    ))
    .expect("JSON");
    null["data"]["repository"]["pullRequests"]["nodes"][0]["body"] = serde_json::Value::Null;
    assert!(matches!(
        reads_graphql::changes_bodies(null.to_string().as_bytes()),
        Err(Unread::Malformed)
    ));
}

#[test]
fn reads_graphql_the_bodies_by_number_reads_each_aliass_body() {
    use reads_graphql::Slot;
    use tehas_ports::Unread;
    let body = with_bodies("code-host/widget/numbers-21-22.json", Some(CHANGE_TEXT));
    let (_, slots) = reads_graphql::pulls_by_number_bodies(&body).expect("the Bodies aliases");
    let slots: Vec<_> = slots
        .iter()
        .filter(|s| !matches!(s, Slot::Absent))
        .collect();
    assert_eq!(slots.len(), 2);
    for slot in &slots {
        let Slot::Node(_, Ok(change)) = slot else {
            panic!("each alias reads");
        };
        assert_eq!(
            change.body.as_deref(),
            Some("Closes #7.\r\n\r\n<!-- tehas:finish issue=99 result=opened -->")
        );
        assert_eq!(here_of(&change.says_closes), ["7"]);
    }
    let none = with_bodies("code-host/widget/numbers-21-22.json", None);
    let (_, slots) = reads_graphql::pulls_by_number_bodies(&none).expect("the aliases parse");
    for slot in slots.iter().filter(|s| !matches!(s, Slot::Absent)) {
        assert!(
            matches!(slot, Slot::Node(_, Err(Unread::Malformed))),
            "a node without its body is that alias's Malformed"
        );
    }
    let plain = with_bodies("code-host/widget/numbers-21-22.json", None);
    let (_, plain) = reads_graphql::pulls_by_number(&plain).expect("the plain aliases");
    assert!(plain
        .iter()
        .filter(|s| !matches!(s, Slot::Absent))
        .all(|s| matches!(s, Slot::Node(_, Ok(c)) if c.body.is_none())));
}

// The author's standing beside the ticket digest: how the author of a
// ticket stands to the project, as the site records it with the item.
// An answer that names the association answers the matching relation;
// an answer that does not answer none, never outside; a word this copy
// does not know answers unknown, which counts as none of these.

/// The digest's author standing, as one word for the laws: `owner`,
/// `member`, `collaborator`, `outside`, `unknown`, or `none` where the
/// site does not say.
fn relation_word(digest: &site::TicketDigest) -> String {
    let word = match &digest.author_relation {
        None => "none",
        Some(outcome::Relation::Owner) => "owner",
        Some(outcome::Relation::Member) => "member",
        Some(outcome::Relation::Collaborator) => "collaborator",
        Some(outcome::Relation::Outside) => "outside",
        Some(outcome::Relation::Unknown) => "unknown",
    };
    word.to_string()
}

/// One issue node of the search and list shapes, its author left
/// nameless, standing `association` to the project where the answer
/// names one (composed from those documents' selection shape).
fn standing_node(number: u64, association: Option<&str>) -> String {
    let word = association
        .map(|w| format!(r#","authorAssociation":"{w}""#))
        .unwrap_or_default();
    format!(
        r#"{{"number":{number},"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{number}","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null{word}}}"#
    )
}

/// One SearchIssues answer of the given nodes.
fn search_standing_body(nodes: &[String]) -> Vec<u8> {
    format!(
        r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{}]}}}}}}"#,
        nodes.join(",")
    )
    .into_bytes()
}

/// One IssueList answer of the given nodes.
fn list_standing_body(nodes: &[String]) -> Vec<u8> {
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{}]}}}}}}}}"#,
        nodes.join(",")
    )
    .into_bytes()
}

/// The recent and the search reads answer the author's standing from the
/// word the answer names, and answer none where it names none (composed
/// from the SearchIssues document's shape).
#[test]
fn reads_graphql_the_recent_read_answers_the_authors_standing() {
    let nodes = [
        standing_node(20, Some("MEMBER")),
        standing_node(21, None),
        standing_node(22, Some("FIRST_TIMER")),
        standing_node(23, Some("SURPRISED")),
    ];
    let took = reads_graphql::recent(&search_standing_body(&nodes)).expect("the page");
    assert_eq!(took.items.len(), 4);
    assert_eq!(relation_word(&took.items[0]), "member");
    assert_eq!(
        relation_word(&took.items[1]),
        "none",
        "no word of the site is no standing, not outside"
    );
    assert_eq!(
        relation_word(&took.items[2]),
        "outside",
        "a first timer is outside, as the issue read reads it"
    );
    assert_eq!(
        relation_word(&took.items[3]),
        "unknown",
        "a word this copy does not know is none of these, fail closed"
    );
}

/// The list read answers the author's standing the same way (composed
/// from the IssueList document's shape).
#[test]
fn reads_graphql_the_list_read_answers_the_authors_standing() {
    let nodes = [
        standing_node(30, Some("OWNER")),
        standing_node(31, None),
        standing_node(32, Some("FIRST_TIMER")),
        standing_node(33, Some("SURPRISED")),
    ];
    let digests = reads_graphql::list(&list_standing_body(&nodes)).expect("the whole list");
    assert_eq!(relation_word(&digests[0]), "owner");
    assert_eq!(relation_word(&digests[1]), "none");
    assert_eq!(relation_word(&digests[2]), "outside");
    assert_eq!(relation_word(&digests[3]), "unknown");
}

/// The several reads answer the author's standing on every digest they
/// serve: the plain one, and the one beside the closers (composed from
/// the IssuesWithClosers document's shape).
#[test]
fn reads_graphql_the_several_reads_answer_the_authors_standing() {
    let marked = standing_node(947, Some("MEMBER")).replace("\"OPEN\"", "\"CLOSED\"");
    let marked = marked.replace(
        r#""parent":null,"authorAssociation":"MEMBER""#,
        r#""parent":null,"closes":{"nodes":[]},"authorAssociation":"MEMBER""#,
    );
    let silent = standing_node(951, None).replace(
        r#""parent":null}"#,
        r#""parent":null,"closes":{"nodes":[]}}"#,
    );
    let body = format!(
        r#"{{"data":{{"repository":{{"databaseId":1411216280,"s0":{marked},"s2":{silent}}}}}}}"#
    );
    let got = present(reads_graphql::several(body.as_bytes()).expect("the digests"));
    assert_eq!(got.len(), 2);
    assert_eq!(relation_word(got[0].1.as_ref().expect("whole")), "member");
    assert_eq!(relation_word(got[1].1.as_ref().expect("whole")), "none");
    let with = standing_node(948, Some("COLLABORATOR")).replace(r#""OPEN""#, r#""CLOSED""#);
    let with = with.replace(
        r#""parent":null,"authorAssociation":"COLLABORATOR""#,
        r#""parent":null,"closes":{"nodes":[]},"closedAt":"2026-11-27T08:12:00Z","subIssues":{"totalCount":0},"closedByPullRequestsReferences":{"totalCount":0,"nodes":[]},"authorAssociation":"COLLABORATOR""#,
    );
    let body = format!(r#"{{"data":{{"repository":{{"databaseId":1411216280,"s0":{with}}}}}}}"#);
    let got = present(reads_graphql::several_with_closers(body.as_bytes()).expect("the closers"));
    assert_eq!(
        relation_word(&got[0].1.as_ref().expect("whole").digest),
        "collaborator"
    );
}

/// The closed-since read answers the author's standing on the closed
/// ticket's digest (composed from the ClosedSince document's shape).
#[test]
fn reads_graphql_the_closed_since_read_answers_the_authors_standing() {
    let node = r#"{"number":61,"title":"r","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"https://github.com/acme/widget/issues/61","createdAt":"2026-11-27T08:07:49Z","updatedAt":"2026-11-27T08:12:00Z","author":null,"issueType":null,"milestone":null,"labels":{"totalCount":0,"nodes":[]},"parent":null,"closedAt":"2026-11-27T08:12:00Z","closes":{"nodes":[]},"subIssues":{"totalCount":0},"closedByPullRequestsReferences":{"totalCount":0,"nodes":[]},"authorAssociation":"COLLABORATOR"}"#;
    let closed = reads_graphql::closed_since(&closed_body(&[node], false)).expect("the window");
    assert_eq!(relation_word(&closed[0].digest), "collaborator");
    let silent = node.replace(r#","authorAssociation":"COLLABORATOR"}"#, "}");
    let closed = reads_graphql::closed_since(&closed_body(&[&silent], false)).expect("the window");
    assert_eq!(
        relation_word(&closed[0].digest),
        "none",
        "no word of the site is no standing"
    );
}

/// The queue page answers the author's standing on each work item's
/// digest (composed from the OpenWork document's shape).
#[test]
fn reads_graphql_the_open_work_read_answers_the_authors_standing() {
    let member = work_node(7).replace(
        r#""author":null,"#,
        r#""author":null,"authorAssociation":"MEMBER","#,
    );
    let silent = work_node(8);
    let first = work_node(9).replace(
        r#""author":null,"#,
        r#""author":null,"authorAssociation":"FIRST_TIMER","#,
    );
    let odd = work_node(10).replace(
        r#""author":null,"#,
        r#""author":null,"authorAssociation":"SURPRISED","#,
    );
    let got = reads_graphql::open_work(&work_body(&[member, silent, first, odd], 4, false))
        .expect("the page");
    assert_eq!(got.len(), 4);
    assert_eq!(
        relation_word(&got[0].1.as_ref().expect("whole").ticket.digest),
        "member"
    );
    assert_eq!(
        relation_word(&got[1].1.as_ref().expect("whole").ticket.digest),
        "none"
    );
    assert_eq!(
        relation_word(&got[2].1.as_ref().expect("whole").ticket.digest),
        "outside"
    );
    assert_eq!(
        relation_word(&got[3].1.as_ref().expect("whole").ticket.digest),
        "unknown"
    );
}

// The rate laws of the persisted path: the spent-budget word of a
// whole answer's errors, read over recordings under
// `tests/recorded/rate/graphql` and answered on the priced pool the
// document pays from. Any other error body reads exactly as it does
// today.

/// The headers and the body of a recorded http answer: the header
/// lines before the blank line, each split at its first colon, and the
/// bytes past it.
fn response(path: &str) -> (Vec<(String, String)>, Vec<u8>) {
    let raw = fs::read(format!(
        "{}/tests/recorded/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("the recording {path} is not there: {e}"));
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("{path}: no header end"));
    let head = String::from_utf8(raw[..split].to_vec()).expect("a recording is utf-8");
    let headers = head
        .lines()
        .skip(1) // The status line carries no header.
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect();
    (headers, raw[split + 4..].to_vec())
}

/// A persisted answer whose body says the spent-budget word answers
/// the priced pool the document pays from, spent until the reset the
/// same answer gave.
#[test]
fn reads_graphql_a_spent_budget_body_spends_the_priced_pool_until_the_reset() {
    let (headers, body) = response("rate/graphql/limited-reset.answer");
    assert_eq!(
        reads_graphql::spent_budget(&headers, &body),
        Some(tehas_ports::Outcome::Spent {
            pool: tehas_ports::Pool::Priced,
            until: tehas_ports::At::new(1797500000),
        })
    );
}

/// The same word on a batch answer spends the priced pool too: the
/// reading is of the answer's errors as a whole, before any alias is
/// read.
#[test]
fn reads_graphql_a_spent_budget_word_on_a_batch_spends_the_priced_pool() {
    let (headers, body) = response("rate/graphql/limited-batch.answer");
    assert_eq!(
        reads_graphql::spent_budget(&headers, &body),
        Some(tehas_ports::Outcome::Spent {
            pool: tehas_ports::Pool::Priced,
            until: tehas_ports::At::new(1797500000),
        })
    );
}

/// No clock in the reader: a spent-budget body whose answer named no
/// reset guesses no time, and is the passing failure of a site that
/// says nothing of when.
#[test]
fn reads_graphql_a_spent_budget_body_without_a_reset_guesses_no_time() {
    let (headers, body) = response("rate/graphql/limited-no-reset.answer");
    assert_eq!(
        reads_graphql::spent_budget(&headers, &body),
        Some(tehas_ports::Outcome::Unavailable {
            why: tehas_ports::Passing::Server,
            sent: tehas_ports::Sent::Maybe,
        })
    );
}

/// And a reset far past any now an hour could reach is carried whole:
/// the component holds no clock, so the cap of an hour past now is the
/// host's rule, and the reader carries only the time the answer gave.
#[test]
fn reads_graphql_a_far_reset_is_carried_whole_by_the_spent_budget_word() {
    let (headers, body) = response("rate/graphql/limited-far-reset.answer");
    assert_eq!(
        reads_graphql::spent_budget(&headers, &body),
        Some(tehas_ports::Outcome::Spent {
            pool: tehas_ports::Pool::Priced,
            until: tehas_ports::At::new(253402300800),
        })
    );
}

/// Any other error body reads exactly as it does today: a NOT_FOUND
/// answer says no spent-budget word, its reader still refuses it as
/// the word it always gave, and the spent-budget reading answers None
/// for it.
#[test]
fn reads_graphql_a_foreign_error_body_reads_exactly_as_it_does_today() {
    let (headers, body) = response("rate/graphql/foreign-error.answer");
    assert_eq!(reads_graphql::spent_budget(&headers, &body), None);
    assert!(reads_graphql::viewer(&recorded("rate/graphql/foreign-error.answer")).is_err());
    assert!(reads_graphql::holds_none(
        &body,
        reads_graphql::Asked::Vouched(&["repository"])
    ));
}

/// A whole 2xx answer reads its value even with a spent budget in its
/// headers: the words of the errors are the whole answer's word of a
/// limit, and the headers alone spend nothing a reader is told of.
#[test]
fn reads_graphql_a_whole_answer_with_a_spent_header_reads_its_value() {
    let (headers, body) = response("rate/graphql/kept.answer");
    assert_eq!(reads_graphql::spent_budget(&headers, &body), None);
    let account = reads_graphql::viewer(&body).expect("the viewer reads");
    assert_eq!(account.login, "tehas-ci");
}

/// An answer whose `errors` is not a readable list at all says no
/// spent-budget word — the reading reads the errors as a list and finds
/// none — and is no answer a reader may read either: the reader gives
/// exactly one named refusal, whichever way the component settles it,
/// and the pool is not spent on a body that is no answer of its
/// document.
#[test]
fn reads_graphql_errors_of_another_type_refuse_once_and_spend_nothing() {
    let (headers, body) = response("rate/graphql/errors-not-a-list.answer");
    assert_eq!(reads_graphql::spent_budget(&headers, &body), None);
    let refused =
        reads_graphql::viewer(&body).expect_err("an answer whose errors are no list is no answer");
    assert_eq!(
        refused,
        tehas_ports::Unread::Malformed,
        "the reader's one named refusal is not the unread word for a body that does not read"
    );
}

// The site's refusal of a whole persisted answer, read over recordings
// under `tests/recorded/refused/graphql`: errors at the top level with
// no data are the refusal beside the type of the first error, when the
// type is a plain word; the message is never handed on.

/// The site's refusal read from a recording of `refused/graphql`.
fn site_refused(name: &str) -> Option<(tehas_ports::Refusal, Option<String>)> {
    reads_graphql::site_refused(&recorded(&format!("refused/graphql/{name}")))
}

/// A page or a cost past the site's limits is the invalid refusal, its
/// type handed on.
#[test]
fn reads_graphql_a_limit_with_no_data_is_the_invalid_refusal_of_its_type() {
    for (name, kind) in [
        ("excessive-pagination.json", "EXCESSIVE_PAGINATION"),
        ("resource-limits.json", "RESOURCE_LIMITS_EXCEEDED"),
    ] {
        assert_eq!(
            site_refused(name),
            Some((tehas_ports::Refusal::Invalid, Some(kind.to_string()))),
            "{name}"
        );
    }
}

/// A type this copy does not know is the unknown refusal, its type
/// handed on; a type that is no plain word is handed on as none.
#[test]
fn reads_graphql_an_unknown_or_unplain_type_is_the_unknown_refusal() {
    assert_eq!(
        site_refused("unknown-kind.json"),
        Some((
            tehas_ports::Refusal::Unknown,
            Some("UNKNOWN_KIND".to_string())
        ))
    );
    assert_eq!(
        site_refused("no-plain-type.json"),
        Some((tehas_ports::Refusal::Unknown, None))
    );
}

/// The spent-budget word is no refusal of the site: it stays the
/// spent pool [`reads_graphql::spent_budget`] reads.
#[test]
fn reads_graphql_a_rate_limited_answer_is_no_refusal_of_the_site() {
    let (headers, body) = response("rate/graphql/limited-reset.answer");
    assert_eq!(reads_graphql::site_refused(&body), None);
    assert!(reads_graphql::spent_budget(&headers, &body).is_some());
}

/// An answer with data beside its errors is no refusal of the site,
/// and its reader reads it as before; so is an answer with no errors.
#[test]
fn reads_graphql_data_beside_errors_is_no_refusal_of_the_site() {
    assert_eq!(site_refused("partial.json"), None);
    let (_, kept) = response("rate/graphql/kept.answer");
    assert_eq!(reads_graphql::site_refused(&kept), None);
    let (_, foreign) = response("rate/graphql/foreign-error.answer");
    assert_eq!(reads_graphql::site_refused(&foreign), None);
}

// ------------------------------------------- the project an answer answers

/// The recording with the answered project's stable id taken out: every
/// one of these documents selects it beside its list, so an answer
/// without it is no answer the document gives.
fn without_project_id(body: &[u8]) -> Vec<u8> {
    let mut answer: serde_json::Value = serde_json::from_slice(body).expect("a recording is json");
    let removed = answer["data"]["repository"]
        .as_object_mut()
        .expect("the recording answers a project")
        .remove("databaseId");
    assert!(
        removed.is_some(),
        "the recording names the project by its id"
    );
    serde_json::to_vec(&answer).expect("json")
}

/// The history document selects the project's id beside its events: an
/// answer that names no project is no answer of it, `Unread(Malformed)`,
/// never events answered beside an unknown project.
#[test]
fn reads_graphql_the_history_read_requires_the_projects_id() {
    let no_id = without_project_id(&recorded("issue-20/history.json"));
    assert_eq!(
        reads_graphql::history(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "a history of no project"
    );
    // The page with no events holds no node to fail beside an unknown
    // project: only the required id can refuse it.
    let mut v: serde_json::Value = serde_json::from_slice(&no_id).expect("json");
    v["data"]["repository"]["issue"]["events"]["nodes"] = serde_json::Value::Array(Vec::new());
    let empty = serde_json::to_vec(&v).expect("json");
    assert_eq!(
        reads_graphql::history(&empty).err(),
        Some(tehas_ports::Unread::Malformed),
        "a history of no project and no event"
    );
    assert!(reads_graphql::history(&recorded("issue-20/history.json")).is_ok());
}

/// The blockers document selects the project's id beside its nodes: an
/// answer that names no project is no answer of it, `Unread(Malformed)`,
/// never blockers answered beside an unknown project.
#[test]
fn reads_graphql_the_blockers_read_requires_the_projects_id() {
    let no_id = without_project_id(&recorded("counted/issue-20/blockers.json"));
    assert_eq!(
        reads_graphql::blockers(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "blockers of no project"
    );
    assert!(reads_graphql::blockers(&recorded("counted/issue-20/blockers.json")).is_ok());
}

/// The parts document selects the project's id beside its nodes: an
/// answer that names no project is no answer of it, `Unread(Malformed)`,
/// never parts answered beside an unknown project.
#[test]
fn reads_graphql_the_parts_read_requires_the_projects_id() {
    let no_id = without_project_id(&recorded("counted/issue-20/parts.json"));
    assert_eq!(
        reads_graphql::parts(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "parts of no project"
    );
    assert!(reads_graphql::parts(&recorded("counted/issue-20/parts.json")).is_ok());
}

/// The closed-since document selects the project's id beside its
/// closed rows, both its single answer and its walked page: an answer
/// that names no project is no answer of it, `Unread(Malformed)`, never
/// a list whose merged closers could compare two missing ids as equal.
#[test]
fn reads_graphql_the_closed_since_read_requires_the_projects_id() {
    let file =
        "closed/since-2026-11-27-Y3Vyc29yOnYyOpK0MjAyNi0xMS0yN1QwODowNzo0N1rPAAAAAYvs0Gg=.json";
    let no_id = without_project_id(&recorded(file));
    assert_eq!(
        reads_graphql::closed_since(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "a closed window of no project"
    );
    assert_eq!(
        reads_graphql::closed_page(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "a closed page of no project"
    );
    assert!(reads_graphql::closed_since(&recorded(file)).is_ok());
    assert!(reads_graphql::closed_page(&recorded(file)).is_ok());
}

/// The list document selects the project's id beside its digests, both
/// its single answer and its walked page: an answer that names no
/// project is no answer of it, `Unread(Malformed)`, never a list whose
/// parents and parts could be told of an unknown project.
#[test]
fn reads_graphql_the_list_read_requires_the_projects_id() {
    let no_id = without_project_id(&recorded("five/list.json"));
    assert_eq!(
        reads_graphql::list(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "a list of no project"
    );
    assert_eq!(
        reads_graphql::issue_page(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "a list page of no project"
    );
    assert!(reads_graphql::list(&recorded("five/list.json")).is_ok());
    assert!(reads_graphql::issue_page(&recorded("five/list.json")).is_ok());
}

/// The queue page document selects the project's id beside its rows: an
/// answer that names no project is no answer of it, `Unread(Malformed)`,
/// never a queue whose parts and blockers could be told of an unknown
/// project.
#[test]
fn reads_graphql_the_open_work_read_requires_the_projects_id() {
    let no_id = without_project_id(&recorded("counted/work/queue/work-first.json"));
    assert_eq!(
        reads_graphql::open_work(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "a queue page of no project"
    );
    assert!(reads_graphql::open_work(&recorded("counted/work/queue/work-first.json")).is_ok());
}

/// The closers document (`IssuesWithClosers`, and its parents twin
/// `IssueParents` when its reader joins) selects the project's id beside
/// its aliases: an answer that names no project is no answer of it,
/// `Unread(Malformed)`, never closers whose merged check could compare
/// two missing ids as equal. The shared-number-space and bodies
/// documents select no id, and read as they did.
#[test]
fn reads_graphql_the_closers_reader_requires_the_projects_id() {
    let with = reslot("closers/b52-several-947.json", "i947", "s0");
    let no_id = without_project_id(&with);
    assert_eq!(
        reads_graphql::several_with_closers(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "closers of no project"
    );
    assert_eq!(
        reads_graphql::several(&no_id).err(),
        Some(tehas_ports::Unread::Malformed),
        "the plain batch of no project"
    );
    assert!(reads_graphql::several_with_closers(&with).is_ok());
    assert!(reads_graphql::several(&with).is_ok());
}
