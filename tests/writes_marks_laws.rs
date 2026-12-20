//! The laws of the marks realm's writes (`src/writes_marks.rs`): a mark
//! put on a ticket or a change and taken off it, a mark made or brought
//! to its spec, and the factory's marks prepared. Each write is driven
//! through the one [`Writer`] over a fake transport keyed by operation
//! name: the fake names each request by the route of the mapping its
//! method and path template are, answers it from that operation's queue
//! of recorded answers, and keeps what it was asked. The recordings are
//! those of `tests/recorded/writes_marks`, each named in its PROVENANCE.
//!
//! The parity reference is the factory's in-tree adapter: the mark and
//! its removal of `console/github/src/forge.rs` (640 to 693), the marks
//! of `console/github/src/port/writes.rs` (54 to 133, 445 to 467) and
//! of `console/github/src/port/code_host_writes.rs` (60 to 97, 193 to
//! 218), and the ports' laws of
//! `console/adapter-api/tests/laws/ticket_writes.rs` (41, 102).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome::{Act, Choice, Sent as WorldSent, State};
use github_adapter::routes::{self, Mapping};
use github_adapter::table;
use github_adapter::transport::{Answer, Error, Outbound, Rule, Transport};
use github_adapter::writes_marks;
use github_adapter::writes_rest::Writer;
use serde_json::Value;
use tehas_ports::{Outcome, Passing, Refusal, Sent, Unread};

// ------------------------------------------------------------ the mapping

/// The committed mapping (src/routes.json), which holds every route
/// this realm sends; the laws read no copy of their own.
fn mapping() -> Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping")
}

/// Every operation the realm may ask, each a rest route of the mapping
/// carried with the factory's credential.
const OPERATIONS: [&str; 7] = [
    "issue_labels.add",
    "issue_labels.remove",
    "issues.get",
    "labels.create",
    "labels.get",
    "labels.update",
    "pulls.get",
];

// --------------------------------------------------------- the recordings

/// The recorded answer `name` of `tests/recorded/writes_marks`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/writes_marks")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The answer of `status` with the recording `name` as its body.
fn answer(status: u16, name: &str) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body: recorded(name),
    })
}

/// The answer of `status` with `body`.
fn raw(status: u16, body: &str) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    })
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
/// past it, and an operation with no queue is the host's refusal of a
/// route it does not hold.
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
        let Some(queue) = self.answers.get_mut(&operation) else {
            return Err(Error::Refused(Rule::Route));
        };
        match queue.len() {
            0 => Err(Error::Refused(Rule::Route)),
            1 => queue[0].clone(),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Error::Refused(Rule::Route))),
        }
    }
}

/// `law` run with a writer over `fake` and `m` that holds `given`, the
/// words the export collects for the call; the answer and the fake.
fn run<V>(
    m: &Mapping,
    mut fake: Fake,
    given: Vec<String>,
    law: impl FnOnce(&mut Writer<'_, Fake>) -> V,
) -> (V, Fake) {
    let got = {
        let mut w = Writer::new(&mut fake, Some(m), None, given);
        law(&mut w)
    };
    (got, fake)
}

// ------------------------------------------------------------- the words

/// The words the export gives a mark's call (`writes_marks::mark_words`
/// and the export's `key_word`): a project's own mark names itself, a
/// table mark gives its label, and the key or the change number is given.
fn given(key: &str, mark: &wit::Mark) -> Vec<String> {
    let mut words = writes_marks::mark_words(mark);
    words.push(key.to_string());
    words
}

fn number(n: &str) -> wit::TicketKey {
    wit::TicketKey::Number(n.to_string())
}

/// A change's number as the call gives it.
fn no(n: &str) -> wit::ChangeNo {
    n.to_string()
}

/// The body of a request as JSON.
fn body(r: &Outbound) -> Value {
    serde_json::from_slice(r.body.as_deref().expect("a body")).expect("a JSON body")
}

/// The value of the path argument `name` of a request.
fn arg<'r>(r: &'r Outbound, name: &str) -> Option<&'r str> {
    r.args
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// The closed set's marks, each with its label as the table spells it.
fn closed() -> Vec<wit::Mark> {
    let mut marks: Vec<wit::Mark> = [
        Act::Approve,
        Act::Plan,
        Act::Refine,
        Act::Finish,
        Act::Block,
        Act::Pause,
    ]
    .into_iter()
    .map(wit::Mark::Act)
    .collect();
    marks.extend(
        [
            State::Running,
            State::Planning,
            State::Refreshing,
            State::AwaitingMerge,
            State::Shipped,
            State::Question,
            State::NeedsPerson,
            State::Replaced,
            State::Refined,
            State::Escalated,
            State::Proposal,
        ]
        .into_iter()
        .map(wit::Mark::State),
    );
    marks.extend([Choice::Lean, Choice::Classic].map(wit::Mark::Choice));
    marks.push(wit::Mark::Epic);
    marks
}

