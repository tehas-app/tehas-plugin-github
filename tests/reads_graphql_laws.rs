//! The laws of the typed readers of the served graphql reads: each
//! read decodes its recorded answer into the port's value, an answer
//! that is not whole answers None, and the honest None (no such
//! branch) reads as Some(None). The recordings live under
//! `tests/recorded/`; bodies a document has no recording for are
//! composed from the document's own selection shape and named so.
//!
//! The world's records carry no equality of their own, so the
//! assertions compare each field by hand, and a check's status and the
//! overall word are read back as plain words.

use std::fs;

use github_adapter::bindings::exports::tehas::adapter::site::{Realm, Tag, TookTag};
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
        assert!(reads_graphql::viewer(body).is_none(), "viewer");
        assert!(reads_graphql::branch(body).is_none(), "branch");
        assert!(reads_graphql::one_tag(body).is_none(), "one_tag");
        assert!(reads_graphql::tags(body).is_none(), "tags");
        assert!(reads_graphql::recent_tags(body).is_none(), "recent_tags");
        assert!(reads_graphql::checks(body).is_none(), "checks");
        assert!(
            reads_graphql::branch_checks(body).is_none(),
            "branch_checks"
        );
        assert!(reads_graphql::facts(body).is_none(), "facts");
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
    assert!(reads_graphql::viewer(&recorded("identity/me-no-id.json")).is_none());
    assert!(reads_graphql::viewer(&recorded("identity/me-limited.json")).is_none());
    assert!(reads_graphql::viewer(&recorded("identity/me-error.json")).is_none());
    assert!(reads_graphql::viewer(&recorded("identity/me-cut.json")).is_none());
    assert!(reads_graphql::viewer(br#"{"data":{}}"#).is_none());
    assert!(reads_graphql::viewer(br#"{"data":{"viewer":{"databaseId":9}}}"#).is_none());
    assert!(reads_graphql::viewer(br#"{"data":{"viewer":{"login":"","databaseId":9}}}"#).is_none());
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
            Some(Some("761ea6d6915b74b5479e29e25019d4d9f09e58c7".to_string())),
            "{file}"
        );
    }
}

/// The honest None: a ref the site holds not reads Some(None).
#[test]
fn reads_graphql_a_branch_the_site_holds_not_reads_some_none() {
    assert_eq!(
        reads_graphql::branch(&recorded("activity/live/branch-no-such-branch-here.json")),
        Some(None)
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
        assert!(reads_graphql::branch(&recorded(file)).is_none(), "{file}");
    }
    assert!(reads_graphql::branch(br#"{"data":{"repository":{}}}"#).is_none());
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
            Some(commit.to_string()),
            "{file}"
        );
    }
}

/// The one tag refusal: a ref the site holds not, and an answer that
/// is none.
#[test]
fn reads_graphql_the_one_tag_read_refuses_a_ref_that_is_not_there() {
    assert!(reads_graphql::one_tag(&recorded("releases/fixture/ref-v8.json")).is_none());
    assert!(reads_graphql::one_tag(br#"{"data":{"repository":{"ref":{}}}}"#).is_none());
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

/// A tags window the one answer cannot vouch whole is no answer: the
/// page info saying more follows, and a count not its nodes (composed
/// from the Tags document's selection shape).
#[test]
fn reads_graphql_a_tags_window_that_may_be_cut_answers_none() {
    let cut = br#"{"data":{"repository":{"refs":{"totalCount":5,"pageInfo":{"hasNextPage":true,"endCursor":"NA"},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}}]}}}}"#;
    assert!(reads_graphql::tags(cut).is_none());
    let short = br#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}}]}}}}"#;
    assert!(reads_graphql::tags(short).is_none());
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
    assert!(reads_graphql::recent_tags(no_cursor).is_none());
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
    assert!(reads_graphql::checks(&body).is_none());
    assert!(reads_graphql::branch_checks(&body).is_some_and(|inner| inner.is_none()));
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
    assert!(reads_graphql::checks(short_count).is_none());
    let bad_start = br#"{"data":{"repository":{"ref":{"name":"main","prefix":"refs/heads/","target":{"__typename":"Commit","oid":"aaaaaaa","checkSuites":{"totalCount":1,"nodes":[{"databaseId":1,"app":{"databaseId":15368,"slug":"github-actions"},"workflowRun":{"event":"push","workflow":{"databaseId":7}},"checkRuns":{"totalCount":1,"nodes":[{"databaseId":11,"name":"build","status":"COMPLETED","conclusion":"SUCCESS","startedAt":"yesterday"}]}}]},"status":{"contexts":[]}}}}}}"#;
    assert!(reads_graphql::checks(bad_start).is_none());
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
    assert!(reads_graphql::facts(br#"{"data":{"repository":null}}"#).is_none());
    assert!(reads_graphql::facts(br#"{"data":{"repository":{"nameWithOwner":"a/b"}}}"#).is_none());
}
