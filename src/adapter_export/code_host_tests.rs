use super::recorded_transport::{answer_of, Form};
use super::tests::{
    answered, answering, change_by, closing, full_pages, links_asked, links_site, listed,
    many_labels, many_links, question, refused, sent, served_of, through, Many, MEMBER, OTHER, OWN,
};
use super::*;
use wit_site::GuestCodeHost;

/// The commit these laws ask: forty lowercase hex bytes, the shape
/// the table's own `sha` rule names.
const AT: &str = "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e";

/// A 2xx answer of this body and no header.
fn ok(body: &[u8]) -> Result<transport::Answer, transport::Error> {
    Ok(transport::Answer {
        status: 200,
        headers: Vec::new(),
        body: body.to_vec(),
    })
}

/// The site's denial: a 403 that is no rate limit, which the status
/// table reads as the ports' `Forbidden`.
fn denied() -> Result<transport::Answer, transport::Error> {
    Ok(transport::Answer {
        status: 403,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    })
}

/// The pairs of a call, from readable words.
fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// The paging words every page of these laws carries: a hundred,
/// page one.
fn page_one() -> Vec<(String, String)> {
    pairs(&[("per_page", "100"), ("page", "1")])
}

/// A page of the commit's check runs: each run `(name, status,
/// conclusion)` of a plain App, each in its own suite, and the count
/// the page says it holds.
fn runs_page(total: u64, runs: &[(&str, &str, Option<&str>)]) -> Vec<u8> {
    let runs: Vec<serde_json::Value> = runs
            .iter()
            .enumerate()
            .map(|(i, (name, status, conclusion))| {
                serde_json::json!({"id": i + 1, "app": {"id": 99001}, "check_suite": {"id": 70_000_000 + i}, "name": name, "status": status, "conclusion": conclusion})
            })
            .collect();
    serde_json::to_vec(&serde_json::json!({"total_count": total, "check_runs": runs}))
        .expect("a page")
}

/// A page of the commit's check runs, every one of GitHub Actions,
/// each in its own suite and started at one hour: `(name,
/// conclusion)`, the count the list says it holds.
fn actions_runs_page(total: u64, runs: &[(&str, &str)]) -> Vec<u8> {
    let runs: Vec<serde_json::Value> = runs
            .iter()
            .enumerate()
            .map(|(i, (name, conclusion))| {
                serde_json::json!({"id": i + 1, "name": name, "status": "completed", "conclusion": conclusion,
                    "started_at": "2026-02-01T10:00:00Z", "app": {"id": 15368, "slug": "github-actions"},
                    "check_suite": {"id": 70_000_000 + i}})
            })
            .collect();
    serde_json::to_vec(&serde_json::json!({"total_count": total, "check_runs": runs}))
        .expect("a page")
}

/// A page of the combined status: each context's newest state as
/// `(context, state)`, and the count it says it holds.
fn statuses_page(total: u64, contexts: &[(&str, &str)]) -> Vec<u8> {
    let statuses: Vec<serde_json::Value> = contexts
        .iter()
        .map(|(context, state)| serde_json::json!({"context": context, "state": state}))
        .collect();
    serde_json::to_vec(&serde_json::json!({"total_count": total, "statuses": statuses}))
        .expect("a page")
}

/// The checks answer as plain words: each run's name beside its
/// status as the world writes it, and the overall word last (the
/// world's records answer `Debug` and not `PartialEq`).
fn words(checks: &wit_site::Checks) -> Vec<String> {
    checks
        .runs
        .iter()
        .map(|check| format!("{}:{:?}", check.name, check.status))
        .chain(std::iter::once(format!("overall:{:?}", checks.overall)))
        .collect()
}

/// The world's words of the ports' outcomes these laws hold to.
fn word(outcome: &wit_site::Outcome) -> String {
    format!("{outcome:?}")
}

fn as_unread(why: Unread) -> String {
    word(&crate::bindings::outcome_to_world(Outcome::Unread(why)))
}

fn as_refused(why: Refusal) -> String {
    word(&crate::bindings::outcome_to_world(Outcome::Refused(why)))
}

fn as_forbidden() -> String {
    word(&crate::bindings::outcome_to_world(Outcome::Forbidden))
}

/// The checks of a commit answer through the port folded: every run
/// of the commit (`filter=all`) folded to the newest of each fold
/// beside the newest state of each status context, a context of a
/// run's own name held beside it, and `overall` of all of them. Two
/// requests when no run is GitHub Actions': the runs page first with
/// `filter=all`, the combined status beside it, no workflow read.
#[test]
fn the_checks_of_a_commit_answer_the_runs_and_contexts_folded() {
    let runs = runs_page(
        2,
        &[
            ("build", "completed", Some("success")),
            ("test", "completed", Some("failure")),
        ],
    );
    let statuses = statuses_page(2, &[("build", "pending"), ("ci/legacy", "failure")]);
    let (got, asked) = through(vec![ok(&runs), ok(&statuses)], || {
        CodeHost::default().checks(AT.to_string(), None)
    });
    let got = got.expect("the checks of the commit");
    assert_eq!(
        words(&got),
        [
            "build:CheckStatus::Done(Conclusion::Passed)",
            "test:CheckStatus::Done(Conclusion::Failed)",
            "build:CheckStatus::Running",
            "ci/legacy:CheckStatus::Done(Conclusion::Failed)",
            "overall:Overall::Fail",
        ],
        "the fold holds each run, the status of the runs' name beside it"
    );
    assert_eq!(
        asked.len(),
        2,
        "no workflow read where no run is GitHub Actions'"
    );
    assert_eq!(
        asked[0].path,
        "/repos/{owner}/{repo}/commits/{sha}/check-runs"
    );
    assert_eq!(asked[0].args, pairs(&[("sha", AT)]));
    assert_eq!(
        asked[0].query,
        pairs(&[("filter", "all"), ("per_page", "100"), ("page", "1")])
    );
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/commits/{sha}/status");
    assert_eq!(asked[1].args, pairs(&[("sha", AT)]));
    assert_eq!(asked[1].query, page_one());
}

/// Asked by name, both lists narrow to it: the runs page asked with
/// `check_name` beside the filter and the paging, the statuses page
/// asked with its paging alone and the contexts of the other names
/// dropped from the answer.
#[test]
fn asked_by_name_the_runs_and_the_contexts_narrow_to_that_name() {
    let runs = runs_page(1, &[("build", "completed", Some("success"))]);
    let statuses = statuses_page(2, &[("build", "pending"), ("lint", "failure")]);
    let (got, asked) = through(vec![ok(&runs), ok(&statuses)], || {
        CodeHost::default().checks(AT.to_string(), Some("build".to_string()))
    });
    let got = got.expect("the checks of one name");
    assert_eq!(
        words(&got),
        [
            "build:CheckStatus::Done(Conclusion::Passed)",
            "build:CheckStatus::Running",
            "overall:Overall::Pending",
        ],
        "the lint context's failure is no word of build"
    );
    assert_eq!(
        asked[0].query,
        pairs(&[
            ("filter", "all"),
            ("per_page", "100"),
            ("page", "1"),
            ("check_name", "build"),
        ])
    );
    assert_eq!(
        asked[1].query,
        page_one(),
        "the bound holds every context read; the name narrows the answer here"
    );
}

/// A cut checks read fails the page with its word: a first page
/// whose own count is past the ports' bound is `Unread(Cut)`, and
/// the cut is known from that count alone — the statuses page is
/// never asked once the runs page says it.
#[test]
fn a_cut_checks_read_fails_the_page_with_its_word() {
    let over = u64::from(tehas_ports::ALL_MAX.get()) + 1;
    let runs = runs_page(over, &[("build", "completed", Some("success"))]);
    let (got, asked) = through(vec![ok(&runs)], || {
        CodeHost::default().checks(AT.to_string(), None)
    });
    assert_eq!(
        word(&got.expect_err("a page past the bound is no answer")),
        as_unread(Unread::Cut)
    );
    assert_eq!(
        asked.len(),
        1,
        "the first page's count says the cut; no further page is asked"
    );
}

/// A workflow runs read the site refuses forbids the whole checks
/// read: the runs cannot be folded without the workflows, so the
/// answer is `Forbidden`, never the runs folded without them, never
/// a missing answer; the word the export gives the poll is the
/// reader's, naming the permission an App lacks.
#[test]
fn a_refused_workflow_read_forbids_the_checks_with_its_word_beside_it() {
    let runs = actions_runs_page(1, &[("test", "success")]);
    let statuses = statuses_page(0, &[]);
    let (got, asked) = through(vec![ok(&runs), ok(&statuses), denied()], || {
        CodeHost::default().checks(AT.to_string(), None)
    });
    assert_eq!(
        word(&got.expect_err("the refusal passes on")),
        as_forbidden()
    );
    assert_eq!(asked.len(), 3, "runs, statuses, then the one workflow read");
    assert_eq!(asked[2].path, "/repos/{owner}/{repo}/actions/runs");
    assert!(asked[2].args.is_empty(), "the head sha rides the query");
    let mut query = pairs(&[("head_sha", AT)]);
    query.extend(page_one());
    assert_eq!(asked[2].query, query);
    assert_eq!(
        crate::reads_checks::WORKFLOW_RUNS_FORBIDDEN,
        "the App cannot read workflow runs (actions: read)",
        "the word the export gives the poll, naming the permission"
    );
}

/// A commit the table cannot name is refused before any request:
/// the runs and contexts of no such commit are no read to make, the
/// ports' `Refused(Invalid)`, recorded, with nothing asked.
#[test]
fn an_unreadable_commit_is_refused_before_any_request() {
    for at in [
        "",
        "abc",
        "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1",
        "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f",
        "3F2A9C1E3F2A9C1E3F2A9C1E3F2A9C1E3F2A9C1E",
        "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1g",
    ] {
        let (got, asked) = through(vec![ok(b"{}")], || {
            CodeHost::default().checks(at.to_string(), None)
        });
        assert_eq!(
            word(&got.expect_err("no commit of the table's shape")),
            as_refused(Refusal::Invalid),
            "{at:?}"
        );
        assert!(asked.is_empty(), "{at:?}: a request was made");
    }
}

/// The whole sha the contents answer of these laws names for its blob.
const BLOB_SHA: &str = "b7d41f2cb7d41f2cb7d41f2cb7d41f2cb7d41f2c";

/// A 2xx or failure answer of the site's status, this body, no header.
fn status(status: u16, body: &[u8]) -> Result<transport::Answer, transport::Error> {
    Ok(transport::Answer {
        status,
        headers: Vec::new(),
        body: body.to_vec(),
    })
}

/// The contents answer of one file: its kind, size and sha, and the
/// inline bytes where `inline` names them.
fn contents_of(kind: &str, size: u64, sha: &str, inline: Option<&str>) -> Vec<u8> {
    let mut v = serde_json::json!({"type": kind, "size": size, "sha": sha});
    if let Some(content) = inline {
        v["encoding"] = serde_json::json!("base64");
        v["content"] = serde_json::json!(content);
    }
    serde_json::to_vec(&v).expect("a contents answer")
}

/// The blob answer: its own sha, and the bytes where `content` names
/// them under the base64 encoding.
fn blob_of(sha: &str, content: Option<&str>) -> Vec<u8> {
    let mut v = serde_json::json!({"sha": sha, "size": 2});
    if let Some(content) = content {
        v["encoding"] = serde_json::json!("base64");
        v["content"] = serde_json::json!(content);
    }
    serde_json::to_vec(&v).expect("a blob answer")
}

/// The revision these laws ask: a branch's head.
fn head() -> wit_site::Rev {
    wit_site::Rev::Branch("main".to_string())
}

/// One call of the file method, as the port asks it.
fn file_at(path: &str, limit: &str) -> Answer<Vec<u8>> {
    CodeHost::default().file(path.to_string(), head(), limit.to_string())
}

/// The file of a branch head answers its inline bytes through the
/// funnel: one request, the contents template of the path, the
/// revision whole under the route's `ref` key, and the decoded bytes
/// of the answer — never a value made up at the seam.
#[test]
fn the_file_at_a_head_answers_its_inline_bytes_through_the_funnel() {
    let contents = contents_of("file", 2, BLOB_SHA, Some("aGk="));
    let (got, asked) = through(vec![ok(&contents)], || file_at("docs/notes.md", "1048576"));
    assert_eq!(got.expect("the inline answer"), b"hi");
    assert_eq!(asked.len(), 1, "no blob is asked of an inline answer");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/contents/{path}");
    assert_eq!(asked[0].args, pairs(&[("path", "docs/notes.md")]));
    assert_eq!(asked[0].query, pairs(&[("ref", "refs/heads/main")]));
}

/// A folder, a symlink form and a submodule answer `NotFound` with the
/// one contents read, through the funnel as the port's own not found.
#[test]
fn no_file_at_the_path_is_not_found_with_one_request() {
    for (kind, body) in [
        ("folder", serde_json::json!([]).to_string().into_bytes()),
        ("symlink", contents_of("symlink", 0, BLOB_SHA, None)),
        ("submodule", contents_of("submodule", 0, BLOB_SHA, None)),
    ] {
        let (got, asked) = through(vec![ok(&body)], || file_at("docs/notes.md", "1048576"));
        assert_eq!(
            word(&got.expect_err("no file at that path")),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound)),
            "{kind}"
        );
        assert_eq!(asked.len(), 1, "{kind}: one ask when one suffices");
    }
}

/// Past the caller's limit is the ports' `Unread(TooLarge)`, recorded,
/// with the second read never asked: the size the contents answer
/// gives says it alone.
#[test]
fn a_file_past_the_limit_is_too_large_with_the_one_read_it_answers() {
    let contents = contents_of("file", 3, BLOB_SHA, None);
    let blob = blob_of(BLOB_SHA, Some("YWJj"));
    let (got, asked) = through(vec![ok(&contents), ok(&blob)], || {
        file_at("docs/notes.md", "2")
    });
    assert_eq!(
        word(&got.expect_err("three bytes within a limit of two")),
        as_unread(Unread::TooLarge)
    );
    assert_eq!(
        asked.len(),
        1,
        "the limit is known from the first answer; no blob is asked"
    );
}

/// What the contents answer does not give inline, the blob answers by
/// the sha the first answer named, so both reads are of one moment:
/// two requests, the contents of the path at the revision beside the
/// blob by that one sha, and the bytes decoded and held to the size
/// the first answer gave.
#[test]
fn the_blob_follow_asks_the_sha_the_contents_answered() {
    let contents = contents_of("file", 2, BLOB_SHA, None);
    let blob = blob_of(BLOB_SHA, Some("aGk="));
    let (got, asked) = through(vec![ok(&contents), ok(&blob)], || {
        file_at("docs/notes.md", "1048576")
    });
    assert_eq!(got.expect("the blob answers the bytes"), b"hi");
    assert_eq!(asked.len(), 2, "the pair the industry's file_of takes");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/git/blobs/{sha}");
    assert_eq!(asked[1].args, pairs(&[("sha", BLOB_SHA)]));
    assert!(asked[1].query.is_empty(), "the blob route lists no key");
}

/// A path the manager's law names is the ports' `Refused(Invalid)`,
/// recorded, before any request: no `..` segment, no leading slash, no
/// query mark and no fragment mark reaches the site.
#[test]
fn an_unreadable_path_is_refused_before_any_request() {
    for path in [
        "",
        "../secrets",
        "docs/../secrets",
        "/etc/passwd",
        "a?b",
        "a#b",
    ] {
        let (got, asked) = through(vec![ok(b"{}")], || file_at(path, "1048576"));
        assert_eq!(
            word(&got.expect_err("no path of the manager's law")),
            as_refused(Refusal::Invalid),
            "{path:?}"
        );
        assert!(asked.is_empty(), "{path:?}: a request was made");
    }
}

