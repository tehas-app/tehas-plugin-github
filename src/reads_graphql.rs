//! The typed readers of the served graphql reads (10.2): each decodes
//! a 2xx answer that names its persisted operation into the ports'
//! value. A well formed answer of the document (`{"data": ...}`) reads
//! as the value; an answer that does not decode, one whose `data` is
//! null, or one that carries `errors`, answers None, which the funnel
//! reads as the ports' `Unread(Malformed)`, never as a value made up
//! here. The words of the values (the folded logins, the peeled commits,
//! the newest run of each App and name) are the factory's, held in its
//! GitHub port; this module reads them the same way, for GitHub's
//! fields are known here and nowhere else (R1).
//!
//! Each reader decodes exactly the shape its document selects from the
//! corpus (`corpus`): Viewer, Branch, OneTag, Tags, BranchChecks and
//! Repository. A list the one answer cannot vouch whole (a page of a
//! hundred, or a count that differs from the nodes it gives) is no
//! whole answer and answers None: the reader has no second question to
//! ask, and the factory's long way belongs to the caller work
//! (tehas-factory#3325).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;

/// Items a page: a list this long may hold more than it gives, so the
/// answer is no whole one.
const ONE_PAGE: usize = 100;

/// The most runs and status contexts the ports take as whole.
fn all_max() -> usize {
    tehas_ports::ALL_MAX.get() as usize
}

/// How deep a tag of a tag is peeled, the factory's bound.
const PEEL_MAX: usize = 3;

/// The slug of GitHub Actions' App, the one App whose check suites are
/// workflow runs. The App is known by its slug, never by its id.
const ACTIONS: &str = "github-actions";

/// The prefix of a branch ref: only a ref under it is a branch.
const HEADS: &str = "refs/heads/";

/// The data of a whole answer: JSON that is an object, no `errors` that
/// says anything, and a `data` that is not null. None is the refusal.
fn data(body: &[u8]) -> Option<Value> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let answer = v.as_object()?;
    if answer
        .get("errors")
        .is_some_and(|e| e.as_array().is_none_or(|a| !a.is_empty()))
    {
        return None;
    }
    answer.get("data").filter(|d| !d.is_null()).cloned()
}

/// A text field of a node, None when it is absent or null.
fn text<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get(key)?.as_str()
}

/// The folded login, as the factory folds it: one account's three
/// spellings (`gh`'s `app/<slug>`, REST's `<slug>[bot]` and GraphQL's
/// `<slug>`) become one, ASCII case folded, and a mark alone names
/// nobody and stays whole.
fn folded(login: &str) -> String {
    let bare = match login {
        "" | "[bot]" | "app/" => login,
        login => {
            let login = login.strip_prefix("app/").unwrap_or(login);
            login.strip_suffix("[bot]").unwrap_or(login)
        }
    };
    bare.to_ascii_lowercase()
}

/// The port's own rule for a commit id: hex, 7 to 64 characters.
fn commit_ok(s: &str) -> bool {
    (7..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Unix seconds of 2026-10-15T18:38:44Z, the one strict reading of the
/// form GitHub writes: every byte of the shape checked, every field
/// digits and no sign, and each value in range. None for any other.
fn from_iso(s: &str) -> Option<i64> {
    let [y, m, d, hh, mm, ss] = iso_fields(s)?;
    if !(1..=12).contains(&m) || !(1..=days_in_month(y, m)).contains(&d) {
        return None;
    }
    if hh > 23 || mm > 59 || ss > 59 {
        return None;
    }
    Some(days_from_civil(y, m, d) * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// Year, month, day, hour, minute and second of the 20-byte form, the
/// factory's own reading; ranges are the caller's.
fn iso_fields(s: &str) -> Option<[i64; 6]> {
    let b = s.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return None;
    }
    let n = |r: std::ops::Range<usize>| {
        let v = s.get(r)?;
        v.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| v.parse().ok())?
    };
    Some([
        n(0..4)?,
        n(5..7)?,
        n(8..10)?,
        n(11..13)?,
        n(14..16)?,
        n(17..19)?,
    ])
}

/// Days since 1970-01-01 of a civil date, Hinnant's algorithm as the
/// factory's `time` module gives it.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// How many days the month `m` of year `y` has.
fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                29
            } else {
                28
            }
        }
    }
}

