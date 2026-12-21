//! The laws of the checks reader (`src/reads_checks.rs`): a commit's
//! check runs and status contexts over the rest API, folded to the
//! newest of each App, workflow and event and name for GitHub Actions
//! and of each App, check suite and name for any other (Decided 129, as
//! amended 2026-11-25), with each status context's newest state held as
//! a run named by its context, and `overall` of all of them. Each read
//! is driven over a fake transport keyed by operation name, which
//! answers each operation from its queue of recorded answers and keeps
//! what it was asked; the recordings are those of
//! `tests/recorded/code-host`, moved here from the factory byte for
//! byte (their PROVENANCE), and bodies a project has no recording for
//! are composed from the shape the reads take. The world's records
//! answer `Debug` and not `PartialEq`, so a status and the overall word
//! are read back as plain words.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site::Checks;
use github_adapter::bindings::tehas::adapter::outcome::{CheckStatus, Conclusion, Overall};
use github_adapter::reads_checks::{
    self as reads_checks, CHECK_RUNS, STATUSES, WORKFLOW_RUNS, WORKFLOW_RUNS_FORBIDDEN,
};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::Call;
use serde_json::Value;
use tehas_ports::{Outcome, Unread, ALL_MAX};

/// The recorded answer `name` of `tests/recorded/code-host/widget`.
fn widget(name: &str) -> Vec<u8> {
    recorded("widget", name)
}

/// The recorded answer `name` of `tests/recorded/code-host` under
/// `project`.
fn recorded(project: &str, name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/code-host")
        .join(project)
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A recorded answer as JSON, to be changed by a law.
fn json(project: &str, name: &str) -> Value {
    serde_json::from_slice(&recorded(project, name)).expect("the recording is JSON")
}

/// One request the fake was asked: the operation, the arguments and the
/// query pairs of its call.
type Asked = (String, Vec<(String, String)>, Vec<(String, String)>);

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does not
/// hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    asked: Vec<Asked>,
}

impl Fake {
    /// The fake with `operation` answering `body`, status 2xx, no header.
    fn with(mut self, operation: &str, body: Vec<u8>) -> Self {
        self.answer(operation, Ok(answered(Vec::new(), body)));
        self
    }

    /// The fake with `operation` answering `answer`.
    fn answer(&mut self, operation: &str, answer: Result<Answered, Outcome>) {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _, _)| op.as_str()).collect()
    }
}

/// A 2xx answer of these headers and this body.
fn answered(headers: Vec<(String, String)>, body: Vec<u8>) -> Answered {
    Answered { headers, body }
}

/// An answer of the fake: owned, so a queue can give its last again.
fn again(answer: &Result<Answered, Outcome>) -> Result<Answered, Outcome> {
    match answer {
        Ok(a) => Ok(answered(a.headers.clone(), a.body.clone())),
        Err(o) => Err(o.clone()),
    }
}

impl Ask for Fake {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.asked.push((
            operation.to_string(),
            call.arguments.clone(),
            call.query.clone(),
        ));
        assert!(
            call.variables.is_empty(),
            "{operation}: a variable of the call's own"
        );
        assert!(call.body.is_none(), "{operation}: a read sends no body");
        let Some(queue) = self.answers.get_mut(operation) else {
            return Err(Outcome::Refused(tehas_ports::Refusal::Invalid));
        };
        match queue.len() {
            0 => Err(Outcome::Refused(tehas_ports::Refusal::Invalid)),
            1 => again(&queue[0]),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Outcome::Refused(tehas_ports::Refusal::Invalid))),
        }
    }
}

/// The word of a check's status, as the graphql laws give it.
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

fn words(checks: &Checks) -> Vec<String> {
    checks.runs.iter().map(|r| word(&r.status)).collect()
}

fn names(checks: &Checks) -> Vec<&str> {
    checks.runs.iter().map(|r| r.name.as_str()).collect()
}

fn overall_word(checks: &Checks) -> String {
    match checks.overall {
        Overall::Pass => "pass",
        Overall::Fail => "fail",
        Overall::Pending => "pending",
        Overall::None => "none",
        Overall::Unknown => "unknown",
    }
    .to_string()
}

/// A commit of the table's own shape: forty lower-case hex bytes.
const AT: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

/// The commit of the nodejs/node recording (#3246).
const NODE: &str = "36ca6a74f19204e710057645c9c28974fc459362";

/// The id of the workflow that runs `get_candidate_prs` in the node
/// recording (Commit Queue), and the suite of its run that failed.
const QUEUE: u64 = 2195107;
const FAILED_SUITE: u64 = 123245603656;

/// The words a call of one commit by its sha gives.
fn sha(at: &str) -> Vec<(String, String)> {
    vec![("sha".to_string(), at.to_string())]
}

/// The query of one page: a hundred, page `page`.
fn paging(page: &str) -> Vec<(String, String)> {
    vec![
        ("per_page".to_string(), "100".to_string()),
        ("page".to_string(), page.to_string()),
    ]
}

/// The query of one page of check runs: `filter=all` first, as the
/// factory's path holds it.
fn runs_query(page: &str) -> Vec<(String, String)> {
    let mut query = vec![("filter".to_string(), "all".to_string())];
    query.extend(paging(page));
    query
}

/// A site's check runs page: each run as `(id, App id, name, status,
/// conclusion)`, and the count it says it holds. The App carries no
/// slug, so it is not GitHub Actions and the read folds by suite.
fn runs_page<S: AsRef<str>>(
    total: usize,
    runs: &[(u64, u64, S, &'static str, Option<&'static str>)],
) -> Vec<u8> {
    let runs: Vec<Value> = runs
        .iter()
        .map(|(id, app, name, status, conclusion)| {
            serde_json::json!({"id": id, "app": {"id": app}, "check_suite": {"id": 70_000_000 + id}, "name": name.as_ref(), "status": status, "conclusion": conclusion})
        })
        .collect();
    serde_json::to_vec(&serde_json::json!({"total_count": total, "check_runs": runs})).unwrap()
}

/// Runs of GitHub Actions, one page, each its own suite, started at the
/// same hour: `(id, name, conclusion)`, the count the list it says it
/// holds.
fn actions_runs(runs: &[(u64, &str, &str)]) -> Vec<u8> {
    actions_runs_at(runs, "2026-02-01T10:00:00Z")
}