/// The refusal the checks work left owed, stated on this head: a 422
/// the site answers on these code host port reads takes the refusal
/// path of the status table, never the body arm — the answer reads as
/// the table's own outcome for the status, the read fails whole, and
/// no second read is asked of an answer already refused.
#[test]
fn a_refused_422_takes_the_refusal_path_with_no_second_read() {
    let (got, asked) = through(
        vec![status(422, b"{\"message\":\"Unprocessable\"}"), ok(b"{}")],
        || file_at("docs/notes.md", "1048576"),
    );
    assert_eq!(
        word(&got.expect_err("the site's 422 is no body to read")),
        as_refused(Refusal::Invalid),
        "the status table's own outcome for the calls pool"
    );
    assert_eq!(
        asked.len(),
        1,
        "a refused answer asks no blob beside itself"
    );
}

/// A 2xx answer of the recording `name` of `tests/recorded`, the body
/// alone, as the fake host gives it.
fn recording(name: &str) -> Result<transport::Answer, transport::Error> {
    Ok(answer_of(name, Form::Body))
}

/// The one ask every may-write law takes: the collaborator permission
/// route of the instance's own repository, the name the one word.
fn asked_permission(asked: &[Outbound], login: &str) {
    assert_eq!(asked.len(), 1, "{login}: the one permission read");
    assert_eq!(
        asked[0].path,
        "/repos/{owner}/{repo}/collaborators/{login}/permission"
    );
    assert_eq!(asked[0].args, pairs(&[("login", login)]));
    assert!(
        asked[0].query.is_empty(),
        "the permission route lists no key"
    );
}

/// Whether the account may write answers whole through the funnel: a
/// role of `admin`, `maintain` or `write` may, each on its one read of
/// the instance's own repository, the name the one word of the path.
#[test]
fn an_admin_a_maintainer_and_a_writer_may_write() {
    for (login, answer) in [
        ("alice", "identity/permission-alice.json"),
        ("carol", "identity/permission-carol.json"),
        ("Bob", "identity/permission-Bob.json"),
    ] {
        let (got, asked) = through(vec![recording(answer)], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert!(got.expect("the role may write"), "{login}");
        asked_permission(&asked, login);
    }
}

/// A read-only role may not: `read` and `triage` answer false on their
/// one read each, the answer carried whole, no more.
#[test]
fn a_read_only_role_may_not_write() {
    for (login, answer) in [
        ("erin", "identity/permission-erin.json"),
        ("dave", "identity/permission-dave.json"),
    ] {
        let (got, asked) = through(vec![recording(answer)], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert!(!got.expect("the role may not write"), "{login}");
        asked_permission(&asked, login);
    }
}

/// `role_name` answers and the legacy word does not: peggy's custom
/// role beside a word of `write` answers false, the word never
/// overriding it, and sybil's empty role beside the same word answers
/// false alike. Where `role_name` is null the word answers: trent's
/// word of `write` answers true, and victor's custom role with no word
/// at all answers false. Each on its one read, and no second.
#[test]
fn the_role_names_the_answer_and_the_legacy_word_follows_its_absence() {
    for (login, answer, may) in [
        ("peggy", "identity/permission-peggy.json", false),
        ("sybil", "identity/permission-sybil.json", false),
        ("trent", "identity/permission-trent.json", true),
        ("victor", "identity/permission-victor.json", false),
    ] {
        let (got, asked) = through(vec![recording(answer)], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert_eq!(got.expect("the answer stands"), may, "{login}");
        asked_permission(&asked, login);
    }
}

/// A name of no login shape is the ports' `Refused(Invalid)`, recorded,
/// before any request: the name would stand in the path, so no such
/// name is ever asked of the site. The shapes refused are the ones the
/// site's published rule for an account name refuses: an underscore
/// outside a managed user's `<handle>_<shortcode>`, a hyphen at either
/// end or twice together, a space, a slash, a name past thirty-nine.
#[test]
fn a_name_of_no_login_shape_is_refused_before_any_request() {
    for login in [
        "",
        "-",
        "a_b",
        "-a",
        "a-",
        "a--b",
        "a b",
        "a/b",
        &"a".repeat(40),
    ] {
        let (got, asked) = through(vec![recording("identity/permission-alice.json")], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert_eq!(
            word(&got.expect_err("no login of the table's shape")),
            as_refused(Refusal::Invalid),
            "{login:?}"
        );
        assert!(asked.is_empty(), "{login:?}: a request was made");
    }
}

/// The shapes the site's published rule for an account name allows
/// stand as names of the read too: a hyphen between letters, the
/// `[bot]` suffix a GitHub App carries — thirty-nine of the name held
/// with the suffix and without it alike — and the `<handle>_<shortcode>`
/// github.com names a managed user of an enterprise by, each asked of
/// the site on its one permission read.
#[test]
fn a_hyphen_between_and_the_bot_suffix_are_names_asked() {
    for login in [
        "a-bot",
        "octocat[bot]",
        "mona-cat_octo",
        &"a".repeat(39),
        &("a".repeat(39) + "[bot]"),
    ] {
        let (got, asked) = through(vec![recording("identity/permission-alice.json")], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert!(got.expect("the name stands"), "{login:?}");
        asked_permission(&asked, login);
    }
}

/// A permission answer of neither word is no answer: an account the
/// site names with neither `role_name` nor a legacy word is
/// `Unread(Malformed)`, recorded, on its one read and no second.
#[test]
fn a_permission_answer_of_neither_word_is_malformed() {
    let (got, asked) = through(
        vec![recording("code-host/may-write/permission-no-words.json")],
        || CodeHost::default().may_write("walter".to_string()),
    );
    assert_eq!(
        word(&got.expect_err("no role word the answer gives")),
        as_unread(Unread::Malformed)
    );
    asked_permission(&asked, "walter");
}

/// A `first` of 0 is no ask the port has: asking for none of the
/// newest tags is the ports' `Refused(Invalid)`, recorded, before any
/// request — the time-ordered document is never asked for a list of
/// none, the ports' word as the siblings answer a bad argument.
#[test]
fn a_recent_tags_ask_of_none_is_refused_before_any_request() {
    let (got, asked) = through(vec![ok(b"{}")], || CodeHost::default().recent_tags(0));
    assert_eq!(
        word(&got.expect_err("none of the newest tags")),
        as_refused(Refusal::Invalid)
    );
    assert!(asked.is_empty(), "recent-tags asked the host for none");
}

/// The served reads, whole: the two rest reads, the viewer read,
/// the persisted code host reads, the ticket realm's reads, the
/// blueprint realm's edits and the board's files, each named beside the
/// port and method it answers and the operation of the mapping it
/// calls. A read joins [`SERVED_READS`] only when the component
/// answers it whole: its method gives the call (a persisted read
/// gives no word, the host fills every variable of a persisted
/// operation), the mapping names its route, its document stands in
/// the corpus, and a typed reader reads its answer into the ports'
/// value. This law is the list the registration must match.
#[test]
fn the_served_reads_are_the_reads_the_component_answers() {
    let want: Vec<(&str, &str, &str)> = vec![
        // The delta read, on the pull requests document beside the
        // comments list the two carrying deltas share.
        ("code_host", "delta", "DeltaPullsOldest"),
        ("code_host", "releases", "code_host.releases"),
        ("code_host", "branch", "Branch"),
        ("code_host", "resolve-tag", "OneTag"),
        ("code_host", "tags", "Tags"),
        ("code_host", "recent-tags", "TagsByTime"),
        ("code_host", "branch-checks", "BranchChecks"),
        ("code_host", "branch-checks-page", "BranchChecksPage"),
        // The board's files, which the code host answers.
        ("code_host", "changed-files", "BoardMoreFiles"),
        // The code host realm: the changes page on the document of
        // its filter, and the change's timeline.
        ("code_host", "changes", "PullsList"),
        ("code_host", "changes-page", "PullsListPage"),
        ("code_host", "changes-viewer", "PullsListViewer"),
        ("code_host", "changes-viewer-page", "PullsListViewerPage"),
        ("code_host", "changes-numbers", "PullsByNumber"),
        ("code_host", "changes-numbers-viewer", "PullsByNumberViewer"),
        // The window last of the activity walks the last document
        // under its own mark, the events keeping the site's order.
        ("code_host", "activity-last", "PullEventsLast"),
        ("code_host", "activity", "PullEvents"),
        // The changes with their bodies.
        ("code_host", "changes-bodies", "PullsListBodies"),
        ("code_host", "changes-bodies-page", "PullsListBodiesPage"),
        (
            "code_host",
            "changes-viewer-bodies",
            "PullsListViewerBodies",
        ),
        (
            "code_host",
            "changes-viewer-bodies-page",
            "PullsListViewerBodiesPage",
        ),
        ("code_host", "changes-numbers-bodies", "PullsByNumberBodies"),
        (
            "code_host",
            "changes-numbers-viewer-bodies",
            "PullsByNumberViewerBodies",
        ),
        ("code_host", "changes-number-alone", "PullByNumber"),
        // The links of a change past the page its list gave.
        ("code_host", "change-links", "ChangeCloses"),
        // The reads of one repository and one issue over rest.
        ("code_host", "facts", "repos.get"),
        ("code_host", "remote", "repos.get"),
        ("code_host", "delta-comments", "deltas.comments"),
        ("code_host", "delta-page", "DeltaPullsOldestPage"),
        ("code_host", "change", "pulls.get"),
        ("code_host", "change-comments", "tickets.notes"),
        ("code_host", "change-files", "BoardMoreFiles"),
        ("code_host", "change-reviews", "pulls.reviews"),
        ("code_host", "change-notes", "pulls.review_comments"),
        ("code_host", "change-edits", "ChangeEdits"),
        // The comment edits walk, asked beside the change's own edit
        // words and beside the conversation, each on a row of its own.
        ("code_host", "change-comment-edits", "IssueCommentEdits"),
        (
            "code_host",
            "change-comment-edits-page",
            "IssueCommentEditsPage",
        ),
        ("code_host", "reviews", "pulls.reviews"),
        ("code_host", "review-comments", "pulls.review_comments"),
        ("code_host", "conversation", "tickets.notes"),
        ("code_host", "conversation-edits", "IssueCommentEdits"),
        // The releases singles, the file and the tarball the sinks
        // answer, and the board's work item under the board's name.
        ("code_host", "release", "code_host.release"),
        ("code_host", "latest-release", "code_host.latest_release"),
        ("code_host", "latest-release-seen", "repos.get"),
        ("code_host", "recent-releases", "code_host.recent_releases"),
        ("code_host", "download", "code_host.release"),
        ("code_host", "download-file", "code_host.release_file"),
        ("code_host", "archive", "code_host.source_archive"),
        // The checks of a commit over the rest API: the runs, the
        // statuses, and the one read of the workflow runs that
        // names the workflow and event of each suite of GitHub
        // Actions, each on a row of its own.
        ("code_host", "checks", "commits.check_runs"),
        ("code_host", "checks-statuses", "commits.statuses"),
        ("code_host", "checks-workflows", "actions.workflow_runs"),
        // The contents of one file at one revision: the contents read
        // by path with the revision whole under `ref`, and the git
        // blob by the sha the first answer names, each on a row of
        // its own.
        ("code_host", "file", "contents.get"),
        ("code_host", "file-blob", "git.blob.get"),
        // Whether the account may write on the instance's own
        // repository, over the collaborator permission route the
        // identity realm registered.
        ("code_host", "may-write", "identity.permission"),
        // The diff of a change, a sink on the path of the change's own
        // read, and the ways of merging, off the repository's read.
        ("code_host", "diff", "code_host.diff"),
        ("code_host", "merge-ways", "repos.get"),
    ];
    let got = served_of("code_host");
    assert_eq!(got, want);
}

/// The reads with no reader and no route answer the ports'
/// `Refused(Unsupported)`, recorded, with nothing asked: the changes
/// and their comments a cursor resumes after, the tickets closed
/// since a time and a target's tickets, whose lists read no blocker,
/// part or mention beside them.
#[test]
fn the_reads_without_a_reader_refuse() {
    let code = CodeHost::default();
    refused(
        &code
            .delta(None, 5)
            .expect_err("no document answers the changes a cursor resumes after"),
    );
}

// ------------------------------------------- the activity window last
//
// The last window of a change's activity walks the last document back
// from the newest under the component's own mark: the first page asks
// with no word, only a continued page names the mark, the events keep
// the site's order across the pages, and the times never reorder them.

/// The answer of one page of the walked activity document: the change
/// `no`, the page's word on earlier events, its mark where named.
fn walked_activity(
    no: u64,
    earlier: bool,
    cursor: Option<&str>,
    nodes: Vec<serde_json::Value>,
) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"pullRequest": {
        "number": no,
        "events": {
            "pageInfo": {"hasPreviousPage": earlier, "startCursor": cursor},
            "nodes": nodes,
        },
    }}}})
    .to_string()
    .into_bytes()
}

/// One timeline node of a walked activity page.
fn walked_activity_node(kind: &str, at: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut node = serde_json::json!({
        "__typename": kind,
        "actor": {"__typename": "User", "login": "octo-person", "databaseId": 11},
        "createdAt": at,
    });
    if let (Some(base), Some(more)) = (node.as_object_mut(), extra.as_object()) {
        for (key, value) in more {
            base.insert(key.clone(), value.clone());
        }
    }
    node
}

/// The body the walk sends: the document by name, and the mark of the
/// page it rides, none on the first.
fn walked_activity_wanted(variables: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"operation": "PullEventsLast", "variables": variables})
}

/// The window last of the activity walks the last document back from
/// the newest: the pages carry the component's cursor, the events keep
/// the site's order across them, a review still pending is not listed,
/// and the walk that met the activity's beginning says no more.
#[test]
fn the_activity_last_window_walks_the_last_document_under_the_pages_marks() {
    let page_one = walked_activity(
        5,
        true,
        Some("Y3Vyc29yLXBwMQ"),
        vec![
            walked_activity_node("MergedEvent", "2026-11-20T11:00:00Z", serde_json::json!({})),
            walked_activity_node(
                "PullRequestReview",
                "2026-11-20T10:30:00Z",
                serde_json::json!({"state": "PENDING", "submittedAt": "2026-11-20T10:30:00Z"}),
            ),
            walked_activity_node(
                "IssueComment",
                "2026-11-20T10:00:00Z",
                serde_json::json!({}),
            ),
        ],
    );
    let page_two = walked_activity(
        5,
        false,
        None,
        vec![
            walked_activity_node(
                "PullRequestCommit",
                "2026-11-20T09:00:00Z",
                serde_json::json!({"commit": {"committedDate": "2026-11-20T08:00:00Z"}}),
            ),
            walked_activity_node(
                "LabeledEvent",
                "2026-11-20T09:30:00Z",
                serde_json::json!({"label": {"name": "tehas:doing", "id": "LA_1"}}),
            ),
        ],
    );
    let (got, asked) = through(vec![ok(&page_one), ok(&page_two)], || {
        CodeHost::default().activity("5".to_string(), wit_site::Window::Last(4))
    });
    assert_eq!(
        asked.len(),
        2,
        "the walk turns the two pages the activity holds"
    );
    let first: serde_json::Value =
        serde_json::from_slice(asked[0].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        first,
        walked_activity_wanted(serde_json::json!({"number": "5"})),
        "the first page asks the walked document by its number alone, no mark"
    );
    let second: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        second,
        walked_activity_wanted(serde_json::json!({"number": "5", "cursor": "Y3Vyc29yLXBwMQ"})),
        "the continued page names its number and the mark alone"
    );
    let took = got.expect("the activity whole");
    assert!(!took.more, "the walk met the activity's beginning");
    let words = took
        .items
        .iter()
        .map(|event| match &event.what {
            world::ChangeHappened::Pushed => "pushed",
            world::ChangeHappened::Commented => "commented",
            world::ChangeHappened::Reviewed => "reviewed",
            world::ChangeHappened::Marked(_) => "marked",
            world::ChangeHappened::Unmarked(_) => "unmarked",
            world::ChangeHappened::Merged => "merged",
            world::ChangeHappened::Closed => "closed",
            world::ChangeHappened::Reopened => "reopened",
            world::ChangeHappened::Unknown => "unknown",
        })
        .collect::<Vec<_>>();
    assert_eq!(
        words,
        vec!["pushed", "marked", "merged", "commented"],
        "the site's order across the pages, the pending review not listed: {words:?}"
    );
    let push = &took.items[0];
    assert_eq!(
        push.committed,
        Some(1_795_161_600),
        "the push carries its commit's own time"
    );
}