/// The repository node of a one-question answer, and the ref it holds:
/// `Some(Some(node))` is a ref the site holds, `Some(None)` is the honest
/// answer that the site holds no such ref (a null `ref`), and None is
/// the refusal: an answer whose required nodes are missing or null.
fn ref_of(answer: &Value) -> Option<Option<&Value>> {
    let repository = answer.get("repository").and_then(Value::as_object)?;
    match repository.get("ref") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(at) if at.is_object() => Some(Some(at)),
        Some(_) => None,
    }
}

/// The commit a ref's target names, through at most `PEEL_MAX` tags: a
/// target that is a tag peels to its target's commit, a commit target
/// names its own commit, and any other kind names no commit.
fn peel(target: &Value, depth: usize) -> Option<wit_site::CommitId> {
    match text(target, "__typename")? {
        "Commit" => Some(text(target, "oid").filter(|o| commit_ok(o))?.to_string()),
        "Tag" if depth < PEEL_MAX => {
            peel(target.get("target").filter(|t| !t.is_null())?, depth + 1)
        }
        _ => None,
    }
}

/// One tag of a refs answer: its name, its peeled commit, the tag's own
/// date when it is an annotated tag and the site gives one (never its
/// commit's), and whether it is annotated.
fn tag_of(node: &Value) -> Option<wit_site::Tag> {
    let name = text(node, "name").filter(|n| !n.is_empty())?;
    let target = node.get("target").filter(|t| !t.is_null())?;
    let commit = peel(target, 0)?;
    let annotated = text(target, "__typename")? == "Tag";
    let at = match (
        annotated,
        target
            .get("tagger")
            .and_then(|t| t.get("date"))
            .filter(|d| !d.is_null()),
    ) {
        (true, Some(date)) => Some(from_iso(date.as_str()?)?),
        _ => None,
    };
    Some(wit_site::Tag {
        name: name.to_string(),
        commit,
        at,
        annotated,
    })
}

/// The refs connection of a Tags answer: the count the site says it
/// holds, whether the page info says more follows and with what cursor,
/// and the page's nodes, each a whole object.
fn refs_of(answer: &Value) -> Option<(u64, bool, Option<&str>, Vec<&Value>)> {
    let refs = answer
        .get("repository")
        .and_then(|r| r.get("refs"))
        .filter(|r| !r.is_null())?;
    let total = refs.get("totalCount").and_then(Value::as_u64)?;
    let page = refs.get("pageInfo").filter(|p| !p.is_null())?;
    let has_next = page.get("hasNextPage").and_then(Value::as_bool)?;
    let end = page.get("endCursor").and_then(Value::as_str);
    let nodes = refs.get("nodes").and_then(Value::as_array)?;
    if nodes.iter().any(|n| !n.is_object()) {
        return None;
    }
    Some((total, has_next, end, nodes.iter().collect()))
}

/// When a check run started, as the site says it: no `startedAt`, or
/// null, is a run not yet started, and a start that is no time of the
/// form GitHub writes cannot be placed.
enum Started {
    /// At this time, in Unix seconds.
    At(i64),
    /// Not yet.
    Not,
    /// A `startedAt` that is not a time of the form GitHub writes.
    Bad,
}

/// What names a check run: its id, the App that made it, whether that
/// App is GitHub Actions, its check suite and when it started.
struct Run {
    id: u64,
    app: u64,
    actions: bool,
    suite: u64,
    started: Started,
}

/// What a check run is folded by: a run of GitHub Actions whose suite
/// the answer gives a workflow run for is held by its App, workflow,
/// event and name, so a newer run of the same workflow and event
/// supersedes; any other by its App, suite and name (Decided 129, as
/// amended 2026-11-25).
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Fold {
    Workflow {
        app: u64,
        workflow: u64,
        event: String,
        name: String,
    },
    Suite {
        app: u64,
        suite: u64,
        name: String,
    },
}

/// The nodes of a list the answer gave whole: fewer than a page, and as
/// many as the count says, each node a whole object. A list that may
/// hold more is no whole answer, and this reader has no second question
/// to ask.
fn whole_nodes(conn: &Value) -> Option<Vec<&Value>> {
    let total = conn.get("totalCount").and_then(Value::as_u64)?;
    let nodes = conn.get("nodes").and_then(Value::as_array)?;
    if nodes.len() >= ONE_PAGE || total != nodes.len() as u64 {
        return None;
    }
    if nodes.iter().any(|n| !n.is_object()) {
        return None;
    }
    Some(nodes.iter().collect())
}

