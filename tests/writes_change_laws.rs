//! The laws of the code host realm's change writes
//! (`src/writes_change.rs`): a change opened, a comment on it, and the
//! edit, the close, the merge and the tag. Each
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
//! 102 to 123, and `pull_before`, 193 to 199), its laws
//! `console/github/tests/open_change.rs`, whose closing line cases are
//! copied here as data with their lines, and for the edit, the close,
//! the merge and the tag the built-in adapter's
//! `crates/github-client/src/ports/code_host_writes.rs` (`edit_of`,
//! `close_of`, `merge_of` and `tag_of`).

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::bindings::tehas::adapter::outcome::Sent as WorldSent;
use github_adapter::markers_edit;
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use github_adapter::writes_change;
use github_adapter::writes_rest::{self, Writer};
use serde_json::Value;
use tehas_ports::{At, Lost, Outcome, Passing, Pool, Refusal, Sent, Unread};

// ------------------------------------------------------------ the mapping

/// The committed mapping (src/routes.json), which holds every route
/// this realm sends; the laws read no copy of their own.
fn mapping() -> Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping")
}

/// Every operation the realm may ask (law g): open_change's
/// `repos.get`, `pulls.by_head` and `pulls.create`; comment_change's
/// `pulls.get`, `issues.comment` and its settle's `tickets.notes`; the
/// edit and the close, whose read is `pulls.get` and whose write is
/// `pulls.update`; the merge's `pulls.merge`, and `git.ref.get`, the
/// branch of a change merged before; and the tag's
/// `git.get_ref` and `git.create_ref`; and `issues.update`, the edit's
/// and the close's write when GitHub refuses `pulls.update` to a token
/// with issues write alone (tehas-app/tehas-factory#5661).
const OPERATIONS: [&str; 12] = [
    "git.create_ref",
    "git.get_ref",
    "git.ref.get",
    "issues.comment",
    "issues.update",
    "pulls.by_head",
    "pulls.create",
    "pulls.get",
    "pulls.merge",
    "pulls.update",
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

/// One change made to a recorded pull request.
type OnPull = fn(&mut Value);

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

/// The head commit of `pull-8-open.json`, as the merge and the tag take it.
const AT: &str = "e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1";

/// `edit_change` of `title` and `body` on change `no` over `fake`, with
/// the words the export gives; `markers` as given.
fn edit(
    m: &Mapping,
    fake: &mut Fake,
    no: &str,
    title: Option<&str>,
    body: Option<&str>,
    markers: &wit::MarkerEdit,
) -> Result<String, Outcome> {
    let mut given = vec![no.to_string()];
    given.extend(title.iter().map(|t| t.to_string()));
    given.extend(body.iter().map(|b| b.to_string()));
    given.extend(writes_rest::marker_words(
        &markers.set,
        markers_edit::render_words,
    ));
    let mut w = Writer::new(fake, Some(m), None, given);
    writes_change::edit_change(&mut w, &no.to_string(), title, body, markers)
}

/// `close_change` of `no` over `fake`, with the words the export gives.
fn close(m: &Mapping, fake: &mut Fake, no: &str) -> Result<(), Outcome> {
    let mut w = Writer::new(fake, Some(m), None, vec![no.to_string()]);
    writes_change::close_change(&mut w, &no.to_string())
}

/// `merge` of `no` at `head` by `how` over `fake`, with the words the
/// export gives.
fn merge(
    m: &Mapping,
    fake: &mut Fake,
    no: &str,
    head: &str,
    how: wit::MergeHow,
) -> Result<(), Outcome> {
    let mut w = Writer::new(fake, Some(m), None, vec![no.to_string(), head.to_string()]);
    writes_change::merge(&mut w, &no.to_string(), &head.to_string(), how)
}

/// The branch pull request 8 merges into.
const BASE: &str = "main";

/// [`merge_into`] of the branch change 8 merges into.
fn merge_as(
    m: &Mapping,
    fake: &mut Fake,
    head: &str,
    how: wit::MergeHow,
    subject: Option<&str>,
    drop_head: bool,
) -> Result<Option<String>, Outcome> {
    merge_into(m, fake, head, BASE, how, subject, drop_head)
}

/// `merge_as` of change 8 at `head` into `base` by `how` over `fake`, with
/// the words the export gives.
fn merge_into(
    m: &Mapping,
    fake: &mut Fake,
    head: &str,
    base: &str,
    how: wit::MergeHow,
    subject: Option<&str>,
    drop_head: bool,
) -> Result<Option<String>, Outcome> {
    let mut given = vec!["8".to_string(), head.to_string()];
    given.extend(subject.map(str::to_string));
    let mut w = Writer::new(fake, Some(m), None, given);
    writes_change::merge_as(
        &mut w,
        &"8".to_string(),
        &head.to_string(),
        &base.to_string(),
        how,
        subject,
        drop_head,
    )
}

/// The branch of pull request 8's head.
const BRANCH: &str = "tehas/issue-7";

/// The recording `name` of pull request 8 with its project's default
/// branch, `main`, and then `change` made to it. Built here: GitHub's
/// answer names the default branch, and the samples left it out.
fn pull_with(name: &str, change: impl Fn(&mut Value)) -> Vec<u8> {
    let mut pull: Value = serde_json::from_slice(&recorded(name)).expect("JSON");
    pull["base"]["repo"]["default_branch"] = "main".into();
    change(&mut pull);
    pull.to_string().into_bytes()
}

/// `tag` of `name` at `at` over `fake`, with the words the export gives.
fn tag(m: &Mapping, fake: &mut Fake, name: &str, at: &str) -> Result<(), Outcome> {
    let mut w = Writer::new(fake, Some(m), None, vec![name.to_string(), at.to_string()]);
    writes_change::tag(&mut w, &name.to_string(), &at.to_string())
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
    assert_eq!(post.args, pairs(&[("no", "8")]));
    assert_eq!(
        json(post),
        serde_json::json!({ "body": "The refresh is done." })
    );
    only_the_instances_routes(&m, &fake);
}

/// tehas-app/tehas-plugin-github#339: a cite of a marker, its words
/// quoted as code as the plugin's own `cite` gives them, is no marker in
/// the change realm either: a comment on a change that holds one is one
/// POST of its bytes. A live marker beside code is still refused with
/// nothing asked.
#[test]
fn a_change_comment_holding_a_cited_marker_is_posted() {
    let m = mapping();
    let body = "Cleared by `<!-- tehas:hold-cleared -->`.";
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("issues.comment", answer(201, "comment-8-created.json"));
    let posted = comment(&m, &mut fake, "8", body, &[]);
    assert!(posted.is_ok(), "{posted:?}");
    assert_eq!(fake.operations(), ["pulls.get", "issues.comment"]);
    assert_eq!(
        json(fake.of("issues.comment")[0]),
        serde_json::json!({ "body": body })
    );
    for live in [
        "`<!-- tehas:hold-cleared -->",
        "`a` <!-- tehas:hold-cleared --> `b`",
    ] {
        let mut fake = Fake::new(&m).on("pulls.get", answer(200, "pull-8-open.json"));
        assert_eq!(
            comment(&m, &mut fake, "8", live, &[]).map(|p| p.id),
            Err(Outcome::Refused(Refusal::Invalid)),
            "{live}"
        );
        assert!(fake.operations().is_empty(), "{live}");
    }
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

/// (c) The comment the settle finds is claimed as ours only where an App
/// account wrote it, `user.type` "Bot" with an id, as the comment edit
/// holds its author: a person, an App account with no id, or no author,
/// who posted the same bytes at the place the read before counted,
/// leaves the comment `sent: Maybe`.
#[test]
fn a_comment_settle_claims_only_an_app_accounts_comment() {
    let m = mapping();
    let body = "The refresh is done.";
    for user in [
        serde_json::json!({"login": "mallory", "id": 666, "type": "User"}),
        serde_json::json!({"login": "an-app[bot]", "type": "Bot"}),
        Value::Null,
    ] {
        let mut page: Value =
            serde_json::from_slice(&recorded("notes-8-page-1.json")).expect("json");
        page[2]["user"] = user.clone();
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("issues.comment", timeout())
            .on("tickets.notes", raw(200, &page.to_string()));
        assert_eq!(
            comment(&m, &mut fake, "8", body, &[]),
            Err(maybe(Passing::Timeout)),
            "{user}"
        );
        assert_eq!(fake.writes(), 1, "{user}");
        assert_eq!(fake.of("tickets.notes").len(), 1, "{user}");
    }
}

// ------------------------------------------------------------- the edit

/// The words a body carries that no marker edit asks.
fn no_markers() -> wit::MarkerEdit {
    wit::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    }
}

/// The marker edit that sets `set` and drops `drop`.
fn marker_edit(
    set: Vec<wit::Marker>,
    drop: Vec<(world::MarkerKind, Option<String>)>,
) -> wit::MarkerEdit {
    wit::MarkerEdit { set, drop }
}

/// The title and body of `pull-8-edited.json`, the edit that applies.
const NEW_TITLE: &str = "The settings page, in the new frame";
const NEW_BODY: &str = "The settings page, in the new frame, with the plan's notes.\n\nCloses #7";

/// An edit reads the change (`pulls.get`), then one `PATCH` of
/// `pulls.update` carries what differs from what was read; the answer
/// is held to what was sent, and its link answers (code_host_writes.rs
/// 654-698, `edit_of`). What does not differ is not sent; nothing to
/// send is done with the read link, with nothing asked after the read.
#[test]
fn an_edit_reads_the_change_then_patches_what_differs() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-edited.json"));
    let link = edit(
        &m,
        &mut fake,
        "8",
        Some(NEW_TITLE),
        Some(NEW_BODY),
        &no_markers(),
    )
    .expect("edited");
    assert_eq!(link, "https://github.com/acme/widget/pull/8");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    let patch = fake.of("pulls.update")[0];
    assert_eq!(patch.method, "PATCH");
    assert_eq!(patch.path, "/repos/{owner}/{repo}/pulls/{no}");
    assert_eq!(patch.args, pairs(&[("no", "8")]));
    assert_eq!(
        json(patch),
        serde_json::json!({ "title": NEW_TITLE, "body": NEW_BODY })
    );
    only_the_instances_routes(&m, &fake);
    // Nothing to send: the read link answers with no write.
    let mut fake = Fake::new(&m).on("pulls.get", answer(200, "pull-8-open.json"));
    let link = edit(
        &m,
        &mut fake,
        "8",
        Some("Settings page"),
        Some("The settings page, as the plan says.\n\nCloses #7"),
        &no_markers(),
    )
    .expect("nothing to edit");
    assert_eq!(link, "https://github.com/acme/widget/pull/8");
    assert_eq!(fake.operations(), ["pulls.get"]);
    // Only what differs goes in the body.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on(
            "pulls.update",
            bytes(
                200,
                edited(
                    "pull-8-edited.json",
                    &[(
                        r#"The settings page, in the new frame, with the plan's notes.\n\nCloses #7"#,
                        r#"The settings page, as the plan says.\n\nCloses #7"#,
                    )],
                ),
            ),
        );
    edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()).expect("titled");
    assert_eq!(
        json(fake.of("pulls.update")[0]),
        serde_json::json!({ "title": NEW_TITLE })
    );
}