// ------------------------------------------------------------- the delta

/// The seconds the composed answers stand at.
const DELTA_S0: &str = "2026-01-01T00:00:00Z";
const DELTA_S1: &str = "2026-01-01T01:00:00Z";

/// The naming every delta law stands on: the read answers for the
/// project the host has named and no other.
fn name_the_project() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
}

/// One page of the deltas' pull requests question, its next cursor
/// beside it, with the count the question selects: `total`, the count
/// of the whole connection, the same on every page of one listing (the
/// delta reads no count).
fn delta_changes_page(total: usize, nodes: Vec<serde_json::Value>, next: Option<&str>) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "pullRequests": {
        "totalCount": total,
        "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next},
        "nodes": nodes,
    }}}})
    .to_string()
    .into_bytes()
}

/// One pull request node of it, with every field the question selects,
/// open on a clean merge from a branch of this repository by a member.
fn delta_pr_node(number: u64, updated: &str) -> serde_json::Value {
    serde_json::json!({"number": number, "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": "OPEN", "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("feature/issue-{number}"),
        "headRefOid": "0123456789abcdef0123456789abcdef01234567",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": DELTA_S0, "updatedAt": updated, "lastEditedAt": null,
        "mergedAt": null, "closedAt": null,
        "additions": 3, "deletions": 1, "changedFiles": 1,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "authorAssociation": "MEMBER",
        "editor": null, "mergedBy": null, "mergeCommit": null,
        "headRepository": {"databaseId": 7001}, "renames": {"nodes": []},
        "body": format!("The work of change {number}."),
        "labels": {"totalCount": 0, "nodes": []},
        "closingIssuesReferences": {"totalCount": 0, "nodes": []}})
}

/// One comment row of the repository's comments list: the list carries
/// the issue link and no pull request link, whatever item the comment
/// stands on (tehas-factory#5006), so the changes read matches each
/// comment to a change by the number that link names.
fn delta_comment_row(id: u64, number: u64, text: &str, updated: &str) -> serde_json::Value {
    serde_json::json!({"id": id,
        "html_url": format!("https://github.com/acme/widget/issues/{number}#issuecomment-{id}"),
        "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{number}"),
        "body": text,
        "user": {"login": "octo-person", "id": 101, "type": "User"},
        "created_at": DELTA_S0, "updated_at": updated})
}

/// The changes delta takes the pull requests and the comments on them:
/// the list carries the issue link alone, so a comment stands on a
/// change when that link names one this pass read, a comment of an
/// item the item read holds not is passed over by the probe, and a
/// cursor of another delta is refused before any ask.
#[test]
fn the_change_delta_takes_pull_requests_and_their_comments_alone() {
    name_the_project();
    let page = delta_changes_page(1, vec![delta_pr_node(9, DELTA_S0)], None);
    // A comment on a change the site no longer has: an issue's comment would
    // say by its page link that it is no change's, and none would be asked.
    let mut of_gone = delta_comment_row(501, 7, "On a change that is gone.", DELTA_S1);
    of_gone["html_url"] = "https://github.com/acme/widget/pull/7#issuecomment-501".into();
    let comments = serde_json::Value::Array(vec![
        of_gone,
        delta_comment_row(502, 9, "On the pull request.", DELTA_S1),
    ])
    .to_string()
    .into_bytes();
    // The probe of number 7: the site holds no pull request of it, so
    // the comment is passed over and the mark moves past it.
    let gone = Ok(transport::Answer {
        status: 404,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    });
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &page),
            super::tests::answered(200, &[], &comments),
            gone,
        ],
        || CodeHost::default().delta(None, 10),
    );
    let delta = got.expect("the changes delta");
    assert_eq!(delta.changes.len(), 1, "the one change this pass read");
    assert_eq!(delta.changes[0].no, "9");
    assert_eq!(delta.comments.len(), 1, "only the comment on the change");
    assert_eq!(delta.comments[0].0, "9");
    assert_eq!(delta.comments[0].1.id, "502");
    assert_eq!(delta.comments[0].1.body, "On the pull request.");
    assert!(!delta.more, "both lists ended within the bound");
    assert!(delta.next.starts_with("v1 changes i="), "{}", delta.next);
    assert!(delta.next.contains("c="), "the comments mark stands too");
    assert_eq!(asked.len(), 3, "the page, the list, and one probe");
    assert_eq!(asked[0].path, "/graphql");
    assert!(
        asked[0]
            .body
            .as_deref()
            .is_some_and(|b| b.windows(16).any(|w| w == b"DeltaPullsOldest")),
        "the body names the persisted document, {:?}",
        asked[0].body
    );
    assert_eq!(
        asked[1].path, "/repos/{owner}/{repo}/issues/comments",
        "the comments ride their own rest route"
    );
    assert_eq!(
        asked[2].path, "/repos/{owner}/{repo}/pulls/{number}",
        "the probe rides the standing change read's row"
    );

    // A cursor this module did not write, of any list, is refused
    // before any ask.
    for bad in [
        "v1 tickets i=- c=- p=-",
        "v2 changes i=- c=- p=-",
        "v1 changes i=- c=-",
        "v1 changes i=- c=- q=-",
        "v1 changes i=x c=- p=-",
    ] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().delta(Some(bad.to_string()), 5)
        });
        assert!(
            matches!(
                got,
                Err(wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                ))
            ),
            "{bad} is no text this module wrote"
        );
        assert!(asked.is_empty(), "a refused cursor asks nothing: {bad}");
    }
}

/// The changes cursor holds the page of the site's list it resumes at,
/// and the next pass asks the document from it: the `after` the read
/// carries is the component's own word of the document's `$cursor`,
/// and a page word of a cursor of the changes list is kept whole.
#[test]
fn the_change_delta_resumes_at_the_page_its_cursor_holds() {
    name_the_project();
    let first = delta_changes_page(2, vec![delta_pr_node(9, DELTA_S0)], Some("Y3Vyc29yOjE="));
    let second = delta_changes_page(
        2,
        vec![delta_pr_node(9, DELTA_S0), delta_pr_node(10, DELTA_S1)],
        None,
    );
    let empty = b"[]".to_vec();
    // The first pass takes one change of the two-page list: the bound
    // holds the pass at one, `more` waits, and the cursor names the
    // page of the item the bound left.
    let (one, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
            super::tests::answered(200, &[], &empty),
        ],
        || CodeHost::default().delta(None, 1),
    );
    let one = one.expect("the first pass");
    assert_eq!(one.changes.len(), 1);
    assert!(one.more, "the page says more follows");
    assert!(
        one.next.ends_with(" p=Y3Vyc29yOjE="),
        "the cursor resumes at the page of the first change not taken: {}",
        one.next
    );
    let opened =
        String::from_utf8(asked[0].body.clone().expect("a persisted body")).expect("utf-8");
    assert!(
        !opened.contains("cursor"),
        "the first pass has no page to resume at: {opened}"
    );
    let (two, asked) = through(
        vec![
            super::tests::answered(200, &[], &second),
            super::tests::answered(200, &[], &empty),
        ],
        || CodeHost::default().delta(Some(one.next.clone()), 10),
    );
    let two = two.expect("the second pass");
    let nos: Vec<&str> = two.changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["10"], "nine was taken, ten was not, none twice");
    let body = String::from_utf8(asked[0].body.clone().expect("a persisted body")).expect("utf-8");
    assert!(
        body.contains("Y3Vyc29yOjE="),
        "the next pass asks the document from the page the cursor holds: {body}"
    );
}

// ------------------------------------------- the walked changes read
//
// The pulls list read to its end on the component's own cursor
// (`crate::reads_changes`): pages no recording of these keys holds,
// answers composed as the walks of the last window compose theirs.

/// 2026-01-03T00:00:00Z, the asked second the time laws stand at.
const WALK_JAN_3: i64 = 1_767_398_400;

/// A page cursor of the site's own alphabet, of the shape a page
/// hands to the next ask.
const WALK_CURSOR: &str = "Y3Vyc29yOnYyOpHOAAAAAg==";

/// One page of the walked pulls list: the project the answer answers,
/// the count the connection stands by, the page words, the nodes, and
/// the asking account where the document names the viewer.
fn walked_page(
    total: u64,
    more: bool,
    cursor: Option<&str>,
    nodes: Vec<serde_json::Value>,
) -> Vec<u8> {
    serde_json::json!({"data": {
        "repository": {
            "databaseId": 7,
            "pullRequests": {
                "totalCount": total,
                "pageInfo": {"hasNextPage": more, "endCursor": cursor},
                "nodes": nodes,
            },
        },
        "viewer": null,
    }})
    .to_string()
    .into_bytes()
}

/// One change node of a walked page: open, authored by `author`,
/// updated at the site's word `updated`.
fn walked_node(number: u64, author: Option<u64>, updated: &str) -> serde_json::Value {
    serde_json::json!({"number": number,
        "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": "OPEN", "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("feature/issue-{number}"),
        "headRefOid": "0123456789abcdef0123456789abcdef01234567",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": "2026-01-01T00:00:00Z", "updatedAt": updated,
        "lastEditedAt": null, "mergedAt": null, "closedAt": null,
        "additions": 1, "deletions": 0, "changedFiles": 1,
        "author": author.map(|id| serde_json::json!(
            {"__typename": "User", "login": format!("u{id}"), "databaseId": id})),
        "editor": null, "mergedBy": null, "mergeCommit": null,
        "renames": {"nodes": []},
        "labels": {"totalCount": 0, "nodes": []},
        "closingIssuesReferences": {"totalCount": 0, "nodes": []}})
}

/// The same node carrying every one of `marks`.
fn walked_marked_node(number: u64, marks: &[&str]) -> serde_json::Value {
    let mut node = walked_node(number, Some(101), "2026-01-02T00:00:00Z");
    node["labels"] = serde_json::json!({
        "totalCount": marks.len(),
        "nodes": marks
            .iter()
            .map(|m| serde_json::json!({"name": m, "id": format!("L-{m}")}))
            .collect::<Vec<_>>(),
    });
    node
}

/// The operation a walked request names and the variables its body
/// carries: the walk gives only the cursor the page before answered,
/// the first page asks with no word of its own.
fn walk_body(request: &transport::Outbound) -> (String, serde_json::Value) {
    let body: serde_json::Value =
        serde_json::from_slice(request.body.as_deref().expect("a graphql body"))
            .expect("the adapter's body is JSON");
    (
        body["operation"]
            .as_str()
            .expect("an operation")
            .to_string(),
        body["variables"].clone(),
    )
}

/// The changes of a project of a hundred and one: the walk turns both
/// pages on the cursor the first answered, asks the next document with
/// no word but that one, and hands back every change in the order of
/// its number, the plain read paging to the count at last.
#[test]
fn the_changes_walk_pages_a_busy_project_to_its_end() {
    name_the_project();
    let first = recording_of("many/changes-OPEN_CLOSED_MERGED-me.json");
    let second =
        recording_of("many/changes-OPEN_CLOSED_MERGED-me-after=Y3Vyc29yOnYyOpHOAAAAZA==.json");
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
        ],
        || CodeHost::default().changes(walk_filter(world::ChangeStates::All), 200),
    );
    let changes = got.expect("the walked hundred and one");
    assert_eq!(changes.len(), 101, "the walk turns both pages");
    assert_eq!(changes.first().expect("the first").no, "1");
    assert_eq!(changes.last().expect("the last").no, "101");
    assert_eq!(asked.len(), 2);
    let (operation, variables) = walk_body(&asked[0]);
    assert_eq!(operation, "PullsList");
    assert_eq!(
        variables,
        serde_json::json!({}),
        "the first page asks no word of its own"
    );
    let (operation, variables) = walk_body(&asked[1]);
    assert_eq!(operation, "PullsList");
    assert_eq!(
        variables,
        serde_json::json!({"after": "Y3Vyc29yOnYyOpHOAAAAZA=="}),
        "the next page rides the cursor the first answered"
    );
}

/// A read the component filters itself follows a page that says more
/// follows at last: the ask that was refused is now the walk's second
/// page, and the keeps are the author's alone across both pages, in
/// the order of their numbers.
#[test]
fn a_filtered_changes_read_walks_a_page_that_says_more_follow() {
    name_the_project();
    let first = walked_page(
        3,
        true,
        Some(WALK_CURSOR),
        vec![
            walked_node(1, Some(102), "2026-01-02T00:00:00Z"),
            walked_node(2, Some(101), "2026-01-02T00:00:00Z"),
        ],
    );
    let second = walked_page(
        3,
        false,
        None,
        vec![walked_node(3, Some(102), "2026-01-02T00:00:00Z")],
    );
    let filter = wit_site::ChangeFilter {
        author: Some(world::Author::Account("102".to_string())),
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
        ],
        || CodeHost::default().changes(filter, 100),
    );
    let changes = got.expect("the filtered walk");
    let nos: Vec<&str> = changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["1", "3"], "the author's own across both pages");
    assert_eq!(
        asked.len(),
        2,
        "the page that says more is asked, not refused"
    );
    let (operation, variables) = walk_body(&asked[1]);
    assert_eq!(operation, "PullsList");
    assert_eq!(variables, serde_json::json!({"after": WALK_CURSOR}));
}

/// A merge time asks the list newest-edits first: the walk pages past
/// the changes that stand at or after the stamp and ends at the first
/// older one, though the page it stopped on still says more follows.
#[test]
fn a_time_filtered_changes_read_walks_to_the_stamp_and_stops() {
    name_the_project();
    let mut merged = walked_node(21, Some(101), "2026-01-03T15:00:00Z");
    merged["state"] = serde_json::json!("MERGED");
    merged["mergedAt"] = serde_json::json!("2026-01-03T15:00:00Z");
    let first = walked_page(4, true, Some(WALK_CURSOR), vec![merged]);
    let second = walked_page(
        4,
        false,
        None,
        vec![walked_node(19, Some(101), "2026-01-01T12:00:00Z")],
    );
    let filter = wit_site::ChangeFilter {
        merged_since: Some(WALK_JAN_3),
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
        ],
        || CodeHost::default().changes(filter, 100),
    );
    let changes = got.expect("the walked stamp");
    let nos: Vec<&str> = changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["21"], "the merge at or after the stamp, none older");
    assert_eq!(asked.len(), 2, "the walk pages before the stamp");
    let (operation, variables) = walk_body(&asked[1]);
    assert_eq!(operation, "PullsList");
    assert_eq!(variables, serde_json::json!({"after": WALK_CURSOR}));
}

/// A page that says more follows and names no cursor to continue from
/// is no answer the document gives: the read fails malformed with no
/// second ask.
#[test]
fn a_changes_page_saying_more_with_no_cursor_is_malformed() {
    name_the_project();
    let mut page: serde_json::Value = serde_json::from_slice(&walked_page(
        3,
        true,
        Some(WALK_CURSOR),
        vec![walked_node(1, None, "2026-01-02T00:00:00Z")],
    ))
    .expect("the page is JSON");
    page["data"]["repository"]["pullRequests"]["pageInfo"]["endCursor"] = serde_json::Value::Null;
    let body = page.to_string().into_bytes();
    let (got, asked) = through(vec![super::tests::answered(200, &[], &body)], || {
        CodeHost::default().changes(walk_filter(world::ChangeStates::Open), 100)
    });
    assert_eq!(
        word(&got.expect_err("no cursor to continue from")),
        as_unread(Unread::Malformed)
    );
    assert_eq!(asked.len(), 1);
}