/// A check run's status and conclusion, in the site's words, as the
/// port's: `success` and `neutral` pass, `skipped` is a skip,
/// `failure`, `timed_out` and `startup_failure` fail, `cancelled` is
/// cancelled, and any other word, or a finished run that names none, is
/// no known end and never a pass. A status that is not `in_progress` or
/// `completed` is queued.
fn run_status(status: &str, conclusion: Option<&str>) -> wit::CheckStatus {
    use wit::{CheckStatus, Conclusion};
    match status {
        "completed" => CheckStatus::Done(match conclusion {
            Some("success" | "neutral") => Conclusion::Passed,
            Some("skipped") => Conclusion::Skipped,
            Some("failure" | "timed_out" | "startup_failure") => Conclusion::Failed,
            Some("cancelled") => Conclusion::Cancelled,
            _ => Conclusion::Unknown,
        }),
        "in_progress" => CheckStatus::Running,
        _ => CheckStatus::Queued,
    }
}

/// A status context's state, in the site's words, as a run's:
/// `success` passes, `failure` and `error` fail, `pending` is running,
/// and any other word is a finished run of no known end, never a pass.
fn status_state(state: &str) -> wit::CheckStatus {
    use wit::{CheckStatus, Conclusion};
    match state {
        "success" => CheckStatus::Done(Conclusion::Passed),
        "failure" | "error" => CheckStatus::Done(Conclusion::Failed),
        "pending" => CheckStatus::Running,
        _ => CheckStatus::Done(Conclusion::Unknown),
    }
}

/// What the runs add up to, the ports' `Overall::of`: none is `None`, a
/// failed one is `Fail`, every one passed or skipped is `Pass`, every
/// one done otherwise is `Unknown`, and a run still open is `Pending`.
fn overall(runs: &[wit::Check]) -> wit::Overall {
    use wit::{CheckStatus, Conclusion, Overall};
    if runs.is_empty() {
        return Overall::None;
    }
    let done = |c: &wit::Check| match c.status {
        CheckStatus::Done(k) => Some(k),
        CheckStatus::Queued | CheckStatus::Running => None,
    };
    if runs.iter().any(|c| done(c) == Some(Conclusion::Failed)) {
        Overall::Fail
    } else if runs
        .iter()
        .all(|c| matches!(done(c), Some(Conclusion::Passed | Conclusion::Skipped)))
    {
        Overall::Pass
    } else if runs.iter().all(|c| done(c).is_some()) {
        Overall::Unknown
    } else {
        Overall::Pending
    }
}

/// The newest run of each fold, in the order the site listed the first
/// of each: a run of GitHub Actions whose suite the answer gives a
/// workflow run for is the newest by its start, then its id, a run not
/// yet started newest of all; any other is the newest by its id. A run
/// whose start is no time cannot be placed, and no value is made of it.
fn newest_of_each(
    runs: Vec<(Run, wit::Check)>,
    workflows: &BTreeMap<u64, (u64, String)>,
) -> Option<Vec<wit::Check>> {
    let mut at: BTreeMap<Fold, usize> = BTreeMap::new();
    let mut kept: Vec<((i64, u64), wit::Check)> = Vec::new();
    for (run, check) in runs {
        let name = check.name.clone();
        let (fold, newness) = match workflows.get(&run.suite).filter(|_| run.actions) {
            Some((workflow, event)) => {
                let started = match run.started {
                    Started::At(t) => t,
                    Started::Not => i64::MAX,
                    Started::Bad => return None,
                };
                (
                    Fold::Workflow {
                        app: run.app,
                        workflow: *workflow,
                        event: event.clone(),
                        name,
                    },
                    (started, run.id),
                )
            }
            None => (
                Fold::Suite {
                    app: run.app,
                    suite: run.suite,
                    name,
                },
                (0, run.id),
            ),
        };
        match at.get(&fold) {
            Some(&i) if kept[i].0 < newness => kept[i] = (newness, check),
            Some(_) => {}
            None => {
                at.insert(fold, kept.len());
                kept.push((newness, check));
            }
        }
    }
    Some(kept.into_iter().map(|(_, c)| c).collect())
}