/// The factory's host/labels.tsv, as the laws expect `prepare` to make
/// each label: its name, colour and text, in the file's order.
const SPECS: [(&str, &str, &str); 19] = [
    (
        "tehas:ready",
        "0e8a16",
        "Tehas: eligible for dispatch (apply by hand to authorize a cycle)",
    ),
    (
        "tehas:running",
        "1d76db",
        "Tehas: a /work cycle owns this issue",
    ),
    (
        "tehas:awaiting-merge",
        "fbca04",
        "Tehas: PR open, only the merge left to a human",
    ),
    (
        "tehas:shipped",
        "8250df",
        "Tehas: closed by a merged pull request (given by the bot)",
    ),
    (
        "needs-human-attention",
        "b60205",
        "Cycle parked; the handoff comment says what to do",
    ),
    (
        "tehas:question",
        "5319e7",
        "Tehas: a question on this issue waits for an answer",
    ),
    (
        "tehas:plan",
        "0e8a16",
        "Tehas: start a planning session on this issue (apply by hand)",
    ),
    (
        "tehas:refine",
        "0e8a16",
        "Tehas: plan this request into one issue sized for one cycle (apply by hand)",
    ),
    (
        "tehas:planning",
        "1d76db",
        "Tehas: a planning turn is running for this issue",
    ),
    (
        "tehas:replaced",
        "c5def5",
        "Tehas: replaced by the issue a refine filed",
    ),
    (
        "tehas:refined",
        "c5def5",
        "Tehas: refined; later parts are planned by hand",
    ),
    (
        "tehas:millwright-escalated",
        "c5def5",
        "Tehas: the millwright left this issue to a person",
    ),
    (
        "tehas:lean",
        "d4c5f9",
        "Tehas: run this issue on the lean driver (apply by hand; tehas:ready still starts it)",
    ),
    (
        "tehas:classic",
        "d4c5f9",
        "Tehas: run this issue on the classic driver where TEHAS_DRIVER=lean (apply by hand)",
    ),
    (
        "tehas:blocked",
        "e4e669",
        "Tehas: started once every issue it names is closed",
    ),
    (
        "tehas:refreshing",
        "1d76db",
        "Tehas: a cycle is refreshing this pull request; do not merge or push now",
    ),
    (
        "epic",
        "3e4b9e",
        "Tehas: an epic; its parts are its sub-issues (added to a title that starts with Epic)",
    ),
    (
        "tehas:finish",
        "c5def5",
        "Tehas: open the draft PR of a stopped cycle; a marked comment gives the reason",
    ),
    (
        "tehas:improvement",
        "5319e7",
        "Tehas: filed by the factory, a proposal",
    ),
];

const ESCALATED: (&str, &str, &str) = SPECS[11];

fn maybe(why: Passing) -> Outcome {
    Outcome::Unavailable {
        why,
        sent: Sent::Maybe,
    }
}

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

// ------------------------------------------- (a) a mark is one POST

/// Every operation the realm asks is a rest route of the mapping that
/// carries the factory's credential.
#[test]
fn every_operation_is_a_rest_route_with_the_factorys_credential() {
    let m = mapping();
    for op in OPERATIONS {
        let route = m.route(op).unwrap_or_else(|| panic!("{op}: no route"));
        assert_eq!(route.kind, routes::Kind::Rest, "{op}");
        assert_eq!(route.credential, "factory", "{op}");
    }
}

/// A mark sends exactly one `POST` of `issue_labels.add` to the call's
/// ticket, its body `{"labels": [label]}`, the label as the table spells
/// it (forge.rs:640 to 669: `labels[]=<label>` to the issue's labels; a
/// mark reads nothing first, writes.rs:11 and 122).
#[test]
fn a_mark_sends_one_post_of_its_label_to_the_calls_ticket() {
    let m = mapping();
    let mut marks = closed();
    marks.push(wit::Mark::Project("area/ui".to_string()));
    for mark in marks {
        let fake = Fake::new(&m).on("issue_labels.add", answer(200, "issue-labels-add-20.json"));
        let (got, fake) = run(&m, fake, given("20", &mark), |w| {
            writes_marks::mark(w, &number("20"), &mark)
        });
        assert_eq!(got, Ok(()), "{mark:?}");
        assert_eq!(fake.operations(), ["issue_labels.add"], "{mark:?}");
        let sent = fake.of("issue_labels.add")[0];
        assert_eq!(sent.method, "POST");
        assert_eq!(sent.args, [("no".to_string(), "20".to_string())]);
        assert_eq!(
            body(sent),
            serde_json::json!({ "labels": [table::mark_name(&mark)] }),
            "{mark:?}"
        );
    }
}

// --------------------------------------------- (b) refused before a send

/// The marks no label is: the unknown cases, and a project's name
/// outside the table's rule.
fn no_labels() -> Vec<wit::Mark> {
    vec![
        wit::Mark::Unknown,
        wit::Mark::Act(Act::Unknown),
        wit::Mark::State(State::Unknown),
        wit::Mark::Choice(Choice::Unknown),
        wit::Mark::Project(String::new()),
        wit::Mark::Project("bad*name".to_string()),
        wit::Mark::Project("new\nline".to_string()),
        wit::Mark::Project("x".repeat(51)),
    ]
}

/// One marks call of a law, over the fake.
type MarkCall<'c> = Box<dyn Fn(&mut Writer<'_, Fake>) -> Result<(), Outcome> + 'c>;