/// More marks than one answer at last: the site narrows the pages by
/// any of them, and the component holds every page's changes to the
/// every-one the filter asks, so a change carrying one mark of two is
/// no change of the list.
#[test]
fn a_multi_mark_changes_read_holds_every_mark_across_the_pages() {
    name_the_project();
    let page = walked_page(
        2,
        false,
        None,
        vec![
            walked_marked_node(1, &["bug", "ready-for-review"]),
            walked_marked_node(2, &["bug"]),
        ],
    );
    let filter = wit_site::ChangeFilter {
        carrying: vec![
            wit_site::Mark::Project("bug".to_string()),
            wit_site::Mark::Project("ready-for-review".to_string()),
        ],
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(vec![super::tests::answered(200, &[], &page)], || {
        CodeHost::default().changes(filter, 100)
    });
    let changes = got.expect("the multi-mark walk");
    let nos: Vec<&str> = changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["1"], "every mark asked, not any of them");
    assert_eq!(asked.len(), 1);
    let (operation, _) = walk_body(&asked[0]);
    assert_eq!(operation, "PullsList");
}

/// A filter of the states alone: the list the site filtered, no word
/// of its own asked.
fn walk_filter(states: world::ChangeStates) -> wit_site::ChangeFilter {
    wit_site::ChangeFilter {
        states,
        author: None,
        head: None,
        carrying: Vec::new(),
        closing: Vec::new(),
        merged_since: None,
        updated_since: None,
        numbers: Vec::new(),
        bodies: false,
    }
}

/// The bytes of a code host recording of the body form.
fn recording_of(name: &str) -> Vec<u8> {
    answer_of(&format!("code-host/{name}"), Form::Body).body
}

/// The closing filter and the author account id of the changes read are
/// words the component decides before any ask and holds by value: a
/// closing word or an account id that is no number is the ports'
/// `Refused(Invalid)` with nothing asked, and a word of leading zeros
/// names the number it stands for: a closing word of `07` takes the
/// change closing blueprint 7, and an account id of `0102` is the
/// author of id 102, never a word asked as it stands and answered with
/// an empty list.
#[test]
fn the_changes_filter_words_are_refused_unasked_or_taken_by_value() {
    name_the_project();
    let mut node = walked_node(21, Some(102), "2026-01-02T00:00:00Z");
    node["closingIssuesReferences"] = serde_json::json!({
        "totalCount": 1,
        "nodes": [{"number": 7,
                   "repository": {"databaseId": 7, "nameWithOwner": "acme/widget"}}],
    });
    let page = walked_page(1, false, None, vec![node]);
    let filter = |closing: &[&str], account: Option<&str>| wit_site::ChangeFilter {
        closing: closing.iter().map(|w| w.to_string()).collect(),
        author: account.map(|id| world::Author::Account(id.to_string())),
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(vec![super::tests::answered(200, &[], &page)], || {
        CodeHost::default().changes(filter(&["07"], None), 100)
    });
    let nos: Vec<String> = got
        .expect("the 07 closing shape names the number it stands for")
        .into_iter()
        .map(|c| c.no)
        .collect();
    assert_eq!(nos, ["21"]);
    assert_eq!(asked.len(), 1);
    let (got, asked) = through(vec![super::tests::answered(200, &[], &page)], || {
        CodeHost::default().changes(filter(&[], Some("0102")), 100)
    });
    let nos: Vec<String> = got
        .expect("the 0102 account shape names the id it stands for")
        .into_iter()
        .map(|c| c.no)
        .collect();
    assert_eq!(nos, ["21"]);
    assert_eq!(asked.len(), 1);
    for (what, closing, account) in [
        ("a closing word of no number", &["7x"][..], None),
        ("an empty closing word", &[""][..], None),
        ("an account id of no number", &[][..], Some("10a")),
    ] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().changes(filter(closing, account), 100)
        });
        let refused = got.expect_err(what);
        assert!(
            matches!(refused, wit_site::Outcome::Refused(world::Refusal::Invalid)),
            "{what}: {refused:?}"
        );
        assert!(asked.is_empty(), "{what} asked the site");
    }
}

/// The notes reviewers left on a pull request's files are asked where
/// GitHub keeps them, under the pull request's `comments`: GitHub has no
/// `review-comments` path and answers 404 there. The list and the change
/// read ask the one route, so both are held to it here.
#[test]
fn the_notes_on_the_files_are_asked_where_github_keeps_them() {
    const NOTES: &str = "/repos/{owner}/{repo}/pulls/{number}/comments";
    let page = serde_json::json!([{
        "url": "https://api.github.com/repos/acme/widget/pulls/comments/5001",
        "pull_request_review_id": 3002,
        "id": 5001,
        "path": "a.rs",
        "line": 12,
        "original_line": 12,
        "body": "Rename this.",
        "created_at": "2026-11-20T10:00:00Z",
        "updated_at": "2026-11-20T10:00:00Z",
        "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
        "html_url": "https://github.com/acme/widget/pull/7#discussion_r5001",
        "user": {"login": "lee", "id": 9, "type": "User"},
    }])
    .to_string()
    .into_bytes();
    let (got, asked) = through(vec![ok(&page)], || {
        CodeHost::default().review_comments("7".to_string(), 100)
    });
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].path, NOTES);
    assert_eq!(asked[0].query, page_one());
    let notes = got.expect("the notes read whole");
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].body, "Rename this.");
    for row in SERVED_READS {
        if ["change-notes", "review-comments"].contains(&row.method) {
            let table = mapping().expect("the committed table reads");
            let route = table.routes.iter().find(|r| r.operation == row.operation);
            assert_eq!(
                route.and_then(|r| r.path.as_deref()),
                Some(NOTES),
                "{}",
                row.method
            );
        }
    }
}

/// A tag that names no commit is left out of the walked list, and the
/// count the site gives still holds the walk whole: the pages are
/// counted by the tags the site listed, not by the ones kept.
#[test]
fn the_tags_walk_leaves_out_a_tag_of_no_commit_and_stays_whole() {
    let page = |more: bool, cursor: Option<&str>, nodes: serde_json::Value| {
        serde_json::json!({"data": {"repository": {"refs": {
            "totalCount": 3,
            "pageInfo": {"hasNextPage": more, "endCursor": cursor},
            "nodes": nodes,
        }}}})
        .to_string()
        .into_bytes()
    };
    let first = page(
        true,
        Some("c1"),
        serde_json::json!([
            {"name": "v1", "target": {"__typename": "Commit", "oid": AT}},
            {"name": "data", "target": {"__typename": "Blob", "oid": AT}},
        ]),
    );
    let second = page(
        false,
        None,
        serde_json::json!([{"name": "v2", "target": {
            "__typename": "Tag",
            "oid": AT,
            "tagger": {"date": "2026-11-17T17:08:32+02:00"},
            "target": {"__typename": "Commit", "oid": AT},
        }}]),
    );
    let (got, asked) = through(vec![ok(&first), ok(&second)], || {
        CodeHost::default().tags(100)
    });
    assert_eq!(asked.len(), 2, "two pages, and no second walk");
    let tags = got.expect("the list reads whole");
    let names: Vec<&str> = tags.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["v1", "v2"]);
    assert_eq!(tags[1].at, Some(1_794_928_112), "15:08:32 in UTC");
}

/// A change with full texts and lists, as a page can give it: a long body
/// and title, a hundred labels, fifty closing issues.
fn full_change(number: u64) -> serde_json::Value {
    let mut node = walked_node(number, Some(102), "2026-01-02T00:00:00Z");
    let mark = "\u{10348}".repeat(50);
    node["title"] = "\u{10348}".repeat(256).into();
    node["body"] = super::tests::full_text().into();
    node["labels"] = serde_json::json!({"totalCount": 100, "nodes": (0..100)
        .map(|n| serde_json::json!({"name": format!("{mark}{n}")}))
        .collect::<Vec<_>>()});
    node["closingIssuesReferences"] = serde_json::json!({"totalCount": 50, "nodes": (1..=50)
        .map(|n| serde_json::json!({"number": n,
            "repository": {"databaseId": 7, "nameWithOwner": "acme/widget"}}))
        .collect::<Vec<_>>()});
    node
}

/// The site of the pulls lists over `all`, each page as its question asks
/// it, `heavy` saying whether the page at a size is too large as it stands.
fn pulls_site(
    all: Vec<serde_json::Value>,
    heavy: fn(usize, usize) -> bool,
) -> impl FnMut(&transport::Outbound) -> Result<transport::Answer, transport::Error> {
    move |request| {
        let (_, words) = super::tests::question(request);
        let (nodes, more, next) = super::tests::part(&all, &words, "after", 100);
        let size = words["first"].as_str().map_or(100, |n| n.parse().unwrap());
        let from = words["after"]
            .as_str()
            .map_or(0, |c| c[1..].parse().unwrap());
        if heavy(from, size) {
            return Err(transport::Error::TooLarge);
        }
        let mut page: serde_json::Value =
            serde_json::from_slice(&walked_page(all.len() as u64, more, next.as_deref(), nodes))
                .expect("the page reads");
        page["data"]["viewer"] = serde_json::json!({"databaseId": 101});
        super::tests::sent(page.to_string().into_bytes())
    }
}

/// The page sizes asked, in order, the standing document's own hundred
/// where a question names none.
fn sizes(asked: &[transport::Outbound]) -> Vec<u64> {
    let size = |words: &serde_json::Value| words["first"].as_str().map(|n| n.parse().unwrap());
    asked
        .iter()
        .map(|request| size(&super::tests::question(request).1).unwrap_or(100))
        .collect()
}

/// Changes with long bodies: where the page of a hundred is too large, the
/// pages of 25 after it hold them all, in order, none twice and none lost, each with its whole body; so for the plain list and for the
/// one that names the viewer.
#[test]
fn changes_with_long_bodies_come_back_whole_by_smaller_pages() {
    name_the_project();
    let all: Vec<_> = (1..=60).map(full_change).collect();
    let whole = walked_page(60, false, None, all.clone());
    assert!(too_large(&whole).is_some(), "past the line as one page");
    let text = super::tests::full_text();
    let viewer = Some(world::Author::Me);
    for (author, own, twin) in [
        (None, "PullsListBodies", "PullsListBodiesPage"),
        (viewer, "PullsListViewerBodies", "PullsListViewerBodiesPage"),
    ] {
        let mut all = all.clone();
        if author.is_some() {
            for node in &mut all {
                node["author"]["databaseId"] = 101.into();
            }
        }
        let filter = wit_site::ChangeFilter {
            bodies: true,
            author,
            ..walk_filter(world::ChangeStates::Open)
        };
        let (got, asked) = answering("code-host.changes", pulls_site(all, |_, _| false), || {
            CodeHost::default().changes(filter, 1000)
        });
        let got = got.expect("the whole list");
        let numbers: Vec<_> = got.iter().map(|change| change.no.clone()).collect();
        let want: Vec<_> = (1..=60).map(|n: u64| n.to_string()).collect();
        assert_eq!(numbers, want, "in order, none twice and none lost");
        assert!(got.iter().all(|change| change.body.as_ref() == Some(&text)));
        assert_eq!(sizes(&asked), [100, 25, 25, 25]);
        let names: Vec<_> = asked.iter().map(|r| super::tests::question(r).0).collect();
        assert_eq!(names, [own, twin, twin, twin]);
    }
}

/// The cap of the walk is a thousand changes whatever the page size: at
/// each size a list of a thousand is whole, and one that says more after
/// a thousand asked for is cut, never handed over as its first part.
#[test]
fn changes_with_bodies_are_cut_at_a_thousand_at_every_page_size() {
    name_the_project();
    type Heavy = fn(usize, usize) -> bool;
    let rows: [(Heavy, u64, u64, usize); 3] = [
        (|_, _| false, 1000, 1001, 10),
        (|_, size| size > 25, 1000, 1001, 41),
        (|_, size| size > 12, 1000, 1009, 86),
    ];
    for (heavy, held, over, requests) in rows {
        for total in [held, over] {
            let all = (1..=total)
                .map(|n| {
                    let mut node = walked_node(n, Some(102), "2026-01-02T00:00:00Z");
                    node["body"] = "b".into();
                    node
                })
                .collect();
            let filter = wit_site::ChangeFilter {
                bodies: true,
                ..walk_filter(world::ChangeStates::Open)
            };
            let (got, asked) = answering("code-host.changes", pulls_site(all, heavy), || {
                CodeHost::default().changes(filter, 5000)
            });
            assert_eq!(asked.len(), requests, "{total} changes");
            match total == held {
                true => assert_eq!(got.expect("whole").len() as u64, held),
                false => assert_eq!(word(&got.expect_err("cut")), as_unread(Unread::Cut)),
            }
        }
    }
}

/// An answer too large at the smallest page stays the error, recorded
/// once, whether it is the first page or a later one.
#[test]
fn changes_too_large_at_the_smallest_page_are_an_error() {
    name_the_project();
    type Heavy = fn(usize, usize) -> bool;
    let rows: [(Heavy, Vec<u64>); 2] = [
        (|_, _| true, vec![100, 25, 12]),
        (|from, _| from >= 100, vec![100, 100, 25, 12]),
    ];
    for (heavy, want) in rows {
        let all = (1..=130)
            .map(|n| {
                let mut node = walked_node(n, Some(102), "2026-01-02T00:00:00Z");
                node["body"] = "b".into();
                node
            })
            .collect();
        let filter = wit_site::ChangeFilter {
            bodies: true,
            ..walk_filter(world::ChangeStates::Open)
        };
        let handle = CodeHost::default();
        let (got, asked) = answering("code-host.changes", pulls_site(all, heavy), || {
            handle.changes(filter, 1000)
        });
        let failed = got.expect_err("no part of the list");
        assert_eq!(word(&failed), as_unread(Unread::TooLarge));
        assert_eq!(sizes(&asked), want);
        assert_eq!(CodeHost::take_reports(&handle).len(), 1);
    }
}

/// The open changes with their bodies over `all`, read to the end.
fn with_bodies(
    all: Vec<serde_json::Value>,
) -> Result<Vec<wit_site::ChangeDigest>, wit_site::Outcome> {
    let filter = wit_site::ChangeFilter {
        bodies: true,
        ..walk_filter(world::ChangeStates::Open)
    };
    let site = pulls_site(all, |_, _| false);
    answering("code-host.changes", site, || {
        CodeHost::default().changes(filter, 1000)
    })
    .0
}

/// Changes with full texts that fill the room of one answer to its last
/// byte are a whole list; one byte more is the cut of the list, never a
/// part of it. The room is under both the whole answer the host takes and
/// what it lifts of one.
#[test]
fn changes_past_the_room_of_one_answer_are_cut() {
    use crate::answer_size::{held, LIST_ROOM};
    name_the_project();
    let room = |of: &[wit_site::ChangeDigest]| of.iter().map(held).sum::<usize>();
    let full = room(&with_bodies(vec![full_change(10)]).expect("one change"));
    // The full ones leave room for more than one of them, which three
    // changes of long texts, each of the same length, fill.
    let count = (LIST_ROOM / full - 1) as u64;
    let filled = |bytes: usize| {
        let mut all: Vec<_> = (1..=count).map(full_change).collect();
        for at in 0..3 {
            let mut node = walked_node(count + 1 + at, Some(101), "2026-01-02T00:00:00Z");
            let own = bytes / 3 + usize::from(at == 0) * (bytes % 3);
            let body = "\u{10348}".repeat(own / 4) + &"b".repeat(own % 4);
            assert!((0x1_0000..=4 * 65_536).contains(&body.len()));
            node["body"] = body.into();
            all.push(node);
        }
        all
    };
    let least = 3 * 0x1_0000;
    let short = room(&with_bodies(filled(least)).expect("a list with room"));
    let whole = least + LIST_ROOM - short;
    let got = with_bodies(filled(whole)).expect("the list that fills the room");
    assert_eq!((got.len() as u64, room(&got)), (count + 3, LIST_ROOM));
    assert!(room(&got) < 16_777_216 && room(&got) < 22_369_621);
    let past = with_bodies(filled(whole + 1)).expect_err("one byte more");
    assert_eq!(word(&past), as_unread(Unread::Cut));
}

