//! The laws of the code host realm's change writes
//! (`src/writes_change.rs`): a change opened, and a comment on it. Each
//! write is driven through the one [`Writer`] over a fake transport keyed
//! by operation name: the fake names each request by the route of the
//! mapping its method and path template are, answers it from that
//! operation's queue of recorded answers, and keeps what it was asked.
//! The recordings are those of `tests/recorded/writes_change`, each named
//! in its PROVENANCE.
//!
//! The parity reference is the factory's in-tree adapter:
//! `console/github/src/port/code_host_writes/open.rs` (the whole file),
//! `console/github/src/port/code_host_writes.rs` (`comment_change`,
//! 102 to 123, and `pull_before`, 193 to 199), and its laws
//! `console/github/tests/open_change.rs`, whose closing line cases are
//! copied here as data with their lines.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::bindings::tehas::adapter::outcome::Sent as WorldSent;
use github_adapter::routes::{self, Mapping, Route};
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use github_adapter::writes_change;
use github_adapter::writes_rest::Writer;
use serde_json::Value;
use tehas_ports::{Outcome, Passing, Refusal, Sent, Unread};

// ------------------------------------------------------------ the mapping

/// The routes of the frozen names this realm sends
/// (rc6-routes-frozen.md), field for field as the table's builder writes
/// them: each a rest route on `api` with the factory's credential, under
/// `/repos/{owner}/{repo}` with the instance's words. The laws add each
/// only where the committed mapping does not hold it yet, so once the
/// table lands they read the committed routes.
const FROZEN: &str = r#"[
  {"operation": "repos.get", "kind": "rest", "method": "GET",
   "path": "/repos/{owner}/{repo}", "origin": "api",
   "pools": ["calls"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"}]},
  {"operation": "pulls.get", "kind": "rest", "method": "GET",
   "path": "/repos/{owner}/{repo}/pulls/{number}", "origin": "api",
   "pools": ["calls"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"},
                 {"name": "number", "ty": "number", "source": "argument"}]},
  {"operation": "pulls.by_head", "kind": "rest", "method": "GET",
   "path": "/repos/{owner}/{repo}/pulls", "origin": "api",
   "keys": [["head", "text(295)"], ["state", "text(32)"], ["per_page", "number"]],
   "pools": ["calls"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"}]},
  {"operation": "issues.comment", "kind": "rest", "method": "POST",
   "path": "/repos/{owner}/{repo}/issues/{number}/comments", "origin": "api",
   "pools": ["writes"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"},
                 {"name": "number", "ty": "number", "source": "argument"}]},
  {"operation": "pulls.create", "kind": "rest", "method": "POST",
   "path": "/repos/{owner}/{repo}/pulls", "origin": "api",
   "pools": ["writes"], "credential": "factory",
   "variables": [{"name": "owner", "ty": "text(100)", "source": "instance"},
                 {"name": "repo", "ty": "text(100)", "source": "instance"}]}
]"#;

/// The committed mapping, with each frozen route it does not hold yet.
/// A frozen route the committed mapping holds is the one written here,
/// field for field.
fn mapping() -> Mapping {
    let mut m = routes::load(include_str!("../src/routes.json")).expect("the committed mapping");
    let frozen: Vec<Route> = serde_json::from_str(FROZEN).expect("the frozen routes");
    for route in frozen {
        match m.route(&route.operation) {
            Some(committed) => assert_eq!(committed, &route, "{}", route.operation),
            None => m.routes.push(route),
        }
    }
    m
}

/// Every operation the realm may ask (law g): open_change's
/// `repos.get`, `pulls.by_head` and `pulls.create`; comment_change's
/// `pulls.get`, `issues.comment` and its settle's `tickets.notes`.
const OPERATIONS: [&str; 6] = [
    "issues.comment",
    "pulls.by_head",
    "pulls.create",
    "pulls.get",
    "repos.get",
    "tickets.notes",
];

// --------------------------------------------------------- the recordings

/// The recorded answer `name` of `tests/recorded/writes_change`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/writes_change")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The recording `name` with each `(from, to)` replaced, as text.
fn edited(name: &str, swaps: &[(&str, &str)]) -> Vec<u8> {
    let mut text = String::from_utf8(recorded(name)).expect("utf-8");
    for (from, to) in swaps {
        assert!(text.contains(from), "{name} holds no {from:?}");
        text = text.replace(from, to);
    }
    text.into_bytes()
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

/// The fake transport keyed by operation name. A request is named by the
/// route of the mapping whose method and path template it carries; each
/// operation answers from its own queue in turn, the last answer again
/// past it. An operation with no queue is the host's refusal of a route
/// it does not hold. A `pulls.by_head` read with a state other than
/// `open` answers from the `closed` queue, so a law can hold a closed
/// pull request where only another state's read would find it.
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
        let operation = self
            .routes
            .iter()
            .find(|(method, path, _)| *method == request.method && *path == request.path)
            .map(|(_, _, op)| op.clone())
            .unwrap_or_else(|| format!("{} {}", request.method, request.path));
        self.asked.push((operation.clone(), request.clone()));
        let state = request
            .query
            .iter()
            .find(|(k, _)| k == "state")
            .map(|(_, v)| v.as_str());
        let queue = match (operation.as_str(), state) {
            ("pulls.by_head", Some(s)) if s != "open" => "closed".to_string(),
            _ => operation,
        };
        let Some(answers) = self.answers.get_mut(&queue) else {
            return Err(Error::Refused(github_adapter::transport::Rule::Route));
        };
        match answers.len() {
            0 => Err(Error::Refused(github_adapter::transport::Rule::Route)),
            1 => answers[0].clone(),
            _ => answers.pop_front().expect("an answer"),
        }
    }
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

// ------------------------------------------------------------- the calls

const HEAD: &str = "tehas/finish-7";

/// The title 1.x's finish gives its draft (open_change.rs:170-171).
const TITLE: &str = "Finish issue #7 from a stopped cycle";

/// The body 1.x's finish gives its draft (open_change.rs:173-178).
const BODY_1X: &str = "Fixes #7.\n\n\
The factory opened this pull request from a cycle that stopped: the cap ran out\n\n\
Its gate did not pass. What is here is the branch the stopped cycle left, rebased onto `main` and pushed as it stood, so the cap, the failing checks and the review decide on it as they would on any other pull request. Nothing here merged on its own.\n\n\
Opened by tehas-cycle finish for issue #7.\n";

/// What the finish asks (open_change.rs:184-195).
fn finish(body: &str, closes: &[&str]) -> wit::NewChange {
    wit::NewChange {
        head: HEAD.to_string(),
        base: "main".to_string(),
        title: TITLE.to_string(),
        body: world::Body::Text(body.to_string()),
        draft: true,
        closes: closes.iter().map(|c| c.to_string()).collect(),
    }
}

/// The words of an open change's call, as the export collects them.
fn open_words(new: &wit::NewChange) -> Vec<String> {
    let mut given = match &new.body {
        world::Body::Text(text) => vec![text.clone()],
        world::Body::Summed(_) => Vec::new(),
    };
    given.extend([new.head.clone(), new.base.clone(), new.title.clone()]);
    given.extend(new.closes.iter().cloned());
    given
}

/// What a write answered: its id and its link.
#[derive(Debug, PartialEq)]
struct Posted {
    id: String,
    link: String,
}

/// `open_change` of `new` over `fake`, with the words the export gives.
fn open(m: &Mapping, fake: &mut Fake, new: &wit::NewChange) -> Result<Posted, Outcome> {
    let mut w = Writer::new(fake, Some(m), None, open_words(new));
    writes_change::open_change(&mut w, new).map(|p| Posted {
        id: p.id,
        link: p.link,
    })
}

/// `comment_change` of `body` with `markers` on change `no` over `fake`,
/// with the words the export gives.
fn comment(
    m: &Mapping,
    fake: &mut Fake,
    no: &str,
    body: &str,
    markers: &[wit::Marker],
) -> Result<Posted, Outcome> {
    let mut w = Writer::new(fake, Some(m), None, vec![no.to_string(), body.to_string()]);
    writes_change::comment_change(&mut w, &no.to_string(), body, markers).map(|p| Posted {
        id: p.id,
        link: p.link,
    })
}

/// A fake that finds the repository and no open pull request of the
/// head, then answers the `POST` with `created`.
fn opening(m: &Mapping, created: Result<Answer, Error>) -> Fake {
    Fake::new(m)
        .on("repos.get", answer(200, "repos-get-widget.json"))
        .on("pulls.by_head", answer(200, "pulls-of-head-none.json"))
        .on("pulls.create", created)
}

/// The JSON body of a request.
fn json(request: &Outbound) -> Value {
    serde_json::from_slice(request.body.as_deref().expect("a body")).expect("json")
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn maybe(why: Passing) -> Outcome {
    Outcome::Unavailable {
        why,
        sent: Sent::Maybe,
    }
}

fn not_sent(why: Passing) -> Outcome {
    Outcome::Unavailable {
        why,
        sent: Sent::No,
    }
}

const INCONSISTENT: Outcome = Outcome::Unread(Unread::Inconsistent);
const MALFORMED: Outcome = Outcome::Unread(Unread::Malformed);
const EXISTS: Outcome = Outcome::Refused(Refusal::Exists);
const INVALID: Outcome = Outcome::Refused(Refusal::Invalid);

// ------------------------------------------------------- open: the request

/// An open reads the repository, then the open pull requests of its head
/// in this repository with the in-tree query (open.rs:118-134:
/// `state=open&head=<owner>:<head>&per_page=100`, the owner the
/// repository's), then sends one `POST` of the title, head, base, body
/// and draft (open.rs:70-78), and answers the pull request's number and
/// link (open_change.rs:239-270).
#[test]
fn an_open_reads_the_head_then_posts_what_the_finish_asked() {
    let m = mapping();
    let mut fake = opening(&m, answer(201, "pull-41-created.json"));
    let posted = open(&m, &mut fake, &finish(BODY_1X, &["7"])).expect("opened");
    assert_eq!(posted.id, "41");
    assert_eq!(posted.link, "https://github.com/acme/widget/pull/41");
    assert_eq!(
        fake.operations(),
        ["repos.get", "pulls.by_head", "pulls.create"]
    );
    let read = fake.of("pulls.by_head")[0];
    assert_eq!(
        read.query,
        pairs(&[
            ("state", "open"),
            ("head", "acme:tehas/finish-7"),
            ("per_page", "100")
        ])
    );
    assert!(read.args.is_empty() && read.body.is_none());
    let post = fake.of("pulls.create")[0];
    assert_eq!(post.method, "POST");
    assert_eq!(
        json(post),
        serde_json::json!({
            "title": TITLE,
            "head": HEAD,
            "base": "main",
            // 1.x's body closes 7 already: no second line.
            "body": BODY_1X,
            "draft": true,
        })
    );
    only_the_instances_routes(&m, &fake);
}

/// The body is the call's body, then one closing line per blueprint
/// `closes` names, each once, after a blank line; a line GitHub reads
/// that is exactly `Fixes #<n>.` or `Fixes #<n>` is not doubled
/// (open.rs:139-173). Every case of the in-tree laws, as data:
/// open_change.rs:296-309, 311-336 and 698-739.
#[test]
fn the_body_closes_each_blueprint_once_as_in_tree() {
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        // open_change.rs:302-308
        (
            "The work.",
            vec!["7", "9", "7"],
            "The work.\n\nFixes #7.\nFixes #9.\n".to_string(),
        ),
        // open_change.rs:314-326
        (BODY_1X, vec!["7"], BODY_1X.to_string()),
        (BODY_1X, vec!["7", "8"], format!("{BODY_1X}\nFixes #8.\n")),
        ("", vec!["7"], "Fixes #7.\n".to_string()),
        (
            "Closes #70.",
            vec!["7"],
            "Closes #70.\n\nFixes #7.\n".to_string(),
        ),
        ("Body.\n", vec![], "Body.\n".to_string()),
        // open_change.rs:701-730
        (
            "```\nFixes #7.\n```",
            vec!["7"],
            "```\nFixes #7.\n```\n\nFixes #7.\n".to_string(),
        ),
        (
            "<!-- Fixes #7 -->",
            vec!["7"],
            "<!-- Fixes #7 -->\n\nFixes #7.\n".to_string(),
        ),
        (
            "> Fixes #7.",
            vec!["7"],
            "> Fixes #7.\n\nFixes #7.\n".to_string(),
        ),
        (
            "    Fixes #7.",
            vec!["7"],
            "    Fixes #7.\n\nFixes #7.\n".to_string(),
        ),
        (
            "See `Fixes #7`.",
            vec!["7"],
            "See `Fixes #7`.\n\nFixes #7.\n".to_string(),
        ),
        ("Fixes #7.", vec!["7"], "Fixes #7.".to_string()),
        (
            "Work.\n\nFixes #7.\n",
            vec!["7"],
            "Work.\n\nFixes #7.\n".to_string(),
        ),
        (
            "Fixes #70.",
            vec!["7"],
            "Fixes #70.\n\nFixes #7.\n".to_string(),
        ),
        (
            "Fixes acme/widget#7.",
            vec!["7"],
            "Fixes acme/widget#7.\n\nFixes #7.\n".to_string(),
        ),
        (
            "Closes #7.",
            vec!["7"],
            "Closes #7.\n\nFixes #7.\n".to_string(),
        ),
        (
            "Fixes\n\n#7",
            vec!["7"],
            "Fixes\n\n#7\n\nFixes #7.\n".to_string(),
        ),
        ("fixed.#7", vec!["7"], "fixed.#7\n\nFixes #7.\n".to_string()),
        ("Fixes:#7", vec!["7"], "Fixes:#7\n\nFixes #7.\n".to_string()),
        (
            "Work. Fixes #7.",
            vec!["7"],
            "Work. Fixes #7.\n\nFixes #7.\n".to_string(),
        ),
        (
            "Work.\n| a |\n| - |\n| Fixes #7 |",
            vec!["7"],
            "Work.\n| a |\n| - |\n| Fixes #7 |\n\nFixes #7.\n".to_string(),
        ),
        (
            "Work.\n  Fixes #7  \nMore.",
            vec!["7"],
            "Work.\n  Fixes #7  \nMore.".to_string(),
        ),
    ];
    for (body, closes, want) in cases {
        let m = mapping();
        let mut fake = opening(&m, answer(201, "pull-41-created.json"));
        let got = open(&m, &mut fake, &finish(body, &closes));
        assert!(got.is_ok(), "{body:?} {closes:?}: {got:?}");
        let sent = json(fake.of("pulls.create")[0]);
        assert_eq!(sent["body"], Value::from(want), "{body:?} {closes:?}");
    }
}

// --------------------------------------------- open: refused before asking

/// A summed body, a title or body that holds a marker, a head or base
/// that is no branch, and a blueprint that is no number are each
/// `Refused(Invalid)` before any request (open.rs:57-62;
/// open_change.rs:340-392). A line of another tool's comment is no
/// marker (open_change.rs:359-368).
#[test]
fn what_cannot_be_sent_is_refused_before_any_request() {
    let m = mapping();
    let mut cases = Vec::new();
    for (title, body) in [
        (TITLE, "Text <!-- tehas:park issue=7 --> more"),
        ("A <!-- tehas:question 7 --> title", "Body."),
        (TITLE, "An open wrapper alone <!-- TEHAS:"),
        (TITLE, "A close alone <!-- /tehas:last-attempt -->"),
    ] {
        let mut new = finish(body, &[]);
        new.title = title.to_string();
        cases.push(new);
    }
    let mut summed = finish("", &[]);
    summed.body = world::Body::Summed(world::Sum {
        sha256: "a".repeat(64),
        len: "3".to_string(),
    });
    cases.push(summed);
    for (head, base) in [
        ("a..b", "main"),
        (HEAD, "ma in"),
        ("", "main"),
        (HEAD, "x:y"),
    ] {
        let mut new = finish("B", &[]);
        new.head = head.to_string();
        new.base = base.to_string();
        cases.push(new);
    }
    for no in ["0", "07", "x", "", "12345678901"] {
        cases.push(finish("B", &["7", no]));
    }
    for new in cases {
        let mut fake = opening(&m, answer(201, "pull-41-created.json"));
        assert_eq!(open(&m, &mut fake, &new), Err(INVALID), "{new:?}");
        assert!(
            fake.asked.is_empty(),
            "{new:?}: asked {:?}",
            fake.operations()
        );
    }
    let body = "<!-- pi-rukas:handoff issue=7 cap=budget -->\nThe work.";
    let mut fake = opening(&m, answer(201, "pull-41-created.json"));
    assert!(open(&m, &mut fake, &finish(body, &[])).is_ok());
    assert_eq!(json(fake.of("pulls.create")[0])["body"], Value::from(body));
}

// ----------------------------------------------- open: one already there

/// (a) An open pull request of the head before the `POST` is
/// `Refused(Exists)` with no `POST` (open.rs:64-67;
/// open_change.rs:396-404), whoever opened it, and two are too.
#[test]
fn an_open_change_of_the_head_before_the_post_is_exists_and_nothing_is_posted() {
    let m = mapping();
    for found in [
        "pulls-of-head-41.json",
        "pulls-of-head-41-by-a-person.json",
        "pulls-of-head-41-other-title.json",
        "pulls-of-head-two.json",
    ] {
        let mut fake = Fake::new(&m)
            .on("repos.get", answer(200, "repos-get-widget.json"))
            .on("pulls.by_head", answer(200, found))
            .on("pulls.create", answer(201, "pull-41-created.json"));
        assert_eq!(
            open(&m, &mut fake, &finish(BODY_1X, &["7"])),
            Err(EXISTS),
            "{found}"
        );
        assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"], "{found}");
        assert_eq!(fake.writes(), 0, "{found}");
    }
}

/// (d) A closed pull request of the head does not block a new one
/// (factory console/adapter-api/tests/laws/code_host_writes.rs:193): the
/// read asks the open ones alone, and a head whose only pull request is
/// closed is opened anew with one `POST`.
#[test]
fn a_closed_change_of_the_head_does_not_block_a_new_one() {
    let m = mapping();
    let mut fake = opening(&m, answer(201, "pull-41-created.json"))
        .on("closed", answer(200, "pulls-of-head-41-closed.json"));
    let posted = open(&m, &mut fake, &finish("B", &[])).expect("opened anew");
    assert_eq!(posted.id, "41");
    assert_eq!(fake.writes(), 1);
    assert!(fake
        .of("pulls.by_head")
        .iter()
        .all(|r| r.query.contains(&("state".to_string(), "open".to_string()))));
}

/// (f) An answer of the head's read that holds a pull request of another
/// head, of the head in another repository (a fork's branch of the same
/// name), or every open pull request (GitHub not taking the head
/// filter), is `Unread(Inconsistent)` with no `POST`: neither "no pull"
/// nor "a pull exists" (open.rs:115-134, 240-255;
/// open_change.rs:499-523). An answer that is no list is
/// `Unread(Malformed)`.
#[test]
fn a_head_read_that_holds_another_head_or_repository_is_inconsistent_and_nothing_is_posted() {
    let m = mapping();
    let state_closed = edited(
        "pulls-of-head-41.json",
        &[("\"state\":\"open\"", "\"state\":\"closed\"")],
    );
    let other_link = edited(
        "pulls-of-head-41.json",
        &[(
            "\"html_url\":\"https://github.com/acme/widget/pull/41\"",
            "\"html_url\":\"https://github.com/acme/gadget/pull/41\"",
        )],
    );
    let link_of_another_number = edited(
        "pulls-of-head-41.json",
        &[(
            "\"html_url\":\"https://github.com/acme/widget/pull/41\"",
            "\"html_url\":\"https://github.com/acme/widget/pull/40\"",
        )],
    );
    for (name, found, want) in [
        (
            "other head",
            recorded("pulls-of-head-other-head.json"),
            INCONSISTENT,
        ),
        ("fork", recorded("pulls-of-head-41-fork.json"), INCONSISTENT),
        ("all open", recorded("pulls-open-all.json"), INCONSISTENT),
        ("closed in the open read", state_closed, INCONSISTENT),
        ("another repository's link", other_link, INCONSISTENT),
        (
            "a link of another number",
            link_of_another_number,
            INCONSISTENT,
        ),
        ("no list", b"{}".to_vec(), MALFORMED),
        ("not json", b"<html>".to_vec(), MALFORMED),
    ] {
        let mut fake = Fake::new(&m)
            .on("repos.get", answer(200, "repos-get-widget.json"))
            .on("pulls.by_head", bytes(200, found))
            .on("pulls.create", answer(201, "pull-41-created.json"));
        assert_eq!(open(&m, &mut fake, &finish("B", &[])), Err(want), "{name}");
        assert_eq!(fake.operations(), ["repos.get", "pulls.by_head"], "{name}");
    }
}

/// The repository read gives the head's owner: one whose name is not its
/// owner's and name, or whose page is not that name's, is
/// `Unread(Inconsistent)` with nothing more asked; a failure of a read
/// before the `POST` is its outcome with nothing sent
/// (open_change.rs:459-498, 924-940).
#[test]
fn each_failure_of_a_read_before_sends_nothing() {
    let m = mapping();
    let base = || Fake::new(&m).on("pulls.create", answer(201, "pull-41-created.json"));
    let repo = |swaps: &[(&str, &str)]| bytes(200, edited("repos-get-widget.json", swaps));
    for (name, fake, want, asked) in [
        (
            "repository of another owner's name",
            base().on(
                "repos.get",
                repo(&[("\"login\":\"acme\"", "\"login\":\"mallory\"")]),
            ),
            INCONSISTENT,
            1,
        ),
        (
            "repository page elsewhere",
            base().on(
                "repos.get",
                repo(&[(
                    "https://github.com/acme/widget",
                    "https://github.com/acme/gadget",
                )]),
            ),
            INCONSISTENT,
            1,
        ),
        (
            "repository not json",
            base().on("repos.get", raw(200, "<html>")),
            MALFORMED,
            1,
        ),
        (
            "repository not found",
            base().on("repos.get", raw(404, "{}")),
            Outcome::NotFound,
            1,
        ),
        (
            "repository timeout",
            base().on("repos.get", timeout()),
            not_sent(Passing::Timeout),
            1,
        ),
        (
            "head read timeout",
            base()
                .on("repos.get", answer(200, "repos-get-widget.json"))
                .on("pulls.by_head", timeout()),
            not_sent(Passing::Timeout),
            2,
        ),
        (
            "head read 5xx",
            base()
                .on("repos.get", answer(200, "repos-get-widget.json"))
                .on("pulls.by_head", raw(502, "")),
            not_sent(Passing::Server),
            2,
        ),
        (
            "head read signed out",
            base()
                .on("repos.get", answer(200, "repos-get-widget.json"))
                .on("pulls.by_head", raw(401, "{}")),
            Outcome::SignedOut,
            2,
        ),
    ] {
        let mut fake = fake;
        assert_eq!(open(&m, &mut fake, &finish("B", &[])), Err(want), "{name}");
        assert_eq!(fake.asked.len(), asked, "{name}");
        assert_eq!(fake.writes(), 0, "{name}");
    }
}

// ------------------------------------------------- open: after the POST

/// (b) A 422 after the `POST` is told apart by one read of the head: an
/// open pull request of the head there now is `Refused(Exists)`; none,
/// or a read that fails, is `Refused(Invalid)`, and the draft is never
/// sent again as a ready one (open.rs:87-91; open_change.rs:406-443).
#[test]
fn a_422_with_a_change_of_the_head_is_exists_and_any_other_is_invalid() {
    let m = mapping();
    for (after, want) in [
        (answer(200, "pulls-of-head-41.json"), EXISTS),
        (answer(200, "pulls-of-head-none.json"), INVALID),
        (timeout(), INVALID),
        (answer(200, "pulls-of-head-other-head.json"), INVALID),
    ] {
        let mut fake = Fake::new(&m)
            .on("repos.get", answer(200, "repos-get-widget.json"))
            .on("pulls.by_head", answer(200, "pulls-of-head-none.json"))
            .on("pulls.by_head", after.clone())
            .on("pulls.create", answer(422, "pulls-create-422.json"));
        assert_eq!(
            open(&m, &mut fake, &finish("B", &[])),
            Err(want),
            "{after:?}"
        );
        assert_eq!(
            fake.operations(),
            [
                "repos.get",
                "pulls.by_head",
                "pulls.create",
                "pulls.by_head"
            ],
            "{after:?}"
        );
        assert_eq!(fake.writes(), 1, "{after:?}");
        assert_eq!(json(fake.of("pulls.create")[0])["draft"], Value::from(true));
    }
}

/// (c) A `POST` that may have landed (a time limit, a 5xx) is settled by
/// exactly one read of the head and never sent again
/// (open.rs:92-99; open_change.rs:570-602). The component knows no id
/// of the factory's bot, so no pull request found is `ours`
/// (open.rs:31-33, 104-113): it stays `sent: Maybe`, as the in-tree
/// adapter answers with no bot id (open_change.rs:673-695). The settle
/// with a bot id is a unit law of `src/writes_change.rs`.
#[test]
fn a_post_that_may_have_landed_is_settled_by_one_read_and_never_sent_again() {
    let m = mapping();
    for (met, why) in [
        (timeout(), Passing::Timeout),
        (raw(500, ""), Passing::Server),
        (
            Err(Error::Unavailable(WorldSent::Maybe)),
            Passing::Unreachable,
        ),
    ] {
        for found in [
            answer(200, "pulls-of-head-41.json"),
            answer(200, "pulls-of-head-none.json"),
            answer(200, "pulls-of-head-two.json"),
            answer(200, "pulls-of-head-other-head.json"),
            raw(503, ""),
        ] {
            let mut fake = Fake::new(&m)
                .on("repos.get", answer(200, "repos-get-widget.json"))
                .on("pulls.by_head", answer(200, "pulls-of-head-none.json"))
                .on("pulls.by_head", found.clone())
                .on("pulls.create", met.clone());
            let new = finish("B", &[]);
            let mut w = Writer::new(&mut fake, Some(&m), None, open_words(&new));
            assert_eq!(
                writes_change::open_change(&mut w, &new).err(),
                Some(maybe(why)),
                "{met:?} {found:?}"
            );
            assert_eq!(w.asked(), 1, "{met:?} {found:?}");
            assert_eq!(
                fake.operations(),
                [
                    "repos.get",
                    "pulls.by_head",
                    "pulls.create",
                    "pulls.by_head"
                ],
                "{met:?} {found:?}"
            );
            assert_eq!(fake.writes(), 1, "{met:?} {found:?}: sent again");
        }
    }
}

/// The answer of the `POST` is held: this repository's pull request of
/// this head, its number and its link apart and agreeing, a draft when a
/// draft was asked (open.rs:228-264; open_change.rs:446-455, 741-764).
/// Each is `Unread` and nothing more is sent.
#[test]
fn an_answer_after_the_post_that_is_not_the_one_asked_is_unread() {
    let m = mapping();
    for (name, out, want) in [
        (
            "ready",
            recorded("pull-41-created-ready.json"),
            INCONSISTENT,
        ),
        (
            "other project",
            recorded("pull-41-created-other-project.json"),
            INCONSISTENT,
        ),
        (
            "other head",
            recorded("pull-41-created-other-head.json"),
            INCONSISTENT,
        ),
        (
            "number apart from link",
            recorded("pull-42-created-link-41.json"),
            INCONSISTENT,
        ),
        (
            "no draft field",
            edited("pull-41-created.json", &[("\"draft\":true,", "")]),
            MALFORMED,
        ),
        ("empty", Vec::new(), MALFORMED),
        ("a list", recorded("pulls-of-head-41.json"), MALFORMED),
    ] {
        let mut fake = opening(&m, bytes(201, out));
        assert_eq!(open(&m, &mut fake, &finish("B", &[])), Err(want), "{name}");
        assert_eq!(fake.writes(), 1, "{name}");
        assert_eq!(fake.asked.len(), 3, "{name}");
    }
    // A ready change asked is taken ready.
    let mut ready = finish("B", &[]);
    ready.draft = false;
    let mut fake = opening(&m, answer(201, "pull-41-created-ready.json"));
    assert!(open(&m, &mut fake, &ready).is_ok());
    assert_eq!(
        json(fake.of("pulls.create")[0])["draft"],
        Value::from(false)
    );
}

/// A failure of the `POST` that says it did not land is its outcome, and
/// nothing is asked after it (open_change.rs:526-568).
#[test]
fn each_failure_of_the_post_is_its_outcome_and_it_is_never_sent_again() {
    let m = mapping();
    for (met, want) in [
        (raw(404, "{}"), Outcome::NotFound),
        (raw(410, "{}"), Outcome::NotFound),
        (raw(403, "{}"), Outcome::Forbidden),
        (raw(401, "{}"), Outcome::SignedOut),
        (
            Err(Error::Timeout(WorldSent::No)),
            not_sent(Passing::Timeout),
        ),
        (
            Err(Error::Unavailable(WorldSent::No)),
            not_sent(Passing::Unreachable),
        ),
    ] {
        let mut fake = opening(&m, met.clone());
        assert_eq!(open(&m, &mut fake, &finish("B", &[])), Err(want), "{met:?}");
        assert_eq!(fake.asked.len(), 3, "{met:?}");
        assert_eq!(fake.writes(), 1, "{met:?}");
    }
}

// -------------------------------------------------------------- comments

/// One `POST` of the body on the pull request's conversation after one
/// read of the pull request; its id is the REST comment id, its link the
/// pull request's with `#issuecomment-<id>` (code_host_writes.rs:99-123,
/// 193-199, 269-289).
#[test]
fn a_comment_reads_the_change_then_posts_its_body_once() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("issues.comment", answer(201, "comment-8-created.json"));
    let posted = comment(&m, &mut fake, "8", "The refresh is done.", &[]).expect("posted");
    assert_eq!(posted.id, "2502345678");
    assert_eq!(
        posted.link,
        "https://github.com/acme/widget/pull/8#issuecomment-2502345678"
    );
    assert_eq!(fake.operations(), ["pulls.get", "issues.comment"]);
    assert_eq!(fake.of("pulls.get")[0].args, pairs(&[("number", "8")]));
    let post = fake.of("issues.comment")[0];
    assert_eq!(post.args, pairs(&[("number", "8")]));
    assert_eq!(
        json(post),
        serde_json::json!({ "body": "The refresh is done." })
    );
    only_the_instances_routes(&m, &fake);
}

/// (e) A comment with markers is `Refused(Unsupported)` with nothing
/// asked (code_host_writes.rs:108-110); a body that holds marker syntax
/// is `Refused(Invalid)` with nothing asked (:111-113); and a number
/// that is no change number is `Refused(Invalid)` with nothing asked.
#[test]
fn a_comment_with_markers_or_marker_text_sends_nothing() {
    let m = mapping();
    let fake = || {
        Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("issues.comment", answer(201, "comment-8-created.json"))
    };
    let mut f = fake();
    assert_eq!(
        comment(&m, &mut f, "8", "Done.", &[wit::Marker::HoldCleared]),
        Err(Outcome::Refused(Refusal::Unsupported))
    );
    assert!(f.asked.is_empty());
    for body in [
        "Done <!-- tehas:park issue=7 -->",
        "<!--tehas:hold-cleared-->",
        "an open wrapper <!-- TEHAS:",
    ] {
        let mut f = fake();
        assert_eq!(comment(&m, &mut f, "8", body, &[]), Err(INVALID), "{body}");
        assert!(f.asked.is_empty(), "{body}");
    }
    for no in ["0", "08", "x", "", "-8"] {
        let mut f = fake();
        assert_eq!(comment(&m, &mut f, no, "Done.", &[]), Err(INVALID), "{no}");
        assert!(f.asked.is_empty(), "{no}");
    }
}

/// The pull request read first is held to the number asked and to its
/// own repository; a comment's answer is held to that pull request's
/// link. Each failure of the read sends nothing; an answer of the `POST`
/// that is not that pull request's comment is `Unread(Inconsistent)`
/// (code_host_writes.rs:235-289).
#[test]
fn a_comment_is_held_to_its_change() {
    let m = mapping();
    for (name, read, want) in [
        ("an issue's number", raw(404, "{}"), Outcome::NotFound),
        (
            "another number",
            bytes(
                200,
                edited("pull-8-open.json", &[("\"number\":8,", "\"number\":9,")]),
            ),
            INCONSISTENT,
        ),
        (
            "a link of another repository",
            bytes(
                200,
                edited(
                    "pull-8-open.json",
                    &[(
                        "\"html_url\":\"https://github.com/acme/widget/pull/8\"",
                        "\"html_url\":\"https://github.com/acme/gadget/pull/8\"",
                    )],
                ),
            ),
            INCONSISTENT,
        ),
        (
            "no state",
            bytes(
                200,
                edited("pull-8-open.json", &[("\"state\":\"open\",", "")]),
            ),
            MALFORMED,
        ),
        ("timeout", timeout(), not_sent(Passing::Timeout)),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", read)
            .on("issues.comment", answer(201, "comment-8-created.json"));
        assert_eq!(
            comment(&m, &mut fake, "8", "Done.", &[]),
            Err(want),
            "{name}"
        );
        assert_eq!(fake.operations(), ["pulls.get"], "{name}");
    }
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on(
            "issues.comment",
            answer(201, "comment-8-other-project.json"),
        );
    assert_eq!(
        comment(&m, &mut fake, "8", "The refresh is done.", &[]),
        Err(INCONSISTENT)
    );
    assert_eq!(fake.writes(), 1);
}

/// (c) A comment that may have landed is settled by one read of the
/// change's comments at the place the read before counted, as the
/// tickets realm settles a note: the comment there with the body sent is
/// done; anything else stays `sent: Maybe`. It is never sent again.
#[test]
fn a_comment_that_may_have_landed_is_settled_by_one_read_and_never_sent_again() {
    let m = mapping();
    let body = "The refresh is done.";
    for (found, want) in [
        (
            answer(200, "notes-8-page-1.json"),
            Ok((
                "2502345678".to_string(),
                "https://github.com/acme/widget/pull/8#issuecomment-2502345678".to_string(),
            )),
        ),
        (
            bytes(
                200,
                edited("notes-8-page-1.json", &[(body, "Another body.")]),
            ),
            Err(maybe(Passing::Timeout)),
        ),
        (raw(200, "[]"), Err(maybe(Passing::Timeout))),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("issues.comment", timeout())
            .on("tickets.notes", found.clone());
        let no = "8".to_string();
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec![no.clone(), body.to_string()],
        );
        let got = writes_change::comment_change(&mut w, &no, body, &[]).map(|p| (p.id, p.link));
        assert_eq!(got, want, "{found:?}");
        if let Err(stays) = want {
            // Past a write that stays unsettled, the writer sends nothing
            // more on its call: the same comment asked again is that Maybe.
            let again =
                writes_change::comment_change(&mut w, &no, body, &[]).map(|p| (p.id, p.link));
            assert_eq!(again, Err(stays), "{found:?}");
        }
        assert_eq!(fake.writes(), 1, "{found:?}: sent again");
        let notes = fake.of("tickets.notes");
        assert_eq!(notes.len(), 1, "{found:?}");
        assert_eq!(notes[0].args, pairs(&[("number", "8")]));
        assert_eq!(notes[0].query, pairs(&[("per_page", "100"), ("page", "1")]));
        only_the_instances_routes(&m, &fake);
    }
}

// ------------------------------------------------------------- the routes

/// (g) Every request of every path of both writes goes only to the
/// instance's `/repos/{owner}/{repo}` routes the realm names, with the
/// factory's credential, counted by the fake transport.
#[test]
fn every_request_goes_only_to_the_instances_routes() {
    let m = mapping();
    let mut fakes = Vec::new();
    for (by_head, post, after) in [
        (
            "pulls-of-head-none.json",
            answer(201, "pull-41-created.json"),
            None,
        ),
        (
            "pulls-of-head-41.json",
            answer(201, "pull-41-created.json"),
            None,
        ),
        (
            "pulls-of-head-none.json",
            answer(422, "pulls-create-422.json"),
            Some("pulls-of-head-41.json"),
        ),
        (
            "pulls-of-head-none.json",
            timeout(),
            Some("pulls-of-head-41.json"),
        ),
    ] {
        let mut fake = Fake::new(&m)
            .on("repos.get", answer(200, "repos-get-widget.json"))
            .on("pulls.by_head", answer(200, by_head))
            .on("pulls.create", post);
        if let Some(a) = after {
            fake = fake.on("pulls.by_head", answer(200, a));
        }
        let _ = open(&m, &mut fake, &finish(BODY_1X, &["7", "9"]));
        fakes.push(fake);
    }
    for post in [answer(201, "comment-8-created.json"), timeout()] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("issues.comment", post)
            .on("tickets.notes", answer(200, "notes-8-page-1.json"));
        let _ = comment(&m, &mut fake, "8", "The refresh is done.", &[]);
        fakes.push(fake);
    }
    let mut seen: Vec<&str> = Vec::new();
    for fake in &fakes {
        assert!(!fake.asked.is_empty());
        only_the_instances_routes(&m, fake);
        for (op, _) in &fake.asked {
            if !seen.contains(&op.as_str()) {
                seen.push(op);
            }
        }
    }
    seen.sort_unstable();
    assert_eq!(seen, OPERATIONS);
}