/// The BranchChecks answer read: the branch's head and its checks, or
/// the honest answer that the site holds no such branch, or the refusal.
fn read_branch_checks(body: &[u8]) -> Option<Option<(wit_site::CommitId, wit_site::Checks)>> {
    let answer = data(body)?;
    let at = match ref_of(&answer) {
        Some(None) => return Some(None),
        Some(Some(at)) => at,
        None => return None,
    };
    text(at, "name").filter(|n| !n.is_empty())?;
    if text(at, "prefix")? != HEADS {
        return None;
    }
    let target = at.get("target").filter(|t| !t.is_null())?;
    if text(target, "__typename")? != "Commit" {
        return None;
    }
    let head = text(target, "oid").filter(|o| commit_ok(o))?.to_string();
    let suites = whole_nodes(target.get("checkSuites").filter(|c| !c.is_null())?)?;
    let mut workflows: BTreeMap<u64, (u64, String)> = BTreeMap::new();
    let mut runs: Vec<(Run, wit::Check)> = Vec::new();
    for suite in suites {
        let suite_id = suite.get("databaseId").and_then(Value::as_u64)?;
        let app = suite.get("app").filter(|a| !a.is_null())?;
        let app_id = app.get("databaseId").and_then(Value::as_u64)?;
        let actions = app.get("slug").and_then(Value::as_str) == Some(ACTIONS);
        if let Some(ran) = suite.get("workflowRun").filter(|r| !r.is_null()) {
            let event = text(ran, "event").filter(|e| !e.is_empty())?.to_string();
            let workflow = ran
                .get("workflow")
                .and_then(|w| w.get("databaseId"))
                .and_then(Value::as_u64)?;
            workflows.insert(suite_id, (workflow, event));
        }
        for node in whole_nodes(suite.get("checkRuns").filter(|c| !c.is_null())?)? {
            let name = text(node, "name")?.to_string();
            let status_word = text(node, "status")?.to_ascii_lowercase();
            let conclusion = text(node, "conclusion").map(|c| c.to_ascii_lowercase());
            let status = run_status(&status_word, conclusion.as_deref());
            let started = match node.get("startedAt") {
                None | Some(Value::Null) => Started::Not,
                Some(t) => t
                    .as_str()
                    .and_then(from_iso)
                    .map_or(Started::Bad, Started::At),
            };
            runs.push((
                Run {
                    id: node.get("databaseId").and_then(Value::as_u64)?,
                    app: app_id,
                    actions,
                    suite: suite_id,
                    started,
                },
                wit::Check { name, status },
            ));
        }
    }
    let mut statuses: Vec<wit::Check> = Vec::new();
    if let Some(combined) = target.get("status").filter(|s| !s.is_null()) {
        let contexts = combined.get("contexts").and_then(Value::as_array)?;
        if contexts.len() >= ONE_PAGE {
            return None;
        }
        for c in contexts {
            if !c.is_object() {
                return None;
            }
            let state = text(c, "state")?.to_ascii_lowercase();
            statuses.push(wit::Check {
                name: text(c, "context")?.to_string(),
                status: status_state(&state),
            });
        }
    }
    if runs.len() + statuses.len() > all_max() {
        return None;
    }
    let mut runs = newest_of_each(runs, &workflows)?;
    runs.extend(statuses);
    let overall = overall(&runs);
    Some(Some((head, wit_site::Checks { runs, overall })))
}

/// The viewer read (`Viewer`): the port's account of the credential's
/// own login. The account is the code host's, its login folded as the
/// factory folds it, and its id the database id the answer gives. The
/// document selects no word of what kind of account it is, so the kind
/// is the site's silence: `Unknown`. A null viewer, a login GitHub
/// gives empty, or a missing or null database id answers None.
pub fn viewer(body: &[u8]) -> Option<wit_site::Account> {
    let answer = data(body)?;
    let viewer = answer.get("viewer")?;
    let login = text(viewer, "login").filter(|l| !l.is_empty())?;
    let database = viewer
        .get("databaseId")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)?;
    Some(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: folded(login),
        id: Some(database.to_string()),
        kind: wit::AccountKind::Unknown,
    })
}