/// The closing lines the old body held come back on the sent text as
/// `with_closes` writes them: a call that gives a body gets the old
/// body's `Fixes #<n>.` lines again, a line GitHub reads that the new
/// text holds already is not doubled, and a line whose number is no
/// word of the call, which the send cannot carry, is
/// `Refused(Unsupported)` with nothing sent (the built-in adapter's
/// `edit_of` keeps the tail through its `closes_tail` and
/// `with_closes`).
#[test]
fn the_edit_keeps_the_closing_lines_the_old_body_held() {
    let m = mapping();
    // Pull request 7's body ends in `Fixes #7.`; a call that gives a
    // new text gets the line again, as `with_closes` writes it, and
    // the answer is held to that text.
    let kept = || {
        edited(
            "pull-8-edited.json",
            &[
                ("pulls/8", "pulls/7"),
                ("pull/8", "pull/7"),
                ("issues/8", "issues/7"),
                ("\"id\":2101230008", "\"id\":2101230007"),
                ("\"number\":8", "\"number\":7"),
                (
                    r#"The settings page, in the new frame, with the plan's notes.\n\nCloses #7"#,
                    r"New text.\n\nFixes #7.\n",
                ),
            ],
        )
    };
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-7-open.json"))
        .on("pulls.update", bytes(200, kept()));
    let link = edit(&m, &mut fake, "7", None, Some("New text."), &no_markers())
        .expect("edited with the tail kept");
    assert_eq!(link, "https://github.com/acme/widget/pull/7");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    assert_eq!(
        json(fake.of("pulls.update")[0]),
        serde_json::json!({ "body": "New text.\n\nFixes #7.\n" })
    );
    only_the_instances_routes(&m, &fake);
    // A line the new text holds already is not doubled: the call's own
    // text goes as it stands, the line once.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-7-open.json"))
        .on("pulls.update", bytes(200, kept()));
    edit(
        &m,
        &mut fake,
        "7",
        None,
        Some("New text.\n\nFixes #7.\n"),
        &no_markers(),
    )
    .expect("edited, the line not doubled");
    assert_eq!(
        json(fake.of("pulls.update")[0]),
        serde_json::json!({ "body": "New text.\n\nFixes #7.\n" })
    );
    only_the_instances_routes(&m, &fake);
    // A closing line of another number than the call's own: its word is
    // no word of the call, the send cannot carry it, and the edit is
    // `Refused(Unsupported)` with nothing sent.
    let pull_9 = edited(
        "pull-8-open.json",
        &[
            ("pulls/8", "pulls/9"),
            ("pull/8", "pull/9"),
            ("issues/8", "issues/9"),
            ("\"id\":2101230008", "\"id\":2101230009"),
            ("\"number\":8", "\"number\":9"),
            (r#"\n\nCloses #7"#, r"\n\nFixes #7."),
        ],
    );
    let mut fake = Fake::new(&m)
        .on("pulls.get", bytes(200, pull_9))
        .on("pulls.update", bytes(200, kept()));
    assert_eq!(
        edit(&m, &mut fake, "9", None, Some("New text."), &no_markers()),
        Err(Outcome::Refused(Refusal::Unsupported)),
        "the send holds no bytes the component read"
    );
    assert_eq!(fake.operations(), ["pulls.get"], "refused before the send");
    assert_eq!(fake.writes(), 0);
    only_the_instances_routes(&m, &fake);
}

/// A marker the call sets that the one render cannot write, a blank
/// title, a body with marker syntax, and a number that is no change
/// number are `Refused(Invalid)` before any request; a marker edit
/// whose body the send cannot carry, bytes the read held, is
/// `Refused(Unsupported)` after the one read and before the send, with
/// nothing sent (edit_of:655-668; src/writes_rest.rs).
#[test]
fn an_edit_refuses_a_bad_word_before_any_request_and_a_body_it_cannot_send_after() {
    let m = mapping();
    let fake = || {
        Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", answer(200, "pull-8-edited.json"))
    };
    let markers = wit::MarkerEdit {
        set: vec![wit::Marker::HoldCleared],
        drop: Vec::new(),
    };
    // The held body holds text the send cannot carry beside a marker
    // the call sets: refused after the one read, nothing sent.
    for (title, body) in [(Some("T"), None), (None, None)] {
        let mut f = fake();
        assert_eq!(
            edit(&m, &mut f, "8", title, body, &markers),
            Err(Outcome::Refused(Refusal::Unsupported)),
            "{title:?} {body:?}"
        );
        assert_eq!(f.operations(), ["pulls.get"], "the read, then refusal");
        assert_eq!(f.writes(), 0, "nothing sent");
    }
    // A marker the render cannot write is no marker to set: refused
    // before any request.
    for set in [
        vec![wit::Marker::Unknown],
        vec![wit::Marker::Unreadable(world::MarkerUnreadable {
            kind: world::MarkerKind::Park,
        })],
    ] {
        let mut f = fake();
        assert_eq!(
            edit(
                &m,
                &mut f,
                "8",
                None,
                None,
                &wit::MarkerEdit {
                    set,
                    drop: Vec::new(),
                }
            ),
            Err(INVALID),
        );
        assert!(
            f.asked.is_empty(),
            "a non-writable marker, before any request"
        );
    }
    // The module's marker-syntax rule holds a body that itself reads as
    // marker syntax refused, marker edit or none, before any request.
    for markers in [&markers, &no_markers()] {
        let mut f = fake();
        assert_eq!(
            edit(
                &m,
                &mut f,
                "8",
                None,
                Some("Done <!-- tehas:park issue=7 -->"),
                markers
            ),
            Err(INVALID),
        );
        assert!(
            f.asked.is_empty(),
            "marker syntax in the body, before any request"
        );
    }
    for title in ["", "   "] {
        let mut f = fake();
        assert_eq!(
            edit(&m, &mut f, "8", Some(title), Some("Body."), &no_markers()),
            Err(INVALID),
            "{title:?}"
        );
        assert!(f.asked.is_empty(), "{title:?}");
    }
    for body in [
        "Done <!-- tehas:park issue=7 -->",
        "<!--tehas:hold-cleared-->",
    ] {
        let mut f = fake();
        assert_eq!(
            edit(&m, &mut f, "8", None, Some(body), &no_markers()),
            Err(INVALID),
            "{body}"
        );
        assert!(f.asked.is_empty(), "{body}");
    }
    for no in ["0", "08", "x", "", "-8"] {
        let mut f = fake();
        assert_eq!(
            edit(&m, &mut f, no, Some("T"), None, &no_markers()),
            Err(INVALID),
            "{no}"
        );
        assert!(f.asked.is_empty(), "{no}");
    }
}

/// A marker edit rewrites the held body's markers through the module's
/// one render: a marker the call sets goes beside the text the call
/// gave, as the render writes it; a marker the call drops by kind and
/// key goes out of the body; and an edit that changes nothing sends
/// nothing, a drop of no such marker, by another key or another kind,
/// and a set of the very marker the body holds already (the built-in
/// adapter's `edit_of` and its `rewritten`).
#[test]
fn a_marker_edit_rewrites_the_held_markers_by_kind_and_key() {
    let m = mapping();
    // The set of a writable marker goes beside the text the call gave.
    let answered = edited(
        "pull-8-edited.json",
        &[(
            r#"The settings page, in the new frame, with the plan's notes.\n\nCloses #7"#,
            r"New text.\n\n<!-- tehas:hold-cleared -->",
        )],
    );
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", bytes(200, answered));
    let link = edit(
        &m,
        &mut fake,
        "8",
        None,
        Some("New text."),
        &marker_edit(vec![wit::Marker::HoldCleared], Vec::new()),
    )
    .expect("marker set");
    assert_eq!(link, "https://github.com/acme/widget/pull/8");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    assert_eq!(
        json(fake.of("pulls.update")[0]),
        serde_json::json!({ "body": "New text.\n\n<!-- tehas:hold-cleared -->" })
    );
    only_the_instances_routes(&m, &fake);
    // The drop of a marker by kind and key takes it out of the body.
    let emptied = edited(
        "pull-8-edited.json",
        &[(
            r#"The settings page, in the new frame, with the plan's notes.\n\nCloses #7"#,
            "",
        )],
    );
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-marked.json"))
        .on("pulls.update", bytes(200, emptied.clone()));
    let link = edit(
        &m,
        &mut fake,
        "8",
        None,
        None,
        &marker_edit(
            Vec::new(),
            vec![(world::MarkerKind::Declined, Some("question=12".to_string()))],
        ),
    )
    .expect("marker dropped");
    assert_eq!(link, "https://github.com/acme/widget/pull/8");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    assert_eq!(
        json(fake.of("pulls.update")[0]),
        serde_json::json!({ "body": "" })
    );
    only_the_instances_routes(&m, &fake);
    // An edit that changes nothing sends nothing.
    for (name, markers) in [
        (
            "a drop of another key",
            marker_edit(
                Vec::new(),
                vec![(world::MarkerKind::Declined, Some("question=13".to_string()))],
            ),
        ),
        (
            "a drop of another kind",
            marker_edit(Vec::new(), vec![(world::MarkerKind::HoldCleared, None)]),
        ),
        (
            "a set of the held marker",
            marker_edit(
                vec![wit::Marker::Declined(world::MarkerDeclined {
                    question: "12".to_string(),
                })],
                Vec::new(),
            ),
        ),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-marked.json"))
            .on("pulls.update", bytes(200, emptied.clone()));
        let link = edit(&m, &mut fake, "8", None, None, &markers).expect("nothing changed");
        assert_eq!(link, "https://github.com/acme/widget/pull/8", "{name}");
        assert_eq!(fake.operations(), ["pulls.get"], "{name}");
        assert_eq!(fake.writes(), 0, "{name}");
    }
}

/// A `PATCH` whose answer did not apply what was sent is `Forbidden`;
/// one that may have landed is settled by exactly one read and never
/// sent again: the change as sent is done, and anything else stays `sent:
/// Maybe`, the change still as it was too, since the write may land yet.
#[test]
fn an_edit_answer_that_did_not_apply_is_forbidden_and_a_maybe_settles_once() {
    let m = mapping();
    // The answer came back as it was read: the edit did not apply.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-open.json"));
    assert_eq!(
        edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
        Err(Outcome::Forbidden)
    );
    for (found, want) in [
        (
            answer(200, "pull-8-edited.json"),
            Ok("https://github.com/acme/widget/pull/8".to_string()),
        ),
        (
            answer(200, "pull-8-open.json"),
            Err(maybe(Passing::Timeout)),
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.get", found.clone())
            .on("pulls.update", timeout());
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["8".to_string(), NEW_TITLE.to_string()],
        );
        let no = "8".to_string();
        let got = writes_change::edit_change(&mut w, &no, Some(NEW_TITLE), None, &no_markers());
        assert_eq!(got, want, "{found:?}");
        assert_eq!(fake.writes(), 1, "{found:?}: sent again");
        assert_eq!(fake.of("pulls.get").len(), 2, "{found:?}");
        only_the_instances_routes(&m, &fake);
    }
}

// ------------------------------------------------------------ the close

/// A close reads the change: open is one `PATCH` of `pulls.update`
/// setting the state `closed`, its answer and one settle read held to
/// it; closed is done with nothing sent; merged is `Refused(Invalid)`
/// (code_host_writes.rs:527-557, `close_of`).
#[test]
fn a_close_reads_the_change_then_patches_the_state_closed() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-closed.json"));
    close(&m, &mut fake, "8").expect("closed");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    let patch = fake.of("pulls.update")[0];
    assert_eq!(patch.method, "PATCH");
    assert_eq!(patch.args, pairs(&[("no", "8")]));
    assert_eq!(json(patch), serde_json::json!({ "state": "closed" }));
    only_the_instances_routes(&m, &fake);
    // Closed already: done with nothing sent.
    let mut fake = Fake::new(&m).on("pulls.get", answer(200, "pull-8-closed.json"));
    assert_eq!(close(&m, &mut fake, "8"), Ok(()));
    assert_eq!(fake.writes(), 0);
    // Merged: tehas-ports' fake, a merged change does not close.
    let mut fake = Fake::new(&m).on("pulls.get", answer(200, "pull-8-merged.json"));
    assert_eq!(close(&m, &mut fake, "8"), Err(INVALID));
    assert_eq!(fake.writes(), 0);
}

/// A close whose answer is not closed is `Forbidden`; one that may have
/// landed is settled by exactly one read and never sent again: closed
/// is done, and anything else stays `sent: Maybe`, still open too.
#[test]
fn a_close_answer_not_closed_is_forbidden_and_a_maybe_settles_once() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-open.json"));
    assert_eq!(close(&m, &mut fake, "8"), Err(Outcome::Forbidden));
    for (found, want) in [
        (answer(200, "pull-8-closed.json"), Ok(())),
        (
            answer(200, "pull-8-open.json"),
            Err(maybe(Passing::Timeout)),
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.get", found.clone())
            .on("pulls.update", timeout());
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["8".to_string()]);
        let no = "8".to_string();
        let got = writes_change::close_change(&mut w, &no);
        assert_eq!(got, want, "{found:?}");
        assert_eq!(fake.writes(), 1, "{found:?}: sent again");
        assert_eq!(fake.of("pulls.get").len(), 2, "{found:?}");
        only_the_instances_routes(&m, &fake);
    }
}

