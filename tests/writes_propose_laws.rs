//! The laws of the code host realm's propose writes
//! (`src/writes_propose.rs`): the files as text in the tree, one blob
//! for a file that is no text, the one commit, the branch, the change. Each exchange replays through a
//! counting fake transport keyed by operation name, as the change laws
//! do: the fake names each request by the route of the mapping whose
//! method and path template it carries, answers it from that
//! operation's queue of recorded answers, and keeps what it was asked;
//! the files answer through the realm's `Files` seam by sum.
//!
//! The register work (tehas-app/tehas-factory#3325) holds six of the
//! git rows this call's entry names in the committed text, and this
//! work's move of a standing branch, `git.ref.update`, is the seventh,
//! held there beside them. These laws load the committed text and
//! append their own copy of the rows (the rows only, on the same
//! origin and credential as every api route) so the realm is driven
//! over what the shipped mapping holds, move included, while the twin
//! law (`every_appended_git_row_equals_its_committed_twin`) pins every
//! appended copy to its committed twin and one law
//! (`without_the_git_routes_the_realm_fails_closed`) holds what the
//! committed text itself answers once all seven rows are taken out of
//! it again. A file of valid UTF-8 with no NUL rides the one tree call
//! as its own text; the one blob stands for a file that is no text, or
//! whose bytes will not fit the tree's one body. The recordings are those of
//! `tests/recorded/writes_propose`, each named in its PROVENANCE.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit_site;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::bindings::tehas::adapter::outcome::Sent as WorldSent;
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use github_adapter::writes_propose::{propose, Files, Stood};
use github_adapter::writes_rest::Did;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Refusal};

// ------------------------------------------------------------ the mapping