/// A label outside the vocabulary of src/table.rs, and a ticket or a
/// change that is no number, is `Refused(Invalid)` with nothing sent
/// (port/mod.rs:66 to 79, `number` and `label_of`; forge.rs:641 and
/// 674, a name no label can have refused without a call). The fake
/// would answer every request.
#[test]
fn a_label_outside_the_vocabulary_or_a_key_no_number_is_refused_unsent() {
    let m = mapping();
    let ready = wit::Mark::Act(Act::Approve);
    let fake = || {
        Fake::new(&m)
            .on("issue_labels.add", answer(200, "issue-labels-add-20.json"))
            .on("issue_labels.remove", raw(204, ""))
            .on("pulls.get", answer(200, "pulls-get-21-open.json"))
            .on("issues.get", answer(200, "issues-get-20.json"))
    };
    let mut cases: Vec<(String, wit::Mark)> = no_labels()
        .into_iter()
        .map(|mark| ("21".to_string(), mark))
        .collect();
    // Eleven digits is past the ten a number holds.
    let long = "9".repeat(11);
    for key in ["", "abc", "-1", "2 1", &long, "21/../7", "0x15"] {
        cases.push((key.to_string(), ready.clone()));
    }
    for (key, mark) in &cases {
        let calls: [(&str, MarkCall<'_>); 4] = [
            (
                "mark",
                Box::new(|w| writes_marks::mark(w, &number(key), mark)),
            ),
            (
                "unmark",
                Box::new(|w| writes_marks::unmark(w, &number(key), mark)),
            ),
            (
                "mark_change",
                Box::new(|w| writes_marks::mark_change(w, key, mark)),
            ),
            (
                "unmark_change",
                Box::new(|w| writes_marks::unmark_change(w, key, mark)),
            ),
        ];
        for (name, call) in calls {
            let (got, fake) = run(&m, fake(), given(key, mark), call);
            assert_eq!(got, Err(invalid()), "{name} {key:?} {mark:?}");
            assert!(
                fake.asked.is_empty(),
                "{name} {key:?} {mark:?}: {:?}",
                fake.operations()
            );
        }
    }
    // A ticket's key is no number: a GitHub ticket is its number.
    let key = wit::TicketKey::Key("ABC-1".to_string());
    for (name, got, fake) in [
        {
            let (got, fake) = run(&m, fake(), given("ABC-1", &ready), |w| {
                writes_marks::mark(w, &key, &ready)
            });
            ("mark", got, fake)
        },
        {
            let (got, fake) = run(&m, fake(), given("ABC-1", &ready), |w| {
                writes_marks::unmark(w, &key, &ready)
            });
            ("unmark", got, fake)
        },
    ] {
        assert_eq!(got, Err(invalid()), "{name}");
        assert!(fake.asked.is_empty(), "{name}");
    }
}

/// A made mark whose name is outside the rule, a project's mark given to
/// `prepare-one`, and a mark of the closed set with no spec (the pause,
/// which host/labels.tsv does not hold) are `Refused(Invalid)` with
/// nothing sent (writes.rs:86 to 93 and 103).
#[test]
fn a_mark_made_outside_the_rule_or_no_factory_spec_is_refused_unsent() {
    let m = mapping();
    let fake = || {
        Fake::new(&m)
            .on("labels.get", answer(404, "labels-get-missing.json"))
            .on("labels.create", answer(201, "labels-create-escalated.json"))
    };
    for name in ["", "bad*name", "new\nline", &"x".repeat(51)] {
        let spec = wit::MarkSpec {
            name: name.to_string(),
            colour: Some("ff0000".to_string()),
            about: None,
        };
        let (got, fake) = run(
            &m,
            fake(),
            vec![name.to_string(), "ff0000".to_string()],
            |w| writes_marks::ensure_mark(w, &spec),
        );
        assert_eq!(got, Err(invalid()), "{name:?}");
        assert!(fake.asked.is_empty(), "{name:?}");
    }
    let mut marks = no_labels();
    marks.push(wit::Mark::Project("area/ui".to_string()));
    marks.push(wit::Mark::Act(Act::Pause));
    for mark in marks {
        let words = given("", &mark)
            .into_iter()
            .filter(|w| !w.is_empty())
            .collect();
        let (got, fake) = run(&m, fake(), words, |w| writes_marks::prepare_one(w, &mark));
        assert_eq!(got, Err(invalid()), "{mark:?}");
        assert!(fake.asked.is_empty(), "{mark:?}");
    }
}

// ------------------------------------------- (c) an absent mark is done

/// Taking off a mark the ticket does not carry is done: GitHub's 404 to
/// the removal is the state wanted (forge.rs:685 to 691; the ports' law
/// laws/ticket_writes.rs:41). One `DELETE` of the label's name, nothing
/// read and nothing sent again.
#[test]
fn taking_off_an_absent_mark_is_done() {
    let m = mapping();
    let running = wit::Mark::State(State::Running);
    let fake = Fake::new(&m).on(
        "issue_labels.remove",
        answer(404, "issue-labels-remove-absent-27.json"),
    );
    let (got, fake) = run(&m, fake, given("27", &running), |w| {
        writes_marks::unmark(w, &number("27"), &running)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["issue_labels.remove"]);
    let sent = fake.of("issue_labels.remove")[0];
    assert_eq!(sent.method, "DELETE");
    assert_eq!(arg(sent, "no"), Some("27"));
    assert_eq!(arg(sent, "name"), Some("tehas:running"));
    assert_eq!(sent.body, None);

    // A removal that lands is done the same way.
    let fake = Fake::new(&m).on("issue_labels.remove", raw(200, "[]"));
    let (got, fake) = run(&m, fake, given("27", &running), |w| {
        writes_marks::unmark(w, &number("27"), &running)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["issue_labels.remove"]);

    // Every other refusal is the removal's answer.
    let fake = Fake::new(&m).on("issue_labels.remove", raw(403, "{}"));
    let (got, _) = run(&m, fake, given("27", &running), |w| {
        writes_marks::unmark(w, &number("27"), &running)
    });
    assert_eq!(got, Err(Outcome::Forbidden));
}

// -------------------------------------------- (d) a mark made or put back

/// A mark made sends `labels.create` with the spec's name, colour and
/// text; a 422, the name held already, is followed by exactly one
/// `labels.update` (`PATCH`) of that name to the spec's colour and text,
/// and no third request (`gh label create --force`, writes.rs:101 to
/// 120).
#[test]
fn ensure_mark_makes_the_label_or_puts_it_back_with_one_patch() {
    let m = mapping();
    let spec = wit::MarkSpec {
        name: "area-ui".to_string(),
        colour: Some("ff0000".to_string()),
        about: Some("The user interface".to_string()),
    };
    let words = vec![
        "area-ui".to_string(),
        "ff0000".to_string(),
        "The user interface".to_string(),
    ];

    let fake = Fake::new(&m).on("labels.create", answer(201, "labels-create-escalated.json"));
    let (got, fake) = run(&m, fake, words.clone(), |w| {
        writes_marks::ensure_mark(w, &spec)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["labels.create"]);
    assert_eq!(
        body(fake.of("labels.create")[0]),
        serde_json::json!({ "name": "area-ui", "color": "ff0000", "description": "The user interface" })
    );

    let words = vec![
        "area-ui".to_string(),
        "ff0000".to_string(),
        "The user interface".to_string(),
    ];
    let fake = Fake::new(&m)
        .on("labels.create", answer(422, "labels-create-exists.json"))
        .on("labels.update", answer(200, "labels-create-escalated.json"));
    let (got, fake) = run(&m, fake, words.clone(), |w| {
        writes_marks::ensure_mark(w, &spec)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["labels.create", "labels.update"]);
    let patch = fake.of("labels.update")[0];
    assert_eq!(patch.method, "PATCH");
    assert_eq!(arg(patch, "name"), Some("area-ui"));
    assert_eq!(
        body(patch),
        serde_json::json!({ "color": "ff0000", "description": "The user interface", "archived": false })
    );

    // The follow refused too: its answer, and no third request.
    for follow in [
        answer(422, "labels-create-exists.json"),
        raw(500, ""),
        timeout(),
    ] {
        let fake = Fake::new(&m)
            .on("labels.create", answer(422, "labels-create-exists.json"))
            .on("labels.update", follow.clone());
        let (got, fake) = run(&m, fake, words.clone(), |w| {
            writes_marks::ensure_mark(w, &spec)
        });
        assert!(got.is_err(), "{follow:?}");
        assert_eq!(
            fake.operations(),
            ["labels.create", "labels.update"],
            "{follow:?}"
        );
    }

    // A spec with no colour and no text gives neither.
    let bare = wit::MarkSpec {
        name: "area-ui".to_string(),
        colour: None,
        about: None,
    };
    let fake = Fake::new(&m).on("labels.create", answer(201, "labels-create-escalated.json"));
    let (got, fake) = run(&m, fake, vec!["area-ui".to_string()], |w| {
        writes_marks::ensure_mark(w, &bare)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(
        body(fake.of("labels.create")[0]),
        serde_json::json!({ "name": "area-ui" })
    );
}

/// A project's own mark name, with the space, the dot or the slash it
/// carries, is no longer refused by the `label` path type: the create
/// goes, and the put back of its 422 names it just as whole, so the
/// method can bring the label it made to its spec again. The edge's
/// encoder takes the name into one segment on the way out.
#[test]
fn ensure_mark_of_a_name_with_space_dot_or_slash_goes_and_names_itself() {
    let m = mapping();
    for name in ["needs review", "area/ui", "v1.0"] {
        let spec = wit::MarkSpec {
            name: name.to_string(),
            colour: Some("ff0000".to_string()),
            about: None,
        };
        let fake = Fake::new(&m)
            .on("labels.create", answer(422, "labels-create-exists.json"))
            .on("labels.update", answer(200, "labels-create-escalated.json"));
        let (got, fake) = run(
            &m,
            fake,
            vec![name.to_string(), "ff0000".to_string()],
            |w| writes_marks::ensure_mark(w, &spec),
        );
        assert_eq!(got, Ok(()), "{name}");
        assert_eq!(
            fake.operations(),
            ["labels.create", "labels.update"],
            "{name}"
        );
        assert_eq!(
            body(fake.of("labels.create")[0])["name"],
            serde_json::json!(name)
        );
        assert_eq!(
            arg(fake.of("labels.update")[0], "name"),
            Some(name),
            "{name}"
        );
    }
}

/// The check of a mark name and the road that takes a label off refuse
/// the very same names: one list walks both. A name whose parts hold an
/// empty part, a single dot or two dots is no name the host's segment
/// rule lets stand, so no mark is put on only to stand never taken off.
#[test]
fn the_name_check_and_the_removal_refuse_the_same_bad_names() {
    let m = mapping();
    let fake = || Fake::new(&m).on("issue_labels.remove", raw(204, ""));
    let drive = |name: &str| {
        let mark = wit::Mark::Project(name.to_string());
        run(&m, fake(), given("27", &mark), |w| {
            writes_marks::unmark(w, &number("27"), &mark)
        })
    };
    for name in ["", "/", "/x", "x/", "a//b", "a/./b", "a/../b", ".", ".."] {
        assert!(!table::is_mark_name(name), "{name:?}: broken segment");
        let (got, fake) = drive(name);
        assert_eq!(got, Err(invalid()), "{name:?}");
        assert!(fake.asked.is_empty(), "{name:?}: sent despite the bad name");
    }
    for name in ["area", "area-1", "part_2", "mark:x-1_2"] {
        assert!(table::is_mark_name(name), "{name:?}");
        let (got, fake) = drive(name);
        assert_eq!(got, Ok(()), "{name:?}");
        assert_eq!(fake.operations(), ["issue_labels.remove"], "{name:?}");
        assert_eq!(arg(fake.of("issue_labels.remove")[0], "name"), Some(name));
    }
}

/// The path the ports' edge fills for a row of one `label` part.
fn label_part(name: &str) -> Result<String, String> {
    use tehas_ports::reach::{edge, Exact};
    let manifest: Value =
        serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON");
    let reach: tehas_ports::Reach = serde_json::from_value(manifest["adapter"]["reach"].clone())
        .expect("the reach reads as the ports read it");
    let row: Exact = serde_json::from_value(serde_json::json!({
        "origin": "api",
        "method": "GET",
        "path": "/labels/{name}",
        "vars": { "name": { "ty": "label", "source": "taken" } },
        "keys": {},
        "credential": "none",
        "methods": ["identity.me"]
    }))
    .expect("the row reads as the ports read it");
    let call = edge::Values {
        project: "acme/widgets".to_string(),
        scope: None,
        code: None,
        back: None,
        name: None,
        client: None,
    };
    let mut taken = edge::Taken::default();
    taken.seed("name", name);
    row.render(&reach, &call, &taken).map(|filled| filled.path)
}

/// A mark carrying the dot, the space and the slash of a project's own
/// name reads its road over the shipped table: put on by one `POST` and
/// taken off by one `DELETE` naming the same label, unencoded in the
/// argument as the host's encoder takes it. That encoder goes into one
/// segment: the slash and the space in their percent forms, the dot
/// standing; a name that leads or trails a slash, holds an empty part,
/// or holds a part that is the dot or its double, is no segment to it,
/// and a name past fifty bytes is none to the table's own hold. GitHub
/// was read only for the GET of an encoded slash
/// (tehas-app/tehas-factory#5609's evidence); the delete road was not
/// tried live.
#[test]
fn a_dotted_spaced_slashed_mark_goes_on_and_off_over_the_shipped_table() {
    let m = mapping();
    let mark = wit::Mark::Project("area/ui 1.0".to_string());
    let fake = Fake::new(&m).on("issue_labels.add", answer(200, "issue-labels-add-20.json"));
    let (got, fake) = run(&m, fake, given("9", &mark), |w| {
        writes_marks::mark(w, &number("9"), &mark)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["issue_labels.add"]);
    assert_eq!(
        body(fake.of("issue_labels.add")[0]),
        serde_json::json!({ "labels": ["area/ui 1.0"] })
    );
    let fake = Fake::new(&m).on("issue_labels.remove", raw(200, "[]"));
    let (got, fake) = run(&m, fake, given("9", &mark), |w| {
        writes_marks::unmark(w, &number("9"), &mark)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["issue_labels.remove"]);
    assert_eq!(
        arg(fake.of("issue_labels.remove")[0], "name"),
        Some("area/ui 1.0")
    );
    // The one segment the edge fills, and the refusals beside it.
    assert_eq!(
        label_part("area/ui 1.0").as_deref(),
        Ok("/labels/area%2Fui%201.0")
    );
    assert_eq!(
        label_part("v1.0").as_deref(),
        Ok("/labels/v1.0"),
        "the dot stands"
    );
    for wild in ["/lead", "trail/", "a//b", "a/./b", "a/../b"] {
        assert!(label_part(wild).is_err(), "{wild} is no segment");
    }
    let long = "x".repeat(51);
    assert!(
        !tehas_ports::reach::kind_ok("label", &long),
        "fifty bytes is the hold"
    );
    assert!(
        routes::check_value("label", &long).is_err(),
        "and the gate's too"
    );
}

// ------------------------------------------------- (e) the marks prepared

/// `prepare-one` makes the mark held (the ports' law
/// laws/ticket_writes.rs:102): the label read, then left where it is
/// right, made where it is missing, and brought back to the table's
/// name, colour and text where it is held otherwise, by one create and,
/// on its 422, one `PATCH` (writes.rs:85 to 96 and 445 to 467).
#[test]
fn prepare_one_makes_the_mark_held() {
    let m = mapping();
    let escalated = wit::Mark::State(State::Escalated);
    let (name, colour, about) = ESCALATED;
    let made = serde_json::json!({ "name": name, "color": colour, "description": about });
    let back = serde_json::json!({
        "new_name": name, "color": colour, "description": about, "archived": false,
    });

    // Right: read, and nothing written.
    let fake = Fake::new(&m).on("labels.get", answer(200, "labels-get-escalated.json"));
    let (got, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
        writes_marks::prepare_one(w, &escalated)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["labels.get"]);
    assert_eq!(arg(fake.of("labels.get")[0], "name"), Some(name));

    // Missing: made, once.
    let fake = Fake::new(&m)
        .on("labels.get", answer(404, "labels-get-missing.json"))
        .on("labels.create", answer(201, "labels-create-escalated.json"));
    let (got, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
        writes_marks::prepare_one(w, &escalated)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["labels.get", "labels.create"]);
    assert_eq!(body(fake.of("labels.create")[0]), made);

    // Another colour, or another case: the create's 422 and one PATCH
    // of the table's name to its name, colour and text.
    for held in [
        "labels-get-escalated-colour.json",
        "labels-get-escalated-case.json",
    ] {
        let fake = Fake::new(&m)
            .on("labels.get", answer(200, held))
            .on("labels.create", answer(422, "labels-create-exists.json"))
            .on("labels.update", answer(200, "labels-create-escalated.json"));
        let (got, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
            writes_marks::prepare_one(w, &escalated)
        });
        assert_eq!(got, Ok(()), "{held}");
        assert_eq!(
            fake.operations(),
            ["labels.get", "labels.create", "labels.update"],
            "{held}"
        );
        let patch = fake.of("labels.update")[0];
        assert_eq!(arg(patch, "name"), Some(name), "{held}");
        assert_eq!(body(patch), back, "{held}");
    }

    // A read that fails is the answer, with nothing sent.
    let fake = Fake::new(&m).on("labels.get", raw(401, "{}"));
    let (got, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
        writes_marks::prepare_one(w, &escalated)
    });
    assert_eq!(got, Err(Outcome::SignedOut));
    assert_eq!(fake.operations(), ["labels.get"]);
    let fake = Fake::new(&m).on("labels.get", timeout());
    let (got, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
        writes_marks::prepare_one(w, &escalated)
    });
    assert_eq!(
        got,
        Err(Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::No
        })
    );
    assert_eq!(fake.operations(), ["labels.get"]);
}

/// An archived label is not held ready, whatever it is named by: the
/// bring asks it as it asks a wrong one — one create and, on its 422,
/// one `PATCH` that un-archives it, `archived` to false. GitHub's label
/// says it is archived by `archived_at`, a time (null where it is not),
/// and `archived_by` beside it; the update's field is `archived`.
#[test]
fn prepare_one_brings_an_archived_label_back() {
    let m = mapping();
    let escalated = wit::Mark::State(State::Escalated);
    let (name, colour, about) = ESCALATED;
    let mut archived: Value =
        serde_json::from_slice(&recorded("labels-get-escalated.json")).expect("json");
    archived["archived_at"] = serde_json::json!("2026-12-01T09:30:00Z");
    archived["archived_by"] = serde_json::json!({
        "login": "octocat", "id": 1, "node_id": "MDQ6VXNlcjE=", "type": "User",
    });
    let fake = Fake::new(&m)
        .on("labels.get", raw(200, &archived.to_string()))
        .on("labels.create", answer(422, "labels-create-exists.json"))
        .on("labels.update", answer(200, "labels-create-escalated.json"));
    let (got, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
        writes_marks::prepare_one(w, &escalated)
    });
    assert_eq!(got, Ok(()), "the archived label was left as held");
    assert_eq!(
        fake.operations(),
        ["labels.get", "labels.create", "labels.update"],
        "the archived label stood ready by its name alone"
    );
    assert_eq!(
        body(fake.of("labels.update")[0]),
        serde_json::json!({
            "new_name": name, "color": colour, "description": about, "archived": false,
        }),
        "the put back un-archives what it makes ready"
    );
}

/// `prepare` brings each label of the factory's table, in the order of
/// host/labels.tsv, as `prepare-one` brings one (writes.rs:54 to 79),
/// and the pause, which the file does not hold, not at all.
#[test]
fn prepare_makes_every_factory_mark_in_the_files_order() {
    let m = mapping();
    let fake = Fake::new(&m)
        .on("labels.get", answer(404, "labels-get-missing.json"))
        .on("labels.create", answer(201, "labels-create-escalated.json"));
    let (got, fake) = run(
        &m,
        fake,
        writes_marks::prepare_words(),
        writes_marks::prepare,
    );
    assert_eq!(got, Ok(()));
    let made: Vec<Value> = fake.of("labels.create").into_iter().map(body).collect();
    let want: Vec<Value> = SPECS
        .iter()
        .map(|(n, c, a)| serde_json::json!({ "name": n, "color": c, "description": a }))
        .collect();
    assert_eq!(made, want);
    let read: Vec<&str> = fake
        .of("labels.get")
        .into_iter()
        .filter_map(|r| arg(r, "name"))
        .collect();
    let names: Vec<&str> = SPECS.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(read, names);
}

/// `prepare` puts back every factory label held otherwise, each by one
/// create and, on its 422, one `PATCH` that names the label in its path.
/// The export gives `prepare` the table's labels as its words
/// (`writes_marks::prepare_words`), so each path name is a word of the
/// call, as the writer's path rule asks; without them each put back is
/// refused before it is sent.
#[test]
fn prepare_puts_back_every_label_held_otherwise_by_the_tables_words() {
    let names: Vec<String> = SPECS.iter().map(|(n, _, _)| n.to_string()).collect();
    assert_eq!(writes_marks::prepare_words(), names);
    let m = mapping();
    let mut fake = Fake::new(&m);
    for _ in SPECS {
        fake = fake
            .on(
                "labels.get",
                answer(200, "labels-get-escalated-colour.json"),
            )
            .on("labels.create", answer(422, "labels-create-exists.json"))
            .on("labels.update", raw(200, "{}"));
    }
    let (got, fake) = run(
        &m,
        fake,
        writes_marks::prepare_words(),
        writes_marks::prepare,
    );
    assert_eq!(got, Ok(()));
    let put: Vec<&str> = fake
        .of("labels.update")
        .into_iter()
        .filter_map(|r| arg(r, "name"))
        .collect();
    assert_eq!(put, names);
}

/// `prepare` reports the first mark that failed, by its name, with the
/// outcome it met (writes.rs:72 to 76), and a write that may have landed
/// is sent no more: nothing past it is sent.
#[test]
fn prepare_names_the_first_mark_that_failed() {
    let m = mapping();
    let fake = Fake::new(&m)
        .on("labels.get", answer(404, "labels-get-missing.json"))
        .on("labels.create", answer(201, "labels-create-escalated.json"))
        .on("labels.create", answer(201, "labels-create-escalated.json"))
        .on("labels.create", raw(502, ""))
        .on("labels.create", answer(201, "labels-create-escalated.json"));
    let (got, fake) = run(
        &m,
        fake,
        writes_marks::prepare_words(),
        writes_marks::prepare,
    );
    assert_eq!(
        got,
        Err((
            Some("tehas:awaiting-merge".to_string()),
            maybe(Passing::Server)
        ))
    );
    assert_eq!(
        fake.of("labels.create").len(),
        3,
        "a write after a maybe was sent"
    );

    // A refusal that is no maybe stops nothing: the first is named.
    let fake = Fake::new(&m)
        .on("labels.get", answer(404, "labels-get-missing.json"))
        .on("labels.create", raw(403, "{}"))
        .on("labels.create", answer(201, "labels-create-escalated.json"));
    let (got, fake) = run(
        &m,
        fake,
        writes_marks::prepare_words(),
        writes_marks::prepare,
    );
    assert_eq!(
        got,
        Err((Some("tehas:ready".to_string()), Outcome::Forbidden))
    );
    assert_eq!(fake.of("labels.create").len(), 19);
}

// ------------------------------------------ (f) a maybe, settled by a read

/// A server's error or a time limit after the mark's `POST` is
/// `Unavailable { sent: Maybe }`, settled by at most one read, the
/// issue's labels, and never sent again: the read that finds the label
/// on answers done; one that does not, or fails, leaves it `Maybe`.
#[test]
fn a_mark_that_may_have_landed_is_settled_by_one_read_never_resent() {
    let m = mapping();
    let shipped = wit::Mark::State(State::Shipped);
    let running = wit::Mark::State(State::Running);
    for (failed, why) in [
        (raw(500, ""), Passing::Server),
        (raw(503, ""), Passing::Server),
        (timeout(), Passing::Timeout),
    ] {
        // Issue 20 carries tehas:shipped: the mark landed.
        let fake = Fake::new(&m)
            .on("issue_labels.add", failed.clone())
            .on("issues.get", answer(200, "issues-get-20.json"));
        let (got, fake) = run(&m, fake, given("20", &shipped), |w| {
            writes_marks::mark(w, &number("20"), &shipped)
        });
        assert_eq!(got, Ok(()), "{failed:?}");
        assert_eq!(
            fake.operations(),
            ["issue_labels.add", "issues.get"],
            "{failed:?}"
        );
        assert_eq!(arg(fake.of("issues.get")[0], "number"), Some("20"));

        // It does not carry tehas:running: the mark may yet land.
        for settle in [answer(200, "issues-get-20.json"), raw(500, ""), timeout()] {
            let fake = Fake::new(&m)
                .on("issue_labels.add", failed.clone())
                .on("issues.get", settle.clone());
            let (got, fake) = run(&m, fake, given("20", &running), |w| {
                let first = writes_marks::mark(w, &number("20"), &running);
                let again = writes_marks::mark(w, &number("20"), &running);
                (first, again)
            });
            assert_eq!(got.0, Err(maybe(why)), "{failed:?} {settle:?}");
            assert_eq!(got.1, Err(maybe(why)), "{failed:?} {settle:?}");
            assert_eq!(
                fake.operations(),
                ["issue_labels.add", "issues.get"],
                "{failed:?} {settle:?}: sent again"
            );
        }
    }
}

/// A removal that may have landed is settled the same way: done when
/// the issue no longer carries the label.
#[test]
fn an_unmark_that_may_have_landed_is_settled_by_one_read_never_resent() {
    let m = mapping();
    let running = wit::Mark::State(State::Running);
    let shipped = wit::Mark::State(State::Shipped);
    let fake = Fake::new(&m)
        .on("issue_labels.remove", raw(502, ""))
        .on("issues.get", answer(200, "issues-get-20.json"));
    let (got, fake) = run(&m, fake, given("20", &running), |w| {
        writes_marks::unmark(w, &number("20"), &running)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["issue_labels.remove", "issues.get"]);

    let fake = Fake::new(&m)
        .on("issue_labels.remove", timeout())
        .on("issues.get", answer(200, "issues-get-20.json"));
    let (got, fake) = run(&m, fake, given("20", &shipped), |w| {
        writes_marks::unmark(w, &number("20"), &shipped)
    });
    assert_eq!(got, Err(maybe(Passing::Timeout)));
    assert_eq!(fake.operations(), ["issue_labels.remove", "issues.get"]);
}

// ---------------------------------------------- (g) security: the words

/// Every value of every request's body and path, as strings.
fn values(r: &Outbound) -> Vec<String> {
    fn leaves(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(items) => items.iter().for_each(|i| leaves(i, out)),
            Value::Object(fields) => fields.values().for_each(|f| leaves(f, out)),
            other => out.push(other.to_string()),
        }
    }
    let mut out: Vec<String> = r.args.iter().map(|(_, v)| v.clone()).collect();
    if let Some(bytes) = &r.body {
        let mut v: Value = serde_json::from_slice(bytes).expect("a JSON body");
        // The one flag of the code's own a body may carry: `archived`
        // false, the field GitHub's published description names for the
        // label's update to take it out of the archive
        // (tehas-app/tehas-plugin-github#314). Any other flag, or this
        // one under another name, stays a value the law holds.
        if let Some(fields) = v.as_object_mut() {
            if fields.get("archived") == Some(&Value::Bool(false)) {
                fields.remove("archived");
            }
        }
        leaves(&v, &mut out);
    }
    out
}

/// The words a request may carry: the call's, and the code's own (the
/// table's labels and host/labels.tsv's colours and texts).
fn allowed(given: &[String]) -> BTreeSet<String> {
    let mut words: BTreeSet<String> = given.iter().cloned().collect();
    words.extend(closed().iter().map(table::mark_name));
    for (n, c, a) in SPECS {
        words.extend([n.to_string(), c.to_string(), a.to_string()]);
    }
    words
}

/// A site's answer that names labels and words of its own: each in the
/// case or the spelling a site may give, none of them the call's.
fn hostile_pull(state: &str) -> Result<Answer, Error> {
    raw(
        200,
        &serde_json::json!({
            "number": 21,
            "state": state,
            "html_url": "https://github.com/acme/widget/pull/21",
            "labels": [
                { "name": "TEHAS:RUNNING-site", "color": "ededed" },
                { "name": "Tehas:Awaiting-Merge", "color": "ededed" },
                { "name": "site\"},{\"labels\":[\"x\"]", "color": "ededed" }
            ]
        })
        .to_string(),
    )
}

fn hostile_label() -> Result<Answer, Error> {
    raw(
        200,
        &serde_json::json!({
            "name": "TEHAS:MILLWRIGHT-ESCALATED",
            "color": "site00",
            "description": "a text the site gave"
        })
        .to_string(),
    )
}

/// The body and the path of every write are functions of the call's
/// arguments and the table's words alone: no string the site answered,
/// to a read before the write or to the read that settles it, reaches a
/// request (`Field::Word` holds only the table's words).
#[test]
fn no_site_string_reaches_a_request() {
    let m = mapping();
    let running = wit::Mark::State(State::Running);
    let awaiting = wit::Mark::State(State::AwaitingMerge);
    let escalated = wit::Mark::State(State::Escalated);
    let project = wit::Mark::Project("area-ui".to_string());

    let mut runs: Vec<(String, Vec<String>, Fake)> = Vec::new();
    for mark in [&running, &awaiting, &project] {
        for state in ["open", "closed"] {
            let fake = Fake::new(&m)
                .on("pulls.get", hostile_pull(state))
                .on("pulls.get", hostile_pull(state))
                .on("issue_labels.add", raw(500, ""))
                .on("issue_labels.remove", raw(500, ""));
            let words = given("21", mark);
            let (_, fake) = run(&m, fake, words.clone(), |w| {
                writes_marks::mark_change(w, &no("21"), mark)
            });
            runs.push((format!("mark_change {mark:?} {state}"), words.clone(), fake));
            let fake = Fake::new(&m)
                .on("pulls.get", hostile_pull(state))
                .on("pulls.get", hostile_pull(state))
                .on("issue_labels.remove", raw(500, ""));
            let (_, fake) = run(&m, fake, words.clone(), |w| {
                writes_marks::unmark_change(w, &no("21"), mark)
            });
            runs.push((format!("unmark_change {mark:?} {state}"), words, fake));
        }
        let fake = Fake::new(&m)
            .on("issue_labels.add", timeout())
            .on("issue_labels.remove", timeout())
            .on("issues.get", hostile_pull("open"));
        let words = given("21", mark);
        let (_, fake) = run(&m, fake, words.clone(), |w| {
            let _ = writes_marks::mark(w, &number("21"), mark);
            writes_marks::unmark(w, &number("21"), mark)
        });
        runs.push((format!("mark {mark:?}"), words, fake));
    }
    for create in [raw(422, "{}"), timeout()] {
        let fake = Fake::new(&m)
            .on("labels.get", hostile_label())
            .on("labels.create", create)
            .on("labels.update", raw(200, "{}"));
        let (_, fake) = run(&m, fake, writes_marks::mark_words(&escalated), |w| {
            writes_marks::prepare_one(w, &escalated)
        });
        runs.push((
            "prepare_one".to_string(),
            writes_marks::mark_words(&escalated),
            fake,
        ));
    }
    let fake = Fake::new(&m)
        .on("labels.get", hostile_label())
        .on("labels.create", raw(422, "{}"))
        .on("labels.update", raw(200, "{}"));
    let (_, fake) = run(
        &m,
        fake,
        writes_marks::prepare_words(),
        writes_marks::prepare,
    );
    runs.push(("prepare".to_string(), writes_marks::prepare_words(), fake));

    let mut writes = 0;
    for (name, words, fake) in &runs {
        let allowed = allowed(words);
        for (op, r) in &fake.asked {
            for v in values(r) {
                assert!(
                    allowed.contains(&v),
                    "{name}: {op} carries {v:?}, no word of the call or the table"
                );
            }
            if r.method != "GET" {
                writes += 1;
            }
        }
    }
    assert!(writes > 20, "the law drove too few writes: {writes}");
}

// --------------------------------------------- (h) the marks of a change

/// A mark on a closed change is `Refused(Invalid)` with only the pull
/// request read (code_host_writes.rs:62 to 67); on an open one it goes
/// to the pull request's issue number, and one it carries, in any case,
/// is done with nothing sent (68 to 70).
#[test]
fn a_mark_on_a_change_goes_to_its_issue_number_and_never_to_a_closed_one() {
    let m = mapping();
    let ready = wit::Mark::Act(Act::Approve);
    let awaiting = wit::Mark::State(State::AwaitingMerge);

    let fake = Fake::new(&m).on("pulls.get", answer(200, "pulls-get-21-closed.json"));
    let (got, fake) = run(&m, fake, given("21", &ready), |w| {
        writes_marks::mark_change(w, &no("21"), &ready)
    });
    assert_eq!(got, Err(invalid()));
    assert_eq!(fake.operations(), ["pulls.get"]);
    assert_eq!(arg(fake.of("pulls.get")[0], "number"), Some("21"));

    let fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pulls-get-21-open.json"))
        .on("issue_labels.add", answer(200, "issue-labels-add-20.json"));
    let (got, fake) = run(&m, fake, given("21", &ready), |w| {
        writes_marks::mark_change(w, &no("21"), &ready)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["pulls.get", "issue_labels.add"]);
    let sent = fake.of("issue_labels.add")[0];
    assert_eq!(arg(sent, "no"), Some("21"));
    assert_eq!(body(sent), serde_json::json!({ "labels": ["tehas:ready"] }));

    // Carried already, in another case: done, nothing sent.
    let fake = Fake::new(&m).on("pulls.get", hostile_pull("open"));
    let (got, fake) = run(&m, fake, given("21", &awaiting), |w| {
        writes_marks::mark_change(w, &no("21"), &awaiting)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["pulls.get"]);

    // A number that is no pull request is the read's NotFound, unsent.
    let fake = Fake::new(&m).on("pulls.get", raw(404, "{}"));
    let (got, fake) = run(&m, fake, given("20", &ready), |w| {
        writes_marks::mark_change(w, &no("20"), &ready)
    });
    assert_eq!(got, Err(Outcome::NotFound));
    assert_eq!(fake.operations(), ["pulls.get"]);

    // An answer of another pull request is inconsistent, unsent.
    let fake = Fake::new(&m).on("pulls.get", answer(200, "pulls-get-21-open.json"));
    let (got, fake) = run(&m, fake, given("22", &ready), |w| {
        writes_marks::mark_change(w, &no("22"), &ready)
    });
    assert_eq!(got, Err(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(fake.operations(), ["pulls.get"]);

    // A mark that may have landed is settled by one read of the pull
    // request (code_host_writes.rs:72 to 77, 204 to 218).
    let fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pulls-get-21-open.json"))
        .on("pulls.get", hostile_pull("open"))
        .on("issue_labels.add", raw(500, ""));
    let (got, fake) = run(&m, fake, given("21", &awaiting), |w| {
        writes_marks::mark_change(w, &no("21"), &awaiting)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(
        fake.operations(),
        ["pulls.get", "issue_labels.add", "pulls.get"]
    );
}

/// A mark comes off a change, open or closed, through its issue number;
/// one it does not carry is done with nothing sent, and so is a 404 on
/// the removal (code_host_writes.rs:83 to 97).
#[test]
fn a_mark_comes_off_a_change_open_or_closed() {
    let m = mapping();
    let awaiting = wit::Mark::State(State::AwaitingMerge);
    let ready = wit::Mark::Act(Act::Approve);

    for removed in [
        raw(200, "[]"),
        answer(404, "issue-labels-remove-absent-27.json"),
    ] {
        let fake = Fake::new(&m)
            .on("pulls.get", answer(200, "pulls-get-21-closed.json"))
            .on("issue_labels.remove", removed.clone());
        let (got, fake) = run(&m, fake, given("21", &awaiting), |w| {
            writes_marks::unmark_change(w, &no("21"), &awaiting)
        });
        assert_eq!(got, Ok(()), "{removed:?}");
        assert_eq!(fake.operations(), ["pulls.get", "issue_labels.remove"]);
        let sent = fake.of("issue_labels.remove")[0];
        assert_eq!(arg(sent, "no"), Some("21"));
        assert_eq!(arg(sent, "name"), Some("tehas:awaiting-merge"));
    }

    let fake = Fake::new(&m).on("pulls.get", answer(200, "pulls-get-21-closed.json"));
    let (got, fake) = run(&m, fake, given("21", &ready), |w| {
        writes_marks::unmark_change(w, &no("21"), &ready)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(fake.operations(), ["pulls.get"]);

    // A removal that may have landed is settled by the pull request.
    let fake = Fake::new(&m)
        .on("pulls.get", answer(200, "pulls-get-21-closed.json"))
        .on("pulls.get", answer(200, "pulls-get-21-open.json"))
        .on("issue_labels.remove", timeout());
    let (got, fake) = run(&m, fake, given("21", &awaiting), |w| {
        writes_marks::unmark_change(w, &no("21"), &awaiting)
    });
    assert_eq!(got, Ok(()));
    assert_eq!(
        fake.operations(),
        ["pulls.get", "issue_labels.remove", "pulls.get"]
    );
}