// ------------------------------------- the edit and the close, issues write only
//
// tehas-app/tehas-factory#5661: a token that holds issues write and not
// pull requests write. GitHub refuses `pulls.update` to it with its
// 403 of an integration, and takes the same fields by `issues.update`,
// whose path takes a pull request's number too. The edit and the close
// send the same fields once by that route, read its answer, an issue,
// and settle a write that may have landed by one read of the change
// (`pulls.get`), never a resend. Any other refusal of `pulls.update`
// is what it was; the open stays on the pull requests' routes.
//
// HAND-MADE ANSWERS. No recording of these answers exists yet: the
// recordings come with the next owner token round
// (tehas-app/tehas-plugin-github#347), and these are to be replaced by
// them. Each is written below in the form GitHub documents, kept here in
// the laws and out of tests/recorded, so its SHA256SUMS does not move.

/// Hand-made, in the form GitHub documents, to be replaced by a
/// recording: GitHub's 403 to a write the token holds no permission
/// for, as it answers a GitHub App's installation token ("Resource not
/// accessible by integration"; the REST docs, troubleshooting, and the
/// composed tests/recorded/rate/rest/forbidden-403.answer), with the
/// rate headers of an answer that has calls left.
fn no_pull_write() -> Result<Answer, Error> {
    Ok(Answer {
        status: 403,
        headers: pairs(&[
            ("x-ratelimit-limit", "5000"),
            ("x-ratelimit-remaining", "4999"),
            ("x-ratelimit-reset", "1797500000"),
            ("x-ratelimit-resource", "core"),
        ]),
        body: br#"{"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/pulls/pulls#update-a-pull-request","status":"403"}"#.to_vec(),
    })
}

/// Hand-made, in the form GitHub documents, to be replaced by a
/// recording: GitHub's answer to `PATCH /repos/{owner}/{repo}/issues/{no}`
/// of the pull request `no` of acme/widget, an issue that names its pull
/// request (`pull_request`), with `title`, `body` and `state`.
fn issue_of_pull(no: u64, title: &str, body: &str, state: &str) -> Vec<u8> {
    serde_json::json!({
        "url": format!("https://api.github.com/repos/acme/widget/issues/{no}"),
        "repository_url": "https://api.github.com/repos/acme/widget",
        "id": 2101230000_u64 + no,
        "node_id": "PR_kwDOAbCdEf5-AbCd",
        "html_url": format!("https://github.com/acme/widget/pull/{no}"),
        "number": no,
        "title": title,
        "user": { "login": "tehas-bot[bot]", "id": 100001, "type": "Bot", "site_admin": false },
        "labels": [],
        "state": state,
        "locked": false,
        "assignee": null,
        "assignees": [],
        "milestone": null,
        "comments": 2,
        "created_at": "2026-11-21T09:00:00Z",
        "updated_at": "2026-11-23T09:00:00Z",
        "closed_at": if state == "closed" { serde_json::json!("2026-11-23T09:00:00Z") } else { Value::Null },
        "author_association": "NONE",
        "draft": false,
        "pull_request": {
            "url": format!("https://api.github.com/repos/acme/widget/pulls/{no}"),
            "html_url": format!("https://github.com/acme/widget/pull/{no}"),
            "diff_url": format!("https://github.com/acme/widget/pull/{no}.diff"),
            "patch_url": format!("https://github.com/acme/widget/pull/{no}.patch"),
            "merged_at": null
        },
        "body": body,
        "state_reason": if state == "closed" { serde_json::json!("not_planned") } else { Value::Null }
    })
    .to_string()
    .into_bytes()
}

/// The title and body of `pull-8-open.json`, as the read before holds them.
const OLD_TITLE: &str = "Settings page";
const OLD_BODY: &str = "The settings page, as the plan says.\n\nCloses #7";

/// (1) An edit with issues write alone: `pulls.update` answers GitHub's
/// 403 of an integration, and the same fields go once by
/// `issues.update`, its answer read as an issue that names the pull
/// request; the edit holds and answers the change's link. A title, a
/// body and both go so; the closing lines the old body held come back,
/// and a marker the call sets goes beside the text, the same bytes as
/// the `PATCH` of the pull request carried.
#[test]
fn an_edit_with_issues_write_alone_goes_once_by_the_issues_route() {
    let m = mapping();
    for (title, body, answered) in [
        (Some(NEW_TITLE), None, (NEW_TITLE, OLD_BODY)),
        (None, Some(NEW_BODY), (OLD_TITLE, NEW_BODY)),
        (Some(NEW_TITLE), Some(NEW_BODY), (NEW_TITLE, NEW_BODY)),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", no_pull_write())
            .on(
                "issues.update",
                bytes(200, issue_of_pull(8, answered.0, answered.1, "open")),
            );
        let link = edit(&m, &mut fake, "8", title, body, &no_markers())
            .unwrap_or_else(|e| panic!("{title:?} {body:?}: {e:?}"));
        assert_eq!(link, "https://github.com/acme/widget/pull/8");
        assert_eq!(
            fake.operations(),
            ["pulls.get", "pulls.update", "issues.update"],
            "{title:?} {body:?}"
        );
        assert_eq!(fake.writes(), 2, "each write once");
        let pull = fake.of("pulls.update")[0];
        let issue = fake.of("issues.update")[0];
        assert_eq!(issue.method, "PATCH");
        assert_eq!(issue.path, "/repos/{owner}/{repo}/issues/{no}");
        assert_eq!(issue.args, pairs(&[("no", "8")]));
        assert_eq!(issue.body, pull.body, "the same fields, byte for byte");
        let mut want = serde_json::Map::new();
        if let Some(t) = title {
            want.insert("title".to_string(), Value::from(t));
        }
        if let Some(b) = body {
            want.insert("body".to_string(), Value::from(b));
        }
        assert_eq!(json(issue), Value::Object(want));
        only_the_instances_routes(&m, &fake);
    }
    // The closing lines the old body held come back on the text the
    // issues route carries, as they do on the pull request's.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-7-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(
                200,
                issue_of_pull(7, "Settings page", "New text.\n\nFixes #7.\n", "open"),
            ),
        );
    let link = edit(&m, &mut fake, "7", None, Some("New text."), &no_markers())
        .expect("edited with the tail kept");
    assert_eq!(link, "https://github.com/acme/widget/pull/7");
    assert_eq!(
        json(fake.of("issues.update")[0]),
        serde_json::json!({ "body": "New text.\n\nFixes #7.\n" })
    );
    only_the_instances_routes(&m, &fake);
    // A marker the call sets goes beside the text, as the one render
    // writes it.
    let marked = "New text.\n\n<!-- tehas:hold-cleared -->";
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, OLD_TITLE, marked, "open")),
        );
    edit(
        &m,
        &mut fake,
        "8",
        None,
        Some("New text."),
        &marker_edit(vec![wit::Marker::HoldCleared], Vec::new()),
    )
    .expect("marker set");
    assert_eq!(
        json(fake.of("issues.update")[0]),
        serde_json::json!({ "body": marked })
    );
    only_the_instances_routes(&m, &fake);
}

/// (1) The issues route's answer is held as the pull request's is: an
/// answer that did not apply what was sent is `Forbidden`; one of
/// another number or of no pull request is `Unread(Inconsistent)`; one
/// that does not parse is `Unread(Malformed)`; its own refusal is its
/// outcome. A write by it that may have landed is settled by exactly one
/// read of the change (`pulls.get`) and never sent again: the change as
/// sent is done, and anything else stays `sent: Maybe`, the change as it
/// was too. Neither route is ever sent twice.
#[test]
fn the_issues_routes_answer_is_held_and_a_maybe_settles_by_one_read_of_the_change() {
    let m = mapping();
    let mut not_a_pull: Value =
        serde_json::from_slice(&issue_of_pull(8, NEW_TITLE, OLD_BODY, "open")).expect("json");
    not_a_pull
        .as_object_mut()
        .expect("an object")
        .remove("pull_request");
    for (answered, want) in [
        (
            bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "open")),
            Outcome::Forbidden,
        ),
        (
            bytes(200, issue_of_pull(9, NEW_TITLE, OLD_BODY, "open")),
            INCONSISTENT,
        ),
        (
            bytes(200, not_a_pull.to_string().into_bytes()),
            INCONSISTENT,
        ),
        (raw(200, "not json"), MALFORMED),
        (raw(403, "{}"), Outcome::Forbidden),
        (raw(404, "{}"), Outcome::NotFound),
        (raw(422, "{}"), INVALID),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", no_pull_write())
            .on("issues.update", answered.clone());
        assert_eq!(
            edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
            Err(want),
            "{answered:?}"
        );
        assert_eq!(fake.writes(), 2, "{answered:?}");
        assert_eq!(fake.of("issues.update").len(), 1, "{answered:?}");
    }
    for (found, want) in [
        (
            answer(200, "pull-8-edited.json"),
            Ok("https://github.com/acme/widget/pull/8".to_string()),
        ),
        (
            answer(200, "pull-8-open.json"),
            Err(maybe(Passing::Timeout)),
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.get", found.clone())
            .on("pulls.update", no_pull_write())
            .on("issues.update", timeout());
        let got = edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers());
        assert_eq!(got, want, "{found:?}");
        assert_eq!(
            fake.operations(),
            ["pulls.get", "pulls.update", "issues.update", "pulls.get"],
            "{found:?}: one settle read, nothing sent again"
        );
        only_the_instances_routes(&m, &fake);
    }
}

/// (2) A close with issues write alone: `pulls.update` answers GitHub's
/// 403 of an integration, and the state `closed` goes once by
/// `issues.update`; its answer, an issue closed, is the close done. An
/// issue answered open is `Forbidden`; a close by it that may have
/// landed is settled by one read of the change and never sent again.
#[test]
fn a_close_with_issues_write_alone_goes_once_by_the_issues_route() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed")),
        );
    assert_eq!(close(&m, &mut fake, "8"), Ok(()));
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.update", "issues.update"]
    );
    let issue = fake.of("issues.update")[0];
    assert_eq!(issue.method, "PATCH");
    assert_eq!(issue.path, "/repos/{owner}/{repo}/issues/{no}");
    assert_eq!(issue.args, pairs(&[("no", "8")]));
    assert_eq!(issue.body, fake.of("pulls.update")[0].body);
    assert_eq!(json(issue), serde_json::json!({ "state": "closed" }));
    only_the_instances_routes(&m, &fake);
    // An answer still open did not apply.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "open")),
        );
    assert_eq!(close(&m, &mut fake, "8"), Err(Outcome::Forbidden));
    assert_eq!(fake.writes(), 2);
    for (found, want) in [
        (answer(200, "pull-8-closed.json"), Ok(())),
        (
            answer(200, "pull-8-open.json"),
            Err(maybe(Passing::Timeout)),
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.get", found.clone())
            .on("pulls.update", no_pull_write())
            .on("issues.update", timeout());
        assert_eq!(close(&m, &mut fake, "8"), want, "{found:?}");
        assert_eq!(
            fake.operations(),
            ["pulls.get", "pulls.update", "issues.update", "pulls.get"],
            "{found:?}: one settle read, nothing sent again"
        );
        only_the_instances_routes(&m, &fake);
    }
}

/// (3) With pull requests write the routes stay as they were: the edit
/// and the close send `pulls.update` alone, and the issues route is
/// never asked, though the fake would answer it.
#[test]
fn with_pull_requests_write_the_edit_and_the_close_send_only_the_pull_route() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-edited.json"))
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, NEW_TITLE, NEW_BODY, "open")),
        );
    edit(
        &m,
        &mut fake,
        "8",
        Some(NEW_TITLE),
        Some(NEW_BODY),
        &no_markers(),
    )
    .expect("edited");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-closed.json"))
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed")),
        );
    close(&m, &mut fake, "8").expect("closed");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
}