/// The same with every run's own `started_at`.
fn actions_runs_at(runs: &[(u64, &str, &str)], started: &str) -> Vec<u8> {
    let runs: Vec<Value> = runs
        .iter()
        .map(|(id, name, conclusion)| {
            serde_json::json!({"id": id, "name": name, "status": "completed", "conclusion": conclusion,
                "started_at": started, "app": {"id": 15368, "slug": "github-actions"},
                "check_suite": {"id": 70_000_000 + id}})
        })
        .collect();
    serde_json::to_vec(&serde_json::json!({"total_count": runs.len(), "check_runs": runs})).unwrap()
}

/// A page of workflow runs, each `(id, suite, workflow)` of `pull_request`.
fn workflow_runs(total: usize, runs: &[(u64, u64, u64)]) -> Vec<u8> {
    let runs: Vec<(u64, u64, u64, &str)> = runs
        .iter()
        .map(|&(id, suite, workflow)| (id, suite, workflow, "pull_request"))
        .collect();
    workflow_runs_of(total, &runs)
}

/// A page of workflow runs, each `(id, suite, workflow, event)`, and the
/// count it says it holds.
fn workflow_runs_of(total: usize, runs: &[(u64, u64, u64, &str)]) -> Vec<u8> {
    let runs: Vec<Value> = runs
        .iter()
        .map(|(id, suite, workflow, event)| {
            serde_json::json!({"id": id, "check_suite_id": suite, "workflow_id": workflow, "event": event})
        })
        .collect();
    serde_json::to_vec(&serde_json::json!({"total_count": total, "workflow_runs": runs})).unwrap()
}

/// A site's combined status page: each context and its newest state, and
/// the count it says it holds.
fn statuses_page(total: usize, statuses: &[(&str, &str)]) -> Vec<u8> {
    let statuses: Vec<Value> = statuses
        .iter()
        .map(|(context, state)| serde_json::json!({"context": context, "state": state}))
        .collect();
    serde_json::to_vec(
        &serde_json::json!({"state": "pending", "total_count": total, "statuses": statuses}),
    )
    .unwrap()
}

/// The checks of a commit whose runs and statuses each fit one page, no
/// run of GitHub Actions: two requests, no workflow read.
fn checks_of<S: AsRef<str>>(
    runs: &[(u64, u64, S, &'static str, Option<&'static str>)],
    statuses: &[(&str, &str)],
) -> Checks {
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs_page(runs.len(), runs))
        .with(STATUSES, statuses_page(statuses.len(), statuses));
    reads_checks::checks(&mut host, AT, None).expect("the read answers")
}

/// The checks of a commit whose one page of GitHub Actions runs is `runs`
/// and whose workflow runs are `workflows`, with no statuses.
fn of_actions(runs: Vec<u8>, workflows: Vec<u8>) -> Checks {
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs)
        .with(STATUSES, statuses_page(0, &[]))
        .with(WORKFLOW_RUNS, workflows);
    reads_checks::checks(&mut host, AT, None).expect("the read answers")
}

fn empty_runs() -> Vec<u8> {
    runs_page::<&str>(0, &[])
}

fn empty_statuses() -> Vec<u8> {
    statuses_page(0, &[])
}

/// The whole read of one commit of the recordings, the three lists by
/// their file names.
fn recorded_read(project: &str, at: &str, base: &str) -> Checks {
    let mut host = Fake::default()
        .with(
            CHECK_RUNS,
            recorded(project, &format!("checks-{base}-1.json")),
        )
        .with(
            STATUSES,
            recorded(project, &format!("statuses-{base}-1.json")),
        );
    let runs = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/code-host")
        .join(project)
        .join(format!("runs-{base}-1.json"));
    if runs.exists() {
        host = host.with(WORKFLOW_RUNS, std::fs::read(&runs).expect("the recording"));
    }
    reads_checks::checks(&mut host, at, None).expect("the read answers")
}

/// The node commit's checks from these answers of its check runs and its
/// workflow runs, its statuses as recorded: the workflows learned in one
/// read.
fn node_checks(checks: Vec<u8>, runs: Vec<u8>) -> Checks {
    let mut host = Fake::default()
        .with(CHECK_RUNS, checks)
        .with(
            STATUSES,
            recorded("node", &format!("statuses-{NODE}-1.json")),
        )
        .with(WORKFLOW_RUNS, runs);
    let got = reads_checks::checks(&mut host, NODE, None).expect("the read answers");
    assert_eq!(
        host.operations(),
        [CHECK_RUNS, STATUSES, WORKFLOW_RUNS],
        "one read of the workflow runs, and no more"
    );
    got
}

/// The runs of `get_candidate_prs` held in an answer.
fn candidate_prs(checks: &Checks) -> Vec<String> {
    checks
        .runs
        .iter()
        .filter(|r| r.name == "get_candidate_prs")
        .map(|r| word(&r.status))
        .collect()
}

/// Each `get_candidate_prs` run in the node recording's check runs, by
/// its suite, set to this conclusion.
fn with_candidate_prs(of: impl Fn(u64) -> Option<&'static str>) -> Vec<u8> {
    let mut checks = json("node", &format!("checks-{NODE}-1.json"));
    for r in checks["check_runs"].as_array_mut().expect("a list") {
        if r["name"] == "get_candidate_prs" {
            if let Some(conclusion) = of(r["check_suite"]["id"].as_u64().expect("a suite")) {
                r["conclusion"] = conclusion.into();
            }
        }
    }
    serde_json::to_vec(&checks).expect("JSON")
}

const PASS: (u64, u64, &str, &str, Option<&str>) =
    (1, 15368, "build", "completed", Some("success"));

// The refusal of a read that was not granted.