/// The open changes, with or without their bodies, as the caller's own or
/// anyone's: each filter with the document asked first and its twin.
fn open_lists() -> [(wit_site::ChangeFilter, &'static str, &'static str); 4] {
    let of = |bodies, author| wit_site::ChangeFilter {
        bodies,
        author,
        ..walk_filter(world::ChangeStates::Open)
    };
    let me = || Some(world::Author::Me);
    [
        (of(false, None), "PullsList", "PullsListPage"),
        (of(false, me()), "PullsListViewer", "PullsListViewerPage"),
        (of(true, None), "PullsListBodies", "PullsListBodiesPage"),
        (
            of(true, me()),
            "PullsListViewerBodies",
            "PullsListViewerBodiesPage",
        ),
    ]
}

/// Plain changes numbered from one, each with a short body.
fn plain_changes(count: u64) -> Vec<serde_json::Value> {
    (1..=count)
        .map(|n| {
            let mut node = walked_node(n, Some(101), "2026-01-02T00:00:00Z");
            node["body"] = "b".into();
            node
        })
        .collect()
}

/// The answer of a site that gives none to a question.
type NoAnswer = fn() -> Result<transport::Answer, transport::Error>;

/// The site's word that a question passed its limits, `data` beside it.
fn past_limits(data: &str) -> Result<transport::Answer, transport::Error> {
    let body = format!(
        r#"{{"data": {data}, "errors": [{{"type": "RESOURCE_LIMITS_EXCEEDED",
            "message": "Resource limits for this query exceeded."}}]}}"#
    );
    super::tests::answered(200, &[], body.as_bytes())
}

/// GitHub gives a large page of some projects no answer: a 502, a 504, or
/// the word that the question passed its resource limits, with or without
/// data beside it. The same place is asked again on the list's twin, on
/// each of the four lists, and the list is whole; refused at the smallest
/// page too, it is the failure of the read, as it was.
#[test]
fn a_page_github_gives_no_answer_to_is_asked_smaller() {
    name_the_project();
    let no_answers: [(NoAnswer, &str); 4] = [
        (
            || super::tests::answered(502, &[], b"<html>"),
            "Unavailable",
        ),
        (|| super::tests::answered(504, &[], b""), "Unavailable"),
        (|| past_limits("null"), "Refused"),
        (|| past_limits(r#"{"repository": null}"#), "Unread"),
    ];
    for (no_answer, said) in no_answers {
        for (filter, own, twin) in open_lists() {
            let steps: &[u64] = match filter.bodies {
                true => &[100, 25, 12],
                false => &[100, 100, 50, 25],
            };
            for refused in 1..=steps.len() {
                let mut site = pulls_site(plain_changes(30), |_, _| false);
                let handle = CodeHost::default();
                let mut turn = 0;
                let (got, asked) = answering(
                    "code-host.changes",
                    move |request| {
                        turn += 1;
                        match turn > refused {
                            true => site(request),
                            false => no_answer(),
                        }
                    },
                    || handle.changes(filter.clone(), 1000),
                );
                let names: Vec<_> = asked.iter().map(|r| super::tests::question(r).0).collect();
                assert_eq!(names[0], own);
                assert!(names[1..].iter().all(|name| name == twin), "{names:?}");
                let rows = CodeHost::take_reports(&handle).len();
                if refused == steps.len() {
                    assert_eq!(sizes(&asked), steps, "{own}");
                    let failed = format!("{:?}", got.expect_err("no answer at any size"));
                    assert!(failed.contains(said), "{own}: {failed}");
                    assert_eq!(rows, 1);
                    continue;
                }
                let sizes = sizes(&asked);
                assert_eq!(sizes[..=refused], steps[..=refused], "{own}");
                assert!(sizes[refused..].iter().all(|size| *size == steps[refused]));
                assert_eq!(got.expect("the whole list").len(), 30, "{own}");
                assert_eq!(rows, 0);
            }
        }
    }
}

/// The twin of a list without bodies asks no merge state and no counts,
/// and a change of it says so: its merge state is not known and its size is
/// not given, never one made up. The pages answered before the refusal keep
/// theirs, and nothing else of a change differs. A list with bodies has
/// both on every page.
#[test]
fn a_change_of_a_page_without_merge_state_says_it_is_not_known() {
    name_the_project();
    let slow = [
        "mergeable",
        "mergeStateStatus",
        "additions",
        "deletions",
        "changedFiles",
    ];
    for (filter, own, twin) in open_lists() {
        let asks = |name: &str, word: &str| {
            let document = crate::corpus::document(name).expect("a persisted document");
            document.text.split_whitespace().any(|w| w == word)
        };
        assert!(slow.iter().all(|word| asks(own, word)));
        assert!(
            slow.iter().all(|word| asks(twin, word) == filter.bodies),
            "{twin}"
        );
        let mut all = plain_changes(150);
        let mut lean = pulls_site(all.clone(), |_, _| false);
        if !filter.bodies {
            for node in &mut all {
                let node = node.as_object_mut().unwrap();
                node.retain(|name, _| !slow.contains(&name.as_str()));
            }
            // The page without them, as its document gives it.
            let mut full = lean;
            let mut bare = pulls_site(all, |_, _| false);
            let answer = move |request: &transport::Outbound| match super::tests::question(request)
                .0
                .ends_with("Page")
            {
                true => bare(request),
                false => full(request),
            };
            let got = later_page_refused(filter, answer);
            for (at, change) in got.iter().enumerate() {
                let known = !matches!(change.merge_state, world::Mergeable::Unknown);
                assert_eq!((known, change.size.is_some()), (at < 100, at < 100), "{at}");
                let mut same = change.clone();
                same.merge_state = got[0].merge_state;
                same.size = got[0].size;
                let want =
                    crate::reads_graphql::pull_of(&plain_changes(at as u64 + 1)[at], Some(7));
                assert_eq!(format!("{same:?}"), format!("{:?}", want.unwrap().unwrap()));
            }
            continue;
        }
        let got = later_page_refused(filter, move |request| lean(request));
        assert!(got
            .iter()
            .all(|change| change.size.is_some()
                && matches!(change.merge_state, world::Mergeable::Yes)));
    }
}

/// The list of 150 where the second page is refused once, read whole.
fn later_page_refused(
    filter: wit_site::ChangeFilter,
    mut site: impl FnMut(&transport::Outbound) -> Result<transport::Answer, transport::Error> + 'static,
) -> Vec<wit_site::ChangeDigest> {
    let mut turn = 0;
    let (got, _) = answering(
        "code-host.changes",
        move |request| {
            turn += 1;
            match turn {
                2 => super::tests::answered(502, &[], b""),
                _ => site(request),
            }
        },
        || CodeHost::default().changes(filter, 1000),
    );
    let got = got.expect("the whole list");
    assert_eq!(got.len(), 150);
    got
}

/// An ask that names its numbers is asked number by number where the one
/// question gets no answer, with or without bodies, for the caller's own or
/// for anyone's: the changes are the same, each with its real merge state
/// and size, and a number the site holds not is none. One refused alone
/// fails the read, and an ask of one number is asked once.
#[test]
fn changes_by_number_are_asked_one_by_one_where_all_get_no_answer() {
    name_the_project();
    let numbers = |count: u64| (1..=count).map(|n| n.to_string()).collect::<Vec<_>>();
    let answer = |number: u64| {
        let node = &plain_changes(number)[number as usize - 1];
        let (node, errors) = match number {
            4 => (
                serde_json::Value::Null,
                serde_json::json!([{"type": "NOT_FOUND",
                "path": ["repository", "s0"], "message": "none"}]),
            ),
            _ => (node.clone(), serde_json::Value::Null),
        };
        let body = serde_json::json!({"errors": errors, "data": {
            "viewer": {"databaseId": 101}, "repository": {"databaseId": 7, "s0": node}}});
        super::tests::sent(body.to_string().into_bytes())
    };
    let refusals: [NoAnswer; 4] = [
        || super::tests::answered(502, &[], b""),
        || super::tests::answered(504, &[], b""),
        || past_limits("null"),
        || Err(transport::Error::TooLarge),
    ];
    for refusal in refusals {
        for (filter, _, _) in open_lists() {
            let ask = |count| wit_site::ChangeFilter {
                numbers: numbers(count),
                states: world::ChangeStates::All,
                ..filter.clone()
            };
            let site = move |request: &transport::Outbound| match super::tests::question(request).1
                ["number"]
                .as_str()
            {
                None => refusal(),
                Some(number) => answer(number.parse().unwrap()),
            };
            let handle = CodeHost::default();
            let (got, asked) =
                answering("code-host.changes", site, || handle.changes(ask(10), 1000));
            let got = got.expect("each number");
            let told: Vec<_> = got.iter().map(|change| change.no.as_str()).collect();
            assert_eq!(told, ["1", "2", "3", "5", "6", "7", "8", "9", "10"]);
            assert_eq!(asked.len(), 11);
            assert!(CodeHost::take_reports(&handle).is_empty());
            for change in &got {
                assert!(matches!(change.merge_state, world::Mergeable::Yes));
                assert!(change.size.is_some());
                assert_eq!(change.body.is_some(), filter.bodies);
            }
            for (count, asks) in [(10, 2), (1, 1)] {
                let (got, asked) = answering(
                    "code-host.changes",
                    move |_| refusal(),
                    || handle.changes(ask(count), 1000),
                );
                assert!(got.is_err());
                assert_eq!(asked.len(), asks);
                assert_eq!(CodeHost::take_reports(&handle).len(), 1);
            }
        }
    }
}

/// What a smaller page does not cure is asked no second time: another
/// failure of the server, a spent budget, a limit that names no time, and
/// a refusal.
#[test]
fn a_failure_a_smaller_page_does_not_cure_is_asked_no_smaller() {
    name_the_project();
    let answers: [NoAnswer; 5] = [
        || super::tests::answered(500, &[], b""),
        || super::tests::answered(503, &[], b""),
        || super::tests::answered(429, &[], b""),
        || super::tests::answered(401, &[], b""),
        || {
            let body = br#"{"data": null, "errors": [{"type": "RATE_LIMITED",
                "message": "of RESOURCE_LIMITS_EXCEEDED"}]}"#;
            super::tests::answered(200, &[], body)
        },
    ];
    for answer in answers {
        for (filter, own, _) in open_lists() {
            let (got, asked) = answering(
                "code-host.changes",
                move |_| answer(),
                || CodeHost::default().changes(filter, 1000),
            );
            assert!(got.is_err());
            assert_eq!(sizes(&asked), [100], "{own}");
        }
    }
}

/// A change opened or closed while the smaller pages are read moves the
/// count: the walk goes on from its place, and every change that stood
/// open the whole time is read once. The list by its last update has no
/// such place, so there a moved count is inconsistent, as a moved count
/// between whole pages is.
#[test]
fn a_count_that_moves_between_smaller_pages_is_no_error() {
    name_the_project();
    let site = |most: usize| {
        let mut turn = 0u64;
        let all = plain_changes(130);
        move |request: &transport::Outbound| {
            let (_, words) = super::tests::question(request);
            let size = words["first"].as_str().map_or(100, |n| n.parse().unwrap());
            if size > most {
                return super::tests::answered(502, &[], b"");
            }
            turn += 1;
            let (nodes, more, next) = super::tests::part(&all, &words, "after", 100);
            // One is closed behind the walk, two are opened, and so on.
            let total = 130 + turn % 3 - 1;
            super::tests::answered(200, &[], &walked_page(total, more, next.as_deref(), nodes))
        }
    };
    let filter = |updated_since| wit_site::ChangeFilter {
        updated_since,
        ..walk_filter(world::ChangeStates::Open)
    };
    let (got, asked) = answering("code-host.changes", site(25), || {
        CodeHost::default().changes(filter(None), 1000)
    });
    let got = got.expect("the list to its end");
    assert_eq!(got.len(), 130);
    assert_eq!(asked.len(), 9, "three refusals, and nothing read twice");
    for (most, since) in [(100, None), (25, Some(0))] {
        let (got, _) = answering("code-host.changes", site(most), || {
            CodeHost::default().changes(filter(since), 1000)
        });
        assert_eq!(
            word(&got.expect_err("the count moved")),
            as_unread(Unread::Inconsistent)
        );
    }
}

/// A walk on smaller pages whose count stands and whose changes fall short
/// of it is no whole list, with bodies and without them.
#[test]
fn smaller_pages_that_end_short_of_a_standing_count_are_inconsistent() {
    name_the_project();
    for (filter, _, twin) in open_lists() {
        for (total, whole) in [(30, true), (31, false)] {
            let all = plain_changes(30);
            let site = move |request: &transport::Outbound| {
                let (name, words) = super::tests::question(request);
                if !name.ends_with("Page") {
                    return super::tests::answered(502, &[], b"");
                }
                let (nodes, more, next) = super::tests::part(&all, &words, "after", 100);
                let page = walked_page(total, more, next.as_deref(), nodes);
                let mut page: serde_json::Value = serde_json::from_slice(&page).unwrap();
                page["data"]["viewer"] = serde_json::json!({"databaseId": 101});
                super::tests::sent(page.to_string().into_bytes())
            };
            let handle = CodeHost::default();
            let (got, _) = answering("code-host.changes", site, || {
                handle.changes(filter.clone(), 1000)
            });
            match whole {
                true => assert_eq!(got.expect("the whole list").len(), 30, "{twin}"),
                false => assert_eq!(
                    word(&got.expect_err("one is missing")),
                    as_unread(Unread::Inconsistent),
                    "{twin}"
                ),
            }
        }
    }
}

// ------------------------------- the lists beside a change of many links
//
// Three changes, the second another account's with more links or labels
// than the document asks a page of. A question other than the list's own is
// refused, as a host that does not know it refuses it.

/// The three changes: 1 and 3 of the account asking, whole, and between
/// them 2 of another account, in the state `closed` says, made `many`.
fn three_changes(many: Many, closed: bool) -> Vec<serde_json::Value> {
    (1..=3)
        .map(|n| {
            let by = if n == 2 { OTHER } else { OWN };
            let mut node = change_by(walked_node(n, None, "2026-01-02T00:00:00Z"), by);
            node["body"] = "b".into();
            if n != 2 {
                return node;
            }
            if closed {
                node["state"] = "CLOSED".into();
                node["closedAt"] = "2026-01-02T00:00:00Z".into();
            }
            many(node, 7)
        })
        .collect()
}

/// What `changes` answers over the three changes, the site narrowing by
/// no word but the page.
fn beside_many(
    many: Many,
    closed: bool,
    filter: wit_site::ChangeFilter,
) -> Result<wit_site::WholeChangeDigest, wit_site::Outcome> {
    name_the_project();
    let mut site = pulls_site(three_changes(many, closed), |_, _| false);
    let site = move |request: &transport::Outbound| {
        let (name, _) = super::tests::question(request);
        match name.starts_with("PullsList") {
            true => site(request),
            false => links_site(request, 7, &[]),
        }
    };
    answering("code-host.changes", site, || {
        CodeHost::default().changes(filter, 100)
    })
    .0
}

/// The filter of the states and the author named.
fn asked_of(states: world::ChangeStates, author: Option<world::Author>) -> wit_site::ChangeFilter {
    wit_site::ChangeFilter {
        author,
        ..walk_filter(states)
    }
}

/// Fifty links and a hundred labels are whole on their pages: every list
/// below reads the three changes.
#[test]
fn a_change_of_full_pages_reads_whole_in_every_changes_list() {
    let (open, all) = (world::ChangeStates::Open, world::ChangeStates::All);
    for (closed, bodies, states) in [
        (false, false, open),
        (false, true, open),
        (true, false, all),
    ] {
        let filter = wit_site::ChangeFilter {
            bodies,
            ..asked_of(states, None)
        };
        let got = beside_many(full_pages, closed, filter).expect("the three changes");
        let numbers: Vec<_> = got.iter().map(|change| change.no.as_str()).collect();
        assert_eq!(numbers, ["1", "2", "3"]);
        assert_eq!((got[1].closes.len(), got[1].marks.len()), (50, 100));
    }
}