/// The git rows the register work adds: the same origin, credential and
/// instance words as every api route of the committed text, the writes
/// on the `writes` pool, the reads on `calls`.
const GIT_ROWS: &str = r#"[
 {"operation":"git.blob","kind":"rest","method":"POST","path":"/repos/{owner}/{repo}/git/blobs","origin":"api","pools":["writes"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"}]},
 {"operation":"git.tree","kind":"rest","method":"POST","path":"/repos/{owner}/{repo}/git/trees","origin":"api","pools":["writes"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"}]},
 {"operation":"git.commit","kind":"rest","method":"POST","path":"/repos/{owner}/{repo}/git/commits","origin":"api","pools":["writes"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"}]},
 {"operation":"git.ref","kind":"rest","method":"POST","path":"/repos/{owner}/{repo}/git/refs","origin":"api","pools":["writes"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"}]},
 {"operation":"git.ref.update","kind":"rest","method":"PATCH","path":"/repos/{owner}/{repo}/git/refs/{ref}","origin":"api","pools":["writes"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"},{"name":"ref","ty":"ref","source":"intent"}]},
 {"operation":"git.ref.get","kind":"rest","method":"GET","path":"/repos/{owner}/{repo}/git/ref/{ref}","origin":"api","pools":["calls"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"},{"name":"ref","ty":"text(1024)","source":"adapter"}]},
 {"operation":"git.compare","kind":"rest","method":"GET","path":"/repos/{owner}/{repo}/compare/{range}","origin":"api","pools":["calls"],"credential":"factory","variables":[{"name":"owner","ty":"text(100)","source":"instance"},{"name":"repo","ty":"text(100)","source":"instance"},{"name":"range","ty":"text(1024)","source":"adapter"}]}
]"#;

/// The seven operations the entry names, all held in the committed
/// text (six by the register work, the move of a standing branch by
/// this work): each appended row of `GIT_ROWS` has its twin there.
const THE_SEVEN: [&str; 7] = [
    "git.blob",
    "git.tree",
    "git.commit",
    "git.ref",
    "git.ref.update",
    "git.ref.get",
    "git.compare",
];

/// The row of `operation` in `rows`, read as a route.
fn the_row(rows: &[Value], operation: &str, where_: &str) -> routes::Route {
    let find = rows.iter().find(|r| r["operation"] == json!(operation));
    let row = find.unwrap_or_else(|| panic!("{operation} names no row of {where_}"));
    serde_json::from_value(row.clone()).expect("the row reads as a route")
}

/// The row of `operation` as the committed table holds it.
fn committed_row(operation: &str) -> routes::Route {
    let committed: Value =
        serde_json::from_str(include_str!("../src/routes.json")).expect("the committed mapping");
    the_row(
        committed["routes"].as_array().expect("routes"),
        operation,
        "the committed table",
    )
}

/// The row of `operation` as `GIT_ROWS` appends it.
fn appended_row(operation: &str) -> routes::Route {
    let rows: Vec<Value> = serde_json::from_str(GIT_ROWS).expect("the git rows");
    the_row(&rows, operation, "GIT_ROWS")
}

/// The committed mapping with the git rows appended. The committed
/// text holds all seven rows of the entry, so the committed copy
/// answers (the search takes the first row of an operation) and the
/// appended one only shadows it; the twin law holds the two copies
/// equal, the move's among them.
fn mapping() -> Mapping {
    let mut committed: Value =
        serde_json::from_str(include_str!("../src/routes.json")).expect("the committed mapping");
    let rows: Vec<Value> = serde_json::from_str(GIT_ROWS).expect("the git rows");
    committed["routes"]
        .as_array_mut()
        .expect("routes")
        .extend(rows);
    let m = routes::load(&committed.to_string()).expect("the mapping with the git rows loads");
    for op in THE_SEVEN {
        assert_eq!(
            m.route(op),
            Some(&committed_row(op)),
            "{op}: not the committed copy answering"
        );
    }
    m
}

/// The committed mapping with this work's git rows taken out again:
/// what the component reads once the seven rows the entry names are
/// removed from the committed text — the mapping of the world before
/// the register work, which the fail-closed law presses.
fn committed_without_the_git_rows() -> Mapping {
    let mut committed: Value =
        serde_json::from_str(include_str!("../src/routes.json")).expect("the committed mapping");
    const ADDED: [&str; 7] = THE_SEVEN;
    let rows = committed["routes"].as_array_mut().expect("routes");
    rows.retain(|r| {
        !ADDED.contains(
            &r["operation"]
                .as_str()
                .unwrap_or_else(|| panic!("a route with no operation name")),
        )
    });
    routes::load(&committed.to_string()).expect("the committed mapping without the git rows")
}

/// Every operation the realm may ask (law g): the three of the change's
/// open, and the git routes of the proposal.
const OPERATIONS: [&str; 10] = [
    "git.blob",
    "git.commit",
    "git.compare",
    "git.ref",
    "git.ref.get",
    "git.ref.update",
    "git.tree",
    "pulls.by_head",
    "pulls.create",
    "repos.get",
];

// ------------------------------------------------------------- the words

const BASE: &str = "d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4";
const BLOB_SHA: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
const TREE_SHA: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
const COMMIT_SHA: &str = "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3";
/// The head commit the recorded pull request of the branch names.
const HEAD_SHA: &str = "e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7";
const BRANCH: &str = "tehas/finish-7";
const TITLE: &str = "Finish issue #7 from a stopped cycle";
const MESSAGE: &str = "Propose finish 7";
const PATH: &str = "src/widget.rs";
const FILE_SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const FILE_BYTES: &[u8] = b"Widget.\n";
const FILE_B64: &str = "V2lkZ2V0Lgo=";
const NO_SUCH: &str = "{\"message\":\"Not Found\"}";

/// The proposal the laws press.
fn proposal() -> wit_site::Proposal {
    wit_site::Proposal {
        base: BASE.to_string(),
        branch: BRANCH.to_string(),
        files: vec![(PATH.to_string(), sum(FILE_SHA, FILE_BYTES.len()))],
        message: MESSAGE.to_string(),
        change: wit_site::NewChange {
            head: BRANCH.to_string(),
            base: "main".to_string(),
            title: TITLE.to_string(),
            body: wit_out::Body::Text("B".to_string()),
            draft: true,
            closes: Vec::new(),
        },
        takeover: wit_out::Takeover::Never,
    }
}

fn same_shape(p: &mut wit_site::Proposal) {
    p.takeover = wit_out::Takeover::SameShape(wit_out::TakeoverSameShape {
        message: MESSAGE.to_string(),
    });
}

fn sum(sha256: &str, len: usize) -> wit_out::Sum {
    wit_out::Sum {
        sha256: sha256.to_string(),
        len: len.to_string(),
    }
}

/// The words of the call, as the export collects them: the proposal's
/// strings, whole, and each file path.
fn given(p: &wit_site::Proposal) -> Vec<String> {
    let mut words = vec![
        p.base.clone(),
        p.branch.clone(),
        p.message.clone(),
        p.change.head.clone(),
        p.change.base.clone(),
        p.change.title.clone(),
    ];
    for (path, _) in &p.files {
        words.push(path.clone());
    }
    if let wit_out::Body::Text(body) = &p.change.body {
        words.push(body.clone());
    }
    words
}

/// `given` without the words `gone` hold: the press of a call whose
/// export gave too few words.
fn minus(words: Vec<String>, gone: &[&str]) -> Vec<String> {
    words
        .into_iter()
        .filter(|w| !gone.contains(&w.as_str()))
        .collect()
}

// --------------------------------------------------------- the recordings

/// The recorded answer `name` of `tests/recorded/writes_propose`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/writes_propose")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The recording `name`, mutated as JSON: the laws' answers no
/// recording holds, made from one.
fn edited(name: &str, mutate: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut v = serde_json::from_slice(&recorded(name)).expect("a recorded answer reads");
    mutate(&mut v);
    v.to_string().into_bytes()
}

/// The answer of `status` with the recording `name` as its body.
fn answer(status: u16, name: &str) -> Result<Answer, Error> {
    bytes(status, recorded(name))
}

/// The answer of `status` with `body`.
fn bytes(status: u16, body: Vec<u8>) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body,
    })
}

/// The answer of `status` with the text `body`.
fn raw(status: u16, body: &str) -> Result<Answer, Error> {
    bytes(status, body.as_bytes().to_vec())
}

/// A time limit after the request left: it may have landed.
fn timeout() -> Result<Answer, Error> {
    Err(Error::Timeout(WorldSent::Maybe))
}

// --------------------------------------------------------------- the fake

/// One request the fake was asked: the operation it is, and the request.
type Asked = (String, Outbound);

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it; a request
/// no queue holds is the host's refusal of a route it does not hold.
struct Fake {
    routes: Vec<(String, String, String)>,
    answers: BTreeMap<String, VecDeque<Result<Answer, Error>>>,
    asked: Vec<Asked>,
}

impl Fake {
    fn new(m: &Mapping) -> Self {
        let routes = m
            .routes
            .iter()
            .filter_map(|r| {
                Some((
                    r.method.clone().unwrap_or_else(|| "GET".to_string()),
                    r.path.clone()?,
                    r.operation.clone(),
                ))
            })
            .collect();
        Self {
            routes,
            answers: BTreeMap::new(),
            asked: Vec::new(),
        }
    }

    /// The fake with `operation` answering `answer` next.
    fn on(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
        self
    }

    /// The fake with `operation` answering `answer` and nothing else:
    /// the poisoned answer takes the place of what was set before.
    fn instead(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        let queue = self.answers.entry(operation.to_string()).or_default();
        queue.clear();
        queue.push_back(answer);
        self
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _)| op.as_str()).collect()
    }

    /// The requests of `operation`, in order.
    fn of(&self, operation: &str) -> Vec<&Outbound> {
        self.asked
            .iter()
            .filter(|(op, _)| op == operation)
            .map(|(_, r)| r)
            .collect()
    }

    /// How many writes were asked.
    fn writes(&self) -> usize {
        self.asked.iter().filter(|(_, r)| r.method != "GET").count()
    }
}

impl Transport for Fake {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        // The search takes the last row of a method and path: the git
        // rows appended above sit after the committed mapping, and the
        // tag write's `git.create_ref` shares the creation's route.
        let operation = self
            .routes
            .iter()
            .rev()
            .find(|(method, path, _)| *method == request.method && *path == request.path)
            .map(|(_, _, op)| op.clone())
            .unwrap_or_else(|| format!("{} {}", request.method, request.path));
        self.asked.push((operation.clone(), request.clone()));
        let Some(answers) = self.answers.get_mut(&operation) else {
            return Err(Error::Refused(github_adapter::transport::Rule::Route));
        };
        match answers.len() {
            0 => Err(Error::Refused(github_adapter::transport::Rule::Route)),
            1 => answers[0].clone(),
            _ => answers.pop_front().expect("an answer"),
        }
    }
}

/// The fake files: the bytes each sum holds, and the asks by sum and
/// place. The host checks the sum before it answers (wit/blobs.wit); a
/// short answer is the law's own device for a file short of its sum.
struct FakeFiles {
    files: BTreeMap<String, Vec<u8>>,
    asked: Vec<(String, u32, u32)>,
}

impl FakeFiles {
    /// The files one proposal names: the laws' file, 8 bytes.
    fn one() -> Self {
        Self {
            files: BTreeMap::from([(FILE_SHA.to_string(), FILE_BYTES.to_vec())]),
            asked: Vec::new(),
        }
    }

    /// The fake with the sum `sha` holding `bytes`.
    fn with(mut self, sha: String, bytes: Vec<u8>) -> Self {
        self.files.insert(sha, bytes);
        self
    }
}

impl Files for FakeFiles {
    fn read(&mut self, file: &wit_out::Sum, at: u32, len: u32) -> Did<Vec<u8>> {
        self.asked.push((file.sha256.clone(), at, len));
        let Some(bytes) = self.files.get(&file.sha256) else {
            return Err(Outcome::Refused(Refusal::Invalid));
        };
        let from = usize::try_from(at).unwrap_or(usize::MAX);
        let to = bytes
            .len()
            .min(from.saturating_add(usize::try_from(len).unwrap_or(usize::MAX)));
        Ok(if from < to {
            bytes[from..to].to_vec()
        } else {
            Vec::new()
        })
    }
}

/// The proposal pressed over `fake` and `files`, uncapped: how the call
/// stood at the site.
fn press(
    m: &Mapping,
    fake: &mut Fake,
    files: &mut FakeFiles,
    p: &wit_site::Proposal,
) -> Result<Stood, wit_site::AppliedProposalPart> {
    propose(fake, m, &given(p), p, files, u32::MAX)
}

// ----------------------------------------------------------------- helps

/// The parts done, the part that stopped, and its outcome, read out of
/// the answer.
fn stopped(
    got: Result<Stood, wit_site::AppliedProposalPart>,
) -> (
    Vec<wit_site::ProposalPart>,
    wit_site::ProposalPart,
    wit_out::Outcome,
) {
    let err = match got {
        Ok(stood) => panic!("the proposal answered {stood:?}"),
        Err(err) => err,
    };
    let (part, outcome) = err.stopped.expect("a part that stopped");
    (err.done, part, outcome)
}

/// The world's outcome has no equality of its own (the bindings write
/// it as data): each law reads the case it expects through one of
/// these.
fn is_refused_invalid(outcome: &wit_out::Outcome) -> bool {
    matches!(
        outcome,
        wit_out::Outcome::Refused(wit_out::Refusal::Invalid)
    )
}

fn is_refused_exists(outcome: &wit_out::Outcome) -> bool {
    matches!(outcome, wit_out::Outcome::Refused(wit_out::Refusal::Exists))
}

fn is_refused_unsupported(outcome: &wit_out::Outcome) -> bool {
    matches!(
        outcome,
        wit_out::Outcome::Refused(wit_out::Refusal::Unsupported)
    )
}

fn is_unread_malformed(outcome: &wit_out::Outcome) -> bool {
    matches!(
        outcome,
        wit_out::Outcome::Unread(wit_out::Unread::Malformed)
    )
}

fn is_unread_inconsistent(outcome: &wit_out::Outcome) -> bool {
    matches!(
        outcome,
        wit_out::Outcome::Unread(wit_out::Unread::Inconsistent)
    )
}

fn is_conflict_changed(outcome: &wit_out::Outcome) -> bool {
    matches!(outcome, wit_out::Outcome::Conflict(wit_out::Lost::Changed))
}

fn is_maybe_timeout(outcome: &wit_out::Outcome) -> bool {
    matches!(
        outcome,
        wit_out::Outcome::Unavailable(wit_out::OutcomeUnavailable {
            why: wit_out::Passing::Timeout,
            sent: wit_out::Sent::Maybe,
        })
    )
}

/// The JSON body a request sent.
fn body(request: &Outbound) -> Value {
    serde_json::from_slice(request.body.as_deref().unwrap_or_default()).expect("a JSON body")
}

/// Every request the fake was asked is one of the realm's operations, a
/// route of the mapping on the instance's repository with the factory's
/// credential, on the api origin, with no word of the host's in it
/// (law g).
fn only_the_instances_routes(m: &Mapping, fake: &Fake) {
    for (op, request) in &fake.asked {
        assert!(OPERATIONS.contains(&op.as_str()), "asked {op}");
        let route = m.route(op).expect("a route");
        assert_eq!(route.credential, "factory", "{op}");
        assert_eq!(request.origin, "api", "{op}");
        assert!(
            request.path == "/repos/{owner}/{repo}"
                || request.path.starts_with("/repos/{owner}/{repo}/"),
            "{op}: {}",
            request.path
        );
        for (name, _) in &request.args {
            assert!(name != "owner" && name != "repo", "{op}: {name}");
        }
    }
}

/// The fake of the clean reads: the repository, no open change, and the
/// branch absent.
fn clean(m: &Mapping) -> Fake {
    Fake::new(m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", raw(200, "[]"))
        .on("git.ref.get", raw(404, NO_SUCH))
}

/// The fake of the clean writes over the absent branch.
fn builds(m: &Mapping) -> Fake {
    clean(m)
        .on("git.blob", answer(201, "blob-created.json"))
        .on("git.tree", answer(201, "tree-created.json"))
        .on("git.commit", answer(201, "commit-created.json"))
        .on("git.ref", answer(201, "ref-at-commit.json"))
        .on("pulls.create", answer(201, "pull-41-created.json"))
}

/// The standing branch, at another commit than the proposal's.
fn standing(m: &Mapping) -> Fake {
    builds(m)
        .instead("git.ref.get", answer(200, "ref-there.json"))
        .on("git.compare", answer(200, "compare-one.json"))
}

// ------------------------------------------------------------------ laws

/// The clean proposal: the reads first, then the one tree over `base`
/// carrying the file's entry as its own text, never its base64, the one commit of the
/// message and that base its one parent, the branch created at the
/// commit, and one open of the change; no blob stands between the reads
/// and the tree. The answer names the change and the head it opened at.
#[test]
fn the_proposal_uploads_builds_makes_places_and_opens() {
    let m = mapping();
    let p = proposal();
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    let proposed = press(&m, &mut fake, &mut files, &p)
        .expect("proposed")
        .proposed;
    assert_eq!(proposed.change.id, "41");
    assert_eq!(
        proposed.change.link,
        "https://github.com/acme/widget/pull/41"
    );
    assert_eq!(proposed.head, COMMIT_SHA);
    assert_eq!(
        fake.operations(),
        [
            "repos.get",
            "pulls.by_head",
            "git.ref.get",
            "git.tree",
            "git.commit",
            "git.ref",
            "repos.get",
            "pulls.by_head",
            "pulls.create",
        ]
    );
    assert_eq!(fake.writes(), 4);
    assert_eq!(files.asked, vec![(FILE_SHA.to_string(), 0, 8)]);
    assert_eq!(
        body(fake.of("git.tree")[0]),
        json!({"base_tree": BASE, "tree": [{"path": PATH, "mode": "100644", "type": "blob", "content": "Widget.\n"}]})
    );
    assert_ne!(
        body(fake.of("git.tree")[0])["tree"][0]["content"],
        json!(FILE_B64),
        "never base64"
    );
    assert_eq!(
        body(fake.of("git.commit")[0]),
        json!({"message": format!("{MESSAGE}\n"), "tree": TREE_SHA, "parents": [BASE]})
    );
    assert_eq!(
        body(fake.of("git.ref")[0]),
        json!({"ref": format!("refs/heads/{BRANCH}"), "sha": COMMIT_SHA})
    );
    assert_eq!(
        body(fake.of("pulls.create")[0]),
        json!({"title": TITLE, "head": BRANCH, "base": "main", "body": "B", "draft": true})
    );
    only_the_instances_routes(&m, &fake);
}

/// A press of a proposal already made: one open change of the branch
/// answers the same change and the head the site holds it at, with
/// nothing sent and no git request at all.
#[test]
fn a_change_already_open_answers_the_same_change_with_no_writes() {
    let m = mapping();
    let p = proposal();
    let mut fake = Fake::new(&m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", answer(200, "pulls-of-head-41.json"));
    let mut files = FakeFiles::one();
    let proposed = press(&m, &mut fake, &mut files, &p)
        .expect("the same change")
        .proposed;
    assert_eq!(proposed.change.id, "41");
    assert_eq!(
        proposed.change.link,
        "https://github.com/acme/widget/pull/41"
    );
    assert_eq!(proposed.head, HEAD_SHA);
    assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"]);
    assert_eq!(fake.writes(), 0);
    assert!(files.asked.is_empty(), "a file was read for nothing");
}

// The one ruling of the standing change, held by two laws: an open
// change of another base is the port's conflict, naming the part
// reached with the parts already made as the stopped parts do, and
// nothing is sent; a difference of title or draft alone answers the
// standing change, and says so.

/// An open change of the branch of another base than the proposal's is
/// no proposal of this ask: `conflict` of `changed`, named at the
/// branch with no part done — the part reached, as the stopped parts
/// name it — with nothing sent and no file read. The realm does not
/// take it over and does not open a second change beside it.
#[test]
fn a_standing_change_of_another_base_is_a_conflict_with_nothing_sent() {
    let m = mapping();
    let p = proposal();
    let mut fake = Fake::new(&m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", answer(200, "pull-41-of-other-base.json"));
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert!(done.is_empty());
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_conflict_changed(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 0);
    assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"]);
    assert!(files.asked.is_empty(), "a file was read for nothing");
}

/// A standing open change that differs of its title or its draft alone
/// answers the same change, at the head the site holds it at — success,
/// with the one word that says so: [`Stood::differs`], which the handle
/// writes to the tally as the report row the host takes. Nothing is
/// sent and no git route is asked. A standing change held as asked says
/// no such word: `differs` is false.
#[test]
fn a_standing_change_that_differs_of_title_or_draft_alone_answers_success_and_says_so() {
    let m = mapping();
    for name in ["pull-41-renamed.json", "pull-41-ready.json"] {
        let p = proposal();
        let mut fake = Fake::new(&m)
            .on("repos.get", answer(200, "repos-get-widget.json"))
            .on("pulls.by_head", answer(200, name));
        let mut files = FakeFiles::one();
        let stood = press(&m, &mut fake, &mut files, &p).expect("the standing change answers");
        assert!(stood.differs, "{name}: the difference went untold");
        assert_eq!(stood.proposed.change.id, "41", "{name}");
        assert_eq!(
            stood.proposed.change.link, "https://github.com/acme/widget/pull/41",
            "{name}"
        );
        assert_eq!(stood.proposed.head, HEAD_SHA, "{name}");
        assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"], "{name}");
        assert_eq!(fake.writes(), 0, "{name}");
        assert!(
            files.asked.is_empty(),
            "{name}: a file was read for nothing"
        );
    }
    // Held as asked, the standing change tells nothing of its own.
    let p = proposal();
    let mut fake = Fake::new(&m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", answer(200, "pulls-of-head-41.json"));
    let mut files = FakeFiles::one();
    let stood = press(&m, &mut fake, &mut files, &p).expect("the same change");
    assert!(
        !stood.differs,
        "a change held as asked told of a difference"
    );
}

/// Two open changes of the branch answer `unread` of `inconsistent`:
/// the realm does not choose one. Nothing is sent.
#[test]
fn two_open_changes_are_unread_inconsistent() {
    let m = mapping();
    let p = proposal();
    // Two distinct pulls of the head: the recording holds one.
    let list = serde_json::from_slice::<Value>(&recorded("pulls-of-head-41.json")).expect("json");
    let one = list[0].clone();
    let other = {
        let mut o = one.clone();
        o["number"] = json!(42);
        o["html_url"] = json!("https://github.com/acme/widget/pull/42");
        o
    };
    let both = json!([one, other]).to_string();
    let mut fake = Fake::new(&m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", raw(200, &both));
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert!(done.is_empty());
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_unread_inconsistent(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 0);
}

/// The inputs the port's rules hold before any request: an unknown
/// takeover rule, a summed body, marker syntax, a head that is not the
/// branch, names outside git's rules, a base that is no commit, a
/// branch that is its own base commit or the branch the change asks
/// against, paths that are no product files, sums that are no sums, a
/// path named twice, one sum with two lengths: each answers `refused`
/// of `invalid` at the branch with nothing asked and no file read.
#[test]
fn a_bad_input_is_refused_before_any_request() {
    let m = mapping();
    /// One twist of the proposal the law presses.
    type Twist = fn(&mut wit_site::Proposal);
    let cases: Vec<(&str, Twist)> = vec![
        ("an unknown takeover rule", |p| {
            p.takeover = wit_out::Takeover::Unknown;
        }),
        ("a summed body", |p| {
            p.change.body = wit_out::Body::Summed(sum(FILE_SHA, 1));
        }),
        ("marker syntax in the title", |p| {
            p.change.title = format!("{TITLE} <!-- tehas:x -->");
        }),
        ("marker syntax in the body", |p| {
            p.change.body = wit_out::Body::Text("<!-- tehas:x -->".to_string());
        }),
        ("a head that is not the branch", |p| {
            p.change.head = "tehas/other".to_string();
        }),
        ("an empty branch", |p| {
            p.branch = String::new();
        }),
        ("a branch of two dots", |p| {
            p.branch = "a..b".to_string();
        }),
        ("a branch with a tilde", |p| {
            p.branch = "tehas~x".to_string();
        }),
        ("a base ref of a question mark", |p| {
            p.change.base = "ma?in".to_string();
        }),
        ("a branch that is its own base", |p| {
            p.branch = p.base.clone();
            p.change.head = p.base.clone();
        }),
        ("a branch that is the change's base", |p| {
            p.branch = "main".to_string();
            p.change.head = "main".to_string();
        }),
        ("a short base commit", |p| {
            p.base = "abc".to_string();
        }),
        ("an upper-case base commit", |p| {
            p.base = BASE.to_uppercase();
        }),
        ("an empty file path", |p| {
            p.files[0].0 = String::new();
        }),
        ("an absolute file path", |p| {
            p.files[0].0 = "/etc/x".to_string();
        }),
        ("a file path walking out", |p| {
            p.files[0].0 = "a/../../b".to_string();
        }),
        ("a backslashed file path", |p| {
            p.files[0].0 = "a\\b".to_string();
        }),
        ("one path named twice", |p| {
            p.files.push((PATH.to_string(), sum(FILE_SHA, 8)));
        }),
        ("a short sum", |p| {
            p.files[0].1.sha256 = "ab".to_string();
        }),
        ("an upper-case sum", |p| {
            p.files[0].1.sha256 = FILE_SHA.to_uppercase();
        }),
        ("a length with a letter", |p| {
            p.files[0].1.len = "8x".to_string();
        }),
        ("a negative length", |p| {
            p.files[0].1.len = "-8".to_string();
        }),
        ("a signed length", |p| {
            p.files[0].1.len = "+8".to_string();
        }),
        ("a length past 4 GiB", |p| {
            p.files[0].1.len = "4294967296".to_string();
        }),
        ("one sum with two lengths", |p| {
            p.files.push(("other.md".to_string(), sum(FILE_SHA, 9)));
        }),
    ];
    for (what, twist) in cases {
        let mut p = proposal();
        twist(&mut p);
        let mut fake = builds(&m);
        let mut files = FakeFiles::one();
        let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
        assert!(done.is_empty(), "{what}: named parts done");
        assert_eq!(part, wit_site::ProposalPart::Branch, "{what}");
        assert!(is_refused_invalid(&outcome), "{what}: {outcome:?}");
        assert!(
            fake.asked.is_empty(),
            "{what}: {:?} asked",
            fake.operations()
        );
        assert!(files.asked.is_empty(), "{what}: a file was read");
    }
}

/// The proposal on the branch `branch`, asked against `base`.
fn on_branch(branch: &str, base: &str) -> wit_site::Proposal {
    let mut p = proposal();
    p.branch = branch.to_string();
    p.change.head = branch.to_string();
    p.change.base = base.to_string();
    p
}

/// A change's branch is never the default branch, which the repository's
/// answer names: not by its name nor by another spelling of it, where the
/// branch stands or not, and whatever the takeover. The repository's read
/// is the one request, so nothing is made.
#[test]
fn a_changes_branch_is_never_the_default_branch() {
    let m = mapping();
    for branch in [
        "main",
        "Main",
        "MAIN",
        "heads/main",
        "refs/heads/main",
        "Refs/Heads/Main",
        "refs/heads/refs/heads/main",
    ] {
        for (moves, stands) in [(false, false), (false, true), (true, true)] {
            let mut p = on_branch(branch, "release");
            if moves {
                same_shape(&mut p);
            }
            let mut fake = if stands { standing(&m) } else { builds(&m) };
            let mut files = FakeFiles::one();
            let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
            assert_eq!(fake.operations(), ["repos.get"], "{branch}");
            assert!(done.is_empty(), "{branch}: named parts done");
            assert_eq!(part, wit_site::ProposalPart::Branch, "{branch}");
            assert!(is_refused_invalid(&outcome), "{branch}: {outcome:?}");
            assert!(files.asked.is_empty(), "{branch}: a file was read");
        }
    }
}

/// Where the repository's answer does not name its default branch, nothing
/// is made on any branch.
#[test]
fn without_the_name_of_the_default_branch_nothing_is_made() {
    let m = mapping();
    let faults: [fn(&mut Value); 4] = [
        |v| drop(v.as_object_mut().expect("fields").remove("default_branch")),
        |v| v["default_branch"] = Value::Null,
        |v| v["default_branch"] = "".into(),
        |v| v["default_branch"] = 7.into(),
    ];
    for fault in faults {
        let repository = edited("repos-get-widget.json", fault);
        let mut fake = builds(&m).instead("repos.get", bytes(200, repository));
        let mut files = FakeFiles::one();
        let (done, _, outcome) = stopped(press(&m, &mut fake, &mut files, &proposal()));
        assert_eq!(fake.operations(), ["repos.get"]);
        assert!(done.is_empty(), "named parts done");
        assert!(is_unread_malformed(&outcome), "{outcome:?}");
    }
}

/// A branch that only looks like the default one is a change's branch, and
/// so is one of the name another repository has for its default branch: the
/// one this repository was forked from.
#[test]
fn a_branch_that_is_not_the_default_one_is_proposed() {
    let m = mapping();
    let names = [
        ("main", "main-2"),
        ("main", "tehas/main"),
        ("main", "main/heads"),
        ("main", "origin/main"),
        ("heads/main", "main"),
        ("trunk", "main"),
    ];
    for (default, branch) in names {
        let repository = edited("repos-get-widget.json", |v| {
            v["default_branch"] = default.into();
            v["fork"] = true.into();
            for of in ["parent", "source"] {
                v[of] = json!({"full_name": "octo/widget", "default_branch": "main"});
            }
        });
        let made = |name: &str| {
            let on_it = |v: &mut Value| v["ref"] = format!("refs/heads/{branch}").into();
            bytes(201, edited(name, on_it))
        };
        let opened = edited("pull-41-created.json", |v| {
            v["head"]["ref"] = branch.into();
            v["head"]["label"] = format!("acme:{branch}").into();
            v["base"]["ref"] = "release".into();
        });
        let mut fake = builds(&m)
            .instead("repos.get", bytes(200, repository))
            .instead("git.ref", made("ref-at-commit.json"))
            .instead("pulls.create", bytes(201, opened));
        let p = on_branch(branch, "release");
        let stood = press(&m, &mut fake, &mut FakeFiles::one(), &p).expect(branch);
        assert_eq!(stood.proposed.head, COMMIT_SHA, "{branch}");
        let sent = body(fake.of("git.ref")[0]);
        assert_eq!(sent["ref"], format!("refs/heads/{branch}"));
    }
}

/// `never` and `own-without-change` never move a standing branch, nor
/// may they answer that they could tell it was theirs: the component
/// knows no word of its own account. The tree and the commit were made;
/// the branch stands where it was.
#[test]
fn a_standing_branch_is_never_moved_by_never_or_own_without_change() {
    let m = mapping();
    for takeover in [
        wit_out::Takeover::Never,
        wit_out::Takeover::OwnWithoutChange,
    ] {
        let mut p = proposal();
        p.takeover = takeover.clone();
        let mut fake = standing(&m);
        let mut files = FakeFiles::one();
        let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
        assert_eq!(done, [wit_site::ProposalPart::Commit], "{takeover:?}");
        assert_eq!(part, wit_site::ProposalPart::Branch, "{takeover:?}");
        assert!(is_refused_exists(&outcome), "{takeover:?}: {outcome:?}");
        assert_eq!(fake.writes(), 2, "{takeover:?}");
        assert!(
            !fake.operations().contains(&"git.ref.update")
                && !fake.operations().contains(&"git.ref"),
            "{takeover:?}: the branch was written"
        );
        assert!(
            !fake.operations().contains(&"git.compare"),
            "{takeover:?}: the compare was read for nothing"
        );
    }
}

/// `same-shape` moves the branch only for the one commit past `base`
/// with one parent and the proposal's message (white space at the end
/// aside): then the force move, then the change, at the new commit.
/// Two commits, two parents, or another message is `refused` of
/// `exists` with the commit made and the branch untouched.
#[test]
fn same_shape_moves_only_the_one_commit_the_proposal_made() {
    let m = mapping();
    let mut p = proposal();
    same_shape(&mut p);
    // The one commit: moved, and pressed on to the change.
    let mut fake = standing(&m).on("git.ref.update", answer(200, "ref-at-commit.json"));
    let mut files = FakeFiles::one();
    let proposed = press(&m, &mut fake, &mut files, &p)
        .expect("moved and opened")
        .proposed;
    assert_eq!(proposed.head, COMMIT_SHA);
    assert_eq!(
        fake.operations(),
        [
            "repos.get",
            "pulls.by_head",
            "git.ref.get",
            "git.compare",
            "git.tree",
            "git.commit",
            "git.ref.update",
            "repos.get",
            "pulls.by_head",
            "pulls.create",
        ]
    );
    assert_eq!(
        body(fake.of("git.ref.update")[0]),
        json!({"sha": COMMIT_SHA, "force": true})
    );
    assert_eq!(
        fake.of("git.ref.update")[0].args,
        vec![("ref".to_string(), format!("heads/{BRANCH}"))]
    );
    // No other shape moves it.
    let no_moves: [(&str, Vec<u8>); 3] = [
        (
            "another message",
            edited("compare-one.json", |v| {
                v["commits"][0]["commit"]["message"] = json!("Someone else's work\n");
            }),
        ),
        (
            "two parents",
            edited("compare-one.json", |v| {
                v["commits"][0]["parents"]
                    .as_array_mut()
                    .expect("parents")
                    .push(json!({"sha": "f6".repeat(20)}));
            }),
        ),
        (
            "two commits",
            edited("compare-one.json", |v| {
                v["commits"]
                    .as_array_mut()
                    .expect("commits")
                    .push(json!({"sha": "9b".repeat(20), "parents": [], "commit": {}}));
            }),
        ),
    ];
    for (what, compare) in no_moves {
        let mut fake = standing(&m).instead("git.compare", bytes(200, compare));
        let mut files = FakeFiles::one();
        let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
        assert_eq!(done, [wit_site::ProposalPart::Commit], "{what}");
        assert_eq!(part, wit_site::ProposalPart::Branch, "{what}");
        assert!(is_refused_exists(&outcome), "{what}: {outcome:?}");
        assert!(
            !fake.operations().contains(&"git.ref.update"),
            "{what}: the branch was moved"
        );
    }
}

/// The branch already stands at this proposal's commit: no move is
/// sent, and the change opens all the same at that commit.
#[test]
fn a_branch_at_this_proposals_commit_needs_no_move() {
    let m = mapping();
    let mut p = proposal();
    same_shape(&mut p);
    let mut fake = standing(&m).instead("git.ref.get", answer(200, "ref-at-commit.json"));
    let mut files = FakeFiles::one();
    let proposed = press(&m, &mut fake, &mut files, &p)
        .expect("opened at the standing commit")
        .proposed;
    assert_eq!(proposed.head, COMMIT_SHA);
    assert!(
        !fake.operations().contains(&"git.ref.update") && !fake.operations().contains(&"git.ref"),
        "the branch was written: {:?}",
        fake.operations()
    );
}

/// A write that may have landed stays `sent: Maybe`, is never sent
/// again, and stops the call at its part; the parts already made are
/// named done. Past it, nothing is asked.
#[test]
fn a_write_that_may_have_landed_stops_the_call_and_is_never_sent_again() {
    let m = mapping();
    let p = proposal();
    for (failed, asked) in [("git.tree", 4), ("git.commit", 5)] {
        let mut fake = builds(&m).instead(failed, timeout());
        let mut files = FakeFiles::one();
        let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
        assert!(done.is_empty(), "{failed}");
        assert_eq!(part, wit_site::ProposalPart::Commit, "{failed}");
        assert!(is_maybe_timeout(&outcome), "{failed}: {outcome:?}");
        assert_eq!(fake.asked.len(), asked, "{failed}: {:?}", fake.operations());
    }
    // The branch: the commit was made.
    let mut fake = builds(&m).instead("git.ref", timeout());
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_maybe_timeout(&outcome), "{outcome:?}");
    assert_eq!(fake.asked.len(), 6, "past a Maybe nothing is asked");
    // The change: the commit and the branch are made; the open's own
    // one settle read finds no change of the head, and it stays Maybe.
    let mut fake = builds(&m).instead("pulls.create", timeout());
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(
        done,
        [
            wit_site::ProposalPart::Commit,
            wit_site::ProposalPart::Branch
        ]
    );
    assert_eq!(part, wit_site::ProposalPart::Change);
    assert!(is_maybe_timeout(&outcome), "{outcome:?}");
    assert_eq!(
        fake.operations(),
        [
            "repos.get",
            "pulls.by_head",
            "git.ref.get",
            "git.tree",
            "git.commit",
            "git.ref",
            "repos.get",
            "pulls.by_head",
            "pulls.create",
            "pulls.by_head",
        ]
    );
}

/// What the site refused is refused, and what lost its answer may be made:
/// the two are never told as each other, at any write of the proposal. In
/// both the answer names the parts made before, so a person sees what
/// stands, and nothing is asked past the write but its one read.
#[test]
fn a_refused_write_and_a_lost_one_are_told_apart_and_both_name_what_stands() {
    use wit_out::ProposalPart::{Branch, Change, Commit};
    let m = mapping();
    let mut moving = proposal();
    same_shape(&mut moving);
    for (write, moves, made, at) in [
        ("git.tree", false, vec![], Commit),
        ("git.commit", false, vec![], Commit),
        ("git.ref", false, vec![Commit], Branch),
        ("git.ref.update", true, vec![Commit], Branch),
        ("pulls.create", false, vec![Commit, Branch], Change),
        ("pulls.create", true, vec![Commit, Branch], Change),
    ] {
        for (reply, refused) in [
            (raw(403, "{}"), true),
            (raw(404, "{}"), true),
            (raw(422, "{}"), true),
            (raw(502, "{}"), false),
            (timeout(), false),
        ] {
            let site = if moves { standing(&m) } else { builds(&m) };
            let mut fake = site.instead(write, reply.clone());
            if moves {
                fake = fake.instead(
                    "git.ref.update",
                    match write {
                        "git.ref.update" => reply.clone(),
                        _ => answer(200, "ref-at-commit.json"),
                    },
                );
            }
            let p = if moves { moving.clone() } else { proposal() };
            let mut files = FakeFiles::one();
            let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
            let case = format!("{write} {reply:?}: {outcome:?}");
            assert_eq!(done, made, "{case}");
            assert_eq!(part, at, "{case}");
            let maybe = matches!(
                outcome,
                wit_out::Outcome::Unavailable(wit_out::OutcomeUnavailable {
                    sent: wit_out::Sent::Maybe,
                    ..
                })
            );
            let passing = matches!(outcome, wit_out::Outcome::Unavailable(_));
            assert_eq!((maybe, passing), (!refused, !refused), "{case}");
            let asked = fake.operations();
            let sent = asked
                .iter()
                .rposition(|op| *op == write)
                .expect("the write");
            let past = &asked[sent + 1..];
            assert!(past.len() <= 1, "{case}: {past:?}");
            assert!(
                past.iter()
                    .all(|op| ["git.ref.get", "pulls.by_head"].contains(op)),
                "{case}: {past:?}"
            );
        }
    }
}

/// A move that may have landed is settled by exactly one read of the
/// ref: found at the new commit it is done and the change opens; found
/// unmoved, or not found at all, it stays `Maybe`.
#[test]
fn a_move_that_may_have_landed_is_settled_by_one_read_of_the_ref() {
    let m = mapping();
    let mut p = proposal();
    same_shape(&mut p);
    // Done by the settle: the second read of the ref finds the move.
    let mut fake = standing(&m)
        .on("git.ref.get", answer(200, "ref-at-commit.json"))
        .instead("git.ref.update", timeout());
    let mut files = FakeFiles::one();
    let proposed = press(&m, &mut fake, &mut files, &p)
        .expect("settled as moved")
        .proposed;
    assert_eq!(proposed.head, COMMIT_SHA);
    assert_eq!(
        fake.operations(),
        [
            "repos.get",
            "pulls.by_head",
            "git.ref.get",
            "git.compare",
            "git.tree",
            "git.commit",
            "git.ref.update",
            "git.ref.get",
            "repos.get",
            "pulls.by_head",
            "pulls.create",
        ]
    );
    // Found unmoved: the write stays Maybe, nothing after it is asked.
    let mut fake = standing(&m).instead("git.ref.update", timeout());
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_maybe_timeout(&outcome), "{outcome:?}");
    assert_eq!(
        fake.operations().len(),
        8,
        "the settle read is the last ask"
    );
    assert_eq!(fake.of("git.ref.get").len(), 2, "exactly one settle read");
    // Nor does a ref that is gone say that nothing was sent.
    let mut fake = standing(&m)
        .on("git.ref.get", raw(404, NO_SUCH))
        .instead("git.ref.update", timeout());
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_maybe_timeout(&outcome), "{outcome:?}");
    assert_eq!(
        fake.of("pulls.create").len(),
        0,
        "no change follows a move that may not have landed"
    );
}

/// An answer that does not hold its shape is the named unread, never a
/// made-up value: an object with no sha, a sha that is no commit, a
/// ref of another name, an answer that is no list, a branch created at
/// another commit.
#[test]
fn an_answer_that_does_not_hold_is_unread() {
    let m = mapping();
    let p = proposal();
    let cases = [
        (
            "a tree answer with no sha",
            "git.tree",
            raw(201, "{}"),
            wit_site::ProposalPart::Commit,
            vec![],
            is_unread_malformed as fn(&wit_out::Outcome) -> bool,
            4,
        ),
        (
            "a commit answer of no commit",
            "git.commit",
            raw(201, "{\"sha\":\"xyz\"}"),
            wit_site::ProposalPart::Commit,
            vec![],
            is_unread_malformed,
            5,
        ),
        (
            "the branch read of another name",
            "git.ref.get",
            answer(200, "ref-other-name.json"),
            wit_site::ProposalPart::Branch,
            vec![],
            is_unread_inconsistent,
            3,
        ),
        (
            "a head answer that is no list",
            "pulls.by_head",
            raw(200, "{}"),
            wit_site::ProposalPart::Branch,
            vec![],
            is_unread_malformed,
            2,
        ),
        (
            "the branch created at another commit",
            "git.ref",
            answer(201, "ref-there.json"),
            wit_site::ProposalPart::Branch,
            vec![wit_site::ProposalPart::Commit],
            is_unread_inconsistent,
            6,
        ),
    ];
    for (what, operation, poisoned, part, done, holds, asked) in cases {
        let mut fake = builds(&m).instead(operation, poisoned);
        let mut files = FakeFiles::one();
        let (got_done, got_part, got_outcome) = stopped(press(&m, &mut fake, &mut files, &p));
        assert_eq!(got_done, done, "{what}");
        assert_eq!(got_part, part, "{what}");
        assert!(holds(&got_outcome), "{what}: {got_outcome:?}");
        assert_eq!(fake.asked.len(), asked, "{what}: {:?}", fake.operations());
    }
}

/// A 422 the site gives a git write is the port's `refused` of
/// `invalid`; the 422 of the branch's creation, GitHub's word for a ref
/// that raced in, is told apart by one read of the ref: found, it is
/// `exists`; gone, it stays `invalid`.
#[test]
fn a_422_is_the_ports_word_and_the_branchs_422_is_read_apart() {
    let m = mapping();
    let p = proposal();
    for operation in ["git.tree", "git.commit"] {
        let mut fake = builds(&m).instead(
            operation,
            raw(422, "{\"message\":\"Unprocessable Entity\"}"),
        );
        let mut files = FakeFiles::one();
        let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
        assert!(done.is_empty(), "{operation}");
        assert_eq!(part, wit_site::ProposalPart::Commit, "{operation}");
        assert!(is_refused_invalid(&outcome), "{operation}: {outcome:?}");
    }
    // A ref that raced in: the one read finds it, so it exists.
    let mut fake = builds(&m)
        .instead(
            "git.ref",
            raw(422, "{\"message\":\"Reference already exists\"}"),
        )
        .on("git.ref.get", answer(200, "ref-there.json"));
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_refused_exists(&outcome), "{outcome:?}");
    assert_eq!(
        fake.operations(),
        [
            "repos.get",
            "pulls.by_head",
            "git.ref.get",
            "git.tree",
            "git.commit",
            "git.ref",
            "git.ref.get",
        ],
        "one read of the ref tells the 422 apart"
    );
    // Still gone: it was no race.
    let mut fake = builds(&m).instead(
        "git.ref",
        raw(422, "{\"message\":\"Unprocessable Entity\"}"),
    );
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_refused_invalid(&outcome), "{outcome:?}");
    // The move's 422 is the same word with no race to tell apart: the
    // commit made, the branch untouched, the refusal answered as the
    // module rule names it, with no read of the ref after it.
    let mut q = proposal();
    same_shape(&mut q);
    let mut fake = standing(&m).instead(
        "git.ref.update",
        raw(422, "{\"message\":\"Unprocessable Entity\"}"),
    );
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &q));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_refused_invalid(&outcome), "{outcome:?}");
    assert_eq!(
        fake.operations(),
        [
            "repos.get",
            "pulls.by_head",
            "git.ref.get",
            "git.compare",
            "git.tree",
            "git.commit",
            "git.ref.update",
        ],
        "the refusal needs no read after it"
    );
}

/// Files are read in pieces by sum from byte 0, the bytes joined are
/// what the tree entry carries as the file's own text; one sum of two
/// paths is read once and fills both entries; a sum of no bytes asks no
/// read yet still fills its entry with the empty content; a file short
/// of its sum is the unread it is, and no tree goes of it.
#[test]
fn files_are_read_in_pieces_by_sum_and_one_sum_fills_every_entry_of_it() {
    let m = mapping();
    // The piece at a time: two asks cover the sum, the text of the
    // join; its bytes stand in the body as they are, unescaped.
    let big = vec![b'A'; 1_500_000];
    let big_sha = "1c".repeat(32);
    let mut p = proposal();
    p.files = vec![("big.bin".to_string(), sum(&big_sha, big.len()))];
    let mut fake = builds(&m);
    let mut files = FakeFiles::one().with(big_sha.clone(), big.clone());
    press(&m, &mut fake, &mut files, &p).expect("the big file proposed");
    assert_eq!(
        files.asked,
        vec![(big_sha.clone(), 0, 1 << 20), (big_sha, 1 << 20, 451_424)]
    );
    let content = body(fake.of("git.tree")[0])["tree"][0]["content"]
        .as_str()
        .expect("the content")
        .to_string();
    assert_eq!(
        content.as_bytes(),
        big.as_slice(),
        "the entry carries the file's own bytes"
    );
    assert!(
        !fake.operations().contains(&"git.blob"),
        "a file that stands in the one body went as a blob"
    );
    // One sum, two paths: read once, two entries of the same content.
    let mut p = proposal();
    p.files.push(("README.md".to_string(), sum(FILE_SHA, 8)));
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    press(&m, &mut fake, &mut files, &p).expect("both paths");
    assert_eq!(files.asked.len(), 1, "one sum is read once");
    let entries = body(fake.of("git.tree")[0])["tree"]
        .as_array()
        .expect("the tree")
        .clone();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["path"], json!(PATH));
    assert_eq!(entries[1]["path"], json!("README.md"));
    assert_eq!(entries[0]["content"], json!("Widget.\n"));
    assert_eq!(entries[1]["content"], json!("Widget.\n"));
    // No bytes promised, no read asked: the empty file still fills.
    let empty_sha = "2d".repeat(32);
    let mut p = proposal();
    p.files = vec![("empty".to_string(), sum(&empty_sha, 0))];
    let mut fake = builds(&m);
    let mut files = FakeFiles::one().with(empty_sha, Vec::new());
    press(&m, &mut fake, &mut files, &p).expect("the empty file proposed");
    assert!(files.asked.is_empty(), "a sum of no bytes asks no read");
    assert_eq!(
        body(fake.of("git.tree")[0])["tree"][0]["content"],
        json!("")
    );
    // Short of its sum: the answer cannot be read whole, and no tree
    // is sent.
    let short_sha = "3e".repeat(32);
    let mut p = proposal();
    p.files = vec![("short".to_string(), sum(&short_sha, 8))];
    let mut fake = builds(&m);
    let mut files = FakeFiles::one().with(short_sha.clone(), vec![7u8; 5]);
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert!(done.is_empty());
    assert_eq!(part, wit_site::ProposalPart::Commit);
    assert!(is_unread_malformed(&outcome), "{outcome:?}");
    assert_eq!(
        files.asked,
        vec![(short_sha.clone(), 0, 8), (short_sha, 5, 3)]
    );
    assert!(
        !fake.operations().contains(&"git.tree"),
        "a short file filled a tree"
    );
}

/// Ten small files make the one tree call, each entry carrying its
/// bytes as their own text: no blob stands in the call at all.
#[test]
fn ten_small_files_make_one_tree_and_no_blob() {
    let m = mapping();
    let mut p = proposal();
    p.files = Vec::new();
    let mut files = FakeFiles::one();
    for n in 0..10_u8 {
        let sha = format!("{:02x}", n).repeat(32);
        files = files.with(sha.clone(), FILE_BYTES.to_vec());
        p.files
            .push((format!("src/w{n}.rs"), sum(&sha, FILE_BYTES.len())));
    }
    let mut fake = builds(&m);
    press(&m, &mut fake, &mut files, &p).expect("ten files in one tree");
    assert!(
        !fake.operations().contains(&"git.blob"),
        "a blob went for a file the one body carries"
    );
    assert_eq!(fake.of("git.tree").len(), 1, "one tree call");
    assert_eq!(fake.writes(), 4, "tree, commit, branch, open");
    let entries = body(fake.of("git.tree")[0])["tree"]
        .as_array()
        .expect("the tree")
        .clone();
    assert_eq!(entries.len(), 10);
    assert!(
        entries
            .iter()
            .all(|e| e["content"] == json!("Widget.\n") && e["type"] == json!("blob")),
        "an entry did not carry its bytes: {entries:?}"
    );
}

/// A file that is no text, no UTF-8 or a NUL, rides the one blob, base64 there.
#[test]
fn a_file_that_is_no_text_rides_the_blob_with_its_sha_alone_in_the_tree() {
    let m = mapping();
    for by in [vec![0xff_u8, 0xfe, 0xc3, 0x28], b"a\0b\n".to_vec()] {
        let mut p = proposal();
        p.files
            .push(("o.bin".to_string(), sum(&"9f".repeat(32), by.len())));
        let mut fake = builds(&m);
        let mut files = FakeFiles::one().with("9f".repeat(32), by);
        press(&m, &mut fake, &mut files, &p).expect("the blob and the tree");
        assert_eq!(body(fake.of("git.blob")[0])["encoding"], json!("base64"));
        let entries = tree_of(&fake);
        assert_eq!(entries[1]["sha"], json!(BLOB_SHA), "not named by the blob");
        assert!(entries[1].get("content").is_none(), "bytes went twice");
    }
}

/// Two files that are no text are more than the one blob: refused whole.
#[test]
fn two_files_that_are_no_text_refuse_the_proposal_whole_before_the_first_write() {
    let m = mapping();
    let (a, b) = ("9a".repeat(32), "9b".repeat(32));
    let (na, nb) = (vec![0xff_u8, 0xfe, 0xff, 0xfe], b"a\0b\n".to_vec());
    let mut p = proposal();
    p.files.push(("a.bin".to_string(), sum(&a, 4)));
    p.files.push(("b.bin".to_string(), sum(&b, 4)));
    let mut fake = builds(&m);
    let mut files = FakeFiles::one().with(a, na).with(b, nb);
    let (_, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(part, wit_site::ProposalPart::Commit);
    assert!(is_refused_invalid(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 0, "a write went");
}

/// Forty paths of one sum weigh forty times; over the true count, no write goes.
#[test]
fn forty_paths_of_one_sum_weigh_forty_times() {
    let m = mapping();
    let mut p = proposal();
    for n in 0..39 {
        p.files.push((format!("f{n}.md"), sum(FILE_SHA, 8)));
    }
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    press(&m, &mut fake, &mut files, &p).expect("forty paths of one file");
    let entries = tree_of(&fake);
    assert!(entries.len() == 40 && entries.iter().all(|e| e["content"] == json!("Widget.\n")));
    let (big, bin) = ("7c".repeat(32), "7d".repeat(32));
    let (kb, nb) = (vec![b'k'; 200_000], vec![0xff_u8, 0xfe, 0xff, 0xfe]);
    let mut p = proposal();
    for n in 0..40 {
        p.files.push((format!("g{n}.md"), sum(&big, 200_000)));
    }
    p.files.push(("bin/x".to_string(), sum(&bin, 4)));
    let mut fake = builds(&m);
    let mut files = FakeFiles::one().with(big, kb).with(bin, nb);
    let (_, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert_eq!(part, wit_site::ProposalPart::Commit);
    assert!(is_refused_invalid(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 0, "a write went before the true count");
}

/// The fake site does what GitHub does: trees write `content` as it stands and
/// never decode, blobs decode base64, and only there; every path comes back
/// with the file's very bytes, quote, backslash, line end and umlaut alike.
#[test]
fn the_site_writes_back_the_very_bytes_the_proposal_gave() {
    let m = mapping();
    let odd: Vec<Vec<u8>> = vec![
        vec![0xff_u8, 0xfe, b'x', b'x', 0xc3, 0x28],
        b"say \"widget\" \\".to_vec(),
        b"line one\nline two\r\n".to_vec(),
        "umlaut ümlaut\n".as_bytes().to_vec(),
        b"back\\slash".to_vec(),
    ];
    let names = ["bin/x", "odd0", "odd1", "odd2", "odd3"];
    let mut p = proposal();
    let mut files = FakeFiles::one();
    for (n, bytes) in odd.iter().enumerate() {
        let sha = format!("{:02x}", 0x8e_usize + n).repeat(32);
        files = files.with(sha.clone(), bytes.clone());
        p.files.push((names[n].to_string(), sum(&sha, bytes.len())));
    }
    let mut fake = builds(&m);
    press(&m, &mut fake, &mut files, &p).expect("text and blob together");
    let blob = body(fake.of("git.blob")[0]);
    let stored = from_base64(blob["content"].as_str().expect("the blob's bytes"));
    let entries = tree_of(&fake);
    for (entry, gav) in entries[1..].iter().zip(&odd) {
        let wrote: &[u8] = match entry.get("content").and_then(Value::as_str) {
            Some(text) => text.as_bytes(),
            None => stored.as_slice(),
        };
        assert_eq!(wrote, gav.as_slice(), "{}: bytes differ", entry["path"]);
    }
}

fn from_base64(text: &str) -> Vec<u8> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut out, mut bits) = (Vec::new(), 0_u32);
    for (n, c) in text.bytes().take_while(|c| *c != b'=').enumerate() {
        bits = bits << 6 | T.iter().position(|&x| x == c).expect("a base64 byte") as u32;
        if n % 4 == 3 {
            out.extend_from_slice(&[(bits >> 16) as u8, (bits >> 8) as u8, bits as u8]);
            bits = 0;
        }
    }
    out
}

fn tree_of(fake: &Fake) -> Vec<Value> {
    let tree = body(fake.of("git.tree")[0])["tree"].clone();
    tree.as_array().expect("the tree").clone()
}

/// One file whose base64 will not stand in the tree's one body sends
/// as the call's one blob, and the tree names it by the sha the blob
/// answer gave: one blob, one tree.
#[test]
fn one_file_too_big_for_the_body_goes_as_the_call_s_one_blob() {
    let m = mapping();
    let big_sha = "4a".repeat(32);
    let big = vec![9u8; 3_500_000];
    assert!(3_500_000_u64.div_ceil(3) * 4 > 4 * 1024 * 1024);
    let mut p = proposal();
    p.files = vec![("big.bin".to_string(), sum(&big_sha, big.len()))];
    let mut fake = builds(&m);
    let mut files = FakeFiles::one().with(big_sha.clone(), big);
    press(&m, &mut fake, &mut files, &p).expect("the blob and the tree");
    assert_eq!(fake.of("git.blob").len(), 1, "the one blob");
    assert_eq!(fake.of("git.tree").len(), 1, "the one tree");
    assert_eq!(body(fake.of("git.blob")[0])["encoding"], json!("base64"));
    let entries = body(fake.of("git.tree")[0])["tree"]
        .as_array()
        .expect("the tree")
        .clone();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["sha"], json!(BLOB_SHA), "named by the blob");
    assert!(entries[0].get("content").is_none(), "no bytes twice");
}

/// Two files whose base64 will not stand in the one body are more than
/// one blob: the proposal is refused whole at the commit part before
/// the first write, no tree and no branch left behind, nothing asked
/// of the host and nothing read of the files.
#[test]
fn two_files_too_big_for_the_body_are_refused_whole_before_the_first_write() {
    let m = mapping();
    let one = vec![9u8; 3_500_000];
    let a = "4a".repeat(32);
    let b = "5b".repeat(32);
    let mut p = proposal();
    p.files = vec![
        ("big-a.bin".to_string(), sum(&a, one.len())),
        ("big-b.bin".to_string(), sum(&b, one.len())),
    ];
    let mut fake = builds(&m);
    let mut files = FakeFiles::one()
        .with(a.clone(), one.clone())
        .with(b.clone(), one);
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert!(done.is_empty());
    assert_eq!(part, wit_site::ProposalPart::Commit);
    assert!(is_refused_invalid(&outcome), "{outcome:?}");
    // The count runs before the first write: the reads went, no write
    // did: no blob, no tree, no branch, no open.
    assert_eq!(fake.writes(), 0, "a write went before the count");
    assert_eq!(
        fake.operations(),
        ["repos.get", "pulls.by_head", "git.ref.get"],
        "the refusal is the first word after the reads"
    );
    assert!(
        files.asked.is_empty(),
        "a file was read for a refused proposal"
    );
}

/// The body holds the call's words and the code's own, with the blobs'
/// bytes and this call's own ids: a word the call did not give is
/// `refused` of `invalid` before the send that would have carried it,
/// with the writes before it made and none after.
#[test]
fn a_word_the_call_did_not_give_is_refused_before_the_send() {
    let m = mapping();
    for (gone, writes) in [
        // Every file path is held before the tree that would carry it.
        (vec![PATH], 0),
        // The base joins the tree body, which it names whole.
        (vec![BASE], 0),
        // The message joins the commit body, after the tree.
        (vec![MESSAGE], 1),
        // The branch joins the branch body, after the commit.
        (vec![BRANCH], 2),
    ] {
        let p = proposal();
        let words = minus(given(&p), &gone);
        let mut fake = builds(&m);
        let mut files = FakeFiles::one();
        let (done, part, outcome) =
            stopped(propose(&mut fake, &m, &words, &p, &mut files, u32::MAX));
        assert!(is_refused_invalid(&outcome), "{gone:?}: {outcome:?}");
        assert_eq!(fake.writes(), writes, "{gone:?}: {:?}", fake.operations());
        if writes <= 1 {
            assert!(done.is_empty(), "{gone:?}");
            assert_eq!(part, wit_site::ProposalPart::Commit, "{gone:?}");
        } else {
            assert_eq!(done, [wit_site::ProposalPart::Commit], "{gone:?}");
            assert_eq!(part, wit_site::ProposalPart::Branch, "{gone:?}");
        }
    }
    // The move's path value is the branch under the code's own
    // `heads/`: a call that gave no branch sends no move.
    let mut p = proposal();
    same_shape(&mut p);
    let words = minus(given(&p), &[BRANCH]);
    let mut fake = standing(&m);
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(propose(&mut fake, &m, &words, &p, &mut files, u32::MAX));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_refused_invalid(&outcome), "{outcome:?}");
    assert!(!fake.operations().contains(&"git.ref.update"));
}

/// A call makes at most the writes its method's entry names: the write
/// that would go over is `refused` of `unsupported` with nothing sent
/// past it, by the one rule of the cap.
#[test]
fn a_write_past_the_cap_is_refused_before_the_send() {
    let m = mapping();
    let p = proposal();
    // Capped at one: the tree is sent, the commit would be the second.
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(propose(&mut fake, &m, &given(&p), &p, &mut files, 1));
    assert!(done.is_empty());
    assert_eq!(part, wit_site::ProposalPart::Commit);
    assert!(is_refused_unsupported(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 1);
    // Capped at two: the commit is made; the branch would be the
    // third write.
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(propose(&mut fake, &m, &given(&p), &p, &mut files, 2));
    assert_eq!(done, [wit_site::ProposalPart::Commit]);
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_refused_unsupported(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 2);
    assert!(!fake.operations().contains(&"git.ref"));
    // Capped at three: the git part lands all three of its writes, and
    // the change's open, the fourth of the call, is refused before the
    // send: the entry names the writes of the whole call, not of one
    // part of it.
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(propose(&mut fake, &m, &given(&p), &p, &mut files, 3));
    assert_eq!(
        done,
        [
            wit_site::ProposalPart::Commit,
            wit_site::ProposalPart::Branch
        ]
    );
    assert_eq!(part, wit_site::ProposalPart::Change);
    assert!(is_refused_unsupported(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 3);
    assert!(!fake.operations().contains(&"pulls.create"));
    // Capped at four: the whole call fits its entry, open included;
    // the figure the entry holds, five, leaves room for the spare.
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    propose(&mut fake, &m, &given(&p), &p, &mut files, 4).expect("four covers the call");
    assert_eq!(fake.writes(), 4);
}

/// Without the git routes — the committed text with this work's six
/// rows taken out of it again, the mapping of the world before the
/// register work — the proposal fails closed: the branch read names no
/// route, and no write is sent.
#[test]
fn without_the_git_routes_the_realm_fails_closed() {
    let m = committed_without_the_git_rows();
    let p = proposal();
    let mut fake = Fake::new(&m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", raw(200, "[]"));
    let mut files = FakeFiles::one();
    let (done, part, outcome) = stopped(press(&m, &mut fake, &mut files, &p));
    assert!(done.is_empty());
    assert_eq!(part, wit_site::ProposalPart::Branch);
    assert!(is_refused_unsupported(&outcome), "{outcome:?}");
    assert_eq!(fake.writes(), 0);
    assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"]);
    assert!(files.asked.is_empty());
}

/// The committed text now holds all seven rows of the entry, the move
/// among them: every appended copy of `GIT_ROWS` equals its committed
/// twin, so a change to a committed row that the appended copy misses
/// fails the laws loudly instead of pressing on under the shadowed
/// copy.
#[test]
fn every_appended_git_row_equals_its_committed_twin() {
    for op in THE_SEVEN {
        assert_eq!(
            appended_row(op),
            committed_row(op),
            "{op}: the law file and the committed table drifted apart"
        );
    }
}

/// Every value the plugin puts into a path of the propose roads is held
/// to the type its row of the shipped table names: over the clean
/// proposal and over the standing move, each path argument of every
/// asked request keeps that type at the component's own gate
/// ([`routes::check_value`]) and at the reach's own hold
/// ([`tehas_ports::reach::kind_ok`]) both: the branch tail and the
/// compare range as `text(1024)`, the move's ref under the code's own
/// `heads/` as `ref`, the words of every row beside them. The mark's
/// encoded slash rides the edge's encoder, named in the marks' laws;
/// nothing here sends one.
#[test]
fn every_value_put_into_a_path_is_held_to_its_tables_type() {
    let m = mapping();
    let clean_p = proposal();
    let mut fake = builds(&m);
    let mut files = FakeFiles::one();
    press(&m, &mut fake, &mut files, &clean_p).expect("the clean proposal asked");
    let mut moved_p = proposal();
    same_shape(&mut moved_p);
    let mut moved = standing(&m).on("git.ref.update", answer(200, "ref-at-commit.json"));
    let mut files = FakeFiles::one();
    propose(
        &mut moved,
        &m,
        &given(&moved_p),
        &moved_p,
        &mut files,
        u32::MAX,
    )
    .expect("the move asked");
    assert!(
        !fake.asked.is_empty() && !moved.asked.is_empty(),
        "nothing asked to hold"
    );
    for (op, request) in fake.asked.iter().chain(moved.asked.iter()) {
        let route = m.route(op).expect("a route of the shipped table");
        for var in &route.variables {
            if var.source == "instance" {
                continue;
            }
            let Some((_, value)) = request.args.iter().find(|(n, _)| *n == var.name) else {
                continue;
            };
            let ty = var.ty.strip_suffix('?').unwrap_or(&var.ty);
            assert!(
                tehas_ports::reach::kind_ok(ty, value),
                "{op}: {value} is no {ty} to the reach"
            );
            assert!(
                routes::check_value(ty, value).is_ok(),
                "{op}: {value} is no {ty} to the gate"
            );
        }
    }
}

/// The moved branch is the call's own branch and nothing else: the one
/// `git.ref.update` carries the one path argument, the call's branch
/// under the code's own `heads/`, and no other branch-shaped word of
/// the call rides into it (the component's own check beside the host's
/// intent wall).
#[test]
fn the_moved_branch_is_the_calls_own_branch_and_nothing_else() {
    let m = mapping();
    let mut p = proposal();
    same_shape(&mut p);
    let mut words = given(&p);
    words.push("heads/main".to_string());
    let mut fake = standing(&m).on("git.ref.update", answer(200, "ref-at-commit.json"));
    let mut files = FakeFiles::one();
    propose(&mut fake, &m, &words, &p, &mut files, u32::MAX).expect("moved");
    let moved = fake.of("git.ref.update");
    assert_eq!(moved.len(), 1, "one move of the branch");
    assert_eq!(
        moved[0].args,
        vec![("ref".to_string(), format!("heads/{BRANCH}"))],
        "a word beside the call's own branch rode the move"
    );
}

/// The conservative side of the standing change's reading, pinned: an
/// answer that names no draft, the field absent or null, cannot be
/// held to the draft the call asked, so it is held to differ and the
/// answer says so by [`Stood::differs`]. The change still answers
/// itself, at the head the site holds it at, with nothing sent, no git
/// route asked and no file read.
#[test]
fn a_standing_change_that_names_no_draft_is_held_to_differ_and_says_so() {
    let m = mapping();
    for (what, pull) in [
        (
            "no draft field",
            edited("pulls-of-head-41.json", |v| {
                v[0].as_object_mut().expect("a pull").remove("draft");
            }),
        ),
        (
            "a null draft field",
            edited("pulls-of-head-41.json", |v| {
                v[0]["draft"] = Value::Null;
            }),
        ),
    ] {
        let p = proposal();
        let mut fake = Fake::new(&m)
            .on("repos.get", answer(200, "repos-get-widget.json"))
            .on("pulls.by_head", bytes(200, pull));
        let mut files = FakeFiles::one();
        let stood = press(&m, &mut fake, &mut files, &p).expect("the standing change answers");
        assert!(stood.differs, "{what}: a silent draft was held as asked");
        assert_eq!(stood.proposed.change.id, "41", "{what}");
        assert_eq!(stood.proposed.head, HEAD_SHA, "{what}");
        assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"], "{what}");
        assert_eq!(fake.writes(), 0, "{what}");
        assert!(
            files.asked.is_empty(),
            "{what}: a file was read for nothing"
        );
    }
}