/// (4) Any other refusal of `pulls.update` is what it was, with no turn
/// to the issues route: a 403 of other words (an archived repository,
/// or none) is `Forbidden`, a 403 of a limit is the limit, a 404
/// `NotFound`, a 422 `Refused(Invalid)`; a 403 of a limit with no time
/// is a write that may have landed, settled by one read of the change.
#[test]
fn another_refusal_of_the_pull_route_takes_no_other_route() {
    let m = mapping();
    let spent = Ok(Answer {
        status: 403,
        headers: pairs(&[
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "1797500000"),
        ]),
        body: br#"{"message":"API rate limit exceeded for installation ID 1."}"#.to_vec(),
    });
    for (refused, edit_want) in [
        (
            raw(
                403,
                r#"{"message":"Repository was archived so is read-only.","documentation_url":"https://docs.github.com/rest/pulls/pulls#update-a-pull-request","status":"403"}"#,
            ),
            Outcome::Forbidden,
        ),
        (raw(403, "{}"), Outcome::Forbidden),
        (raw(404, "{}"), Outcome::NotFound),
        (raw(422, "{}"), INVALID),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", refused.clone())
            .on(
                "issues.update",
                bytes(200, issue_of_pull(8, NEW_TITLE, OLD_BODY, "open")),
            );
        assert_eq!(
            edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
            Err(edit_want.clone()),
            "{refused:?}"
        );
        assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", refused.clone())
            .on(
                "issues.update",
                bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed")),
            );
        assert_eq!(close(&m, &mut fake, "8"), Err(edit_want), "{refused:?}");
        assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    }
    // A limit is the limit, its time GitHub's own.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", spent.clone());
    let got = edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers());
    assert!(matches!(got, Err(Outcome::Spent { .. })), "{got:?}");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    // A limit with no time may have landed: one settle read of the
    // change, which finds it as it was, and nothing sent again.
    let unknown = raw(
        403,
        r#"{"message":"You have exceeded a secondary rate limit."}"#,
    );
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", unknown.clone());
    assert_eq!(
        edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
        Err(maybe(Passing::Server))
    );
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.update", "pulls.get"]
    );
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", unknown);
    assert_eq!(close(&m, &mut fake, "8"), Err(maybe(Passing::Server)));
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.update", "pulls.get"]
    );
}

/// (5) An open with issues write alone is refused as it was: GitHub's
/// 403 of an integration to `pulls.create` is `Forbidden`, and no issue
/// route is asked; opening a pull request needs pull requests write.
#[test]
fn an_open_with_issues_write_alone_is_refused_as_it_was() {
    let m = mapping();
    let mut fake = opening(&m, no_pull_write());
    assert_eq!(
        open(&m, &mut fake, &finish(BODY_1X, &["7"])),
        Err(Outcome::Forbidden)
    );
    assert_eq!(
        fake.operations(),
        ["repos.get", "pulls.by_head", "pulls.create"]
    );
    assert_eq!(fake.writes(), 1);
    only_the_instances_routes(&m, &fake);
}

/// The issues route's answer `bytes` with `change` made to its JSON.
fn changed(bytes: Vec<u8>, change: impl FnOnce(&mut serde_json::Map<String, Value>)) -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(&bytes).expect("json");
    change(v.as_object_mut().expect("an object"));
    v.to_string().into_bytes()
}

/// Hand-made, in the form GitHub documents, to be replaced by a
/// recording: the issue of `issue_of_pull` with its pull request merged
/// (`pull_request.merged_at` set), as GitHub answers an issue whose pull
/// request was merged.
fn issue_of_merged_pull(no: u64, title: &str, body: &str, state: &str) -> Vec<u8> {
    changed(issue_of_pull(no, title, body, state), |issue| {
        issue["pull_request"]["merged_at"] = Value::from("2026-11-23T08:59:00Z");
    })
}

/// The close race: the change is open when the close reads it, and
/// merged before the issues route's write lands. The issues route
/// closes the issue and answers it with `pull_request.merged_at` set;
/// the close is refused as the pull request route refuses a merged
/// change, `Refused(Invalid)` (tehas-ports' fake: a merged change does
/// not close), and is never taken as done. Nothing is sent again.
#[test]
fn a_close_by_the_issues_route_of_a_change_merged_meanwhile_is_refused_as_merged() {
    let m = mapping();
    for state in ["closed", "open"] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", no_pull_write())
            .on(
                "issues.update",
                bytes(200, issue_of_merged_pull(8, OLD_TITLE, OLD_BODY, state)),
            );
        assert_eq!(close(&m, &mut fake, "8"), Err(INVALID), "{state}");
        assert_eq!(
            fake.operations(),
            ["pulls.get", "pulls.update", "issues.update"],
            "{state}"
        );
        assert_eq!(fake.writes(), 2, "{state}");
        only_the_instances_routes(&m, &fake);
    }
    // The same refusal the pull request route gives a merged change.
    let mut fake = Fake::new(&m).on("pulls.get", answer(200, "pull-8-merged.json"));
    assert_eq!(close(&m, &mut fake, "8"), Err(INVALID));
    assert_eq!(fake.writes(), 0);
}

/// The edit has no such race to refuse: the pull request route edits
/// the title and the text of a merged change as of an open one, so the
/// issues route's answer with `pull_request.merged_at` set holds the
/// edit as any other does.
#[test]
fn an_edit_by_the_issues_route_of_a_change_merged_meanwhile_holds_as_the_pull_route_does() {
    let m = mapping();
    let merged_edited = changed(recorded("pull-8-merged.json"), |pull| {
        pull.insert("title".to_string(), Value::from(NEW_TITLE));
    });
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-merged.json"))
        .on("pulls.update", bytes(200, merged_edited));
    assert_eq!(
        edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
        Ok("https://github.com/acme/widget/pull/8".to_string())
    );
    assert_eq!(fake.operations(), ["pulls.get", "pulls.update"]);
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(200, issue_of_merged_pull(8, NEW_TITLE, OLD_BODY, "closed")),
        );
    assert_eq!(
        edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
        Ok("https://github.com/acme/widget/pull/8".to_string())
    );
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.update", "issues.update"]
    );
    only_the_instances_routes(&m, &fake);
}

/// Hand-made, in the form GitHub documents, to be replaced by a
/// recording: GitHub's 403 to a write the token holds no permission
/// for, as it answers a fine-grained personal access token ("Resource
/// not accessible by personal access token"; the REST docs,
/// troubleshooting), with the rate headers of an answer that has calls
/// left.
fn no_pull_write_by_token() -> Result<Answer, Error> {
    Ok(Answer {
        status: 403,
        headers: pairs(&[
            ("x-ratelimit-limit", "5000"),
            ("x-ratelimit-remaining", "4999"),
            ("x-ratelimit-reset", "1797500000"),
            ("x-ratelimit-resource", "core"),
        ]),
        body: br#"{"message":"Resource not accessible by personal access token","documentation_url":"https://docs.github.com/rest/pulls/pulls#update-a-pull-request","status":"403"}"#.to_vec(),
    })
}

/// GitHub's 403 to a personal access token without pull requests write
/// takes the issues route as the integration's does: the edit and the
/// close each send the same fields once by `issues.update`.
#[test]
fn the_personal_access_tokens_403_also_goes_once_by_the_issues_route() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write_by_token())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, NEW_TITLE, OLD_BODY, "open")),
        );
    assert_eq!(
        edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
        Ok("https://github.com/acme/widget/pull/8".to_string())
    );
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.update", "issues.update"]
    );
    assert_eq!(
        fake.of("issues.update")[0].body,
        fake.of("pulls.update")[0].body
    );
    only_the_instances_routes(&m, &fake);
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write_by_token())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed")),
        );
    assert_eq!(close(&m, &mut fake, "8"), Ok(()));
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.update", "issues.update"]
    );
    assert_eq!(
        json(fake.of("issues.update")[0]),
        serde_json::json!({ "state": "closed" })
    );
    only_the_instances_routes(&m, &fake);
}

/// The words of no permission beside a sign of a limit are a limit, as
/// they were before the issues route: a 403 with
/// `x-ratelimit-remaining: 0` or a `retry-after` is never the issues
/// route's. With a time it reads, it is the writes pool spent until
/// then; with none, a write that may have landed, settled by one read
/// of the change, which finds it as it was.
#[test]
fn the_words_of_no_permission_beside_a_limit_are_the_limit_and_take_no_other_route() {
    let m = mapping();
    // The `date` of the answer and its second, the wait counted from it.
    const DATE: (&str, &str) = ("date", "Sun, 20 Dec 2026 16:08:19 GMT");
    const SENT: i64 = 1_797_782_899;
    let words = br#"{"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/pulls/pulls#update-a-pull-request","status":"403"}"#;
    let spent = |at: i64| -> Result<(), Outcome> {
        Err(Outcome::Spent {
            pool: Pool::Writes,
            until: At::new(at),
        })
    };
    for (headers, want, settled) in [
        (
            vec![
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "1797500000"),
            ],
            spent(1_797_500_000),
            false,
        ),
        (
            vec![
                ("x-ratelimit-remaining", "4999"),
                ("x-ratelimit-reset", "1797500000"),
                ("retry-after", "60"),
                DATE,
            ],
            spent(SENT + 60),
            false,
        ),
        (
            vec![("x-ratelimit-remaining", "0")],
            Err(maybe(Passing::Server)),
            true,
        ),
        (
            vec![
                ("x-ratelimit-remaining", "4999"),
                ("x-ratelimit-reset", "1797500000"),
                ("retry-after", "60"),
            ],
            Err(maybe(Passing::Server)),
            true,
        ),
    ] {
        let limited = Ok(Answer {
            status: 403,
            headers: pairs(&headers),
            body: words.to_vec(),
        });
        let ops: &[&str] = if settled {
            &["pulls.get", "pulls.update", "pulls.get"]
        } else {
            &["pulls.get", "pulls.update"]
        };
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", limited.clone())
            .on(
                "issues.update",
                bytes(200, issue_of_pull(8, NEW_TITLE, OLD_BODY, "open")),
            );
        assert_eq!(
            edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
            want.clone().map(|()| String::new()),
            "{headers:?}"
        );
        assert_eq!(fake.operations(), ops, "{headers:?}");
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", limited)
            .on(
                "issues.update",
                bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed")),
            );
        assert_eq!(close(&m, &mut fake, "8"), want, "{headers:?}");
        assert_eq!(fake.operations(), ops, "{headers:?}");
    }
}

/// The issues route's answer of the right number that names a page of
/// another repository, by its own `html_url`, by its pull request's, or
/// by both, is `Unread(Inconsistent)` and never taken as held, for the
/// edit and the close alike. Nothing is sent again. Its issue link of
/// the same repository and number is held.
#[test]
fn the_issues_routes_answer_of_another_repository_is_never_held() {
    let m = mapping();
    let elsewhere = "https://github.com/other/widget/pull/8";
    type Change = fn(&mut serde_json::Map<String, Value>, &str);
    let own: Change = |issue, at| {
        issue.insert("html_url".to_string(), Value::from(at));
    };
    let pull: Change = |issue, at| {
        issue["pull_request"]["html_url"] = Value::from(at);
    };
    let both: Change = |issue, at| {
        issue.insert("html_url".to_string(), Value::from(at));
        issue["pull_request"]["html_url"] = Value::from(at);
    };
    for (name, change) in [("own", own), ("pull", pull), ("both", both)] {
        let answered = changed(issue_of_pull(8, NEW_TITLE, OLD_BODY, "open"), |issue| {
            change(issue, elsewhere);
        });
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", no_pull_write())
            .on("issues.update", bytes(200, answered));
        assert_eq!(
            edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
            Err(INCONSISTENT),
            "{name}"
        );
        assert_eq!(
            fake.operations(),
            ["pulls.get", "pulls.update", "issues.update"],
            "{name}"
        );
        let answered = changed(issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed"), |issue| {
            change(issue, elsewhere);
        });
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", no_pull_write())
            .on("issues.update", bytes(200, answered));
        assert_eq!(close(&m, &mut fake, "8"), Err(INCONSISTENT), "{name}");
        assert_eq!(
            fake.operations(),
            ["pulls.get", "pulls.update", "issues.update"],
            "{name}"
        );
    }
    // The issue link of the same repository and number names the same
    // change, and is held.
    let answered = changed(issue_of_pull(8, NEW_TITLE, OLD_BODY, "open"), |issue| {
        own(issue, "https://github.com/acme/widget/issues/8");
    });
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on("issues.update", bytes(200, answered));
    assert_eq!(
        edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers()),
        Ok("https://github.com/acme/widget/pull/8".to_string())
    );
}