/// The open changes of every author stand beside one of fifty one links.
#[test]
fn the_open_changes_stand_beside_one_of_many_links() {
    let filter = asked_of(world::ChangeStates::Open, None);
    let got = beside_many(many_links, false, filter).expect("the changes beside it");
    assert_eq!(listed(&got), ["1", "3"]);
}

/// The open changes of every author stand beside one of a hundred and one labels.
#[test]
fn the_open_changes_stand_beside_one_of_many_labels() {
    let filter = asked_of(world::ChangeStates::Open, None);
    let got = beside_many(many_labels, false, filter).expect("the changes beside it");
    assert_eq!(listed(&got), ["1", "3"]);
}

/// The open changes with their bodies stand beside one of fifty one links.
#[test]
fn the_open_changes_with_bodies_stand_beside_one_of_many_links() {
    let filter = wit_site::ChangeFilter {
        bodies: true,
        ..asked_of(world::ChangeStates::Open, None)
    };
    let got = beside_many(many_links, false, filter).expect("the changes beside it");
    assert_eq!(listed(&got), ["1", "3"]);
}

/// The open changes with their bodies stand beside one of a hundred and one labels.
#[test]
fn the_open_changes_with_bodies_stand_beside_one_of_many_labels() {
    let filter = wit_site::ChangeFilter {
        bodies: true,
        ..asked_of(world::ChangeStates::Open, None)
    };
    let got = beside_many(many_labels, false, filter).expect("the changes beside it");
    assert_eq!(listed(&got), ["1", "3"]);
}

/// The changes of every state stand beside a closed one of fifty one links.
#[test]
fn the_changes_of_every_state_stand_beside_a_closed_one_of_many_links() {
    let filter = asked_of(world::ChangeStates::All, None);
    let got = beside_many(many_links, true, filter).expect("the changes beside it");
    assert_eq!(listed(&got), ["1", "3"]);
}

/// The changes of every state stand beside a closed one of a hundred and one labels.
#[test]
fn the_changes_of_every_state_stand_beside_a_closed_one_of_many_labels() {
    let filter = asked_of(world::ChangeStates::All, None);
    let got = beside_many(many_labels, true, filter).expect("the changes beside it");
    assert_eq!(listed(&got), ["1", "3"]);
}