/// A checks read the App was not granted answers a refusal named as
/// forbidden, never an empty list and never a missing answer: the site's
/// `Forbidden` on either page passes on whole with the pages after it
/// unasked, and the workflow runs refused is the whole read refused, the
/// word beside it saying an App without `actions: read` (the factory's
/// line, given once the poll meets it). The runs alone are never the
/// answer, so a refused statuses read is never runs alone either.
#[test]
fn checks_that_may_not_be_read_are_forbidden_and_not_none() {
    // The runs refused: the answer is the refusal, and the statuses are
    // never asked after it.
    let mut host = Fake::default();
    host.answer(CHECK_RUNS, Err(Outcome::Forbidden));
    let got = reads_checks::checks(&mut host, AT, None);
    assert_eq!(got.err(), Some(Outcome::Forbidden));
    assert_eq!(host.operations(), vec![CHECK_RUNS]);

    // The statuses refused: the runs alone are no answer.
    let mut host = Fake::default().with(CHECK_RUNS, runs_page(1, &[PASS]));
    host.answer(STATUSES, Err(Outcome::Forbidden));
    let got = reads_checks::checks(&mut host, AT, None);
    assert_eq!(got.err(), Some(Outcome::Forbidden));
    assert_eq!(host.operations(), vec![CHECK_RUNS, STATUSES]);

    // The workflow runs refused: an App made before the read needs
    // `actions: read`, and the read is Forbidden, not the runs folded
    // without their workflows.
    let mut host = Fake::default()
        .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
        .with(STATUSES, empty_statuses());
    host.answer(WORKFLOW_RUNS, Err(Outcome::Forbidden));
    let got = reads_checks::checks(&mut host, AT, None);
    assert_eq!(got.err(), Some(Outcome::Forbidden));
    assert_eq!(host.operations(), vec![CHECK_RUNS, STATUSES, WORKFLOW_RUNS]);
    assert_eq!(
        WORKFLOW_RUNS_FORBIDDEN, "the App cannot read workflow runs (actions: read)",
        "the word the export gives the poll, naming the permission"
    );

    // Refused on a second page of the workflow runs: the same refusal,
    // the fold never made from the first page alone.
    let first = workflow_runs(
        101,
        &(1..=100)
            .map(|i| (i, 70_000_000 + i, 7))
            .collect::<Vec<_>>(),
    );
    let mut host = Fake::default()
        .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
        .with(STATUSES, empty_statuses());
    host.answer(WORKFLOW_RUNS, Ok(answered(Vec::new(), first)));
    host.answer(WORKFLOW_RUNS, Err(Outcome::Forbidden));
    let got = reads_checks::checks(&mut host, AT, None);
    assert_eq!(got.err(), Some(Outcome::Forbidden));
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS, STATUSES, WORKFLOW_RUNS, WORKFLOW_RUNS]
    );
}

/// Any other failure of the workflow runs read is the whole read unread
/// for this poll: the runs are not folded per suite in its place. A read
/// the site answers gives none: a body that is no page is Malformed.
#[test]
fn a_failed_read_of_the_workflow_runs_is_unread() {
    for why in [
        Outcome::NotFound,
        Outcome::Unavailable {
            why: tehas_ports::Passing::Timeout,
            sent: tehas_ports::Sent::No,
        },
        Outcome::SignedOut,
    ] {
        let mut host = Fake::default()
            .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
            .with(STATUSES, empty_statuses());
        host.answer(WORKFLOW_RUNS, Err(why));
        assert_eq!(
            reads_checks::checks(&mut host, AT, None).err(),
            Some(Outcome::Unread(Unread::Inconsistent)),
            "a failure that is not a refusal leaves the read unread"
        );
        assert_eq!(
            host.operations()
                .iter()
                .filter(|o| **o == WORKFLOW_RUNS)
                .count(),
            1,
            "one page, no retry"
        );
    }
    let mut host = Fake::default()
        .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
        .with(STATUSES, empty_statuses())
        .with(WORKFLOW_RUNS, br#"{"total_count": 1}"#.to_vec());
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Malformed)),
        "a count with no list of runs is no page"
    );
}

// The whole read, and the shape of its asks.

/// The whole read of the widget commit the factory recorded: three runs
/// of GitHub Actions on one page, their workflows on one page, no
/// statuses. The asks are the runs page first, the statuses page second,
/// the workflow runs third, the runs call holding `filter=all`, and the
/// newest of each is held as the site listed it.
#[test]
fn a_recorded_widget_commit_is_read_whole_in_three_reads() {
    let at = "e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1";
    let mut host = Fake::default()
        .with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")))
        .with(STATUSES, widget(&format!("statuses-{at}-1.json")))
        .with(WORKFLOW_RUNS, widget(&format!("runs-{at}-1.json")));
    let c = reads_checks::checks(&mut host, at, None).expect("the read answers");
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS, STATUSES, WORKFLOW_RUNS],
        "the runs, the statuses, then the workflow runs once"
    );
    assert_eq!(
        host.asked,
        vec![
            (CHECK_RUNS.to_string(), sha(at), runs_query("1")),
            (STATUSES.to_string(), sha(at), paging("1")),
            (
                WORKFLOW_RUNS.to_string(),
                vec![],
                [("head_sha".to_string(), at.to_string())]
                    .into_iter()
                    .chain(paging("1"))
                    .collect()
            ),
        ]
    );
    assert_eq!(names(&c), ["build", "test", "lint"]);
    assert_eq!(
        words(&c),
        ["done:passed", "done:failed", "running"],
        "the fold keeps the newest of each, the running lint among them"
    );
    assert_eq!(overall_word(&c), "fail", "one failed test fails the commit");
}

/// The cheapest checks read is two requests: the newest runs and the
/// combined status. Asked by name, the runs call carries `check_name`,
/// the statuses call does not, and a commit with no run of GitHub
/// Actions asks no workflow runs at all.
#[test]
fn the_cheapest_read_is_two_requests_and_no_workflow_read() {
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs_page(1, &[PASS]))
        .with(STATUSES, empty_statuses());
    let c = reads_checks::checks(&mut host, AT, Some("test")).expect("the read answers");
    assert_eq!(host.operations(), vec![CHECK_RUNS, STATUSES]);
    let mut asked = runs_query("1");
    asked.push(("check_name".to_string(), "test".to_string()));
    assert_eq!(
        host.asked,
        vec![
            (CHECK_RUNS.to_string(), sha(AT), asked),
            (STATUSES.to_string(), sha(AT), paging("1")),
        ],
        "the name filters the runs where GitHub's filter does, and the status read holds every context"
    );
    assert_eq!(names(&c), ["build"]);

    let mut none = Fake::default()
        .with(CHECK_RUNS, empty_runs())
        .with(STATUSES, empty_statuses());
    let c = reads_checks::checks(&mut none, AT, None).expect("the read answers");
    assert_eq!(none.operations(), vec![CHECK_RUNS, STATUSES]);
    assert!(c.runs.is_empty());
    assert_eq!(overall_word(&c), "none");
}