// ------------------------------------------------------------ the merge

/// A merge reads the change, then one `PUT` of `pulls.merge` gives the
/// head and the way, and its `merged` true answers
/// (code_host_writes.rs:739-806, `merge_of`).
#[test]
fn a_merge_reads_the_change_then_puts_the_head_and_the_way() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.merge", answer(200, "merge-8-done.json"));
    merge(&m, &mut fake, "8", AT, wit::MergeHow::Squash).expect("merged");
    assert_eq!(fake.operations(), ["pulls.get", "pulls.merge"]);
    let put = fake.of("pulls.merge")[0];
    assert_eq!(put.method, "PUT");
    assert_eq!(put.path, "/repos/{owner}/{repo}/pulls/{no}/merge");
    assert_eq!(put.args, pairs(&[("no", "8")]));
    assert_eq!(
        json(put),
        serde_json::json!({ "sha": AT, "merge_method": "squash" })
    );
    only_the_instances_routes(&m, &fake);
    for (how, word) in [
        (wit::MergeHow::Merge, "merge"),
        (wit::MergeHow::Rebase, "rebase"),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.merge", answer(200, "merge-8-done.json"));
        merge(&m, &mut fake, "8", AT, how).expect("merged");
        assert_eq!(json(fake.of("pulls.merge")[0])["merge_method"], word);
    }
}

/// The read before the `PUT` holds the race: merged at that head is a
/// merge that landed; merged at another or closed is
/// `Refused(NotMergeable)`; a head moved since is `Conflict(HeadMoved)`;
/// a draft and a change the site will not merge are
/// `Refused(NotMergeable)`; an unknown way is `Refused(Invalid)`; a
/// head that is no commit word is `Refused(Invalid)`. None of these
/// asks anything (merge_of:745-776; the wit: an unknown way never
/// reaches a request). The site's default way is refused, if at all, by
/// the read it must make: below.
#[test]
fn what_a_merge_refuses_before_asking_is_refused_by_the_read_or_the_words() {
    let m = mapping();
    let reading = |pull: &str| {
        Fake::new(&m)
            .on("pulls.get", answer(200, pull))
            .on("pulls.merge", answer(200, "merge-8-done.json"))
    };
    let mut fake = reading("pull-8-merged.json");
    assert_eq!(merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge), Ok(()));
    assert_eq!(
        fake.writes(),
        0,
        "a merge at the head is done with nothing sent"
    );
    let at_other = "b".repeat(40);
    let mut fake = reading("pull-8-merged.json");
    assert_eq!(
        merge(&m, &mut fake, "8", &at_other, wit::MergeHow::Merge),
        Err(Outcome::Refused(Refusal::NotMergeable))
    );
    assert_eq!(fake.operations(), ["pulls.get"], "the read alone");
    let mut fake = reading("pull-8-closed.json");
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Refused(Refusal::NotMergeable))
    );
    assert_eq!(fake.operations(), ["pulls.get"], "the read alone");
    let mut fake = reading("pull-8-head-moved.json");
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Conflict(Lost::HeadMoved)),
        "the head moved since the call was made"
    );
    assert_eq!(fake.operations(), ["pulls.get"], "the read alone");
    let mut fake = reading("pull-8-draft.json");
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Refused(Refusal::NotMergeable))
    );
    assert_eq!(fake.operations(), ["pulls.get"], "the read alone");
    let mut fake = reading("pull-8-mergeable-false.json");
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Refused(Refusal::NotMergeable)),
        "what GitHub answers 405 for, the read says before the send"
    );
    assert_eq!(fake.operations(), ["pulls.get"], "the read alone");
    let mut fake = reading("pull-8-open.json");
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Unknown),
        Err(INVALID),
        "an unknown way is no way at all"
    );
    assert!(fake.asked.is_empty(), "Unknown");
    for head in [
        "a".repeat(39),
        "a".repeat(41),
        "z".repeat(40),
        String::new(),
    ] {
        let mut fake = reading("pull-8-open.json");
        assert_eq!(
            merge(&m, &mut fake, "8", &head, wit::MergeHow::Merge),
            Err(INVALID),
            "{head:?}"
        );
        assert!(fake.asked.is_empty(), "{head:?}");
    }
}

/// The project's own default way is `Refused(Unsupported)` before any
/// request: GitHub's REST answer of a pull request names no such way, it
/// stands in GraphQL alone, where no document of the plugin asks it. The
/// same change merges by a way the call names, so no way is guessed.
#[test]
fn a_merge_by_the_sites_default_way_is_refused_unasked() {
    let m = mapping();
    for pull in ["pull-8-open.json", "pull-8-merged.json"] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, pull))
            .on("pulls.merge", answer(200, "merge-8-done.json"));
        assert_eq!(
            merge(&m, &mut fake, "8", AT, wit::MergeHow::Site),
            Err(Outcome::Refused(Refusal::Unsupported)),
            "{pull}"
        );
        assert!(fake.asked.is_empty(), "{pull}: a request went out");
        assert_eq!(merge(&m, &mut fake, "8", AT, wit::MergeHow::Squash), Ok(()));
    }
}

/// The `PUT` itself: a 409 is the race GitHub answers the same way the
/// read did, `Conflict(HeadMoved)`; a 2xx that says it did not merge is
/// `Refused(NotMergeable)`; one that may have landed is settled by
/// exactly one read and never sent again (merge_of:782-805).
#[test]
fn a_merge_409_is_the_race_and_a_maybe_settles_by_one_read() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.merge", answer(409, "merge-8-head-moved.json"));
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Conflict(Lost::HeadMoved))
    );
    assert_eq!(fake.writes(), 1);
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.merge", answer(200, "merge-8-refused.json"));
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Refused(Refusal::NotMergeable))
    );
    // The settle read still open leaves the merge `sent: Maybe`: asked
    // again on the same call, the one write is not sent a second time
    // and the Maybe stands. (A settle read that itself failed is
    // covered by the comment law's twin: there the read before the
    // second send cannot stand either.)
    for (found, want, retry) in [
        (answer(200, "pull-8-merged.json"), Ok(()), false),
        (
            answer(200, "pull-8-open.json"),
            Err(maybe(Passing::Timeout)),
            true,
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout)), false),
    ] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.get", found.clone())
            .on("pulls.merge", timeout());
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["8".to_string(), AT.to_string()],
        );
        let no = "8".to_string();
        let head = AT.to_string();
        let got = writes_change::merge(&mut w, &no, &head, wit::MergeHow::Merge);
        assert_eq!(got, want, "{found:?}");
        if retry {
            let Err(stays) = &want else {
                unreachable!("a retry case is a Maybe")
            };
            assert_eq!(
                writes_change::merge(&mut w, &no, &head, wit::MergeHow::Merge),
                Err(stays.clone()),
                "{found:?}"
            );
        }
        assert_eq!(fake.writes(), 1, "{found:?}: sent again");
        only_the_instances_routes(&m, &fake);
    }
}

/// A merge that may have landed is done only where the settle read says
/// the change merged at the head asked: merged at another head is not the
/// merge asked, and stays `sent: Maybe` with nothing sent again and no
/// branch named. Both merges settle by the one body.
#[test]
fn a_merge_settled_at_another_head_is_not_the_merge_asked() {
    let m = mapping();
    let elsewhere = || {
        pull_with("pull-8-merged.json", |p| {
            p["head"]["sha"] = "b".repeat(40).into();
        })
    };
    let after = |found: Result<Answer, Error>| {
        Fake::new(&m)
            .on(
                "pulls.get",
                bytes(200, pull_with("pull-8-open.json", |_| {})),
            )
            .on("pulls.get", found)
            .on("pulls.merge", timeout())
    };
    let asked = ["pulls.get", "pulls.merge", "pulls.get"];
    let lost = Err(maybe(Passing::Timeout));
    let mut fake = after(bytes(200, elsewhere()));
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Squash),
        Err(maybe(Passing::Timeout))
    );
    assert_eq!(fake.operations(), asked);
    for drop_head in [false, true] {
        let named = drop_head.then(|| BRANCH.to_string());
        for (found, want) in [
            (bytes(200, elsewhere()), lost.clone()),
            (answer(200, "pull-8-open.json"), lost.clone()),
            (raw(200, "{}"), lost.clone()),
            // The settle read that fails itself tells nothing, and its own
            // failure is not the merge's answer.
            (raw(403, "{}"), lost.clone()),
            (raw(404, "{}"), lost.clone()),
            (raw(500, ""), lost.clone()),
            (Err(Error::Timeout(WorldSent::No)), lost.clone()),
            (answer(200, "pull-8-merged.json"), Ok(named)),
        ] {
            let mut fake = after(found);
            assert_eq!(
                merge_as(
                    &m,
                    &mut fake,
                    AT,
                    wit::MergeHow::Squash,
                    Some("S"),
                    drop_head
                ),
                want
            );
            assert_eq!(fake.operations(), asked);
        }
    }
}

/// Pull request 7 merged at the head asked of 8: another change's merge.
fn seven_merged() -> Result<Answer, Error> {
    bytes(
        200,
        pull_with("pull-7-open.json", |p| {
            p["state"] = "closed".into();
            p["merged"] = true.into();
        }),
    )
}

/// GitHub's 405 and 409 to the merge may answer a change that another call
/// merged at the head asked after the read before: one more read tells.
/// Merged at that head is done, its branch named or gone as when a merged
/// change is asked again; anything else leaves the refusal as GitHub gave
/// it. The `PUT` is never sent again.
#[test]
fn a_refused_merge_of_a_change_merged_meanwhile_is_done() {
    let m = mapping();
    let elsewhere = pull_with("pull-8-merged.json", |p| {
        p["head"]["sha"] = "b".repeat(40).into();
    });
    let stands = || {
        let object = serde_json::json!({ "type": "commit", "sha": "b".repeat(40) });
        raw(200, &serde_json::json!({ "object": object }).to_string())
    };
    for (put, refused) in [
        (
            answer(405, "merge-8-not-mergeable.json"),
            Outcome::Refused(Refusal::NotMergeable),
        ),
        (
            answer(409, "merge-8-head-moved.json"),
            Outcome::Conflict(Lost::HeadMoved),
        ),
    ] {
        let fake = |found: &Result<Answer, Error>, branch: Result<Answer, Error>| {
            Fake::new(&m)
                .on(
                    "pulls.get",
                    bytes(200, pull_with("pull-8-open.json", |_| {})),
                )
                .on("pulls.get", found.clone())
                .on("pulls.merge", put.clone())
                .on("git.ref.get", branch)
        };
        let squash = wit::MergeHow::Squash;
        let asked = ["pulls.get", "pulls.merge", "pulls.get"];
        let merged = answer(200, "pull-8-merged.json");

        let mut plain = fake(&merged, stands());
        assert_eq!(merge(&m, &mut plain, "8", AT, squash), Ok(()), "{put:?}");
        assert_eq!(plain.operations(), asked);
        let mut kept = fake(&merged, stands());
        assert_eq!(
            merge_as(&m, &mut kept, AT, squash, Some("S"), false),
            Ok(None),
            "{put:?}"
        );
        assert_eq!(kept.operations(), asked);
        for (branch, want) in [
            (stands(), Some(BRANCH.to_string())),
            (raw(500, ""), Some(BRANCH.to_string())),
            (raw(404, "{}"), None),
        ] {
            let mut fake = fake(&merged, branch.clone());
            assert_eq!(
                merge_as(&m, &mut fake, AT, squash, Some("S"), true),
                Ok(want),
                "{put:?} {branch:?}"
            );
            assert_eq!(
                fake.operations(),
                ["pulls.get", "pulls.merge", "pulls.get", "git.ref.get"]
            );
            only_the_instances_routes(&m, &fake);
        }

        for found in [
            answer(200, "pull-8-open.json"),
            answer(200, "pull-8-head-moved.json"),
            answer(200, "pull-8-closed.json"),
            bytes(200, elsewhere.clone()),
            seven_merged(),
            raw(200, "{}"),
            raw(403, "{}"),
            raw(404, "{}"),
            raw(500, ""),
            timeout(),
        ] {
            let mut plain = fake(&found, stands());
            assert_eq!(
                merge(&m, &mut plain, "8", AT, squash),
                Err(refused.clone()),
                "merge: {put:?} {found:?}"
            );
            assert_eq!(plain.operations(), asked);
            for drop_head in [false, true] {
                let mut fake = fake(&found, stands());
                assert_eq!(
                    merge_as(&m, &mut fake, AT, squash, None, drop_head),
                    Err(refused.clone()),
                    "merge-as: {drop_head} {put:?} {found:?}"
                );
                assert_eq!(fake.operations(), asked);
            }
        }
    }
}