/// The open changes of the account asking are read beside another
/// account's of fifty one links, which the ask leaves out.
#[test]
fn the_own_changes_stand_beside_anothers_of_many_links() {
    let filter = asked_of(world::ChangeStates::Open, Some(world::Author::Me));
    let got = beside_many(many_links, false, filter).expect("the changes beside it");
    assert_eq!(
        got.iter()
            .map(|change| change.no.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

/// The open changes of the account asking are read beside another
/// account's of a hundred and one labels, which the ask leaves out.
#[test]
fn the_own_changes_stand_beside_anothers_of_many_labels() {
    let filter = asked_of(world::ChangeStates::Open, Some(world::Author::Me));
    let got = beside_many(many_labels, false, filter).expect("the changes beside it");
    assert_eq!(
        got.iter()
            .map(|change| change.no.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

/// The changes of every state of the account asking are read beside
/// another account's closed one of fifty one links, which the ask leaves out.
#[test]
fn the_own_changes_of_every_state_stand_beside_anothers_of_many_links() {
    let filter = asked_of(world::ChangeStates::All, Some(world::Author::Me));
    let got = beside_many(many_links, true, filter).expect("the changes beside it");
    assert_eq!(
        got.iter()
            .map(|change| change.no.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

/// The changes of every state of the account asking are read beside
/// another account's closed one of a hundred and one labels, which the ask leaves out.
#[test]
fn the_own_changes_of_every_state_stand_beside_anothers_of_many_labels() {
    let filter = asked_of(world::ChangeStates::All, Some(world::Author::Me));
    let got = beside_many(many_labels, true, filter).expect("the changes beside it");
    assert_eq!(
        got.iter()
            .map(|change| change.no.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

/// The open changes of a named account are read beside another
/// account's of fifty one links, which the ask leaves out.
#[test]
fn the_changes_of_a_named_account_stand_beside_anothers_of_many_links() {
    let filter = asked_of(
        world::ChangeStates::Open,
        Some(world::Author::Account(OWN.to_string())),
    );
    let got = beside_many(many_links, false, filter).expect("the changes beside it");
    assert_eq!(
        got.iter()
            .map(|change| change.no.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

/// The open changes of a named account are read beside another
/// account's of a hundred and one labels, which the ask leaves out.
#[test]
fn the_changes_of_a_named_account_stand_beside_anothers_of_many_labels() {
    let filter = asked_of(
        world::ChangeStates::Open,
        Some(world::Author::Account(OWN.to_string())),
    );
    let got = beside_many(many_labels, false, filter).expect("the changes beside it");
    assert_eq!(
        got.iter()
            .map(|change| change.no.as_str())
            .collect::<Vec<_>>(),
        ["1", "3"]
    );
}

/// The delta of the changes answers the changes beside one of fifty one
/// links whose question is refused: those before it and those behind it, and
/// says that it is still to come.
#[test]
fn the_change_delta_stands_beside_one_of_many_links() {
    name_the_project();
    let nodes = (1..=3)
        .map(|n| match n {
            2 => many_links(change_by(delta_pr_node(n, DELTA_S0), OTHER), 7001),
            _ => delta_pr_node(n, DELTA_S0),
        })
        .collect();
    let page = delta_changes_page(3, nodes, None);
    let site = move |request: &transport::Outbound| {
        if request.path != "/graphql" {
            return ok(b"[]");
        }
        match super::tests::question(request).0.starts_with("DeltaPulls") {
            true => ok(&page),
            false => links_site(request, 7, &[]),
        }
    };
    let (got, _) = answering("code-host.delta", site, || {
        let first = CodeHost::default().delta(None, 10)?;
        let from = Some(first.next.clone());
        Ok::<_, world::Outcome>((first, CodeHost::default().delta(from, 10)?))
    });
    let (first, second) = got.expect("the changes beside it");
    assert_eq!(listed(&first.changes), ["1", "3"]);
    assert!(second.changes.is_empty());
    assert!(first.more && second.more);
}

/// The delta of the changes answers the changes beside one of
/// a hundred and one labels.
#[test]
fn the_change_delta_stands_beside_one_of_many_labels() {
    name_the_project();
    let nodes = (1..=3)
        .map(|n| match n {
            2 => many_labels(change_by(delta_pr_node(n, DELTA_S0), OTHER), 7001),
            _ => delta_pr_node(n, DELTA_S0),
        })
        .collect();
    let page = delta_changes_page(3, nodes, None);
    let site = move |request: &transport::Outbound| {
        if request.path != "/graphql" {
            return ok(b"[]");
        }
        match super::tests::question(request).0.starts_with("DeltaPulls") {
            true => ok(&page),
            false => links_site(request, 7, &[]),
        }
    };
    let (got, _) = answering("code-host.delta", site, || {
        CodeHost::default().delta(None, 10)
    });
    let got = got.expect("the changes beside it");
    assert_eq!(listed(&got.changes), ["1", "3"]);
}

// ------------------------------- the links of a change past its first page

/// A list of changes, each by its account and the count of its links, in
/// the order of their numbers from 1.
fn of_links(changes: &[(u64, u64)]) -> Vec<serde_json::Value> {
    (1..)
        .zip(changes)
        .map(|(n, (by, links))| {
            let node = change_by(walked_node(n, None, "2026-01-02T00:00:00Z"), *by);
            closing(node, 7, *links)
        })
        .collect()
}

/// What a question for links is told in place of its links, by how many
/// were asked before it; None is the links.
type Told = fn(usize) -> Option<Result<transport::Answer, transport::Error>>;

/// Every question is answered.
const LINKS_GIVEN: Told = |_| None;

/// The host does not know the question for links.
const NOT_KNOWN: Told = |_| Some(Err(transport::Error::Refused(transport::Rule::Route)));

/// The changes a read gave, and its requests.
type Linked<T> = (
    Result<wit_site::WholeChangeDigest, wit_site::Outcome>,
    Vec<T>,
);

/// What the ask for `changes` answers, and whose links it asked, each
/// question for links told as `told` says. `total` is the count the site
/// gives, where it is not the count of the changes.
fn linked(
    changes: &[(u64, u64)],
    filter: wit_site::ChangeFilter,
    told: Told,
    total: Option<u64>,
) -> Linked<u64> {
    let (got, asked) = linked_as(changes, filter, told, total);
    (got, links_asked(&asked))
}

/// [`linked`], with every request.
fn linked_as(
    changes: &[(u64, u64)],
    filter: wit_site::ChangeFilter,
    told: Told,
    total: Option<u64>,
) -> Linked<transport::Outbound> {
    name_the_project();
    let nodes = of_links(changes);
    let held: Vec<(u64, u64)> = (1..)
        .zip(changes)
        .map(|(n, (_, links))| (n, *links))
        .collect();
    let mut list = pulls_site(nodes.clone(), |_, _| false);
    let numbers = filter.numbers.clone();
    let mut before = 0;
    let site = move |request: &transport::Outbound| {
        let (name, _) = super::tests::question(request);
        if name.starts_with("PullsByNumber") {
            let mut project = serde_json::json!({"databaseId": 7});
            for (at, no) in numbers.iter().enumerate() {
                let no: usize = no.parse().expect("a number");
                project[format!("s{at}")] = nodes[no - 1].clone();
            }
            let body = serde_json::json!({"data": {"viewer": {"databaseId": OWN},
                "repository": project}});
            return super::tests::sent(body.to_string().into_bytes());
        }
        if !name.starts_with("PullsList") {
            before += 1;
            return told(before - 1).unwrap_or_else(|| links_site(request, 7, &held));
        }
        let answer = list(request)?;
        let Some(total) = total else {
            return Ok(answer);
        };
        let mut page: serde_json::Value =
            serde_json::from_slice(&answer.body).expect("the page reads");
        page["data"]["repository"]["pullRequests"]["totalCount"] = total.into();
        super::tests::sent(page.to_string().into_bytes())
    };
    answering("code-host.changes", site, || {
        CodeHost::default().changes(filter, 100)
    })
}

/// The open changes, of every author or of the one named.
fn open_of(author: Option<world::Author>) -> wit_site::ChangeFilter {
    asked_of(world::ChangeStates::Open, author)
}

/// The numbers of the changes read, each with the count of its links.
fn links_read(got: &Result<wit_site::WholeChangeDigest, wit_site::Outcome>) -> Vec<(&str, usize)> {
    got.as_ref()
        .expect("the changes")
        .iter()
        .map(|change| (change.no.as_str(), change.closes.len()))
        .collect()
}

/// The word of a list that is not handed over whole.
fn cut<T>(got: &Result<T, wit_site::Outcome>) -> bool {
    matches!(got, Err(wit_site::Outcome::Unread(world::Unread::Cut)))
}

/// A change of more links than its list gives is read whole, whoever wrote
/// it, up to five hundred: a hundred of them to a question.
#[test]
fn the_links_past_a_lists_page_are_read_a_hundred_at_a_time() {
    for by in [OWN, MEMBER, OTHER] {
        for (links, questions) in [(50, 0), (51, 1), (100, 1), (101, 2), (500, 5)] {
            let (got, asked) = linked(&[(OWN, 1), (by, links)], open_of(None), LINKS_GIVEN, None);
            assert_eq!(links_read(&got), [("1", 1), ("2", links as usize)]);
            assert_eq!(asked, vec![2; questions], "{links} links");
            let change = &got.expect("the changes")[1];
            let last = (1000 + links).to_string();
            assert!(matches!(change.closes.last(),
                Some(world::RefBlueprintNo::Here(no)) if *no == last));
        }
    }
    let me = open_of(Some(world::Author::Me));
    let (got, asked) = linked(&[(OWN, 51), (OTHER, 51)], me, LINKS_GIVEN, None);
    assert_eq!((links_read(&got), asked), (vec![("1", 51)], vec![1]));
}

/// A change from a fork of more than five hundred links is left out of the
/// list and asked nothing; where its branch is in the repository, the list is
/// cut, whoever opened it.
#[test]
fn a_change_of_more_than_five_hundred_links_is_left_out_only_from_a_fork() {
    let two = [(OWN, 1), (OTHER, 501), (OTHER, 501)];
    let (got, asked) = linked(&two, open_of(None), LINKS_GIVEN, None);
    assert_eq!((links_read(&got), asked), (vec![("1", 1)], vec![]));
    let me = Some(world::Author::Me);
    for (by, author) in [(OWN, None), (MEMBER, None), (OWN, me)] {
        let two = [(OTHER, 1), (by, 501)];
        let (got, _) = linked(&two, open_of(author), LINKS_GIVEN, None);
        assert!(cut(&got), "{got:?}");
    }
}

/// A change left out still counts for the total the site gives.
#[test]
fn a_change_left_out_counts_for_the_total_of_the_list() {
    let three = [(OWN, 1), (OTHER, 501), (OWN, 1)];
    let (got, _) = linked(&three, open_of(None), LINKS_GIVEN, Some(3));
    assert_eq!(links_read(&got), [("1", 1), ("3", 1)]);
    for total in [2, 4] {
        let (got, _) = linked(&three, open_of(None), LINKS_GIVEN, Some(total));
        assert!(matches!(
            got,
            Err(wit_site::Outcome::Unread(world::Unread::Inconsistent))
        ));
    }
}

/// Where the host does not know the question, a change of many links from a
/// fork is left out; one whose branch is in the repository cuts the list.
#[test]
fn a_host_that_does_not_know_the_question_for_links_leaves_the_change_out() {
    let three = [(OWN, 1), (OTHER, 51), (OWN, 1)];
    let (got, _) = linked(&three, open_of(None), NOT_KNOWN, None);
    assert_eq!(links_read(&got), [("1", 1), ("3", 1)]);
    let me = Some(world::Author::Me);
    for (by, author) in [(OWN, None), (MEMBER, None), (OWN, me)] {
        let two = [(by, 51), (OTHER, 1)];
        let (got, _) = linked(&two, open_of(author), NOT_KNOWN, None);
        assert!(cut(&got), "{got:?}");
    }
}

/// One call asks five questions for links at most: the changes past them
/// are left out.
#[test]
fn one_call_asks_five_questions_for_links_and_leaves_the_rest_out() {
    let (got, asked) = linked(&[(OTHER, 51); 7], open_of(None), LINKS_GIVEN, None);
    let whole = ["1", "2", "3", "4", "5"].map(|no| (no, 51));
    assert_eq!(links_read(&got), whole);
    assert_eq!(asked, [1, 2, 3, 4, 5]);
    // One that needs more of them than are left is asked nothing.
    let long = [(OTHER, 250), (OTHER, 250), (OTHER, 150)];
    let (got, asked) = linked(&long, open_of(None), LINKS_GIVEN, None);
    assert_eq!(links_read(&got), [("1", 250), ("3", 150)]);
    // The one that needs the fewest goes first.
    assert_eq!(asked, [3, 3, 1, 1, 1]);
}

/// A change whose branch is in the repository is read before those from a
/// fork, so it is whole behind any number of them, however long, whoever
/// opened it.
#[test]
fn a_change_of_the_repository_is_read_whole_behind_five_from_forks() {
    for (by, links) in [OWN, MEMBER]
        .into_iter()
        .flat_map(|by| [51, 500, 501].map(|n| (by, n)))
    {
        let mut changes = vec![(OTHER, links); 5];
        changes.push((by, 51));
        let (got, asked) = linked(&changes, open_of(None), LINKS_GIVEN, None);
        assert_eq!(links_read(&got).last(), Some(&("6", 51)), "{links} links");
        let want = if links == 51 {
            vec![6, 1, 2, 3, 4]
        } else {
            vec![6]
        };
        assert_eq!(asked, want, "{links} links");
    }
}

/// A change named by its number is read whole, or the read is cut: never
/// an answer without it.
#[test]
fn a_change_named_by_its_number_is_whole_or_cut_and_never_missing() {
    let named = || wit_site::ChangeFilter {
        numbers: vec!["2".to_string()],
        ..asked_of(world::ChangeStates::All, None)
    };
    let (got, asked) = linked(&[(OWN, 1), (OTHER, 51)], named(), LINKS_GIVEN, None);
    assert_eq!((links_read(&got), asked), (vec![("2", 51)], vec![2]));
    for (links, told) in [(501, LINKS_GIVEN), (51, NOT_KNOWN)] {
        let (got, _) = linked(&[(OWN, 1), (OTHER, links)], named(), told, None);
        assert!(cut(&got), "{got:?}");
    }
}

/// The blueprints a filter names are sought among all the links that were
/// read, those past the list's own page too.
#[test]
fn a_filter_of_closed_blueprints_reads_the_links_past_the_page() {
    let closing_only = |no: &str| wit_site::ChangeFilter {
        closing: vec![no.to_string()],
        ..open_of(None)
    };
    let three = [(OTHER, 1), (OTHER, 51), (OTHER, 0)];
    for (no, want) in [
        ("1001", vec![("1", 1), ("2", 51)]),
        ("1051", vec![("2", 51)]),
        ("1052", vec![]),
    ] {
        let (got, asked) = linked(&three, closing_only(no), LINKS_GIVEN, None);
        assert_eq!((links_read(&got), asked), (want, vec![2]), "{no}");
    }
    let (got, _) = linked(
        &[(OTHER, 1), (OTHER, 501)],
        closing_only("1001"),
        LINKS_GIVEN,
        None,
    );
    assert_eq!(links_read(&got), [("1", 1)]);
}

/// A change that the ask leaves out by another word than its links is
/// asked nothing more.
#[test]
fn a_change_the_ask_leaves_out_is_asked_no_question_for_its_links() {
    use world::{Author, Mark, State};
    let filters = [
        open_of(Some(Author::Me)),
        open_of(Some(Author::Account(OWN.to_string()))),
        wit_site::ChangeFilter {
            carrying: vec![
                Mark::State(State::Running),
                Mark::State(State::AwaitingMerge),
            ],
            ..open_of(None)
        },
        wit_site::ChangeFilter {
            merged_since: Some(1),
            ..asked_of(world::ChangeStates::All, None)
        },
        wit_site::ChangeFilter {
            updated_since: Some(1_800_000_000),
            ..open_of(None)
        },
        wit_site::ChangeFilter {
            numbers: vec!["1".to_string(), "2".to_string()],
            ..open_of(Some(Author::Account(OWN.to_string())))
        },
    ];
    for (at, filter) in filters.into_iter().enumerate() {
        for links in [51, 501] {
            let (got, asked) = linked(
                &[(OWN, 1), (OTHER, links)],
                filter.clone(),
                LINKS_GIVEN,
                None,
            );
            let got = got.map_err(|word| (at, word)).expect("the changes");
            assert!(got.iter().all(|change| change.no != "2"), "filter {at}");
            assert!(asked.is_empty(), "filter {at}: {asked:?}");
        }
    }
}

/// A question for links that the host ends, by its time or by its count,
/// is the last one of the call, and never costs the list: the changes not
/// read by then are left out, the others stand.
#[test]
fn a_question_for_links_that_the_host_ends_never_costs_the_list() {
    use transport::Error;
    use world::Sent;
    let ends: [Told; 4] = [
        |_| Some(Err(Error::Timeout(Sent::Maybe))),
        |_| Some(Err(Error::Timeout(Sent::No))),
        |_| Some(Err(Error::Cut)),
        |_| Some(Err(Error::Spent)),
    ];
    let mut changes = vec![(OTHER, 51); 5];
    changes.push((OWN, 1));
    for end in ends {
        let (got, asked) = linked(&changes, open_of(None), end, None);
        assert_eq!((links_read(&got), asked), (vec![("6", 1)], vec![1]));
    }
    // Slow answers, of which the third is past the time of the call.
    let slow: Told = |before| (before > 1).then_some(Err(Error::Timeout(Sent::Maybe)));
    let (got, asked) = linked(&changes, open_of(None), slow, None);
    assert_eq!(links_read(&got), [("1", 51), ("2", 51), ("6", 1)]);
    assert_eq!(asked, [1, 2, 3]);
}

/// After a list of more than eight pages no question for links is asked.
#[test]
fn a_list_of_more_than_eight_pages_asks_no_question_for_links() {
    let of_other = || open_of(Some(world::Author::Account(OTHER.to_string())));
    for (count, whole) in [(800, vec![("1", 51)]), (801, vec![])] {
        let mut changes = vec![(OTHER, 51)];
        changes.resize(count, (OWN, 0));
        let (got, asked) = linked(&changes, of_other(), LINKS_GIVEN, None);
        assert_eq!(asked.len(), whole.len());
        assert_eq!(links_read(&got), whole);
    }
}

/// A question for links that is answered with no links leaves its change
/// out, and the next change is asked. One the site is not there for or
/// refuses, or that is past a limit that names no time, is the last one.
#[test]
fn a_question_for_links_that_the_site_fails_leaves_that_change_out() {
    use transport::Error;
    const LIMIT: &[u8] = br#"{"message": "You have exceeded a secondary rate limit."}"#;
    let next: [Told; 2] = [
        |before| (before == 0).then(|| ok(br#"{"data": null}"#)),
        |before| (before == 0).then_some(Err(Error::TooLarge)),
    ];
    let last: [Told; 7] = [
        |before| (before == 0).then(|| answered(502, &[], b"")),
        |before| (before == 0).then(|| answered(504, &[], b"")),
        |before| (before == 0).then(|| answered(403, &[], b"{}")),
        |before| (before == 0).then(|| answered(403, &[], LIMIT)),
        |before| (before == 0).then(|| answered(429, &[], b"{}")),
        |before| (before == 0).then_some(Err(Error::Unavailable(world::Sent::Maybe))),
        |before| (before == 0).then_some(Err(Error::Refused(transport::Rule::Route))),
    ];
    let three = [(OTHER, 51), (OTHER, 51), (OWN, 1)];
    for (at, fail) in next.into_iter().enumerate() {
        let (got, asked) = linked(&three, open_of(None), fail, None);
        assert_eq!(links_read(&got), [("2", 51), ("3", 1)], "answer {at}");
        assert_eq!(asked, [1, 2], "answer {at}");
    }
    for (at, fail) in last.into_iter().enumerate() {
        let (got, asked) = linked(&three, open_of(None), fail, None);
        assert_eq!(links_read(&got), [("3", 1)], "answer {at}");
        assert_eq!(asked, [1], "answer {at}");
    }
}

/// The site's own limit and a credential no longer good fail the read, as
/// they do on any page.
#[test]
fn a_question_for_links_past_the_sites_limit_fails_the_read() {
    let two = [(OTHER, 51), (OWN, 1)];
    let limit: Told = |_| {
        let until = [("x-ratelimit-reset", "1800000000")];
        Some(super::tests::answered(429, &until, b"{}"))
    };
    let (got, _) = linked(&two, open_of(None), limit, None);
    assert!(matches!(got, Err(wit_site::Outcome::Spent(_))), "{got:?}");
    let (got, _) = linked(
        &two,
        open_of(None),
        |_| Some(super::tests::answered(401, &[], b"{}")),
        None,
    );
    assert!(matches!(got, Err(wit_site::Outcome::SignedOut)), "{got:?}");
}

/// The log names a change left out and says why: more links than are
/// read, or a fault that the next read may not meet.
#[test]
fn the_log_says_why_a_change_was_left_out() {
    let lines = |links: u64, told: Told| {
        crate::wit_shell::told_lines();
        let (got, _) = linked(&[(OWN, 1), (OTHER, links)], open_of(None), told, None);
        assert_eq!(links_read(&got), [("1", 1)]);
        let mut lines = crate::wit_shell::told_lines();
        lines.retain(|line| line.contains("#2"));
        assert_eq!(lines.len(), 1, "{lines:?}");
        lines.remove(0)
    };
    let over = lines(501, LINKS_GIVEN);
    let fault = lines(51, |_| Some(super::tests::answered(502, &[], b"")));
    assert!(over.contains("more than 500 links"), "{over}");
    assert!(fault.contains("could not be read this time"), "{fault}");
    // A list of more than eight pages says that, and no fault of the site.
    crate::wit_shell::told_lines();
    let mut changes = vec![(OTHER, 51)];
    changes.resize(801, (OWN, 0));
    let of_other = open_of(Some(world::Author::Account(OTHER.to_string())));
    let (got, _) = linked(&changes, of_other, LINKS_GIVEN, None);
    assert_eq!(links_read(&got), []);
    let told = crate::wit_shell::told_lines();
    let long: Vec<_> = told.iter().filter(|line| line.contains("#1")).collect();
    assert_eq!(long.len(), 1, "{told:?}");
    assert!(long[0].contains("a list of more than 8 pages"), "{long:?}");
    assert!(!long[0].contains("could not be read"), "{long:?}");
}

/// The questions for links come right behind the pages of the changes delta
/// and before its comments.
#[test]
fn the_change_delta_asks_for_links_before_its_comments() {
    name_the_project();
    let nodes: Vec<_> = of_links(&[(OWN, 1), (OTHER, 51), (OTHER, 51)])
        .into_iter()
        .map(|mut node| {
            node["body"] = "b".into();
            node
        })
        .collect();
    let site = move |request: &transport::Outbound| {
        if request.path != "/graphql" {
            return ok(b"[]");
        }
        match super::tests::question(request).0.as_str() {
            "DeltaPullsOldest" => {
                let body = serde_json::json!({"data": {"repository": {"databaseId": 7,
                    "pullRequests": {"totalCount": 3, "nodes": nodes,
                        "pageInfo": {"hasNextPage": false, "endCursor": null}}}}});
                super::tests::sent(body.to_string().into_bytes())
            }
            _ => links_site(request, 7, &[(2, 51), (3, 51)]),
        }
    };
    let (got, asked) = answering("code-host.delta", site, || {
        CodeHost::default().delta(None, 100)
    });
    let got = got.expect("the delta").changes;
    let links: Vec<_> = got.iter().map(|change| change.closes.len()).collect();
    assert_eq!(links, [1, 51, 51]);
    let asked: Vec<_> = asked
        .iter()
        .map(|request| match request.path == "/graphql" {
            true => super::tests::question(request).0,
            false => "comments".to_string(),
        })
        .collect();
    assert_eq!(
        asked,
        [
            "DeltaPullsOldest",
            "ChangeCloses",
            "ChangeCloses",
            "comments"
        ]
    );
}

/// A change from a fork of more labels than its list gives is left out of a
/// list, and the read is cut where the branch is in the repository or the
/// change is named by its number.
#[test]
fn a_change_of_many_labels_is_left_out_unless_it_is_asked_for() {
    name_the_project();
    let read = |by: u64, filter: wit_site::ChangeFilter| {
        let mut nodes = of_links(&[(OWN, 1), (by, 1)]);
        let running = crate::table::mark_name(&world::Mark::State(world::State::Running));
        nodes[0]["labels"] = serde_json::json!({"totalCount": 1, "nodes": [{"name": running}]});
        nodes[1] = many_labels(nodes[1].clone(), 7);
        let named = nodes[1].clone();
        let mut list = pulls_site(nodes, |_, _| false);
        let site = move |request: &transport::Outbound| {
            let (name, _) = super::tests::question(request);
            match name.as_str() {
                name if name.starts_with("PullsByNumber") => {
                    let body = serde_json::json!({"data": {"viewer": {"databaseId": OWN},
                        "repository": {"databaseId": 7, "s0": named}}});
                    super::tests::sent(body.to_string().into_bytes())
                }
                _ => list(request),
            }
        };
        answering("code-host.changes", site, || {
            CodeHost::default().changes(filter, 100)
        })
        .0
    };
    let got = read(OTHER, open_of(None));
    assert_eq!(links_read(&got), [("1", 1)]);
    let running = wit_site::ChangeFilter {
        carrying: vec![world::Mark::State(world::State::Running)],
        ..open_of(None)
    };
    // The mark asked may be among the labels the list did not give.
    assert!(cut(&read(OWN, running)));
    assert!(cut(&read(OWN, open_of(None))));
    assert!(cut(&read(MEMBER, open_of(None))));
    let named = wit_site::ChangeFilter {
        numbers: vec!["2".to_string()],
        ..asked_of(world::ChangeStates::All, None)
    };
    assert!(cut(&read(OTHER, named)));
}

/// An answer that is not the one asked for leaves its change out: of
/// another project or change, a count that moves, a page that names no
/// cursor or the same one, one that breaks the rule of a cursor, and pages
/// that end short of the count or run past it.
#[test]
fn an_answer_of_links_that_does_not_add_up_leaves_the_change_out() {
    type Turned = fn(&mut serde_json::Value, usize);
    const OF: &str = "/data/repository/pullRequest/closingIssuesReferences";
    fn set(answer: &mut serde_json::Value, at: &str, to: serde_json::Value) {
        *answer.pointer_mut(at).expect("the place") = to;
    }
    let turned: [Turned; 11] = [
        |answer, _| set(answer, "/data/repository/databaseId", 8.into()),
        |answer, _| set(answer, "/data/repository/pullRequest/number", 3.into()),
        |answer, _| {
            set(
                answer,
                "/data/repository/pullRequest",
                serde_json::Value::Null,
            )
        },
        |answer, at| set(answer, &format!("{OF}/totalCount"), (251 + at).into()),
        |answer, _| {
            set(
                answer,
                &format!("{OF}/pageInfo/endCursor"),
                serde_json::Value::Null,
            )
        },
        |answer, _| set(answer, &format!("{OF}/pageInfo/endCursor"), "c100".into()),
        |answer, _| set(answer, &format!("{OF}/pageInfo/endCursor"), "a\nb".into()),
        |answer, _| set(answer, &format!("{OF}/pageInfo/hasNextPage"), false.into()),
        |answer, _| set(answer, &format!("{OF}/nodes"), serde_json::json!([])),
        // A link twice on one page, and the last link of a page again on
        // the next.
        |answer, _| set(answer, &format!("{OF}/nodes/1/number"), 1001.into()),
        |answer, at| {
            set(
                answer,
                &format!("{OF}/nodes/0/number"),
                (1001 + 99 * at).into(),
            )
        },
    ];
    // The questions asked before the answer that ends it.
    let questions = [1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 2];
    name_the_project();
    for (n, (turn, questions)) in turned.into_iter().zip(questions).enumerate() {
        let mut list = pulls_site(of_links(&[(OWN, 1), (OTHER, 251)]), |_, _| false);
        let mut before = 0;
        let site = move |request: &transport::Outbound| {
            if super::tests::question(request).0.starts_with("PullsList") {
                return list(request);
            }
            let answer = links_site(request, 7, &[(2, 251)])?;
            let mut body = serde_json::from_slice(&answer.body).expect("the answer reads");
            turn(&mut body, before);
            before += 1;
            super::tests::sent(body.to_string().into_bytes())
        };
        crate::wit_shell::told_lines();
        let (got, asked) = answering("code-host.changes", site, || {
            CodeHost::default().changes(open_of(None), 100)
        });
        assert_eq!(links_read(&got), [("1", 1)], "answer {n}");
        assert_eq!(links_asked(&asked).len(), questions, "answer {n}");
        let told = crate::wit_shell::told_lines();
        // The page that ends the list before its count is read whole.
        let why = match n {
            7 => "GitHub counts more links than it gives",
            _ => "the links could not be read this time",
        };
        let why = format!("changes left out: 1 ({why}: #2)");
        assert!(told.iter().any(|line| line.contains(&why)), "{n}: {told:?}");
    }
}

/// Every request of a read counts before the questions for links: the
/// changes of several numbers each asked alone. In the delta they come first,
/// however many changes it asks for behind its comments.
#[test]
fn every_request_of_a_read_counts_before_the_questions_for_links() {
    name_the_project();
    // Of ten numbers each asked alone after the one question of them all.
    let nodes = of_links(&[(OTHER, 51); 10]);
    let site = move |request: &transport::Outbound| {
        let (name, words) = super::tests::question(request);
        match name.as_str() {
            "PullsByNumber" => super::tests::answered(502, &[], b""),
            "PullByNumber" => {
                let at: usize = words["number"].as_str().unwrap().parse().unwrap();
                let body = serde_json::json!({"data": {"viewer": {"databaseId": OWN},
                    "repository": {"databaseId": 7, "s0": nodes[at - 1]}}});
                super::tests::sent(body.to_string().into_bytes())
            }
            _ => links_site(request, 7, &[(1, 51)]),
        }
    };
    let filter = wit_site::ChangeFilter {
        numbers: (1..=10).map(|n| n.to_string()).collect(),
        ..asked_of(world::ChangeStates::All, None)
    };
    let (got, asked) = answering("code-host.changes", site, || {
        CodeHost::default().changes(filter, 100)
    });
    assert!(cut(&got), "{got:?}");
    assert_eq!((links_asked(&asked).len(), asked.len()), (0, 11));
    // The delta's page, its comments, and one change for each comment.
    for comments in [6, 7, 20] {
        let mut node = of_links(&[(OTHER, 51)]).remove(0);
        node["body"] = "b".into();
        let instance = instance().expect("the project");
        let (owner, name) = instance.words();
        let rows: Vec<_> = (1..=comments)
            .map(|n| {
                serde_json::json!({"id": 900 + n, "body": "c", "user": null,
                    "issue_url":
                        format!("https://api.github.com/repos/{owner}/{name}/issues/{}", 70 + n),
                    "html_url":
                        format!("https://github.com/{owner}/{name}/pull/7#issuecomment-{}", 900 + n),
                    "created_at": "2026-01-02T00:00:00Z", "updated_at": "2026-01-02T00:00:00Z"})
            })
            .collect();
        let rows = serde_json::Value::from(rows).to_string();
        let site = move |request: &transport::Outbound| {
            if request.path != "/graphql" {
                return match request.path.contains("/pulls/") {
                    true => super::tests::answered(404, &[], b"{}"),
                    false => ok(rows.as_bytes()),
                };
            }
            match super::tests::question(request).0.as_str() {
                "DeltaPullsOldest" => {
                    let body = serde_json::json!({"data": {"repository": {"databaseId": 7,
                        "pullRequests": {"totalCount": 1, "nodes": [node],
                            "pageInfo": {"hasNextPage": false, "endCursor": null}}}}});
                    super::tests::sent(body.to_string().into_bytes())
                }
                _ => links_site(request, 7, &[(1, 51)]),
            }
        };
        let (got, asked) = answering("code-host.delta", site, || {
            CodeHost::default().delta(None, 100)
        });
        let got = got.expect("the delta");
        assert_eq!(got.changes[0].closes.len(), 51);
        assert_eq!(asked.len(), 3 + comments);
    }
}

// ------------------------------- a change not whole whose branch is here

/// The answers to the question for links that end the asking, and one that
/// is of its change alone.
const UNANSWERED: [Told; 8] = [
    NOT_KNOWN,
    |_| Some(Err(transport::Error::Timeout(world::Sent::Maybe))),
    |_| Some(Err(transport::Error::Spent)),
    |_| Some(answered(502, &[], b"")),
    |_| Some(answered(403, &[], b"{}")),
    |_| Some(answered(429, &[], b"{}")),
    |_| Some(ok(b"{")),
    |_| Some(ok(br#"{"data": null}"#)),
];

/// A change of many links whose branch is in the repository is whole, or the
/// list is cut, whoever opened it: where the question for its links has no
/// answer, alone and beside those from forks, where it has more than are
/// read, where the questions of the call are spent, and after a list of more
/// than eight pages.
#[test]
fn a_list_without_a_whole_change_of_the_repository_is_cut() {
    for by in [OWN, MEMBER] {
        for (at, told) in UNANSWERED.into_iter().enumerate() {
            for changes in [vec![(by, 51), (OTHER, 1)], vec![(OTHER, 51), (by, 51)]] {
                let (got, asked) = linked(&changes, open_of(None), told, None);
                assert!(cut(&got), "answer {at}: {got:?}");
                let here = changes.iter().position(|(who, _)| *who == by).unwrap();
                assert_eq!(asked[0], 1 + here as u64, "answer {at}");
            }
        }
        let mut many = vec![(OTHER, 51); 5];
        many.push((by, 501));
        assert!(cut(&linked(&many, open_of(None), LINKS_GIVEN, None).0));
        // The sixth of the repository has no question left.
        let six = [(by, 51); 6];
        let (got, asked) = linked(&six, open_of(None), LINKS_GIVEN, None);
        assert_eq!((cut(&got), asked), (true, vec![1, 2, 3, 4, 5]));
        for (count, whole) in [(800, true), (801, false)] {
            let mut changes = vec![(by, 51)];
            changes.resize(count, (OTHER, 0));
            let of_it = open_of(Some(world::Author::Account(by.to_string())));
            let (got, asked) = linked(&changes, of_it, LINKS_GIVEN, None);
            assert_eq!((cut(&got), asked.len()), (!whole, usize::from(whole)));
        }
    }
}

/// A change of many links from a fork, whatever its question is told, never
/// costs the list: the others stand.
#[test]
fn a_change_from_a_fork_never_costs_the_list() {
    for (at, told) in UNANSWERED.into_iter().enumerate() {
        for links in [51, 501] {
            let three = [(OWN, 1), (OTHER, links), (MEMBER, 50)];
            let (got, _) = linked(&three, open_of(None), told, None);
            assert_eq!(links_read(&got), [("1", 1), ("3", 50)], "answer {at}");
        }
    }
}

/// A change whose branch is in the repository goes first and has all the
/// questions, whatever one from a fork needs.
#[test]
fn a_change_of_the_repository_has_all_the_questions_beside_one_from_a_fork() {
    for by in [OWN, MEMBER] {
        let (got, asked) = linked(&[(OTHER, 51), (by, 401)], open_of(None), LINKS_GIVEN, None);
        assert_eq!((links_read(&got), asked), (vec![("2", 401)], vec![2; 5]));
    }
}

/// The open changes of a site with one of `links` links, whose words on where
/// its branch is are turned by `turn`.
fn placed(
    links: u64,
    turn: fn(&mut serde_json::Value),
) -> Result<wit_site::WholeChangeDigest, wit_site::Outcome> {
    name_the_project();
    let mut nodes = of_links(&[(OTHER, links), (OWN, 1)]);
    turn(&mut nodes[0]);
    let mut list = pulls_site(nodes, |_, _| false);
    let site = move |request: &transport::Outbound| match question(request).0.as_str() {
        "PullsList" => list(request),
        _ => links_site(request, 7, &[(1, links)]),
    };
    answering("code-host.changes", site, || {
        CodeHost::default().changes(open_of(None), 100)
    })
    .0
}

/// The site says of a change whose fork is gone that its branch is in
/// another repository, and names no head repository and at times no owner of
/// one. Such a change reads as one from a fork, whole and not.
#[test]
fn a_change_whose_fork_is_gone_is_one_from_a_fork() {
    let gone = |node: &mut serde_json::Value| {
        node["isCrossRepository"] = true.into();
        node["headRepository"] = serde_json::Value::Null;
        node["headRepositoryOwner"] = serde_json::Value::Null;
    };
    let whole = placed(1, gone);
    assert_eq!(links_read(&whole), [("1", 1), ("2", 1)]);
    let forks: Vec<_> = whole.expect("both").iter().map(|c| c.from_fork).collect();
    assert_eq!(forks, [true, false]);
    assert_eq!(links_read(&placed(501, gone)), [("2", 1)]);
}

/// A change without the site's word on where its branch is fails the read:
/// it is neither left out nor given.
#[test]
fn a_change_that_does_not_say_where_its_branch_is_fails_the_read() {
    let untold: [fn(&mut serde_json::Value); 2] = [
        |node| {
            node.as_object_mut().unwrap().remove("isCrossRepository");
        },
        |node| node["isCrossRepository"] = serde_json::Value::Null,
    ];
    for turn in untold {
        for links in [1, 51, 501] {
            assert!(matches!(
                placed(links, turn),
                Err(wit_site::Outcome::Unread(world::Unread::Malformed))
            ));
        }
    }
}

/// The list of one open change, its links as `turn` leaves them.
fn turned_links(by: u64, links: u64, turn: impl Fn(&mut serde_json::Value)) -> Linked<u64> {
    name_the_project();
    let mut nodes = of_links(&[(by, links), (OWN, 1)]);
    turn(&mut nodes[0]["closingIssuesReferences"]);
    let mut list = pulls_site(nodes, |_, _| false);
    let site = move |request: &transport::Outbound| match question(request).0.as_str() {
        "PullsList" => list(request),
        _ => links_site(request, 7, &[(1, links)]),
    };
    let (got, asked) = answering("code-host.changes", site, || {
        CodeHost::default().changes(open_of(None), 100)
    });
    (got, links_asked(&asked))
}

/// A list whose page gives a link as null, or fewer than it counts, asks
/// for the links of that change as it does for those past the page. More
/// links than are counted, and one that does not read, are no list.
#[test]
fn a_link_the_list_does_not_give_is_asked_for() {
    for by in [OWN, OTHER] {
        let null = |links: &mut serde_json::Value| links["nodes"][1] = serde_json::Value::Null;
        let fewer = |links: &mut serde_json::Value| {
            links["nodes"].as_array_mut().unwrap().pop();
        };
        for (got, asked) in [turned_links(by, 3, null), turned_links(by, 3, fewer)] {
            assert_eq!(links_read(&got), [("1", 3), ("2", 1)]);
            assert_eq!(asked, [1]);
        }
        let (got, _) = turned_links(by, 3, |links| links["totalCount"] = 2.into());
        assert!(matches!(
            got,
            Err(wit_site::Outcome::Unread(world::Unread::Inconsistent))
        ));
        let (got, _) = turned_links(by, 60, |links| links["nodes"][1] = serde_json::json!({}));
        assert!(matches!(
            got,
            Err(wit_site::Outcome::Unread(world::Unread::Malformed))
        ));
    }
}

/// A link of another project past the list's page is that project's.
#[test]
fn a_link_of_another_project_past_the_page_is_read_as_its_own() {
    name_the_project();
    let mut list = pulls_site(of_links(&[(OTHER, 101)]), |_, _| false);
    let site = move |request: &transport::Outbound| {
        if question(request).0 == "PullsList" {
            return list(request);
        }
        let answer = links_site(request, 7, &[(1, 101)])?;
        let mut body: serde_json::Value = serde_json::from_slice(&answer.body).unwrap();
        // The one link of the second page: the number of the first link.
        let links = "/data/repository/pullRequest/closingIssuesReferences/nodes";
        if let Some([link]) = body
            .pointer_mut(links)
            .and_then(|n| n.as_array_mut())
            .map(|n| &mut n[..])
        {
            *link = serde_json::json!({"number": 1001,
                "repository": {"databaseId": 8, "nameWithOwner": "acme/other"}});
        }
        sent(body.to_string().into_bytes())
    };
    let (got, _) = answering("code-host.changes", site, || {
        CodeHost::default().changes(open_of(None), 100)
    });
    let closes = &got.expect("the change")[0].closes;
    assert_eq!(closes.len(), 101);
    let elsewhere =
        |link: &&world::RefBlueprintNo| matches!(link, world::RefBlueprintNo::Elsewhere(_));
    assert_eq!(closes.iter().filter(elsewhere).count(), 1);
    assert!(matches!(&closes[100], world::RefBlueprintNo::Elsewhere(link) if link.item == "1001"));
}

/// One call writes one line of the changes not whole: how many, and of each
/// reason the first five numbers.
#[test]
fn the_log_has_one_line_for_all_the_changes_left_out() {
    let lines = |changes: &[(u64, u64)], told: Told| {
        crate::wit_shell::told_lines();
        let (got, _) = linked(changes, open_of(None), told, None);
        let mut lines = crate::wit_shell::told_lines();
        lines.retain(|line| line.contains("left out"));
        assert_eq!(lines.len(), 1, "{lines:?}");
        (cut(&got), lines.remove(0))
    };
    let mut changes = vec![(OTHER, 501); 60];
    changes.extend([(OTHER, 51); 7]);
    let (cut, line) = lines(&changes, LINKS_GIVEN);
    let links = "more than 500 links: #1, #2, #3, #4, #5 and 55 more";
    let spent = "the call had no question left for the links: #66, #67";
    assert!(!cut && line.contains("changes left out: 62 ("), "{line}");
    assert!(line.contains(links) && line.contains(spent), "{line}");
    let late: Told = |_| Some(Err(transport::Error::Timeout(world::Sent::Maybe)));
    let (cut, line) = lines(&[(OWN, 501), (OTHER, 51)], late);
    assert!(cut, "{line}");
    assert!(
        line.contains("changes left out: 1 (the call had no time left for the links: #2)"),
        "{line}"
    );
    assert!(
        line.contains("not whole, and not left out: 1 (more than 500 links: #1)"),
        "{line}"
    );
}

/// A call asks at most eight requests and then five questions for links; past
/// eight of its own none.
#[test]
fn a_list_asks_five_requests_past_its_own_at_most() {
    let of_other = || open_of(Some(world::Author::Account(OTHER.to_string())));
    for (count, past) in [(800, 5), (801, 0), (1000, 0)] {
        let mut changes = vec![(OTHER, 51); 7];
        changes.resize(count, (OWN, 0));
        let (got, asked) = linked_as(&changes, of_other(), LINKS_GIVEN, None);
        assert!(got.is_ok(), "{got:?}");
        assert_eq!(asked.len(), count.div_ceil(100) + past);
    }
}

/// The bound of a list is of the changes it gives: one from a fork that is
/// not whole takes no place in it, whether or not the list is asked for the
/// changes that close a ticket. One that is whole, or is made whole and
/// asked for, does.
#[test]
fn a_change_that_is_left_out_takes_no_place_in_the_bound() {
    let read = |changes: &[(u64, u64)], closing: &[&str], bound: u32| {
        name_the_project();
        let mut list = pulls_site(of_links(changes), |_, _| false);
        let held: Vec<(u64, u64)> = (1..)
            .zip(changes)
            .map(|(no, (_, links))| (no, *links))
            .collect();
        let site = move |request: &transport::Outbound| match super::tests::question(request)
            .0
            .starts_with("PullsList")
        {
            true => list(request),
            false => links_site(request, 7, &held),
        };
        let filter = wit_site::ChangeFilter {
            closing: closing.iter().map(|no| no.to_string()).collect(),
            ..open_of(None)
        };
        answering("code-host.changes", site, || {
            CodeHost::default().changes(filter, bound)
        })
        .0
    };
    // Change 2 closes 1060; the one from a fork beside it does from 60 on.
    for fork in [50, 55, 501] {
        let got = read(&[(OTHER, fork), (OWN, 60)], &["1060"], 1);
        assert_eq!(links_read(&got), [("2", 60)], "{fork}");
    }
    assert!(cut(&read(&[(OTHER, 60), (OWN, 60)], &["1060"], 1)));
    let got = read(&[(OTHER, 60), (OWN, 60)], &["1060"], 2);
    assert_eq!(links_read(&got).len(), 2);
    for (fork, links) in [(501, 1), (501, 60)] {
        let got = read(&[(OTHER, fork), (OWN, links)], &[], 1);
        assert_eq!(links_read(&got), [("2", links as usize)]);
    }
    for fork in [50, 51] {
        assert!(cut(&read(&[(OTHER, fork), (OWN, 1)], &[], 1)), "{fork}");
    }
    let mut many = vec![(OTHER, 501); 99];
    many.push((OWN, 1));
    assert_eq!(links_read(&read(&many, &[], 1)), [("100", 1)]);
    // The bound is held to what the walk has whole, as it goes.
    assert!(cut(&read(&[(OWN, 501), (OWN, 1)], &[], 1)));
}