/// Asked by name, the site's filtered answer is read as it comes, and
/// the workflows are still learned in one read: the widget commit's runs
/// of the name `test`, with their workflow runs, hold the newest of each
/// workflow apart.
#[test]
fn asked_by_name_the_filtered_page_is_read_whole() {
    let at = "ecececececececececececececececececececec";
    let mut host = Fake::default()
        .with(
            CHECK_RUNS,
            widget_at("workflows", &format!("checks-{at}-1-name=test.json")),
        )
        .with(
            STATUSES,
            recorded("workflows", &format!("statuses-{at}-1.json")),
        )
        .with(
            WORKFLOW_RUNS,
            recorded("workflows", &format!("runs-{at}-1.json")),
        );
    let c = reads_checks::checks(&mut host, at, Some("test")).expect("the read answers");
    assert_eq!(host.operations(), vec![CHECK_RUNS, STATUSES, WORKFLOW_RUNS]);
    let mut asked = runs_query("1");
    asked.push(("check_name".to_string(), "test".to_string()));
    assert_eq!(host.asked[0].2, asked, "the runs asked by the name");
    assert_eq!(names(&c), ["test", "test"]);
    assert_eq!(words(&c), ["done:passed", "done:failed"]);
    assert_eq!(overall_word(&c), "fail");
}

/// The recording lives under a project's directory, beside its own runs
/// and statuses.
fn widget_at(project: &str, name: &str) -> Vec<u8> {
    recorded(project, name)
}

/// The fold of Decided 129: two Apps' runs of one name stay apart
/// whatever GitHub's own `latest` would keep, and a status named like a
/// run stays beside it, so a failing status beside a passing run fails
/// the checks.
#[test]
fn one_apps_failure_is_never_hidden_by_another_apps_pass() {
    let c = checks_of(
        &[
            (1, 15368, "test", "completed", Some("failure")),
            (2, 99001, "test", "completed", Some("success")),
        ],
        &[],
    );
    assert_eq!(names(&c), ["test", "test"]);
    assert_eq!(overall_word(&c), "fail");

    let c = checks_of(&[PASS], &[("build", "failure")]);
    assert_eq!(names(&c), ["build", "build"], "the status is no run");
    assert_eq!(overall_word(&c), "fail");
}

/// A failed status fails the whole, beside a passing run, for each of
/// the site's two failing words.
#[test]
fn a_failing_status_beside_a_passing_run_fails_the_checks() {
    for state in ["failure", "error"] {
        let c = checks_of(&[PASS], &[("ci/legacy", state)]);
        assert_eq!(names(&c), ["build", "ci/legacy"]);
        assert_eq!(
            words(&c),
            ["done:passed", "done:failed"],
            "{state} is a run of no known end's opposite"
        );
        assert_eq!(overall_word(&c), "fail", "{state}");
    }
}

/// A pending status is not done: the checks keep pending beside a
/// passing run.
#[test]
fn a_pending_status_keeps_the_checks_pending() {
    let c = checks_of(&[PASS], &[("deploy/preview", "pending")]);
    assert_eq!(words(&c), ["done:passed", "running"]);
    assert_eq!(overall_word(&c), "pending");
}

/// The runs alone are the checks, the statuses alone are the checks,
/// and neither is the checks of none.
#[test]
fn runs_alone_or_statuses_alone_or_neither_are_the_answer() {
    let c = checks_of(&[PASS], &[]);
    assert_eq!(names(&c), ["build"]);
    assert_eq!(overall_word(&c), "pass");

    let c = checks_of::<&str>(&[], &[("ci/legacy", "success"), ("lint", "success")]);
    assert_eq!(names(&c), ["ci/legacy", "lint"]);
    assert_eq!(overall_word(&c), "pass");

    let c = checks_of::<&str>(&[], &[]);
    assert!(c.runs.is_empty());
    assert_eq!(overall_word(&c), "none");
}

/// Asked by name, the contexts of that name alone are held beside the
/// runs of that name: the bound holds every context the read took, and
/// the fold answers of what it kept.
#[test]
fn asked_by_name_the_status_of_that_context_alone_is_held_beside_the_runs_of_that_name() {
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs_page(1, &[PASS]))
        .with(
            STATUSES,
            statuses_page(2, &[("build", "pending"), ("lint", "failure")]),
        );
    let c = reads_checks::checks(&mut host, AT, Some("build")).expect("the read answers");
    assert_eq!(names(&c), ["build", "build"]);
    assert_eq!(words(&c), ["done:passed", "running"]);
    assert_eq!(
        overall_word(&c),
        "pending",
        "the lint's failure is no word of build"
    );
}

// The words of the fold.

/// A cancelled run beside one running is pending: nothing failed, and
/// no run has reached its end.
#[test]
fn a_cancelled_run_beside_one_running_is_pending() {
    let c = checks_of(
        &[
            (1, 15368, "e2e", "completed", Some("cancelled")),
            (2, 15368, "build", "in_progress", None),
        ],
        &[],
    );
    assert_eq!(overall_word(&c), "pending");
}

/// Runs all done, cancelled or in a word the reading does not know, with
/// none failed, are unknown: never a fail, never a pass. The widget
/// recording of the commit with an `action_required` deploy and a
/// cancelled e2e gives the words.
#[test]
fn runs_all_done_cancelled_or_unknown_with_none_failed_are_unknown_never_a_fail_or_a_pass() {
    let at = "e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5";
    let mut host = Fake::default()
        .with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")))
        .with(STATUSES, widget(&format!("statuses-{at}-1.json")));
    // The runs are GitHub Actions', so their workflows come first.
    host = host.with(WORKFLOW_RUNS, widget(&format!("runs-{at}-1.json")));
    let c = reads_checks::checks(&mut host, at, None).expect("the read answers");
    assert_eq!(
        words(&c),
        ["done:passed", "done:unknown", "done:cancelled"],
        "build passed, the action_required deploy is no known end, the e2e was cancelled"
    );
    assert_eq!(overall_word(&c), "unknown");

    let c = checks_of(
        &[
            (1, 15368, "build", "completed", Some("success")),
            (2, 15368, "e2e", "completed", Some("cancelled")),
            (3, 15368, "deploy", "completed", Some("stale")),
        ],
        &[],
    );
    assert_eq!(
        overall_word(&c),
        "unknown",
        "as the scripted page gives it too"
    );
}

/// A neutral run passes.
#[test]
fn a_neutral_run_passes() {
    let c = checks_of(&[(1, 15368, "advice", "completed", Some("neutral"))], &[]);
    assert_eq!(words(&c), ["done:passed"]);
    assert_eq!(overall_word(&c), "pass");
}