/// A merge that was sent, and its answer lost or not readable, may be the
/// one that merged the change, into another branch than the caller named
/// too: the base may change between the read and the merge. Found merged
/// at the head into another base it is a write that may be made, `sent:
/// Maybe`, never a `Conflict`, which says that nothing was merged, and
/// never done. Merged into the base named, it is done. The `PUT` is sent
/// once and the change read once after it.
#[test]
fn a_merge_sent_and_found_in_another_base_may_be_made() {
    let m = mapping();
    let into = |name: &str, base: &'static str| {
        bytes(200, pull_with(name, |p| p["base"]["ref"] = base.into()))
    };
    let squash = wit::MergeHow::Squash;
    for (put, why) in [
        (timeout(), Passing::Timeout),
        (raw(500, ""), Passing::Server),
        (raw(502, "{}"), Passing::Server),
        // GitHub answered, and nobody can read what: it may say merged.
        (raw(200, "{}"), Passing::Server),
        (raw(200, "no JSON"), Passing::Server),
        (Err(Error::TooLarge), Passing::Server),
    ] {
        for drop_head in [false, true] {
            let named = drop_head.then(|| BRANCH.to_string());
            for (base, want) in [("develop", Err(maybe(why))), (BASE, Ok(named))] {
                let mut fake = Fake::new(&m)
                    .on("pulls.get", into("pull-8-open.json", BASE))
                    .on("pulls.get", into("pull-8-merged.json", base))
                    .on("pulls.merge", put.clone());
                assert_eq!(
                    merge_as(&m, &mut fake, AT, squash, Some("S"), drop_head),
                    want,
                    "{put:?} {base} {drop_head}"
                );
                assert_eq!(fake.operations(), ["pulls.get", "pulls.merge", "pulls.get"]);
                assert_eq!(fake.writes(), 1);
            }
        }
        // `merge` names no base: merged at the head is done.
        let mut plain = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.get", into("pull-8-merged.json", "develop"))
            .on("pulls.merge", put);
        assert_eq!(merge(&m, &mut plain, "8", AT, squash), Ok(()));
    }
}

/// GitHub's 405 and 409 to the merge say that this merge was not made. The
/// one read after them tells more where the caller named a base: a change
/// that merges into another branch now, open, or merged at the head by
/// another call, is `Conflict(Changed)`, and so is an open one whose head
/// moved as well. A head that moved alone, and a change closed or merged
/// at another head, stay as GitHub's own answer says it. What GitHub
/// refused is never a write that may be made.
#[test]
fn a_refused_merge_of_a_change_with_another_base_is_a_conflict() {
    let m = mapping();
    let not_mergeable = Outcome::Refused(Refusal::NotMergeable);
    let moved = Outcome::Conflict(Lost::HeadMoved);
    let changed = Outcome::Conflict(Lost::Changed);
    let squash = wit::MergeHow::Squash;
    let kept: OnPull = |_| {};
    let away: OnPull = |p| p["head"]["sha"] = "b".repeat(40).into();
    for (put, refused) in [
        (answer(405, "merge-8-not-mergeable.json"), &not_mergeable),
        (answer(409, "merge-8-head-moved.json"), &moved),
    ] {
        for (name, change, base, want) in [
            ("pull-8-open.json", kept, "develop", &changed),
            ("pull-8-merged.json", kept, "develop", &changed),
            ("pull-8-open.json", away, "develop", &changed),
            ("pull-8-open.json", away, BASE, refused),
            ("pull-8-open.json", kept, BASE, refused),
            ("pull-8-closed.json", kept, "develop", refused),
            ("pull-8-merged.json", away, "develop", refused),
            // An answer that names no base tells of none.
            ("pull-8-open.json", kept, "", refused),
            ("pull-8-merged.json", kept, "", refused),
        ] {
            let found = pull_with(name, |p| {
                change(p);
                p["base"]["ref"] = base.into();
            });
            let fake = || {
                Fake::new(&m)
                    .on(
                        "pulls.get",
                        bytes(200, pull_with("pull-8-open.json", |_| {})),
                    )
                    .on("pulls.get", bytes(200, found.clone()))
                    .on("pulls.merge", put.clone())
            };
            for drop_head in [false, true] {
                let mut fake = fake();
                assert_eq!(
                    merge_as(&m, &mut fake, AT, squash, None, drop_head),
                    Err(want.clone()),
                    "{put:?} {name} {base:?} {drop_head}"
                );
                assert_eq!(fake.operations(), ["pulls.get", "pulls.merge", "pulls.get"]);
            }
            // `merge` names no base, so nothing but a merge at the head
            // takes the place of the refusal.
            let landed = name == "pull-8-merged.json" && found_at_head(&found);
            assert_eq!(
                merge(&m, &mut fake(), "8", AT, squash),
                if landed { Ok(()) } else { Err(refused.clone()) }
            );
        }
    }
}

/// Whether the pull request of `answer` stands at the head asked.
fn found_at_head(answer: &[u8]) -> bool {
    let pull: Value = serde_json::from_slice(answer).expect("JSON");
    pull["head"]["sha"] == AT
}