/// The branch read (`Branch`): the commit a branch names, None when the
/// site holds no such branch. Only a ref under `refs/heads/` whose
/// target is a commit is a branch's head; a ref under another prefix, a
/// target that is no commit, and an oid the port cannot carry answer
/// None. The answer's own name cannot be held to the branch asked
/// here: the reader is given no asking.
pub fn branch(body: &[u8]) -> Option<Option<wit_site::CommitId>> {
    let answer = data(body)?;
    let at = ref_of(&answer)?;
    let at = match at {
        None => return Some(None),
        Some(at) => at,
    };
    text(at, "name").filter(|n| !n.is_empty())?;
    if text(at, "prefix")? != HEADS {
        return None;
    }
    let target = at.get("target").filter(|t| !t.is_null())?;
    if text(target, "__typename")? != "Commit" {
        return None;
    }
    Some(Some(
        text(target, "oid").filter(|o| commit_ok(o))?.to_string(),
    ))
}

/// The one tag read (`OneTag`): the peeled commit a tag names. A target
/// that is a tag peels to its target's commit, through at most three
/// tags; a target that names no commit answers None, as does a ref the
/// site holds not.
pub fn one_tag(body: &[u8]) -> Option<wit_site::CommitId> {
    let answer = data(body)?;
    let Some(Some(at)) = ref_of(&answer) else {
        return None;
    };
    text(at, "name").filter(|n| !n.is_empty())?;
    let target = at.get("target").filter(|t| !t.is_null())?;
    peel(target, 0)
}

/// The tags read (`Tags`): the project's tags, as GitHub lists refs,
/// whole. The page must be the list: no page info saying more follows,
/// and the count saying as many as the nodes give.
pub fn tags(body: &[u8]) -> Option<wit_site::WholeTag> {
    let answer = data(body)?;
    let (total, has_next, _end, nodes) = refs_of(&answer)?;
    if has_next || total != nodes.len() as u64 {
        return None;
    }
    nodes.iter().copied().map(tag_of).collect()
}

/// The recent tags read (`Tags`): the first tags of the list, with
/// whether the site holds more, which is the page info's word. A page
/// that says more follows must give the cursor to read on from, and a
/// last page must give the count its nodes.
pub fn recent_tags(body: &[u8]) -> Option<wit_site::TookTag> {
    let answer = data(body)?;
    let (total, has_next, end, nodes) = refs_of(&answer)?;
    if has_next {
        end?;
    } else if total != nodes.len() as u64 {
        return None;
    }
    let items = nodes
        .iter()
        .copied()
        .map(tag_of)
        .collect::<Option<Vec<_>>>()?;
    Some(wit_site::TookTag {
        items,
        more: has_next,
    })
}

/// The checks read (`BranchChecks`): the newest run of each App and
/// name beside the status contexts, and what they add up to. None when
/// the site holds no such ref. Runs of different Apps of one name are
/// both held, and a status context is never collapsed with a run of its
/// name. A list the answer cannot vouch whole answers None.
pub fn checks(body: &[u8]) -> Option<wit_site::Checks> {
    read_branch_checks(body)?.map(|(_, checks)| checks)
}

/// The branch's head and its checks (`BranchChecks`): the commit the
/// branch names and its checks, None when the site holds no such branch.
pub fn branch_checks(body: &[u8]) -> Option<Option<(wit_site::CommitId, wit_site::Checks)>> {
    read_branch_checks(body)
}

/// The facts read (`Repository`): what the site says of the project.
/// The document selects the id and the name alone, so those two are
/// read (the name folded as the world asks) and the rest of the record
/// stands as the site did not say it: `public`, `tracker-on` and
/// `archived` false and no default branch. The caller work
/// (tehas-factory#3325) names the gap; nothing here is made up of what
/// the document does not select.
pub fn facts(body: &[u8]) -> Option<wit_site::Facts> {
    let answer = data(body)?;
    let repository = answer.get("repository")?;
    let database = repository
        .get("databaseId")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)?;
    let name = text(repository, "nameWithOwner").filter(|n| !n.is_empty())?;
    Some(wit_site::Facts {
        id: Some(database.to_string()),
        name: name.to_ascii_lowercase(),
        public: false,
        tracker_on: false,
        archived: false,
        default_branch: String::new(),
    })
}