/// A run that names no App, or no check suite, is a body that lacks a
/// field every run has: `Unread(Malformed)`, never a run folded without
/// its App or suite.
#[test]
fn a_run_that_names_no_app_or_no_check_suite_is_malformed() {
    for run in [
        r#"{"id":1,"check_suite":{"id":1},"name":"build","status":"completed","conclusion":"success"}"#,
        r#"{"id":1,"app":{"id":15368},"name":"build","status":"completed","conclusion":"success"}"#,
    ] {
        let page = format!(r#"{{"total_count":1,"check_runs":[{run}]}}"#);
        let mut host = Fake::default()
            .with(CHECK_RUNS, page.into_bytes())
            .with(STATUSES, empty_statuses());
        assert_eq!(
            reads_checks::checks(&mut host, AT, None).err(),
            Some(Outcome::Unread(Unread::Malformed))
        );
    }
}

/// A run whose App no longer exists answers `"app": null` (the shape
/// GitHub gives for a run of a deleted App): the run is kept, read as
/// no run of any App that stands, and the list beside it stays
/// readable. One odd entry never makes the whole list unreadable.
#[test]
fn a_run_whose_app_no_longer_exists_is_kept_and_the_list_stands() {
    let runs = vec![
        serde_json::json!({"id": 11, "app": Value::Null, "check_suite": {"id": 71},
            "name": "gone-app", "status": "completed", "conclusion": "success"}),
        serde_json::json!({"id": 12, "app": {"id": 4}, "check_suite": {"id": 72},
            "name": "build", "status": "completed", "conclusion": "success"}),
    ];
    let page =
        serde_json::to_vec(&serde_json::json!({"total_count": 2, "check_runs": runs})).unwrap();
    let mut host = Fake::default()
        .with(CHECK_RUNS, page)
        .with(STATUSES, empty_statuses());
    let c = reads_checks::checks(&mut host, AT, None).expect("the list stands");
    assert_eq!(
        names(&c),
        ["gone-app", "build"],
        "the odd entry is no reason to drop the list"
    );
    assert_eq!(overall_word(&c), "pass");
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS, STATUSES],
        "a null App names no slug, so no workflow read"
    );
}

/// A status state the reading does not know is a finished run of no
/// known end, never a pass: alone, and beside passing runs.
#[test]
fn an_unknown_status_state_alone_is_unknown_never_a_pass() {
    let c = checks_of::<&str>(&[], &[("ci/legacy", "queued_new")]);
    assert_eq!(words(&c), ["done:unknown"]);
    assert_eq!(overall_word(&c), "unknown");

    let c = checks_of(
        &[PASS, (2, 15368, "test", "completed", Some("success"))],
        &[("ci/legacy", "queued_new")],
    );
    assert_eq!(words(&c), ["done:passed", "done:passed", "done:unknown"]);
    assert_eq!(overall_word(&c), "unknown");
}

/// A skipped run and a neutral run pass on, beside a passing build: the
/// widget recording of the commit that has all three gives the words.
#[test]
fn a_skipped_run_and_a_neutral_run_pass_on() {
    // The widget commit with a skipped docs run and a neutral advice:
    // both pass on, and nothing keeps them from it.
    let at = "e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2";
    let c = recorded_read("widget", at, at);
    assert_eq!(words(&c), ["done:passed", "done:skipped", "done:passed"]);
    assert_eq!(overall_word(&c), "pass");
}

// The pages.

/// The statuses over two pages are read whole, a hundred to a page, the
/// second asked by its number, and the contexts of both pages are held.
#[test]
fn a_statuses_list_over_one_page_is_read_whole_to_its_count() {
    let first: Vec<(&str, &str)> = (1..=100)
        .map(|i| (format!("ctx-{i}"), "success"))
        .map(|(n, s)| {
            let n: &'static str = Box::leak(n.into_boxed_str());
            (n, s)
        })
        .collect();
    let mut host = Fake::default()
        .with(CHECK_RUNS, empty_runs())
        .with(STATUSES, statuses_page(101, &first));
    host.answer(
        STATUSES,
        Ok(answered(
            Vec::new(),
            statuses_page(101, &[("ctx-101", "success")]),
        )),
    );
    let c = reads_checks::checks(&mut host, AT, None).expect("the read answers");
    assert_eq!(c.runs.len(), 101);
    assert_eq!(overall_word(&c), "pass");
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS, STATUSES, STATUSES],
        "a full page is asked its next, a short page ends the list"
    );
    assert_eq!(host.asked[2].2, paging("2"));
}

/// Pages that move under the read are `Unread(Inconsistent)`: a count
/// that differs from page to page, a context named twice across the
/// pages, and a short page with the count saying more. The widget
/// recordings of the three failing commits give the same words from
/// GitHub's own answers.
#[test]
fn pages_that_move_under_the_read_are_inconsistent() {
    let first: Vec<(&str, &str)> = (1..=100)
        .map(|i| {
            let n: &'static str = Box::leak(format!("ctx-{i}").into_boxed_str());
            (n, "success")
        })
        .collect();
    for page2 in [
        statuses_page(102, &[("ctx-101", "success")]),
        statuses_page(101, &[("ctx-100", "success"), ("ctx-101", "success")]),
        statuses_page(101, &[]),
    ] {
        let mut host = Fake::default()
            .with(CHECK_RUNS, empty_runs())
            .with(STATUSES, statuses_page(101, &first));
        host.answer(STATUSES, Ok(answered(Vec::new(), page2)));
        assert_eq!(
            reads_checks::checks(&mut host, AT, None).err(),
            Some(Outcome::Unread(Unread::Inconsistent)),
            "the second page disagrees with the first"
        );
    }

    // A short page with more to come: the site counted three, the first
    // page held two, the second holds nothing.
    let at = "e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7";
    let mut host = Fake::default()
        .with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")))
        .with(STATUSES, widget(&format!("statuses-{at}-1.json")));
    host.answer(
        CHECK_RUNS,
        Ok(answered(Vec::new(), widget(&format!("checks-{at}-2.json")))),
    );
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Inconsistent))
    );
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS, STATUSES, CHECK_RUNS],
        "the read stops at the page that cannot end the list"
    );
}

/// A page that names one run twice is the list said twice: no item may
/// stand under two pages' keys.
#[test]
fn a_page_that_names_one_run_twice_is_inconsistent() {
    let at = "e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9";
    let mut host = Fake::default()
        .with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")))
        .with(STATUSES, widget(&format!("statuses-{at}-1.json")));
    host.answer(
        CHECK_RUNS,
        Ok(answered(Vec::new(), widget(&format!("checks-{at}-2.json")))),
    );
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "run 50901 stands on both pages"
    );
}