/// An answer to the merge that does not read does not say whether it was
/// made: one read of the change tells. Merged at the head asked is
/// done, its branch named where the drop was asked; anything else leaves
/// the merge as unread as it was. The `PUT` is never sent again. An answer
/// that reads, and says the change is not merged, asks no such read.
#[test]
fn a_merge_whose_answer_does_not_read_is_settled_by_one_read() {
    let m = mapping();
    let elsewhere = pull_with("pull-8-merged.json", |p| {
        p["head"]["sha"] = "b".repeat(40).into();
    });
    for (put, unread) in [
        (raw(200, ""), MALFORMED),
        (raw(200, "no JSON"), MALFORMED),
        (raw(200, "{}"), MALFORMED),
        (raw(200, r#"{"merged":"true"}"#), MALFORMED),
        (raw(200, r#"{"merged":null}"#), MALFORMED),
        (raw(204, ""), MALFORMED),
        (Err(Error::TooLarge), Outcome::Unread(Unread::TooLarge)),
    ] {
        for (found, landed) in [
            (answer(200, "pull-8-merged.json"), true),
            (bytes(200, elsewhere.clone()), false),
            (answer(200, "pull-8-open.json"), false),
            (answer(200, "pull-8-closed.json"), false),
            (seven_merged(), false),
            (raw(200, "{}"), false),
            (raw(404, "{}"), false),
            (raw(500, ""), false),
            (timeout(), false),
        ] {
            let case = format!("{put:?} {found:?}");
            let fake = || {
                Fake::new(&m)
                    .on(
                        "pulls.get",
                        bytes(200, pull_with("pull-8-open.json", |_| {})),
                    )
                    .on("pulls.get", found.clone())
                    .on("pulls.merge", put.clone())
            };
            let asked = ["pulls.get", "pulls.merge", "pulls.get"];
            let mut plain = fake();
            assert_eq!(
                merge(&m, &mut plain, "8", AT, wit::MergeHow::Squash),
                if landed { Ok(()) } else { Err(unread.clone()) },
                "merge: {case}"
            );
            assert_eq!(plain.operations(), asked, "merge: {case}");
            for drop_head in [false, true] {
                let mut fake = fake();
                let named = drop_head.then(|| BRANCH.to_string());
                assert_eq!(
                    merge_as(
                        &m,
                        &mut fake,
                        AT,
                        wit::MergeHow::Squash,
                        Some("S"),
                        drop_head
                    ),
                    if landed {
                        Ok(named)
                    } else {
                        Err(unread.clone())
                    },
                    "merge-as: {drop_head} {case}"
                );
                assert_eq!(fake.operations(), asked, "merge-as: {drop_head} {case}");
                only_the_instances_routes(&m, &fake);
            }
        }
    }
}

/// A merge with a subject is `merge`'s one `PUT` at the head, the subject
/// its `commit_title` byte for byte and no `commit_message`; with none it
/// is `merge`'s very request. It names no branch.
#[test]
fn a_merge_with_a_subject_puts_it_as_the_commits_title() {
    let m = mapping();
    let ready = || {
        Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.merge", answer(200, "merge-8-done.json"))
    };
    for subject in [
        "Land the \"work\" (#8), \u{e4}\u{4e16}",
        // An outer space is the caller's own: sent, never cut in silence.
        " Land the work",
        "Land the work  ",
        "\u{a0}Land the work\u{3000}",
        // Beside the marks that are refused, and none of them.
        "a\u{200d}b\u{2010}c\u{202f}d\u{2065}e\u{206a}f~\u{a0}",
        // Right to left letters turn no direction by a mark.
        "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
    ] {
        for (how, word) in [
            (wit::MergeHow::Merge, "merge"),
            (wit::MergeHow::Squash, "squash"),
        ] {
            let mut fake = ready();
            assert_eq!(
                merge_as(&m, &mut fake, AT, how, Some(subject), false),
                Ok(None),
                "{subject:?}"
            );
            assert_eq!(fake.operations(), ["pulls.get", "pulls.merge"]);
            let put = fake.of("pulls.merge")[0];
            assert_eq!(put.args, pairs(&[("no", "8")]));
            assert_eq!(
                json(put),
                serde_json::json!({ "sha": AT, "merge_method": word, "commit_title": subject })
            );
            only_the_instances_routes(&m, &fake);
        }
    }
    for how in [
        wit::MergeHow::Merge,
        wit::MergeHow::Squash,
        wit::MergeHow::Rebase,
    ] {
        let (mut plain, mut none) = (ready(), ready());
        assert_eq!(merge(&m, &mut plain, "8", AT, how), Ok(()));
        assert_eq!(merge_as(&m, &mut none, AT, how, None, false), Ok(None));
        assert_eq!(format!("{:?}", none.asked), format!("{:?}", plain.asked));
    }
}

/// What a merge-as refuses of its words reaches no request, and the first
/// refusal of its order wins where a call has more than one fault: the
/// unknown way, the rebase with a subject, the subject that is no line,
/// and then `merge`'s own. The drop of the head changes none of them.
#[test]
fn what_a_merge_as_refuses_of_its_words_is_refused_unasked_and_in_order() {
    let m = mapping();
    let unsupported = Outcome::Refused(Refusal::Unsupported);
    let (merge_way, squash, rebase, site, unknown) = (
        wit::MergeHow::Merge,
        wit::MergeHow::Squash,
        wit::MergeHow::Rebase,
        wit::MergeHow::Site,
        wit::MergeHow::Unknown,
    );
    let mut cases = vec![
        // One fault alone.
        (AT, unknown, None, INVALID),
        (AT, rebase, Some("S"), unsupported.clone()),
        (AT, site, None, unsupported.clone()),
        (AT, site, Some("S"), unsupported.clone()),
        ("short", squash, Some("S"), INVALID),
        // The unknown way before every other fault.
        (AT, unknown, Some(""), INVALID),
        // A subject on a rebase before the subject's own fault.
        (AT, rebase, Some(""), unsupported.clone()),
        (AT, rebase, Some("a\nb"), unsupported.clone()),
        // The subject's fault before the site's way.
        (AT, site, Some(""), INVALID),
        // The site's way before the head's word, as `merge` has it.
        ("short", site, None, unsupported),
    ];
    for bad in [
        "",
        " ",
        "\t",
        "a\nb",
        "a\n",
        "\na",
        "a\rb",
        "a\r\nb",
        "a\u{b}b",
        "a\u{c}b",
        "a\u{85}b",
        "a\u{2028}b",
        "a\u{2029}b",
    ] {
        cases.push((AT, merge_way, Some(bad), INVALID));
        cases.push((AT, squash, Some(bad), INVALID));
    }
    // Every control character, and every mark that turns the direction,
    // at the start, inside and at the end.
    let marked: Vec<String> = ('\0'..='\u{1f}')
        .chain('\u{7f}'..='\u{9f}')
        .chain(['\u{61c}'])
        .chain('\u{200e}'..='\u{200f}')
        .chain('\u{202a}'..='\u{202e}')
        .chain('\u{2066}'..='\u{2069}')
        .flat_map(|c| [format!("{c}ab"), format!("a{c}b"), format!("ab{c}")])
        .collect();
    for bad in &marked {
        cases.push((AT, squash, Some(bad), INVALID));
    }
    for pull in ["pull-8-open.json", "pull-8-merged.json"] {
        for drop_head in [false, true] {
            for (head, how, subject, want) in &cases {
                let mut fake = Fake::new(&m)
                    .on("pulls.get", bytes(200, pull_with(pull, |_| {})))
                    .on("pulls.merge", answer(200, "merge-8-done.json"));
                let case = format!("{pull} {head} {how:?} {subject:?} {drop_head}");
                assert_eq!(
                    merge_as(&m, &mut fake, head, *how, *subject, drop_head),
                    Err(want.clone()),
                    "{case}"
                );
                assert!(fake.asked.is_empty(), "{case}: a request went out");
            }
        }
    }
}

/// `merge-as` keeps every refusal of `merge`: the read before the `PUT`
/// and the `PUT`'s own refusals give both the same outcome and the same
/// requests, with a subject or none, and with the drop of the head or
/// not. No refusal names a branch, and nothing is ever deleted.
#[test]
fn a_merge_as_answers_as_the_merge_does() {
    let m = mapping();
    let not_mergeable = Outcome::Refused(Refusal::NotMergeable);
    let moved = Outcome::Conflict(Lost::HeadMoved);
    let read = |name: &str| bytes(200, pull_with(name, |_| {}));
    let done = || answer(200, "merge-8-done.json");
    let open = || read("pull-8-open.json");
    for (pull, put, requests, want) in [
        (read("pull-8-closed.json"), done(), 1, not_mergeable.clone()),
        (read("pull-8-head-moved.json"), done(), 1, moved.clone()),
        (read("pull-8-draft.json"), done(), 1, not_mergeable.clone()),
        (
            read("pull-8-mergeable-false.json"),
            done(),
            1,
            not_mergeable.clone(),
        ),
        (
            bytes(
                200,
                pull_with("pull-8-merged.json", |p| {
                    p["head"]["sha"] = "b".repeat(40).into();
                }),
            ),
            done(),
            1,
            not_mergeable.clone(),
        ),
        (raw(404, "{}"), done(), 1, Outcome::NotFound),
        (raw(200, "{}"), done(), 1, MALFORMED),
        // Pull request 7 answered for 8.
        (
            read("pull-7-open.json"),
            done(),
            1,
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            open(),
            answer(200, "merge-8-refused.json"),
            2,
            not_mergeable.clone(),
        ),
        (open(), raw(403, "{}"), 2, Outcome::Forbidden),
        (open(), raw(404, "{}"), 2, Outcome::NotFound),
        (open(), raw(422, "{}"), 2, INVALID),
        // Each of these leaves one read of the change, which finds it
        // open still.
        (open(), answer(409, "merge-8-head-moved.json"), 3, moved),
        (
            open(),
            answer(405, "merge-8-not-mergeable.json"),
            3,
            not_mergeable,
        ),
        (open(), raw(500, ""), 3, maybe(Passing::Server)),
        (open(), raw(503, "{}"), 3, maybe(Passing::Server)),
        (open(), raw(200, "{}"), 3, MALFORMED),
    ] {
        let fake = || {
            Fake::new(&m)
                .on("pulls.get", pull.clone())
                .on("pulls.merge", put.clone())
        };
        let mut plain = fake();
        assert_eq!(
            merge(&m, &mut plain, "8", AT, wit::MergeHow::Squash),
            Err(want.clone()),
            "merge: {pull:?} {put:?}"
        );
        assert_eq!(plain.asked.len(), requests, "{pull:?} {put:?}");
        for subject in [None, Some("Land the work")] {
            for drop_head in [false, true] {
                let mut fake = fake();
                assert_eq!(
                    merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, subject, drop_head),
                    Err(want.clone()),
                    "merge-as: {subject:?} {drop_head} {pull:?} {put:?}"
                );
                assert_eq!(fake.operations(), plain.operations());
            }
        }
    }
}

/// `merge-as` into another branch than the change merges into, open or
/// merged at the head, is `Conflict(Changed)` after the one read: nothing
/// is merged and nothing looked up, with the drop of the head and without.
/// The head is compared first, and the base before the draft and the
/// site's word that it cannot merge. A branch's name in another case is
/// another branch. An answer that names no base cannot be held to one.
/// `merge` names no base and is held to none.
#[test]
fn a_merge_as_into_another_base_is_a_conflict() {
    let m = mapping();
    let changed = Outcome::Conflict(Lost::Changed);
    let not_mergeable = Outcome::Refused(Refusal::NotMergeable);
    let other = |p: &mut Value| p["base"]["ref"] = "develop".into();
    let away = |p: &mut Value| {
        p["base"]["ref"] = "develop".into();
        p["head"]["sha"] = "b".repeat(40).into();
    };
    let unnamed = |p: &mut Value| p["base"]["ref"] = Value::Null;
    let empty = |p: &mut Value| p["base"]["ref"] = "".into();
    let shout = |p: &mut Value| p["base"]["ref"] = "Main".into();
    let cases: [(&str, OnPull, Outcome); 12] = [
        ("pull-8-open.json", other, changed.clone()),
        ("pull-8-merged.json", other, changed.clone()),
        ("pull-8-open.json", shout, changed.clone()),
        ("pull-8-draft.json", other, changed.clone()),
        ("pull-8-mergeable-false.json", other, changed),
        ("pull-8-open.json", away, Outcome::Conflict(Lost::HeadMoved)),
        ("pull-8-merged.json", away, not_mergeable.clone()),
        ("pull-8-closed.json", other, not_mergeable),
        ("pull-8-open.json", unnamed, MALFORMED),
        ("pull-8-merged.json", unnamed, MALFORMED),
        ("pull-8-open.json", empty, MALFORMED),
        ("pull-8-merged.json", empty, MALFORMED),
    ];
    for (pull, change, want) in cases {
        for drop_head in [false, true] {
            let mut fake = Fake::new(&m)
                .on("pulls.get", bytes(200, pull_with(pull, change)))
                .on("pulls.merge", answer(200, "merge-8-done.json"));
            assert_eq!(
                merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, None, drop_head),
                Err(want.clone()),
                "{pull} {drop_head}"
            );
            assert_eq!(fake.operations(), ["pulls.get"], "{pull} {drop_head}");
        }
    }
    for change in [other as OnPull, unnamed] {
        let mut fake = Fake::new(&m)
            .on(
                "pulls.get",
                bytes(200, pull_with("pull-8-open.json", change)),
            )
            .on("pulls.merge", answer(200, "merge-8-done.json"));
        let merged = merge(&m, &mut fake, "8", AT, wit::MergeHow::Squash);
        assert_eq!(merged, Ok(()));
    }
    // Named the branch it does merge into, it merges, and no request
    // carries the name.
    let mut fake = Fake::new(&m)
        .on(
            "pulls.get",
            bytes(200, pull_with("pull-8-open.json", other)),
        )
        .on("pulls.merge", answer(200, "merge-8-done.json"));
    let squash = wit::MergeHow::Squash;
    let merged = merge_into(&m, &mut fake, AT, "develop", squash, None, false);
    assert_eq!(merged, Ok(None));
    assert_eq!(
        json(fake.of("pulls.merge")[0]),
        serde_json::json!({ "sha": AT, "merge_method": "squash" })
    );
}

/// Asked to drop the head, a merge merges, deletes nothing and names the
/// change's branch, with no request after the `PUT`: whatever would fail
/// there cannot turn the merge into an error.
#[test]
fn a_merge_that_drops_the_head_deletes_nothing_and_names_the_branch() {
    let m = mapping();
    for (how, subject) in [
        (wit::MergeHow::Merge, None),
        (wit::MergeHow::Squash, Some("Land the work")),
        (wit::MergeHow::Rebase, None),
    ] {
        let mut fake = Fake::new(&m)
            .on(
                "pulls.get",
                bytes(200, pull_with("pull-8-open.json", |_| {})),
            )
            .on("pulls.merge", answer(200, "merge-8-done.json"));
        assert_eq!(
            merge_as(&m, &mut fake, AT, how, subject, true),
            Ok(Some(BRANCH.to_string()))
        );
        assert_eq!(fake.operations(), ["pulls.get", "pulls.merge"]);
        assert!(fake.asked.iter().all(|(_, r)| r.method != "DELETE"));
        only_the_instances_routes(&m, &fake);
    }
}

/// A second call on a change merged at the head merges nothing and is
/// done. Asked to drop the head it reads the branch once: none only where
/// GitHub says it holds no such ref, and the branch by name on every
/// other answer, a failure of the read among them. Not asked, it reads
/// nothing more and names none.
#[test]
fn a_second_call_names_the_branch_unless_it_is_gone() {
    let m = mapping();
    let again = |found: Result<Answer, Error>| {
        Fake::new(&m)
            .on(
                "pulls.get",
                bytes(200, pull_with("pull-8-merged.json", |_| {})),
            )
            .on("git.ref.get", found)
            .on("pulls.merge", answer(200, "merge-8-done.json"))
    };
    let stands = |sha: &str| {
        let body = serde_json::json!({
            "ref": format!("refs/heads/{BRANCH}"),
            "object": { "type": "commit", "sha": sha }
        });
        raw(200, &body.to_string())
    };
    let named = Some(BRANCH.to_string());
    for (found, want) in [
        (raw(404, r#"{"message":"Not Found"}"#), None),
        (stands(AT), named.clone()),
        // Moved past the head: it still stands.
        (stands(&"b".repeat(40)), named.clone()),
        (raw(200, "{}"), named.clone()),
        (raw(200, "no JSON"), named.clone()),
        (raw(301, "{}"), named.clone()),
        (raw(401, "{}"), named.clone()),
        (raw(403, "{}"), named.clone()),
        (raw(409, "{}"), named.clone()),
        (raw(429, "{}"), named.clone()),
        (raw(500, ""), named.clone()),
        (timeout(), named.clone()),
        (
            Err(Error::Refused(github_adapter::transport::Rule::Route)),
            named,
        ),
    ] {
        for subject in [None, Some("Land the work")] {
            let mut fake = again(found.clone());
            assert_eq!(
                merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, subject, true),
                Ok(want.clone()),
                "{found:?}"
            );
            assert_eq!(fake.operations(), ["pulls.get", "git.ref.get"]);
            assert_eq!(
                fake.of("git.ref.get")[0].args,
                pairs(&[("ref", "heads/tehas/issue-7")])
            );
            only_the_instances_routes(&m, &fake);
        }
        let mut fake = again(found);
        assert_eq!(
            merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, None, false),
            Ok(None)
        );
        assert_eq!(fake.operations(), ["pulls.get"]);
    }
}

/// A branch that may not be dropped refuses the merge after the one read,
/// with nothing merged, whether the change is open, merged, closed or
/// moved: a
/// head in another project, a fork's branch of our branch's name and a
/// repository that is gone among them, and the project's default branch,
/// are `Refused(Invalid)`. An answer that does not say is
/// `Unread(Malformed)`. The same changes merge where no drop is asked.
#[test]
fn a_branch_that_may_not_be_dropped_refuses_the_merge() {
    let m = mapping();
    let cases: [(OnPull, Outcome); 8] = [
        (
            |p| p["head"]["repo"]["full_name"] = "someone/widget".into(),
            INVALID,
        ),
        (
            |p| p["head"]["repo"]["full_name"] = "acme/widget2".into(),
            INVALID,
        ),
        (|p| p["head"]["repo"] = Value::Null, INVALID),
        (|p| p["head"]["ref"] = "main".into(), INVALID),
        (
            |p| p["base"]["repo"]["default_branch"] = Value::Null,
            MALFORMED,
        ),
        (
            |p| p["base"]["repo"]["default_branch"] = "".into(),
            MALFORMED,
        ),
        (|p| p["head"]["repo"] = serde_json::json!({}), MALFORMED),
        (|p| p["head"]["ref"] = Value::Null, MALFORMED),
    ];
    for (change, want) in cases {
        for pull in [
            "pull-8-open.json",
            "pull-8-merged.json",
            "pull-8-closed.json",
            "pull-8-head-moved.json",
        ] {
            let mut fake = Fake::new(&m)
                .on("pulls.get", bytes(200, pull_with(pull, change)))
                .on("pulls.merge", answer(200, "merge-8-done.json"));
            assert_eq!(
                merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, None, true),
                Err(want.clone()),
                "{pull}"
            );
            assert_eq!(fake.operations(), ["pulls.get"], "{pull}");
        }
        let mut fake = Fake::new(&m)
            .on(
                "pulls.get",
                bytes(200, pull_with("pull-8-open.json", change)),
            )
            .on("pulls.merge", answer(200, "merge-8-done.json"));
        assert_eq!(
            merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, None, false),
            Ok(None)
        );
        assert_eq!(fake.operations(), ["pulls.get", "pulls.merge"]);
    }
    // The project's own name in another case is the project; a branch's
    // name in another case is another branch, so `Main` beside the default
    // branch `main` may be dropped.
    let own: [(OnPull, &str); 2] = [
        (
            |p| p["head"]["repo"]["full_name"] = "Acme/Widget".into(),
            BRANCH,
        ),
        (|p| p["head"]["ref"] = "Main".into(), "Main"),
    ];
    for (change, branch) in own {
        let mut fake = Fake::new(&m)
            .on(
                "pulls.get",
                bytes(200, pull_with("pull-8-open.json", change)),
            )
            .on("pulls.merge", answer(200, "merge-8-done.json"));
        assert_eq!(
            merge_as(&m, &mut fake, AT, wit::MergeHow::Squash, None, true),
            Ok(Some(branch.to_string()))
        );
    }
}