/// A second page under a moved count is no page of one read.
#[test]
fn a_second_page_under_a_moved_count_is_inconsistent() {
    let at = "eaeaeaeaeaeaeaeaeaeaeaeaeaeaeaeaeaeaeaea";
    let mut host = Fake::default()
        .with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")))
        .with(STATUSES, widget(&format!("statuses-{at}-1.json")));
    host.answer(
        CHECK_RUNS,
        Ok(answered(Vec::new(), widget(&format!("checks-{at}-2.json")))),
    );
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the first page said three, the second says four"
    );
}

/// The runs of a hundred and one are read whole over two pages, and the
/// workflow runs of the same commit over their own two pages: five asks,
/// the items adding up to the counts.
#[test]
fn a_runs_list_of_a_hundred_and_one_is_read_over_two_pages_whole() {
    let at = "e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6";
    let mut host = Fake::default()
        .with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")))
        .with(STATUSES, widget(&format!("statuses-{at}-1.json")));
    host.answer(
        CHECK_RUNS,
        Ok(answered(Vec::new(), widget(&format!("checks-{at}-2.json")))),
    );
    host.answer(
        WORKFLOW_RUNS,
        Ok(answered(Vec::new(), widget(&format!("runs-{at}-1.json")))),
    );
    host.answer(
        WORKFLOW_RUNS,
        Ok(answered(Vec::new(), widget(&format!("runs-{at}-2.json")))),
    );
    let c = reads_checks::checks(&mut host, at, None).expect("the read answers");
    assert_eq!(c.runs.len(), 101, "each shard held once");
    assert_eq!(overall_word(&c), "pass");
    assert_eq!(
        host.operations(),
        vec![
            CHECK_RUNS,
            STATUSES,
            CHECK_RUNS,
            WORKFLOW_RUNS,
            WORKFLOW_RUNS
        ],
        "the runs whole before the workflows are learned"
    );
    assert_eq!(host.asked[2].2, runs_query("2"));
    let mut wf = vec![("head_sha".to_string(), at.to_string())];
    wf.extend(paging("2"));
    assert_eq!(host.asked[4].2, wf);
}

/// The bound is known from the counts before any further page: a list
/// past `ALL_MAX` is the cut from its first page's count with no second
/// page asked, and runs and contexts one past it together are the cut
/// from the two first pages alone.
#[test]
fn the_bound_is_cut_from_the_first_pages_counts() {
    // The widget recording of the thousand-and-first run.
    let at = "ebebebebebebebebebebebebebebebebebebebeb";
    let mut host = Fake::default().with(CHECK_RUNS, widget(&format!("checks-{at}-1.json")));
    assert_eq!(
        reads_checks::checks(&mut host, at, None).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "the first page's own count is past the bound"
    );
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS],
        "no page asked once the count says the cut"
    );

    let all = ALL_MAX.get() as usize;
    let full: Vec<(u64, u64, &str, &str, Option<&str>)> = (1..=100)
        .map(|i| (i, 15368, "shard", "completed", Some("success")))
        .collect();
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs_page(all, &full))
        .with(STATUSES, statuses_page(1, &[("ci/legacy", "success")]));
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "a thousand runs and one context are past the bound together"
    );
    assert_eq!(
        host.operations(),
        vec![CHECK_RUNS, STATUSES],
        "the two first pages' counts say it, and no further page is asked"
    );
}

/// A thousand runs, the bound alone, are read whole: ten pages, the
/// items adding up to the count, and the pass that follows from it.
#[test]
fn runs_alone_at_the_bound_are_read_whole() {
    let all = ALL_MAX.get() as usize;
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs_page(all, &shards(1, 100)))
        .with(STATUSES, empty_statuses());
    for page in 2..=all / 100 {
        host.answer(
            CHECK_RUNS,
            Ok(answered(
                Vec::new(),
                runs_page(all, &shards(page * 100 + 1, page * 100 + 100)),
            )),
        );
    }
    let c = reads_checks::checks(&mut host, AT, None).expect("the bound is read whole");
    assert_eq!(c.runs.len(), all);
    assert_eq!(overall_word(&c), "pass");
    assert_eq!(host.operations().len(), 2 + all / 100 - 1);
}

/// The passing runs of the ids `from..=to`, each of its own name.
fn shards(from: usize, to: usize) -> Vec<(u64, u64, String, &'static str, Option<&'static str>)> {
    (from..=to)
        .map(|i| {
            (
                i as u64,
                15368,
                format!("shard-{i}"),
                "completed",
                Some("success"),
            )
        })
        .collect()
}

/// A commit word that breaks the table's own `sha` rule is refused
/// before any ask: no page of a commit the table cannot name.
#[test]
fn a_commit_word_that_breaks_the_tables_rule_is_refused_before_any_ask() {
    for bad in [
        "",
        "abc",
        "zzz3456789abcdef0123456789abcdef01234567",
        &"e".repeat(39),
    ] {
        let mut host = Fake::default()
            .with(CHECK_RUNS, empty_runs())
            .with(STATUSES, empty_statuses());
        assert_eq!(
            reads_checks::checks(&mut host, bad, None).err(),
            Some(Outcome::Refused(tehas_ports::Refusal::Invalid)),
            "{bad:?} is no sha"
        );
        assert!(host.asked.is_empty(), "{bad:?}: a request was made");
    }
}

// The workflow fold (Decided 129, as amended 2026-11-25).

/// Two workflows' runs of one name are both held, and the re-run of one
/// workflow hides its own first run and no other: the widget commit the
/// factory recorded for this, whose lint workflow re-ran.
#[test]
fn two_workflows_runs_of_one_name_are_both_held() {
    let at = "ecececececececececececececececececececec";
    let c = recorded_read("workflows", at, at);
    assert_eq!(names(&c), ["test", "test", "deploy"]);
    assert_eq!(
        words(&c),
        ["done:passed", "done:failed", "done:skipped",],
        "the lint workflow's re-run hides its own first run, and no other"
    );
    assert_eq!(overall_word(&c), "fail");
}