/// The `PUT`'s 405 is the site's own refusal to merge the change: the
/// answer the read before the send gives for a change it says it
/// cannot merge, `Refused(NotMergeable)`, with the one `PUT` asked and no
/// second send (merge_of:782-805, the 405 arm: the status the source
/// answers beside the 409 race). The one read after it finds the change
/// open still.
#[test]
fn a_merge_405_is_refused_not_mergeable_where_the_change_is_open_still() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.merge", answer(405, "merge-8-not-mergeable.json"));
    assert_eq!(
        merge(&m, &mut fake, "8", AT, wit::MergeHow::Merge),
        Err(Outcome::Refused(Refusal::NotMergeable))
    );
    assert_eq!(
        fake.operations(),
        ["pulls.get", "pulls.merge", "pulls.get"],
        "the refusal is looked up once"
    );
    assert_eq!(fake.writes(), 1, "the merge is not sent again");
    only_the_instances_routes(&m, &fake);
}

// --------------------------------------------------------------- the tag

/// A tag reads the tag: no ref is one `POST` of `git.create_ref` making
/// `refs/tags/<name>` at the commit, whose answer is held to that commit
/// (code_host_writes.rs:808-848, `tag_of`).
#[test]
fn a_tag_reads_the_tag_then_makes_the_ref() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("git.get_ref", raw(404, "{}"))
        .on("git.create_ref", answer(201, "refs-created-v1.json"));
    tag(&m, &mut fake, "v1", AT).expect("tagged");
    assert_eq!(fake.operations(), ["git.get_ref", "git.create_ref"]);
    let read = fake.of("git.get_ref")[0];
    assert_eq!(read.path, "/repos/{owner}/{repo}/git/ref/tags/{name}");
    assert_eq!(read.args, pairs(&[("name", "v1")]));
    let post = fake.of("git.create_ref")[0];
    assert_eq!(post.method, "POST");
    assert_eq!(post.path, "/repos/{owner}/{repo}/git/refs");
    assert!(post.args.is_empty());
    assert_eq!(
        json(post),
        serde_json::json!({ "ref": "refs/tags/v1", "sha": AT })
    );
    only_the_instances_routes(&m, &fake);
}

/// The tag read first: the commit it names is done with nothing sent;
/// another commit is `Conflict(Elsewhere)`; a ref of another name in
/// the answer is `Unread(Inconsistent)`; a name that is no tag and a
/// commit that is no word are `Refused(Invalid)` before any request
/// (tag_of:810-830).
#[test]
fn a_tag_holds_its_ref_and_refuses_bad_words_before_asking() {
    let m = mapping();
    let mut fake = Fake::new(&m).on("git.get_ref", answer(200, "git-ref-v1.json"));
    assert_eq!(tag(&m, &mut fake, "v1", AT), Ok(()));
    assert_eq!(fake.writes(), 0);
    let mut fake = Fake::new(&m).on("git.get_ref", answer(200, "git-ref-v1-other.json"));
    assert_eq!(
        tag(&m, &mut fake, "v1", AT),
        Err(Outcome::Conflict(Lost::Elsewhere))
    );
    assert_eq!(fake.writes(), 0);
    for name in ["a/b", "", "a b", "../x"] {
        let mut fake = Fake::new(&m)
            .on("git.get_ref", raw(404, "{}"))
            .on("git.create_ref", answer(201, "refs-created-v1.json"));
        assert_eq!(tag(&m, &mut fake, name, AT), Err(INVALID), "{name:?}");
        assert!(fake.asked.is_empty(), "{name:?}");
    }
    for at in ["a".repeat(39), "a".repeat(41), "g".repeat(40)] {
        let mut fake = Fake::new(&m)
            .on("git.get_ref", raw(404, "{}"))
            .on("git.create_ref", answer(201, "refs-created-v1.json"));
        assert_eq!(tag(&m, &mut fake, "v1", &at), Err(INVALID), "{at}");
        assert!(fake.asked.is_empty(), "{at}");
    }
}

/// The `POST` itself: a 422 of GitHub's `Object does not exist` words is
/// `NotFound`, its 422 of other words no ref made; an answer made at
/// another commit is `Unread(Inconsistent)`; one that may have landed is
/// settled by exactly one read of the tag and never sent again
/// (tag_of:832-847).
#[test]
fn a_tag_422_of_no_object_is_not_found_and_a_maybe_settles_by_one_read() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on("git.get_ref", raw(404, "{}"))
        .on("git.create_ref", answer(422, "refs-create-422.json"));
    assert_eq!(tag(&m, &mut fake, "v1", AT), Err(Outcome::NotFound));
    assert_eq!(fake.writes(), 1);
    let mut fake = Fake::new(&m).on("git.get_ref", raw(404, "{}")).on(
        "git.create_ref",
        raw(422, r#"{"message":"Reference already exists"}"#),
    );
    assert_eq!(
        tag(&m, &mut fake, "v1", AT),
        Err(Outcome::Unread(Unread::Malformed))
    );
    let other = bytes(
        201,
        edited("refs-created-v1.json", &[(AT, &"b".repeat(40))]),
    );
    let mut fake = Fake::new(&m)
        .on("git.get_ref", raw(404, "{}"))
        .on("git.create_ref", other);
    assert_eq!(
        tag(&m, &mut fake, "v1", AT),
        Err(Outcome::Unread(Unread::Inconsistent))
    );
    // A settle read still finding no ref leaves the tag `sent: Maybe`:
    // asked again on the same call, the one `POST` is not sent a second
    // time and the Maybe stands. (A settle read finding the ref at
    // another commit is the same Maybe; its second read would speak
    // over the standing one, as the comment law's twin holds.)
    for (found, want, retry) in [
        (answer(200, "git-ref-v1.json"), Ok(()), false),
        (
            answer(200, "git-ref-v1-other.json"),
            Err(maybe(Passing::Timeout)),
            false,
        ),
        (raw(404, "{}"), Err(maybe(Passing::Timeout)), true),
    ] {
        let mut fake = Fake::new(&m)
            .on("git.get_ref", raw(404, "{}"))
            .on("git.get_ref", found.clone())
            .on("git.create_ref", timeout());
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["v1".to_string(), AT.to_string()],
        );
        let name = "v1".to_string();
        let at = AT.to_string();
        let got = writes_change::tag(&mut w, &name, &at);
        assert_eq!(got, want, "{found:?}");
        if retry {
            let Err(stays) = &want else {
                unreachable!("a retry case is a Maybe")
            };
            assert_eq!(
                writes_change::tag(&mut w, &name, &at),
                Err(stays.clone()),
                "{found:?}"
            );
        }
        assert_eq!(fake.writes(), 1, "{found:?}: sent again");
        // The settle read, plus the one read the retried call makes
        // before the standing Maybe stops its send.
        assert_eq!(
            fake.of("git.get_ref").len(),
            2 + usize::from(retry),
            "{found:?}"
        );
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
    for (title, body) in [(Some("A new title"), None), (None, Some("A new body."))] {
        let mut fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pull-8-open.json"))
            .on("pulls.update", answer(200, "pull-8-edited.json"));
        let _ = edit(
            &m,
            &mut fake,
            "8",
            title,
            body,
            &wit::MarkerEdit {
                set: Vec::new(),
                drop: Vec::new(),
            },
        );
        fakes.push(fake);
    }
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", answer(200, "pull-8-closed.json"));
    let _ = close(&m, &mut fake, "8");
    fakes.push(fake);
    // Issues write alone: the edit and the close by the issues route.
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, NEW_TITLE, OLD_BODY, "open")),
        );
    let _ = edit(&m, &mut fake, "8", Some(NEW_TITLE), None, &no_markers());
    fakes.push(fake);
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.update", no_pull_write())
        .on(
            "issues.update",
            bytes(200, issue_of_pull(8, OLD_TITLE, OLD_BODY, "closed")),
        );
    let _ = close(&m, &mut fake, "8");
    fakes.push(fake);
    let mut fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pull-8-open.json"))
        .on("pulls.merge", answer(200, "merge-8-done.json"));
    let _ = merge(&m, &mut fake, "8", AT, wit::MergeHow::Rebase);
    fakes.push(fake);
    let mut fake = Fake::new(&m)
        .on(
            "pulls.get",
            bytes(200, pull_with("pull-8-merged.json", |_| {})),
        )
        .on("git.ref.get", raw(404, "{}"));
    let _ = merge_as(&m, &mut fake, AT, wit::MergeHow::Merge, Some("S"), true);
    fakes.push(fake);
    let mut fake = Fake::new(&m)
        .on("git.get_ref", raw(404, "{}"))
        .on("git.create_ref", answer(201, "refs-created-v1.json"));
    let _ = tag(&m, &mut fake, "v1", AT);
    fakes.push(fake);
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