/// The commit of nodejs/node the issue #3246 was seen on, live-recorded:
/// one workflow ran eleven times on the commit, its `get_candidate_prs`
/// failing once and passing in every newer run. The newer passes
/// supersede the old failure, so the commit reads passing where the
/// per-suite fold kept the failure and read it failing forever, and the
/// workflows are learned in one read of the commit's workflow runs.
#[test]
fn an_old_failure_then_newer_passes_of_one_workflow_reads_passing() {
    let checks = recorded("node", &format!("checks-{NODE}-1.json"));
    let runs = recorded("node", &format!("runs-{NODE}-1.json"));
    let c = node_checks(checks, runs);
    assert_eq!(candidate_prs(&c), ["done:passed"]);
    assert_eq!(overall_word(&c), "pass");
    for job in ["start-ci", "get-prs-for-ci", "commitQueue"] {
        assert_eq!(c.runs.iter().filter(|r| r.name == job).count(), 1, "{job}");
    }
    assert_eq!(c.runs.len(), 76 - 4 * 10, "eleven runs, one held");
}

/// Law 2 of #3246: two workflows that each have a job of one name, one
/// failing, read failing, whoever ran last: the failed run's suite moved
/// to a workflow of its own, and the newer passes of the other workflow
/// hide nothing.
#[test]
fn two_workflows_with_one_job_name_one_failing_read_failing() {
    let mut runs = json("node", &format!("runs-{NODE}-1.json"));
    for w in runs["workflow_runs"].as_array_mut().expect("a list") {
        if w["check_suite_id"] == FAILED_SUITE {
            assert_eq!(w["workflow_id"], QUEUE);
            w["workflow_id"] = 1.into();
        }
    }
    let c = node_checks(
        recorded("node", &format!("checks-{NODE}-1.json")),
        serde_json::to_vec(&runs).expect("JSON"),
    );
    let mut held = candidate_prs(&c);
    held.sort();
    assert_eq!(
        held,
        ["done:failed", "done:passed"],
        "the failed workflow stands beside the passing one"
    );
    assert_eq!(overall_word(&c), "fail");
}

/// Law 3 of #3246: a newer failure after a pass reads failing, and an
/// older failure is superseded by the newer passes whichever order the
/// site lists them in.
#[test]
fn a_newer_failure_after_a_pass_of_one_workflow_reads_failing() {
    let checks = with_candidate_prs(|suite| match suite {
        FAILED_SUITE => Some("success"),
        123253441310 => Some("failure"),
        _ => None,
    });
    let runs = recorded("node", &format!("runs-{NODE}-1.json"));
    let c = node_checks(checks, runs.clone());
    assert_eq!(candidate_prs(&c), ["done:failed"]);
    assert_eq!(overall_word(&c), "fail");

    // The same runs, every one passing but the oldest: the oldest is
    // superseded, the pages reversed with it.
    let passing = with_candidate_prs(|suite| match suite {
        FAILED_SUITE => Some("success"),
        _ => None,
    });
    let mut checks: Value = serde_json::from_slice(&passing).expect("JSON");
    let first = checks["check_runs"]
        .as_array()
        .expect("a list")
        .iter()
        .filter(|r| r["name"] == "get_candidate_prs")
        .min_by_key(|r| r["started_at"].as_str().expect("a start").to_string())
        .expect("the oldest run")["id"]
        .clone();
    for r in checks["check_runs"].as_array_mut().expect("a list") {
        if r["id"] == first {
            r["conclusion"] = "failure".into();
        }
    }
    checks["check_runs"]
        .as_array_mut()
        .expect("a list")
        .reverse();
    let c = node_checks(serde_json::to_vec(&checks).expect("JSON"), runs);
    assert_eq!(candidate_prs(&c), ["done:passed"], "the newest decides");
}

/// Law 4 of #3246: a suite the workflow runs do not map keeps Decided
/// 129's fold by App, suite and name, so its failure is held whatever
/// newer runs pass; the suites they map still fold by workflow. A run of
/// any App but GitHub Actions is never folded by workflow.
#[test]
fn a_suite_the_workflow_runs_do_not_map_keeps_its_own_fold() {
    let mut runs = json("node", &format!("runs-{NODE}-1.json"));
    let all = runs["workflow_runs"].as_array_mut().expect("a list");
    all.retain(|w| w["check_suite_id"] != FAILED_SUITE);
    let left = all.len();
    runs["total_count"] = left.into();
    let c = node_checks(
        recorded("node", &format!("checks-{NODE}-1.json")),
        serde_json::to_vec(&runs).expect("JSON"),
    );
    let mut held = candidate_prs(&c);
    held.sort();
    assert_eq!(
        held,
        ["done:failed", "done:passed"],
        "the unmapped suite's failure is held beside the workflow's newest"
    );
    assert_eq!(overall_word(&c), "fail");
    assert_eq!(
        c.runs.iter().filter(|r| r.name == "commitQueue").count(),
        2,
        "commitQueue of the unmapped suite is held beside the workflow's"
    );

    // Another App's runs in the suites the workflow runs map: each
    // suite's run is held, as 129 has it.
    let checks = with_candidate_prs(|_| {
        // Every candidate is the other App's, folded by suite.
        None
    });
    let mut checks: Value = serde_json::from_slice(&checks).expect("JSON");
    for r in checks["check_runs"].as_array_mut().expect("a list") {
        if r["name"] == "get_candidate_prs" {
            r["app"] = serde_json::json!({"id": 9, "slug": "other-ci"});
        }
    }
    let c = node_checks(
        serde_json::to_vec(&checks).expect("JSON"),
        recorded("node", &format!("runs-{NODE}-1.json")),
    );
    assert_eq!(candidate_prs(&c).len(), 11, "every suite holds its own");
    assert_eq!(overall_word(&c), "fail");
}

/// One workflow run by `push` and by `pull_request` on one head stay
/// apart (law 5 of #3251's review): the `pull_request` run tests the
/// merge with the base, the `push` run the branch alone, so a later
/// passing `push` run never hides a failing `pull_request` run. The same
/// runs both of `push`: the newer supersedes.
#[test]
fn a_push_pass_after_a_pull_request_failure_of_one_workflow_reads_failing() {
    let runs = workflow_runs_of(
        2,
        &[
            (5, 70_000_001, 7, "pull_request"),
            (6, 70_000_002, 7, "push"),
        ],
    );
    let c = of_actions(
        actions_runs(&[(1, "test", "failure"), (2, "test", "success")]),
        runs,
    );
    assert_eq!(c.runs.len(), 2);
    assert_eq!(overall_word(&c), "fail");

    let runs = workflow_runs_of(2, &[(5, 70_000_001, 7, "push"), (6, 70_000_002, 7, "push")]);
    let c = of_actions(
        actions_runs(&[(1, "test", "failure"), (2, "test", "success")]),
        runs,
    );
    assert_eq!(
        overall_word(&c),
        "pass",
        "the newer run of one event decides"
    );
}

/// A fresh re-run, queued and not yet started (no `started_at`), after a
/// pass of the same workflow and event is the newest of its key, whatever
/// its id: the job reads queued, the commit pending, and the rest of the
/// commit's checks still read — on the node recording, with a re-run of
/// `get_candidate_prs` queued in a suite of its own.
#[test]
fn a_queued_rerun_after_a_pass_reads_pending_and_the_rest_still_reads() {
    const RERUN_SUITE: u64 = 1;
    let mut checks = json("node", &format!("checks-{NODE}-1.json"));
    checks["check_runs"]
        .as_array_mut()
        .expect("a list")
        .push(serde_json::json!({
            "id": 1, "name": "get_candidate_prs", "status": "queued",
            "conclusion": null, "started_at": null, "completed_at": null,
            "app": {"id": 15368, "slug": "github-actions"},
            "check_suite": {"id": RERUN_SUITE}
        }));
    checks["total_count"] = 77.into();
    let mut runs = json("node", &format!("runs-{NODE}-1.json"));
    runs["workflow_runs"]
        .as_array_mut()
        .expect("a list")
        .push(serde_json::json!({
            "id": 1, "name": "Commit Queue", "event": "schedule",
            "workflow_id": QUEUE, "check_suite_id": RERUN_SUITE
        }));
    runs["total_count"] = 36.into();
    let c = node_checks(
        serde_json::to_vec(&checks).expect("JSON"),
        serde_json::to_vec(&runs).expect("JSON"),
    );
    assert_eq!(candidate_prs(&c), ["queued"]);
    assert_eq!(overall_word(&c), "pending");
    assert_eq!(c.runs.len(), 76 - 4 * 10, "the rest are read as before");
}

/// The workflow runs are read whole, a page of a hundred at a time, up
/// to the bound: the second page asked by its number, and a list past it
/// cut from the first page's count with no further page asked.
#[test]
fn the_workflow_runs_are_paged_and_cut_past_the_bound() {
    let first: Vec<(u64, u64, u64)> = (1..=100).map(|i| (i, 70_000_000 + i, 7)).collect();
    let mut host = Fake::default()
        .with(
            CHECK_RUNS,
            actions_runs(&[(1, "test", "failure"), (2, "test", "success")]),
        )
        .with(STATUSES, empty_statuses())
        .with(WORKFLOW_RUNS, workflow_runs(101, &first));
    host.answer(
        WORKFLOW_RUNS,
        Ok(answered(
            Vec::new(),
            workflow_runs(101, &[(101, 70_000_101, 7)]),
        )),
    );
    let c = reads_checks::checks(&mut host, AT, None).expect("the read answers");
    assert_eq!(c.runs.len(), 1, "suites 1 and 2 are runs of workflow 7");
    assert_eq!(
        overall_word(&c),
        "pass",
        "the larger id wins a tie of starts"
    );
    let mut asked = vec![("head_sha".to_string(), AT.to_string())];
    asked.extend(paging("2"));
    assert_eq!(host.asked[3].2, asked, "the next page asked by its number");

    let all = ALL_MAX.get() as usize;
    let mut host = Fake::default()
        .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
        .with(STATUSES, empty_statuses())
        .with(WORKFLOW_RUNS, workflow_runs(all + 1, &first));
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Cut))
    );
    assert_eq!(
        host.operations().len(),
        3,
        "the first page's count says the cut, and no second page is asked"
    );
}

/// The workflow fold refuses what it cannot place: two workflow runs
/// giving one suite two workflows, or two events, are inconsistent; a
/// run folded by workflow whose start is no time cannot be placed; and a
/// commit with no run of GitHub Actions asks no workflow runs.
#[test]
fn the_workflow_fold_refuses_what_it_cannot_place() {
    // A non-Actions page asks nothing of the workflows.
    let mut host = Fake::default()
        .with(CHECK_RUNS, runs_page(1, &[PASS]))
        .with(STATUSES, empty_statuses());
    let c = reads_checks::checks(&mut host, AT, None).expect("the read answers");
    assert_eq!(overall_word(&c), "pass");
    assert!(!host.operations().contains(&WORKFLOW_RUNS));

    let mut host = Fake::default()
        .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
        .with(STATUSES, empty_statuses())
        .with(
            WORKFLOW_RUNS,
            workflow_runs(2, &[(5, 70_000_001, 7), (6, 70_000_001, 8)]),
        );
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "one suite of two workflows names no workflow"
    );

    let mut host = Fake::default()
        .with(CHECK_RUNS, actions_runs(&[(1, "test", "success")]))
        .with(STATUSES, empty_statuses())
        .with(
            WORKFLOW_RUNS,
            workflow_runs_of(
                2,
                &[
                    (5, 70_000_001, 7, "push"),
                    (6, 70_000_001, 7, "pull_request"),
                ],
            ),
        );
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "one suite of two events names no event"
    );

    let mut runs: Value =
        serde_json::from_slice(&actions_runs(&[(1, "test", "success")])).expect("JSON");
    runs["check_runs"][0]["started_at"] = "yesterday".into();
    let mut host = Fake::default()
        .with(CHECK_RUNS, serde_json::to_vec(&runs).expect("JSON"))
        .with(STATUSES, empty_statuses())
        .with(WORKFLOW_RUNS, workflow_runs(1, &[(5, 70_000_001, 7)]));
    assert_eq!(
        reads_checks::checks(&mut host, AT, None).err(),
        Some(Outcome::Unread(Unread::Malformed)),
        "a start that is no time cannot place the run in its fold"
    );
}

/// A live read-only answer of a public repository, its workflow runs
/// read after its check runs and so holding newer runs no check run
/// names: a newer run of a workflow supersedes an older one, and one run
/// of each job of each workflow is held.
#[test]
fn a_live_commit_holds_each_workflows_newest_run_of_one_name() {
    let at = "e015a08e7601a17f5d9a2938136537aab0f66b6c";
    let c = recorded_read("images", at, at);
    assert_eq!(c.runs.len(), 4);
    assert_eq!(
        c.runs
            .iter()
            .filter(|r| r.name == "Create_GitHub_release")
            .count(),
        1,
        "three runs of one workflow and event, the newest held"
    );
    assert_eq!(overall_word(&c), "pass");
}
