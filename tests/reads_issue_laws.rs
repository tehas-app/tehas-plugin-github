//! The laws of the reads of one repository and one issue
//! (`src/reads_issue.rs`): the code host's facts and remote, a blueprint
//! and its comments, and a ticket. Each read is driven over a fake
//! transport keyed by operation name, which answers each operation from
//! its queue of recorded answers and keeps what it was asked; the
//! recordings are those of `tests/recorded/reads_issue`, each named in
//! its PROVENANCE. The world's records answer `Debug` and not
//! `PartialEq`, so a whole value is held by its debug text.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::reads_rest::issue::{self as reads_issue, Answered, Ask};
use github_adapter::routes::{self, Call};
use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

/// The recorded answer `name` of `tests/recorded/reads_issue`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/reads_issue")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A recorded answer as JSON, to be changed by a law.
fn json(name: &str) -> Value {
    serde_json::from_slice(&recorded(name)).expect("the recording is JSON")
}

/// One request the fake was asked: the operation, the arguments and the
/// query pairs of its call. The variables stand beside in their own
/// list, kept for the one read that carries a word of its own.
type Asked = (String, Vec<(String, String)>, Vec<(String, String)>);

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does not
/// hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    asked: Vec<Asked>,
    /// The variables each call carried, beside [`Fake::asked`] in the
    /// same order: empty on every ask of these reads, save the body
    /// edit document of a read that knows its number
    /// (tehas-app/tehas-plugin-github#196).
    vars: Vec<(String, Vec<(String, String)>)>,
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
        self.vars
            .push((operation.to_string(), call.variables.clone()));
        // Every ask of these reads carries no variable of its own,
        // save the body edit document of a read that knows its
        // number, which carries the number with the question
        // (tehas-app/tehas-plugin-github#196).
        if operation == "BodyEdit" {
            assert_eq!(
                call.variables.len(),
                1,
                "the body document carries its number alone"
            );
            assert_eq!(
                call.variables[0].0, "number",
                "the carried word is the number"
            );
        } else {
            assert!(
                call.variables.is_empty(),
                "{operation}: a variable of the call's own"
            );
        }
        assert!(call.body.is_none(), "{operation}: a read sends no body");
        let Some(queue) = self.answers.get_mut(operation) else {
            return Err(Outcome::Refused(Refusal::Invalid));
        };
        match queue.len() {
            0 => Err(Outcome::Refused(Refusal::Invalid)),
            1 => again(&queue[0]),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Outcome::Refused(Refusal::Invalid))),
        }
    }
}

/// The words a call of one issue by number gives.
fn number(n: &str) -> Vec<(String, String)> {
    vec![("number".to_string(), n.to_string())]
}

/// The query of one page of comments.
fn page(per_page: &str, page: &str) -> Vec<(String, String)> {
    vec![
        ("per_page".to_string(), per_page.to_string()),
        ("page".to_string(), page.to_string()),
    ]
}

fn malformed<T: std::fmt::Debug>(got: Result<T, Outcome>) {
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Malformed)));
}

fn inconsistent<T: std::fmt::Debug>(got: Result<T, Outcome>) {
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Inconsistent)));
}

// The facts.

#[test]
fn facts_read_all_six_words_of_the_repository() {
    let mut host = Fake::default().with("repos.get", recorded("repos-get-widget.json"));
    let facts = reads_issue::facts(&mut host).expect("the widget's facts read");
    assert_eq!(facts.id.as_deref(), Some("7001"));
    assert_eq!(facts.name, "acme/widget");
    assert!(facts.public);
    assert!(facts.tracker_on);
    assert!(!facts.archived);
    assert_eq!(facts.default_branch, "main");
    assert_eq!(host.asked, vec![("repos.get".to_string(), vec![], vec![])]);

    let vault = reads_issue::read_facts(&recorded("repos-get-vault.json")).expect("vault");
    assert_eq!(vault.id.as_deref(), Some("7007"));
    assert_eq!(vault.name, "acme/vault");
    assert!(!vault.public, "a private repository is not public");
    assert!(!vault.tracker_on, "its tracker is off");
    assert!(vault.archived);
    assert_eq!(vault.default_branch, "trunk");

    let live = reads_issue::read_facts(&recorded("repos-get-live.json")).expect("live");
    assert_eq!(live.id.as_deref(), Some("1473248788"));
    assert_eq!(live.name, "tehas-app/tehas-rec-releases");
    assert!(live.public && live.tracker_on && !live.archived);
    assert_eq!(live.default_branch, "main");
}

#[test]
fn facts_name_is_the_sites_full_name_folded() {
    let mut v = json("repos-get-widget.json");
    v["full_name"] = "Acme/Widget".into();
    v["name"] = "Widget".into();
    v["owner"]["login"] = "Acme".into();
    v["html_url"] = "https://github.com/Acme/Widget".into();
    let facts = reads_issue::read_facts(v.to_string().as_bytes()).expect("reads");
    assert_eq!(facts.name, "acme/widget");
}

/// The id the facts give is the repository's own number, which the pin
/// of a write handle holds: the same number GitHub answers as the
/// repository's `databaseId`, proven on the replay's own exchanges of
/// acme/widget, whose recordings name it.
#[test]
fn facts_id_is_the_databaseid_the_replays_acme_widget_answers_give() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let exchanges: Value = serde_json::from_slice(
        &std::fs::read(root.join("tests/replay/exchanges.json")).expect("exchanges"),
    )
    .expect("exchanges are JSON");
    let mut ids = Vec::new();
    for x in exchanges["exchanges"].as_array().expect("a list") {
        if x["instance"]["owner"] != "acme" || x["instance"]["repo"] != "widget" {
            continue;
        }
        let Some(rel) = x["recording"].as_str() else {
            continue;
        };
        let Ok(bytes) = std::fs::read(root.join("tests/recorded").join(rel)) else {
            continue;
        };
        let Ok(answer) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        if let Some(id) = answer["data"]["repository"]["databaseId"].as_u64() {
            ids.push(id.to_string());
        }
    }
    assert!(
        !ids.is_empty(),
        "no replayed answer of acme/widget names its databaseId"
    );
    let facts = reads_issue::read_facts(&recorded("repos-get-widget.json")).expect("reads");
    for id in ids {
        assert_eq!(facts.id.as_deref(), Some(id.as_str()));
    }
}

#[test]
fn facts_of_another_full_name_are_inconsistent() {
    let mut other = json("repos-get-widget.json");
    other["full_name"] = "acme/gadget".into();
    assert_eq!(
        reads_issue::read_facts(other.to_string().as_bytes()).err(),
        Some(Unread::Inconsistent)
    );
    let mut page = json("repos-get-widget.json");
    page["html_url"] = "https://github.com/acme/gadget".into();
    assert_eq!(
        reads_issue::read_facts(page.to_string().as_bytes()).err(),
        Some(Unread::Inconsistent)
    );
    let mut owner = json("repos-get-widget.json");
    owner["owner"]["login"] = "octo".into();
    assert_eq!(
        reads_issue::read_facts(owner.to_string().as_bytes()).err(),
        Some(Unread::Inconsistent)
    );
}

#[test]
fn facts_lacking_a_field_every_repository_has_are_malformed() {
    for field in [
        "id",
        "full_name",
        "name",
        "owner",
        "html_url",
        "private",
        "has_issues",
        "archived",
        "default_branch",
    ] {
        let mut v = json("repos-get-widget.json");
        v.as_object_mut().expect("an object").remove(field);
        assert_eq!(
            reads_issue::read_facts(v.to_string().as_bytes()).err(),
            Some(Unread::Malformed),
            "{field}"
        );
    }
    let mut zero = json("repos-get-widget.json");
    zero["id"] = 0.into();
    assert_eq!(
        reads_issue::read_facts(zero.to_string().as_bytes()).err(),
        Some(Unread::Malformed)
    );
    assert_eq!(
        reads_issue::read_facts(b"not json").err(),
        Some(Unread::Malformed)
    );
    assert_eq!(
        reads_issue::read_facts(b"[]").err(),
        Some(Unread::Malformed)
    );
}

#[test]
fn facts_pass_the_sites_outcome_on() {
    let mut host = Fake::default();
    host.answer("repos.get", Err(Outcome::NotFound));
    assert_eq!(reads_issue::facts(&mut host).err(), Some(Outcome::NotFound));
}

// The remote.

#[test]
fn remote_is_the_clone_link_the_answer_gives() {
    let mut host = Fake::default().with("repos.get", recorded("repos-get-live.json"));
    let link = reads_issue::remote(&mut host, wit::Access::Fetch).expect("the remote");
    assert_eq!(link, "https://github.com/tehas-app/tehas-rec-releases.git");
    let mut push = Fake::default().with("repos.get", recorded("repos-get-widget.json"));
    let link = reads_issue::remote(&mut push, wit::Access::Push).expect("the remote");
    assert_eq!(link, "https://github.com/acme/widget.git");
    assert_eq!(push.operations(), vec!["repos.get"]);
}

#[test]
fn remote_of_another_host_is_refused_and_a_credential_never_passes() {
    let with = |link: &str| {
        let mut v = json("repos-get-widget.json");
        v["clone_url"] = link.into();
        reads_issue::read_remote(v.to_string().as_bytes())
    };
    assert_eq!(
        with("https://ghe.example.com/acme/widget.git").err(),
        Some(Outcome::Refused(Refusal::Unsupported))
    );
    for link in [
        "https://x-access-token:abc@github.com/acme/widget.git",
        "https://user@github.com/acme/widget.git",
        "https://github.com:443/acme/widget.git",
        "http://github.com/acme/widget.git",
        "git@github.com:acme/widget.git",
        "https://github.com/acme/widget.git?token=abc",
    ] {
        malformed(with(link));
    }
    inconsistent(with("https://github.com/acme/gadget.git"));
    let mut none = json("repos-get-widget.json");
    none.as_object_mut().expect("an object").remove("clone_url");
    malformed(reads_issue::read_remote(none.to_string().as_bytes()));
}

// The blueprint.

#[test]
fn a_blueprint_at_depth_cut_of_no_notes_is_the_issue_read_alone() {
    let mut host = Fake::default().with("issues.get", recorded("issues-get-7.json"));
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let b = reads_issue::blueprint(&mut host, "7", &depth).expect("the blueprint");
    assert_eq!(
        host.asked,
        vec![("issues.get".to_string(), number("7"), vec![])]
    );
    assert_eq!(b.no, "7");
    assert_eq!(b.title, "A plan");
    assert!(b.open);
    assert_eq!(
        b.raw.as_deref(),
        Some("<!-- tehas:link blueprint=7 -->\r\nDo it.\r\n\r\n<!-- tehas:finish issue=8 result=opened -->")
    );
    assert_eq!(
        b.body, "Do it.\r\n\r\n<!-- tehas:finish issue=8 result=opened -->",
        "our marker taken out, issue 8's copy kept as text"
    );
    assert_eq!(
        format!("{:?}", b.markers),
        format!(
            "{:?}",
            vec![wit::Marker::Link(wit_out::MarkerLink {
                blueprint: "7".to_string(),
                remove: false
            })]
        )
    );
    let author = b.author.as_ref().expect("an author");
    assert_eq!(author.login, "octo-dev");
    assert_eq!(author.id.as_deref(), Some("5001"));
    assert_eq!(author.kind, wit_out::AccountKind::Person);
    assert_eq!(b.author_relation, Some(wit_out::Relation::Collaborator));
    assert!(
        b.editor.is_none() && b.edited.is_none(),
        "never changed: unedited"
    );
    assert_eq!(b.created, 1795165200, "2026-11-20T09:00:00Z");
    assert!(b.comments.items.is_empty());
    assert!(b.comments.more, "the issue's count says it holds comments");
    assert_eq!(b.link, "https://github.com/acme/widget/issues/7");
    let title = tehas_core::sum::sha256_hex(b"A plan");
    let body = tehas_core::sum::sha256_hex(
        b"<!-- tehas:link blueprint=7 -->\nDo it.\n\n<!-- tehas:finish issue=8 result=opened -->",
    );
    assert_eq!(b.revision, format!("{title}:{body}"));
}

#[test]
fn a_blueprint_changed_since_it_was_opened_asks_its_last_edit() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7-touched.json"))
        .with("BodyEdit", recorded("body-edit-7.json"));
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let b = reads_issue::blueprint(&mut host, "7", &depth).expect("the blueprint");
    assert_eq!(host.operations(), vec!["issues.get", "BodyEdit"]);
    assert!(
        host.asked[1].1.is_empty() && host.asked[1].2.is_empty(),
        "the route takes no argument and no query of the caller"
    );
    assert_eq!(
        host.vars[1],
        (
            "BodyEdit".to_string(),
            vec![("number".to_string(), "7".to_string())]
        ),
        "the read that knows the number carries it with the question"
    );
    assert_eq!(b.edited, Some(1795248000), "2026-11-21T08:00:00Z");
    let editor = b.editor.as_ref().expect("an editor");
    assert_eq!(editor.login, "octo-dev");
    assert_eq!(editor.id.as_deref(), Some("5001"));
    assert_eq!(b.author_relation, None, "the answer gives no relation");
    let mut never = Fake::default()
        .with("issues.get", recorded("issues-get-7-touched.json"))
        .with(
            "BodyEdit",
            br#"{"data":{"repository":{"issue":{"lastEditedAt":null,"editor":null}}}}"#.to_vec(),
        );
    let b = reads_issue::blueprint(&mut never, "7", &depth).expect("the blueprint");
    assert!(b.edited.is_none() && b.editor.is_none());
}

#[test]
fn a_pull_requests_number_is_no_blueprint_and_no_ticket() {
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 3 });
    let mut host = Fake::default().with("issues.get", recorded("issues-get-30-pull.json"));
    assert_eq!(
        reads_issue::blueprint(&mut host, "30", &depth).err(),
        Some(Outcome::NotFound)
    );
    assert_eq!(
        host.operations(),
        vec!["issues.get"],
        "nothing asked after it"
    );
    let mut ticket = Fake::default().with("issues.get", recorded("issues-get-30-pull.json"));
    let key = wit::TicketKey::Number("30".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    assert_eq!(
        reads_issue::ticket(&mut ticket, &key, &cut, None).err(),
        Some(Outcome::NotFound)
    );
    assert_eq!(ticket.operations(), vec!["issues.get"]);
}

#[test]
fn a_404_is_not_found_and_another_issue_is_inconsistent() {
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let mut gone = Fake::default();
    gone.answer("issues.get", Err(Outcome::NotFound));
    assert_eq!(
        reads_issue::blueprint(&mut gone, "7", &depth).err(),
        Some(Outcome::NotFound)
    );
    let mut other = Fake::default().with("issues.get", recorded("issues-get-7.json"));
    inconsistent(reads_issue::blueprint(&mut other, "8", &depth));
    let mut link = json("issues-get-7.json");
    link["html_url"] = "https://github.com/acme/widget/issues/70".into();
    let mut host = Fake::default().with("issues.get", link.to_string().into_bytes());
    inconsistent(reads_issue::blueprint(&mut host, "7", &depth));
    let mut bad = Fake::default().with("issues.get", b"{\"number\":7}".to_vec());
    malformed(reads_issue::blueprint(&mut bad, "7", &depth));
    let mut zero = Fake::default();
    assert_eq!(
        reads_issue::blueprint(&mut zero, "0", &depth).err(),
        Some(Outcome::Refused(Refusal::Invalid))
    );
    assert!(zero.asked.is_empty(), "a bad number asks nothing");
}

#[test]
fn a_blueprint_at_depth_last_takes_the_newest_comments() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7.json"));
    let depth = wit::Depth::Last(wit_out::DepthLast { notes: 1 });
    let b = reads_issue::blueprint(&mut host, "7", &depth).expect("the blueprint");
    assert_eq!(
        host.asked,
        vec![
            ("issues.get".to_string(), number("7"), vec![]),
            ("tickets.notes".to_string(), number("7"), page("100", "1")),
        ]
    );
    assert_eq!(b.comments.items.len(), 1);
    assert!(b.comments.more);
    assert_eq!(b.comments.items[0].id, "2501240012");

    let mut all = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7.json"));
    let b = reads_issue::blueprint(&mut all, "7", &wit::Depth::All).expect("the blueprint");
    assert_eq!(b.comments.items.len(), 2);
    assert!(!b.comments.more, "depth all: more is false");
}

#[test]
fn a_blueprint_at_depth_cut_cuts_each_comments_text() {
    let mut long = json("comments-7.json");
    long[1]["body"] = "x".repeat(300).into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", long.to_string().into_bytes());
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 2 });
    let b = reads_issue::blueprint(&mut host, "7", &depth).expect("the blueprint");
    assert_eq!(b.comments.items[1].body.chars().count(), 200);
    assert_eq!(b.comments.items[1].raw.as_deref().map(str::len), Some(300));
}

// The comments.

#[test]
fn comments_7_100_sends_exactly_the_first_page_of_a_hundred() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7.json"));
    let got = reads_issue::comments(&mut host, "7", 100).expect("the comments");
    assert_eq!(got.len(), 2);
    assert_eq!(
        host.asked,
        vec![
            ("issues.get".to_string(), number("7"), vec![]),
            ("tickets.notes".to_string(), number("7"), page("100", "1")),
        ]
    );
    // The committed route builds it, and the host of acme/widget sends it
    // as GET /repos/acme/widget/issues/7/comments?per_page=100&page=1.
    let mapping = routes::load(include_str!("../src/routes.json")).expect("the mapping");
    let call = Call {
        arguments: number("7"),
        query: page("100", "1"),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let out = routes::request(&mapping, "tickets.notes", &call).expect("the request");
    assert_eq!(out.method, "GET");
    assert_eq!(out.origin, "api");
    let mut sent = out
        .path
        .replace("{owner}", "acme")
        .replace("{repo}", "widget");
    for (name, value) in &out.args {
        sent = sent.replace(&format!("{{{name}}}"), value);
    }
    let query: Vec<String> = out.query.iter().map(|(k, v)| format!("{k}={v}")).collect();
    assert_eq!(
        format!("{sent}?{}", query.join("&")),
        "/repos/acme/widget/issues/7/comments?per_page=100&page=1"
    );
}

#[test]
fn comments_read_as_the_blueprints_comments() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7.json"));
    let got = reads_issue::comments(&mut host, "7", 100).expect("the comments");
    let first = &got[0];
    assert_eq!(first.id, "2501240011", "the comment's REST number");
    assert_eq!(first.body, "Opened the change.");
    assert_eq!(
        format!("{:?}", first.markers),
        format!(
            "{:?}",
            vec![wit::Marker::Finish(wit_out::FinishMarker {
                blueprint: "7".to_string(),
                result: wit_out::FinishResult::Opened,
                by_poll: false,
            })]
        )
    );
    let raw = first.raw.as_deref().expect("the raw text");
    assert_eq!(
        first.revision,
        tehas_core::sum::sha256_hex(raw.replace('\r', "").as_bytes())
    );
    let bot = first.author.as_ref().expect("the bot");
    assert_eq!(bot.login, "tehas-bot", "the app's spellings folded to one");
    assert_eq!(bot.kind, wit_out::AccountKind::Bot);
    assert!(first.edited.is_none() && first.editor.is_none());
    let second = &got[1];
    assert!(
        second.markers.is_empty(),
        "issue 8's marker is no marker of issue 7"
    );
    assert_eq!(
        second.body,
        "Copied from the other plan: <!-- tehas:finish issue=8 result=opened -->"
    );
}

#[test]
fn comments_past_the_bound_or_past_the_page_are_cut() {
    let mut counted = Fake::default().with("issues.get", recorded("issues-get-7.json"));
    assert_eq!(
        reads_issue::comments(&mut counted, "7", 1).err(),
        Some(Outcome::Unread(Unread::Cut))
    );
    assert_eq!(
        counted.operations(),
        vec!["issues.get"],
        "no page read past the count"
    );

    let mut next = Fake::default().with("issues.get", recorded("issues-get-7.json"));
    next.answer(
        "tickets.notes",
        Ok(answered(
            vec![(
                "Link".to_string(),
                "<https://api.github.com/x?page=2>; rel=\"next\"".to_string(),
            )],
            recorded("comments-7.json"),
        )),
    );
    assert_eq!(
        reads_issue::comments(&mut next, "7", 100).err(),
        Some(Outcome::Unread(Unread::Cut))
    );

    let mut more = json("issues-get-7.json");
    more["comments"] = 0.into();
    let mut drift = Fake::default()
        .with("issues.get", more.to_string().into_bytes())
        .with("tickets.notes", recorded("comments-7.json"));
    assert_eq!(
        reads_issue::comments(&mut drift, "7", 1).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "the page holds more than the bound though the count said none"
    );
    assert_eq!(drift.asked[1].2, page("1", "1"), "a page of the bound");
}

#[test]
fn comments_of_a_touched_page_are_refused_and_of_a_pull_request_not_found() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7-touched.json"));
    assert_eq!(
        reads_issue::comments(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported))
    );
    let mut pull = Fake::default().with("issues.get", recorded("issues-get-30-pull.json"));
    assert_eq!(
        reads_issue::comments(&mut pull, "30", 100).err(),
        Some(Outcome::NotFound)
    );
    assert_eq!(pull.operations(), vec!["issues.get"]);
}

#[test]
fn comments_of_another_issue_are_inconsistent_and_read_twice() {
    let mut other = json("comments-7.json");
    other[0]["html_url"] = "https://github.com/acme/widget/issues/8#issuecomment-2501240011".into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", other.to_string().into_bytes());
    inconsistent(reads_issue::comments(&mut host, "7", 100));
    assert_eq!(
        host.operations(),
        vec!["issues.get", "tickets.notes", "issues.get", "tickets.notes"],
        "an inconsistent read is made once more"
    );
}

// The ticket.

#[test]
fn a_ticket_at_depth_cut_is_the_issue_and_what_stands_beside_it() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirst", recorded("issue-first-20.json"));
    let key = wit::TicketKey::Number("20".to_string());
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let t = reads_issue::ticket(&mut host, &key, &depth, None).expect("the ticket");
    assert_eq!(host.operations(), vec!["issues.get", "IssueFirst"]);
    assert_eq!(host.asked[0].1, number("20"));
    let d = &t.digest;
    assert_eq!(d.title, "Ship the importer");
    assert_eq!(
        format!("{:?}", d.state),
        format!(
            "{:?}",
            wit_out::TicketState::Closed(wit_out::CloseReason::Done)
        )
    );
    assert_eq!(
        format!("{:?}", d.kind),
        format!("{:?}", Some(wit::Kind::Feature))
    );
    assert_eq!(d.labels, vec!["bug", "tehas:shipped", "not a label?"]);
    assert!(
        d.marks_held.is_empty(),
        "the answer gives the labels no node id"
    );
    let target = d.target.as_ref().expect("the milestone");
    assert_eq!((target.id.as_str(), target.title.as_str()), ("3", "v2"));
    assert_eq!(target.open, Some(true));
    assert!(d.parent.is_none());
    assert_eq!(d.link, "https://github.com/acme/widget/issues/20");
    assert_eq!(t.closed, Some(1770116400), "2026-02-03T11:00:00Z");
    assert_eq!(
        format!("{:?}", t.closer),
        format!(
            "{:?}",
            Some(wit_out::Closer::Change(wit_out::CloserChange {
                no: "31".to_string(),
                merged: true
            }))
        )
    );
    assert_eq!(t.blockers.len(), 1);
    assert_eq!(t.parts.len(), 3);
    assert_eq!(
        format!("{:?}", t.mentioned_by),
        format!(
            "{:?}",
            vec![
                wit_out::RefChangeNo::Here("31".to_string()),
                wit_out::RefChangeNo::Elsewhere(wit_out::RefChangeNoElsewhere {
                    project: "octo/tools".to_string(),
                    item: "9".to_string()
                }),
            ]
        )
    );
    let logins: Vec<&str> = t.assignees.iter().map(|a| a.login.as_str()).collect();
    assert_eq!(logins, vec!["alice", "bob"]);
    assert!(t.history.items.is_empty());
    assert!(t.history.more, "depth cut: no history, with more");
    assert_eq!(
        t.text,
        "Import the old data.\r\n\r\n> <!-- tehas:blocked by=99 -->\r\n\r\ntehas:blocked by=23"
    );
    assert_eq!(t.markers.len(), 2, "the bare marker and the wrapped one");
}

#[test]
fn a_tickets_marks_hold_the_ids_the_answer_gives() {
    let mut first = json("issue-first-20.json");
    first["data"]["repository"]["issue"]["number"] = 7.into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("IssueFirst", first.to_string().into_bytes());
    let key = wit::TicketKey::Number("7".to_string());
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let t = reads_issue::ticket(&mut host, &key, &depth, None).expect("the ticket");
    assert_eq!(t.digest.marks_held.len(), 1);
    assert_eq!(t.digest.marks_held[0].id, "LA_kwDOFixt0006340");
    assert!(t.closer.is_none(), "an open ticket has no closer");
}

#[test]
fn a_ticket_with_a_window_of_history_is_refused_before_any_request() {
    let key = wit::TicketKey::Number("20".to_string());
    for (depth, history) in [
        (wit::Depth::Last(wit_out::DepthLast { notes: 3 }), None),
        (wit::Depth::All, None),
        (
            wit::Depth::Cut(wit_out::DepthCut { notes: 0 }),
            Some(wit::Window::Whole(10)),
        ),
    ] {
        let mut host = Fake::default();
        assert_eq!(
            reads_issue::ticket(&mut host, &key, &depth, history.as_ref()).err(),
            Some(Outcome::Refused(Refusal::Unsupported))
        );
        assert!(host.asked.is_empty());
    }
    let mut host = Fake::default();
    let text = wit::TicketKey::Key("elsewhere/7".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    assert_eq!(
        reads_issue::ticket(&mut host, &text, &cut, None).err(),
        Some(Outcome::Refused(Refusal::Unsupported))
    );
}

#[test]
fn a_ticket_beside_another_issue_is_inconsistent_and_a_cut_list_is_cut() {
    let key = wit::TicketKey::Number("20".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let mut other = json("issue-first-20.json");
    other["data"]["repository"]["issue"]["number"] = 21.into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirst", other.to_string().into_bytes());
    inconsistent(reads_issue::ticket(&mut host, &key, &cut, None));

    let mut more = json("issue-first-20.json");
    more["data"]["repository"]["issue"]["mentions"]["pageInfo"]["hasNextPage"] = true.into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirst", more.to_string().into_bytes());
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(Outcome::Unread(Unread::Cut))
    );

    for (total, word) in [(9, Unread::Cut), (3, Unread::Inconsistent)] {
        let mut counted = json("issue-first-20.json");
        counted["data"]["repository"]["issue"]["mentions"]["totalCount"] = total.into();
        let mut host = Fake::default()
            .with("issues.get", recorded("issues-get-20.json"))
            .with("IssueFirst", counted.to_string().into_bytes());
        assert_eq!(
            reads_issue::ticket(&mut host, &key, &cut, None).err(),
            Some(Outcome::Unread(word)),
            "four mentions on the page, the site counting {total}"
        );
    }

    let none = br#"{"data":{"repository":{"databaseId":7001,"issue":null}},"errors":[{"type":"NOT_FOUND","path":["repository","issue"],"message":"no issue"}]}"#;
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirst", none.to_vec());
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(Outcome::NotFound)
    );

    let mut no_parent = json("issue-first-20.json");
    no_parent["data"]["repository"]["issue"]
        .as_object_mut()
        .expect("an object")
        .remove("parent");
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirst", no_parent.to_string().into_bytes());
    malformed(reads_issue::ticket(&mut host, &key, &cut, None));
}

// A ticket's 404, judged for absence (factory console/github/src/tickets.rs:213-247,
// `visible_or` and `repository_seen`, taken by `ticket` at ticket.rs:623;
// tehas-app/tehas-factory#4083): GitHub answers 404 to a credential that cannot
// see the repository, so one read of the repository tells the issue's own
// absence from a refusal.

/// The outcome of a read that could not be had.
fn timeout() -> Outcome {
    Outcome::Unavailable {
        why: tehas_ports::Passing::Timeout,
        sent: tehas_ports::Sent::No,
    }
}

#[test]
fn a_tickets_404_in_a_repository_the_credential_sees_is_not_found() {
    let mut host = Fake::default().with("repos.get", recorded("repos-get-widget.json"));
    host.answer("issues.get", Err(Outcome::NotFound));
    let key = wit::TicketKey::Number("7".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(Outcome::NotFound)
    );
    assert_eq!(
        host.operations(),
        vec!["issues.get", "repos.get"],
        "one read of the repository, then nothing"
    );
    assert!(
        host.asked[1].1.is_empty(),
        "the repository read gives no word"
    );
}

#[test]
fn a_tickets_404_in_a_repository_the_credential_cannot_see_is_forbidden() {
    let mut host = Fake::default();
    host.answer("issues.get", Err(Outcome::NotFound));
    host.answer("repos.get", Err(Outcome::NotFound));
    let key = wit::TicketKey::Number("7".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(Outcome::Forbidden)
    );
    assert_eq!(host.operations(), vec!["issues.get", "repos.get"]);
}

#[test]
fn a_tickets_404_with_no_repository_read_passes_that_reads_failure() {
    let mut host = Fake::default();
    host.answer("issues.get", Err(Outcome::NotFound));
    host.answer("repos.get", Err(timeout()));
    let key = wit::TicketKey::Number("7".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(timeout())
    );
    assert_eq!(host.operations(), vec!["issues.get", "repos.get"]);
}

#[test]
fn a_tickets_other_failure_and_a_blueprints_404_ask_no_repository() {
    let key = wit::TicketKey::Number("7".to_string());
    let cut = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    for failure in [Outcome::Forbidden, Outcome::SignedOut, timeout()] {
        let mut host = Fake::default().with("repos.get", recorded("repos-get-widget.json"));
        host.answer("issues.get", Err(failure.clone()));
        assert_eq!(
            reads_issue::ticket(&mut host, &key, &cut, None).err(),
            Some(failure)
        );
        assert_eq!(host.operations(), vec!["issues.get"]);
    }
    // The blueprint read takes the 404 as it comes (port/blueprints.rs:277-279).
    let mut host = Fake::default().with("repos.get", recorded("repos-get-widget.json"));
    host.answer("issues.get", Err(Outcome::NotFound));
    assert_eq!(
        reads_issue::blueprint(&mut host, "7", &cut).err(),
        Some(Outcome::NotFound)
    );
    assert_eq!(host.operations(), vec!["issues.get"]);
}

// The comments by id.

/// The recorded `comments.get` answer of the question comment on issue
/// 7 (tests/recorded/writes_blueprints, a byte copy of the factory's
/// sample).
fn question_comment() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/writes_blueprints/comment-7-question.json");
    serde_json::from_slice(&std::fs::read(&path).expect("the recording")).expect("JSON")
}

/// The question comment with `fields` set.
fn question_with(fields: &[(&str, Value)]) -> Vec<u8> {
    let mut v = question_comment();
    for (k, x) in fields {
        v[*k] = x.clone();
    }
    serde_json::to_vec(&v).expect("JSON")
}

/// `blueprints.comments-by-id` reads each comment by its REST number,
/// one `comments.get` each, the number the host fills from the call's
/// word; the comment is the one the blueprint's comments read gives for
/// the same answer, its author's kind and id among it.
#[test]
fn comments_by_id_reads_each_comment_by_its_rest_number() {
    let mut host = Fake::default().with("comments.get", recorded_question());
    let got = reads_issue::comments_by_id(&mut host, &["2501230002".to_string()]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, "2501230002");
    let comment = got[0].1.as_ref().expect("the comment");
    assert_eq!(comment.id, "2501230002");
    let bot = comment.author.as_ref().expect("the bot");
    assert_eq!(bot.kind, wit_out::AccountKind::Bot);
    assert_eq!(
        format!("{:?}", comment.markers),
        format!(
            "{:?}",
            vec![wit::Marker::Question(wit_out::MarkerQuestion {
                kind: wit_out::QuestionKind::Plan,
                blueprint: "7".to_string(),
                turn: 1,
            })]
        )
    );
    assert_eq!(
        host.asked,
        vec![(
            "comments.get".to_string(),
            vec![("id".to_string(), "2501230002".to_string())],
            Vec::new()
        )]
    );
    // The same answer on the blueprint's page reads as the same comment.
    let page = serde_json::to_vec(&vec![question_comment()]).expect("JSON");
    let on_page = github_adapter::reads_rest::issue_comments(7, &[], &page).expect("the page");
    assert_eq!(format!("{:?}", on_page.comments[0]), format!("{comment:?}"));
}

fn recorded_question() -> Vec<u8> {
    serde_json::to_vec(&question_comment()).expect("JSON")
}

/// One call asks at most as many comments as one page of the
/// blueprint's comments holds, 100: past that, each id asked answers
/// `Refused(Invalid)` and no request is made; at 100 each is read.
#[test]
fn comments_by_id_refuses_more_ids_than_one_page_before_any_request() {
    let ids: Vec<String> = (0..101).map(|_| "2501230002".to_string()).collect();
    let mut host = Fake::default().with("comments.get", recorded_question());
    let got = reads_issue::comments_by_id(&mut host, &ids);
    assert_eq!(got.len(), 101);
    for (id, answer) in &got {
        assert_eq!(id, "2501230002");
        assert_eq!(
            answer.as_ref().err(),
            Some(&Outcome::Refused(Refusal::Invalid))
        );
    }
    assert!(host.asked.is_empty(), "{} asked", host.asked.len());
    let mut host = Fake::default().with("comments.get", recorded_question());
    let got = reads_issue::comments_by_id(&mut host, &ids[..100]);
    assert!(got.iter().all(|(_, answer)| answer.is_ok()));
    assert_eq!(host.asked.len(), 100);
}

/// Each answer is held to the comment asked: an id that is no REST
/// number is `NotFound` with no request; an answer of another number,
/// or whose links name another issue or repository than its own API
/// link, is `Unread(Inconsistent)`; a comment on a pull request is no
/// blueprint's, `NotFound`; one that was touched is
/// `Refused(Unsupported)`, as the blueprint's comments read refuses it;
/// the site's failure is that comment's own outcome. No comment is
/// skipped: every id asked has its answer, in the order asked.
#[test]
fn comments_by_id_holds_each_answer_to_the_comment_asked() {
    for id in [
        "",
        "0",
        "07",
        "12a",
        "-1",
        "IC_kwDOAbCdEf6VFm0002",
        "123456789012345678901",
    ] {
        let mut host = Fake::default().with("comments.get", recorded_question());
        let got = reads_issue::comments_by_id(&mut host, &[id.to_string()]);
        assert_eq!(got.len(), 1, "{id:?}");
        assert_eq!(got[0].0, id);
        assert_eq!(got[0].1.as_ref().err(), Some(&Outcome::NotFound), "{id:?}");
        assert!(host.asked.is_empty(), "{id:?}");
    }
    let other = "https://github.com/acme/other/issues/7#issuecomment-2501230002";
    let cases: Vec<(Vec<u8>, Outcome)> = vec![
        (
            question_with(&[("id", 2501230003u64.into())]),
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            question_with(&[("html_url", other.into())]),
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            question_with(&[(
                "issue_url",
                "https://api.github.com/repos/acme/widget/issues/8".into(),
            )]),
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            question_with(&[("url", Value::Null)]),
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            question_with(&[(
                "html_url",
                "https://github.com/acme/widget/pull/7#issuecomment-2501230002".into(),
            )]),
            Outcome::NotFound,
        ),
        (
            question_with(&[("updated_at", "2026-11-21T11:00:00Z".into())]),
            Outcome::Refused(Refusal::Unsupported),
        ),
        (b"[]".to_vec(), Outcome::Unread(Unread::Malformed)),
    ];
    for (body, want) in cases {
        let mut host = Fake::default().with("comments.get", body);
        let got = reads_issue::comments_by_id(&mut host, &["2501230002".to_string()]);
        assert_eq!(got[0].1.as_ref().err(), Some(&want));
        assert_eq!(host.operations(), ["comments.get"]);
    }
    // A missing comment is its own answer, and the next is still read.
    let mut host = Fake::default();
    host.answer("comments.get", Err(Outcome::NotFound));
    host.answer(
        "comments.get",
        Ok(answered(Vec::new(), recorded_question())),
    );
    let ids = ["2501230001".to_string(), "2501230002".to_string()];
    let got = reads_issue::comments_by_id(&mut host, &ids);
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].0, ids[0]);
    assert_eq!(got[0].1.as_ref().err(), Some(&Outcome::NotFound));
    assert_eq!(got[1].0, ids[1]);
    assert!(got[1].1.is_ok());
    assert_eq!(host.operations(), ["comments.get", "comments.get"]);
}

// The change, whole, and its three lists.

/// The head commit of the pull request the laws read.
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// The pull request's rest read, as the change read takes it: two
/// conversation comments, one review comment and two files, at the
/// moment `updated`.
fn pull_body(over: &[(&str, serde_json::Value)]) -> Vec<u8> {
    let mut v = serde_json::json!({
        "number": 7,
        "url": "https://api.github.com/repos/acme/widget/pulls/7",
        "html_url": "https://github.com/acme/widget/pull/7",
        "title": "Add the settings page",
        "body": "Closes #5.\n<!-- tehas:finish issue=7 result=refused -->",
        "state": "open",
        "draft": false,
        "merged": false,
        "created_at": "2026-11-02T10:00:00Z",
        "updated_at": "2026-11-03T11:00:00Z",
        "merge_commit_sha": null,
        "user": { "login": "Robin", "id": 5, "type": "User" },
        "author_association": "MEMBER",
        "head": { "ref": "feature/settings", "sha": HEAD },
        "base": { "ref": "main", "sha": "89abcdef0123456789abcdef0123456789abcdef" },
        "labels": [{ "name": "tehas:running" }],
        "comments": 2,
        "review_comments": 2,
        "additions": 31,
        "deletions": 4,
        "changed_files": 2,
    });
    for (k, value) in over {
        v[k] = value.clone();
    }
    serde_json::to_vec(&v).unwrap()
}

/// A page of the pull request's conversation comments: `count` of them,
/// numbered from 901 and a minute apart, none of them touched.
fn notes_body(count: usize, first_id: u64) -> Vec<u8> {
    let mut items = Vec::new();
    for n in 0..count {
        let at = format!("2026-11-2{}T10:00:00Z", (n / 60) % 8);
        items.push(serde_json::json!({
            "id": first_id + n as u64,
            "html_url": format!("https://github.com/acme/widget/pull/7#issuecomment-{}", first_id + n as u64),
            "body": format!("Word {n}."),
            "created_at": at,
            "updated_at": at,
            "user": { "login": "Robin", "id": 5, "type": "User" },
        }));
    }
    serde_json::to_vec(&serde_json::Value::Array(items)).unwrap()
}

/// The page of the pull request's reviews: a pending review, an
/// approval whose body carries our marker, and a comment-only review.
fn reviews_body() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!([
        {
            "id": 3001,
            "state": "PENDING",
            "body": null,
            "submitted_at": null,
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3001",
            "user": { "login": "Robin", "id": 5, "type": "User" },
        },
        {
            "id": 3002,
            "state": "APPROVED",
            "body": "Good.\n<!-- tehas:hold-cleared -->",
            "submitted_at": "2026-11-20T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3002",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
        {
            "id": 3003,
            "state": "COMMENTED",
            "body": "Any notes?",
            "submitted_at": "2026-11-21T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3003",
            "user": { "login": "Robin", "id": 5, "type": "User" },
        },
    ]))
    .unwrap()
}

/// The page of the pull request's review comments: a note of the
/// approval, and a note of the pending review, which is left out with it.
fn review_notes_body() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!([
        {
            "id": 5001,
            "pull_request_review_id": 3002,
            "path": "a.rs",
            "line": 12,
            "original_line": null,
            "body": "Rename this.",
            "created_at": "2026-11-20T10:00:00Z",
            "updated_at": "2026-11-20T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#discussion_r5001",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
        {
            "id": 5002,
            "pull_request_review_id": 3001,
            "path": "b.rs",
            "line": null,
            "original_line": null,
            "body": "Note of a review never given.",
            "created_at": "2026-11-20T11:00:00Z",
            "updated_at": "2026-11-20T11:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#discussion_r5002",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
    ]))
    .unwrap()
}

/// The files page of the board document, whole: two files, no next.
fn files_body(total: u64, has_next: bool) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "data": { "repository": { "pullRequest": { "files": {
            "totalCount": total,
            "pageInfo": { "hasNextPage": has_next, "endCursor": null },
            "nodes": [
                { "path": "a.rs", "additions": 30, "deletions": 4 },
                { "path": "b.rs", "additions": 1, "deletions": 0 },
            ],
        }}}}
    }))
    .unwrap()
}

/// The change's last question, answered at the moment the pull was read.
fn edits_body(head: &str, updated: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "data": { "repository": {
            "databaseId": 123,
            "pullRequest": {
                "number": 7,
                "headRefOid": head,
                "updatedAt": updated,
                "isCrossRepository": false,
                "mergeable": "MERGEABLE",
                "mergeStateStatus": "CLEAN",
                "lastEditedAt": "2026-11-02T12:00:00Z",
                "editor": { "__typename": "User", "login": "Robin", "databaseId": 5 },
                "closingIssuesReferences": {
                    "totalCount": 2,
                    "nodes": [
                        { "number": 5, "repository": { "databaseId": 123, "nameWithOwner": "acme/widget" } },
                        { "number": 9, "repository": { "databaseId": 7, "nameWithOwner": "other/thing" } },
                    ],
                },
            },
        }}
    }))
    .unwrap()
}

/// The whole read, at rest: the requests in the factory's order, the
/// digest beside what only the question gives, the reviews with their
/// notes, and the comments and the files whole.
#[test]
fn a_change_is_read_whole_in_the_factorys_order() {
    let mut host = Fake::default();
    host.answer("pulls.get", Ok(answered(Vec::new(), pull_body(&[]))));
    host.answer(
        "tickets.notes",
        Ok(answered(Vec::new(), notes_body(2, 901))),
    );
    host.answer(
        "BoardMoreFiles",
        Ok(answered(Vec::new(), files_body(2, false))),
    );
    host.answer("pulls.reviews", Ok(answered(Vec::new(), reviews_body())));
    host.answer(
        "pulls.review_comments",
        Ok(answered(Vec::new(), review_notes_body())),
    );
    host.answer(
        "ChangeEdits",
        Ok(answered(
            Vec::new(),
            edits_body(HEAD, "2026-11-03T11:00:00Z"),
        )),
    );
    let change = reads_issue::change(&mut host, "7", 100).expect("the change reads whole");
    assert_eq!(
        host.operations(),
        [
            "pulls.get",
            "tickets.notes",
            "BoardMoreFiles",
            "pulls.reviews",
            "pulls.review_comments",
            "ChangeEdits",
        ],
        "the question is asked last, so every part is of one moment"
    );
    let d = &change.digest;
    assert_eq!(d.no, "7");
    assert_eq!(d.title, "Add the settings page");
    assert_eq!(d.marks.len(), 1, "the label that is a mark");
    let size = d.size.expect("the answer gives the size");
    assert_eq!((size.files, size.added, size.deleted), (2, 31, 4));
    assert!(!d.from_fork);
    assert!(
        matches!(d.merge_state, wit_out::Mergeable::Yes),
        "the question says it can merge"
    );
    assert_eq!(d.edited, Some(1_793_620_800));
    assert_eq!(d.editor.as_ref().expect("the editor").login, "robin");
    assert!(
        matches!(
            &d.closes[..],
            [wit_out::RefBlueprintNo::Here(a), wit_out::RefBlueprintNo::Elsewhere(w)]
                if a == "5" && w.project == "other/thing" && w.item == "9"
        ),
        "the blueprint of this project first, the other project's after"
    );
    match &d.says_closes[..] {
        [wit_out::RefBlueprintNo::Here(n)] => assert_eq!(n, "5", "the text's own closing word"),
        other => panic!("says closes is {other:?}"),
    }
    assert_eq!(change.body, "Closes #5.");
    assert_eq!(change.files.len(), 2);
    assert_eq!(change.comments.len(), 2);
    assert_eq!(
        change.reviews.len(),
        2,
        "the pending review was given nothing"
    );
    assert_eq!(change.reviews[0].notes.len(), 2, "its text and its note");
    assert_eq!(change.reviews[0].notes[0].body, "Good.");
    assert_eq!(change.reviews[0].notes[1].path.as_deref(), Some("a.rs"));
    assert_eq!(
        change.reviews[1].notes.len(),
        1,
        "its own text is its one note; the note of the pending review is left out with it"
    );
    assert_eq!(change.reviews[1].notes[0].body, "Any notes?");
    assert_eq!(
        change.reviews[1].notes[0].path, None,
        "its text is a note of the whole change"
    );
    // The question's words came with nothing of the call's own.
    for (op, arguments, query) in &host.asked {
        if op == "BoardMoreFiles" || op == "ChangeEdits" {
            assert!(
                arguments.is_empty() && query.is_empty(),
                "{op}: a persisted question gives no word"
            );
        }
    }
}

/// More than the bound, or more files than the site ever lists, is the
/// cut before any page is read.
#[test]
fn a_change_past_the_bound_or_the_sites_files_bound_is_cut_alone() {
    let mut host = Fake::default();
    host.answer(
        "pulls.get",
        Ok(answered(
            Vec::new(),
            pull_body(&[("comments", serde_json::json!(5))]),
        )),
    );
    assert_eq!(
        reads_issue::change(&mut host, "7", 3).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "more comments than the bound"
    );
    assert_eq!(host.operations(), ["pulls.get"], "no page after the count");

    let mut host = Fake::default();
    host.answer(
        "pulls.get",
        Ok(answered(
            Vec::new(),
            pull_body(&[("changed_files", serde_json::json!(3001))]),
        )),
    );
    assert_eq!(
        reads_issue::change(&mut host, "7", 4000).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "more files than the site lists"
    );
    assert_eq!(host.operations(), ["pulls.get"]);
}

/// The files run to a second page the host cannot ask: the read is the
/// cut, and it does not answer half the files as the whole.
#[test]
fn a_change_with_files_running_to_a_second_page_is_cut() {
    let mut host = Fake::default();
    host.answer("pulls.get", Ok(answered(Vec::new(), pull_body(&[]))));
    host.answer(
        "tickets.notes",
        Ok(answered(Vec::new(), notes_body(2, 901))),
    );
    host.answer(
        "BoardMoreFiles",
        Ok(answered(Vec::new(), files_body(3, true))),
    );
    assert_eq!(
        reads_issue::change(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Cut))
    );
    assert_eq!(
        host.operations(),
        ["pulls.get", "tickets.notes", "BoardMoreFiles"],
        "the read stops at the files it cannot complete"
    );
}

/// A conversation comment edited since it was written is the refusal:
/// who edited it is no word of the rest answer, and the question that
/// asks it takes the comments' node ids, which the host cannot fill.
#[test]
fn a_change_with_an_edited_conversation_comment_is_refused() {
    let mut host = Fake::default();
    host.answer(
        "pulls.get",
        Ok(answered(
            Vec::new(),
            pull_body(&[("comments", serde_json::json!(1))]),
        )),
    );
    let page = serde_json::to_vec(&serde_json::json!([{
        "id": 901,
        "html_url": "https://github.com/acme/widget/pull/7#issuecomment-901",
        "body": "Edited.",
        "created_at": "2026-11-20T10:00:00Z",
        "updated_at": "2026-11-21T10:00:00Z",
        "user": { "login": "Robin", "id": 5, "type": "User" },
    }]))
    .unwrap();
    host.answer("tickets.notes", Ok(answered(Vec::new(), page)));
    assert_eq!(
        reads_issue::change(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "an edited comment is refused, as the blueprints' comments are"
    );
    assert_eq!(
        host.operations(),
        ["pulls.get", "tickets.notes"],
        "the read stops at the page it cannot answer whole"
    );
}

/// The last question's head and time must be the first read's: an
/// answer that disagrees is the pull request changed under the read,
/// once more, and no other failure is retried.
#[test]
fn a_change_whose_last_question_disagrees_is_made_once_more() {
    let mut host = Fake::default();
    host.answer("pulls.get", Ok(answered(Vec::new(), pull_body(&[]))));
    host.answer(
        "tickets.notes",
        Ok(answered(Vec::new(), notes_body(2, 901))),
    );
    host.answer(
        "BoardMoreFiles",
        Ok(answered(Vec::new(), files_body(2, false))),
    );
    host.answer("pulls.reviews", Ok(answered(Vec::new(), reviews_body())));
    host.answer(
        "pulls.review_comments",
        Ok(answered(Vec::new(), review_notes_body())),
    );
    host.answer(
        "ChangeEdits",
        Ok(answered(
            Vec::new(),
            edits_body(
                "ffffffffffffffffffffffffffffffffffffffff",
                "2026-11-03T11:00:00Z",
            ),
        )),
    );
    host.answer(
        "ChangeEdits",
        Ok(answered(
            Vec::new(),
            edits_body(HEAD, "2026-11-03T11:00:00Z"),
        )),
    );
    reads_issue::change(&mut host, "7", 100).expect("the second read is whole");
    assert_eq!(
        host.operations(),
        [
            "pulls.get",
            "tickets.notes",
            "BoardMoreFiles",
            "pulls.reviews",
            "pulls.review_comments",
            "ChangeEdits",
            "pulls.get",
            "tickets.notes",
            "BoardMoreFiles",
            "pulls.reviews",
            "pulls.review_comments",
            "ChangeEdits",
        ],
        "the whole read, once more"
    );
}

/// A page that does not hold what the count says is no page: the read
/// is the one inconsistent word, retried once, and the answer stands.
#[test]
fn a_change_whose_pages_do_not_hold_the_count_is_inconsistent() {
    let mut host = Fake::default();
    host.answer("pulls.get", Ok(answered(Vec::new(), pull_body(&[]))));
    // The count says two comments; the page holds one.
    host.answer(
        "tickets.notes",
        Ok(answered(Vec::new(), notes_body(1, 901))),
    );
    assert_eq!(
        reads_issue::change(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent))
    );
    assert_eq!(
        host.operations(),
        ["pulls.get", "tickets.notes", "pulls.get", "tickets.notes",],
        "made once more, and no further"
    );
}

/// Over more than one page the pull request is read again after the
/// last, and its counts must be what they were: a count that moved
/// while the pages were read is no whole read.
#[test]
fn a_change_spread_over_pages_demands_the_same_counts() {
    let mut host = Fake::default();
    let first = {
        let mut items = Vec::new();
        for n in 0..100 {
            let at = "2026-11-20T10:00:00Z";
            items.push(serde_json::json!({
                "id": 901 + n,
                "html_url": format!("https://github.com/acme/widget/pull/7#issuecomment-{}", 901 + n),
                "body": "x",
                "created_at": at,
                "updated_at": at,
            }));
        }
        serde_json::to_vec(&serde_json::Value::Array(items)).unwrap()
    };
    let second = notes_body(1, 1001);
    let queue = std::collections::VecDeque::from([
        Ok(answered(Vec::new(), first.clone())),
        Ok(answered(Vec::new(), second.clone())),
        Ok(answered(Vec::new(), first)),
        Ok(answered(Vec::new(), second)),
    ]);
    host.answers.insert("tickets.notes".to_string(), queue);
    host.answers.insert("pulls.get".to_string(), {
        let mut both = std::collections::VecDeque::new();
        both.push_back(Ok(answered(
            Vec::new(),
            pull_body(&[("comments", serde_json::json!(101))]),
        )));
        both.push_back(Ok(answered(
            Vec::new(),
            pull_body(&[("comments", serde_json::json!(102))]),
        )));
        both.push_back(Ok(answered(
            Vec::new(),
            pull_body(&[("comments", serde_json::json!(101))]),
        )));
        both.push_back(Ok(answered(
            Vec::new(),
            pull_body(&[("comments", serde_json::json!(102))]),
        )));
        both
    });
    // The rest of the read answers whole.
    host.answer(
        "BoardMoreFiles",
        Ok(answered(Vec::new(), files_body(2, false))),
    );
    host.answer("pulls.reviews", Ok(answered(Vec::new(), reviews_body())));
    host.answers.insert("pulls.review_comments".to_string(), {
        let mut q = std::collections::VecDeque::new();
        for _ in 0..4 {
            q.push_back(Ok(answered(Vec::new(), review_notes_body())));
        }
        q
    });
    host.answers.insert("pulls.reviews".to_string(), {
        let mut q = std::collections::VecDeque::new();
        for _ in 0..2 {
            q.push_back(Ok(answered(Vec::new(), reviews_body())));
        }
        q
    });
    assert_eq!(
        reads_issue::change(&mut host, "7", 500).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the counts moved while the pages were read"
    );
}

/// A number that breaks the mapping's rule is refused before any ask.
#[test]
fn a_change_number_that_breaks_the_rule_is_refused_before_any_ask() {
    for bad in ["0", "seven", ""] {
        let mut host = Fake::default();
        assert_eq!(
            reads_issue::change(&mut host, bad, 10).err(),
            Some(Outcome::Refused(Refusal::Invalid)),
            "{bad:?} is no number"
        );
        assert!(host.asked.is_empty(), "{bad:?}: a request was made");
        assert_eq!(
            reads_issue::reviews(&mut host, bad, 10).err(),
            Some(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(
            reads_issue::review_comments(&mut host, bad, 10).err(),
            Some(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(
            reads_issue::conversation(&mut host, bad, 10).err(),
            Some(Outcome::Refused(Refusal::Invalid))
        );
        assert!(host.asked.is_empty(), "{bad:?}: a request was made");
    }
}

/// The three list reads page to the first short page and hold their
/// words whole: the pending review left out, the notes kept with their
/// edit, the conversation kept with its edit and no editor.
#[test]
fn the_list_reads_page_to_the_first_short_page() {
    let mut host = Fake::default();
    host.answer("pulls.reviews", Ok(answered(Vec::new(), reviews_body())));
    let reviews = reads_issue::reviews(&mut host, "7", 100).expect("the reviews read whole");
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0].id, "3002");
    assert_eq!(reviews[0].by.as_ref().expect("who submitted").login, "lee");
    assert_eq!(
        reviews[0].link,
        "https://github.com/acme/widget/pull/7#pullrequestreview-3002"
    );
    assert_eq!(
        reviews[0].body, "Good.\n<!-- tehas:hold-cleared -->",
        "as the site wrote it"
    );
    assert_eq!(reviews[1].id, "3003", "the commenting review is kept too");
    assert_eq!(
        host.operations(),
        ["pulls.reviews"],
        "one short page is the whole list"
    );

    let mut host = Fake::default();
    host.answer(
        "pulls.review_comments",
        Ok(answered(Vec::new(), review_notes_body())),
    );
    let notes = reads_issue::review_comments(&mut host, "7", 100).expect("the notes read whole");
    assert_eq!(
        notes.len(),
        2,
        "a note of a pending review stays: it was written"
    );
    assert_eq!(notes[0].id, "5001");
    assert_eq!(notes[0].line, Some(12));
    assert_eq!(notes[0].edited, None);
    assert_eq!(notes[1].id, "5002");

    let mut host = Fake::default();
    host.answer(
        "tickets.notes",
        Ok(answered(Vec::new(), notes_body(2, 901))),
    );
    let talk = reads_issue::conversation(&mut host, "7", 100).expect("the talk reads whole");
    assert_eq!(talk.len(), 2);
    assert_eq!(talk[0].id, "901");
    assert_eq!(talk[0].edited, None);
    assert_eq!(host.operations(), ["tickets.notes"]);
}

/// More than the bound is the cut, and more than ten pages is the cut
/// too: a long list is never answered as the whole from its first pages.
#[test]
fn the_list_reads_cut_past_the_bound_and_past_ten_pages() {
    let mut host = Fake::default();
    host.answer("pulls.reviews", Ok(answered(Vec::new(), reviews_body())));
    assert_eq!(
        reads_issue::reviews(&mut host, "7", 1).err(),
        Some(Outcome::Unread(Unread::Cut))
    );

    let full = |kind: &str, ids: std::ops::Range<u64>| -> Vec<u8> {
        let items: Vec<serde_json::Value> = ids
            .map(|id| match kind {
                "reviews" => serde_json::json!({
                    "id": id,
                    "state": "APPROVED",
                    "body": "ok",
                    "submitted_at": "2026-11-20T10:00:00Z",
                    "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
                    "html_url": format!("https://github.com/acme/widget/pull/7#pullrequestreview-{id}"),
                    "user": { "login": "Lee", "id": 9, "type": "User" },
                }),
                "notes" => serde_json::json!({
                    "id": id,
                    "pull_request_review_id": null,
                    "path": "a.rs",
                    "line": 1,
                    "body": "x",
                    "created_at": "2026-11-20T10:00:00Z",
                    "updated_at": "2026-11-20T10:00:00Z",
                    "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
                    "html_url": format!("https://github.com/acme/widget/pull/7#discussion_r{id}"),
                    "user": { "login": "Lee", "id": 9, "type": "User" },
                }),
                _ => serde_json::json!({
                    "id": id,
                    "html_url": format!("https://github.com/acme/widget/issues/7#issuecomment-{id}"),
                    "body": "x",
                    "created_at": "2026-11-20T10:00:00Z",
                    "updated_at": "2026-11-20T10:00:00Z",
                    "user": { "login": "Lee", "id": 9, "type": "User" },
                }),
            })
            .collect();
        serde_json::to_vec(&serde_json::Value::Array(items)).unwrap()
    };
    let mut host = Fake::default();
    host.answers.insert("pulls.reviews".to_string(), {
        let mut q = std::collections::VecDeque::new();
        for page in 0..11u64 {
            q.push_back(Ok(answered(
                Vec::new(),
                full("reviews", 4000 + page * 100..4100 + page * 100),
            )));
        }
        q
    });
    assert_eq!(
        reads_issue::reviews(&mut host, "7", 2000).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "ten full pages is the bound of one read"
    );
    let mut host = Fake::default();
    host.answers.insert("tickets.notes".to_string(), {
        let mut q = std::collections::VecDeque::new();
        for page in 0..11u64 {
            q.push_back(Ok(answered(
                Vec::new(),
                full("talk", 7000 + page * 100..7100 + page * 100),
            )));
        }
        q
    });
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 2000).err(),
        Some(Outcome::Unread(Unread::Cut))
    );
}

/// A list whose ids do not rise is the one inconsistent word: the page
/// of the site that repeats or falls is no list.
#[test]
fn a_list_whose_ids_fall_is_inconsistent() {
    let mut host = Fake::default();
    let out_of_order = serde_json::to_vec(&serde_json::json!([
        {
            "id": 3002,
            "state": "APPROVED",
            "body": "ok",
            "submitted_at": "2026-11-20T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3002",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
        {
            "id": 3002,
            "state": "COMMENTED",
            "body": "again",
            "submitted_at": "2026-11-21T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3002",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
    ]))
    .unwrap();
    host.answer("pulls.reviews", Ok(answered(Vec::new(), out_of_order)));
    assert_eq!(
        reads_issue::reviews(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent))
    );
}

// The site's latest release.

/// A release answer of the latest read, whole and minimal.
fn latest_body(tag: &str) -> Vec<u8> {
    format!(
        r#"{{"id":1,"tag_name":"{tag}","name":null,"draft":false,"prerelease":false,"published_at":"2026-11-26T14:09:53Z","body":null,"assets":[],"html_url":"https://github.com/acme/widget/releases/tag/{tag}"}}"#
    )
    .into_bytes()
}

/// The site's latest release: a 2xx answers it; the 404 of the latest
/// read tells its two meanings apart by the one read of the repository
/// — where the repository answers, the site has no release to mark,
/// `Ok(None)`; where it is absent too, the site holds no such project,
/// `NotFound`, as the ticket's 404 is judged; any other failure passes
/// on with the repository not asked.
#[test]
fn the_latest_release_tells_a_site_with_none_from_a_site_not_there() {
    let repo = recorded("repos-get-widget.json");
    let mut fake = Fake::default().with(reads_issue::LATEST_RELEASE, latest_body("v2.0.0"));
    let got = reads_issue::latest_release(&mut fake).expect("the latest answers");
    assert_eq!(got.expect("some").tag, "v2.0.0");
    assert_eq!(fake.operations(), ["code_host.latest_release"]);

    let mut fake = Fake::default();
    fake.answer(reads_issue::LATEST_RELEASE, Err(Outcome::NotFound));
    fake.answer(
        reads_issue::REPOS_GET,
        Ok(answered(Vec::new(), repo.clone())),
    );
    assert!(
        reads_issue::latest_release(&mut fake)
            .expect("no latest")
            .is_none(),
        "a repository with no release to mark answers none"
    );
    assert_eq!(
        fake.operations(),
        ["code_host.latest_release", "repos.get"],
        "the repository read tells the absence"
    );

    let mut fake = Fake::default();
    fake.answer(reads_issue::LATEST_RELEASE, Err(Outcome::NotFound));
    fake.answer(reads_issue::REPOS_GET, Err(Outcome::NotFound));
    assert_eq!(
        reads_issue::latest_release(&mut fake).unwrap_err(),
        Outcome::NotFound,
        "no repository at all is the site without the project"
    );

    let mut fake = Fake::default();
    fake.answer(
        reads_issue::LATEST_RELEASE,
        Err(Outcome::Unread(Unread::Malformed)),
    );
    assert_eq!(
        reads_issue::latest_release(&mut fake).unwrap_err(),
        Outcome::Unread(Unread::Malformed)
    );
    assert_eq!(
        fake.operations(),
        ["code_host.latest_release"],
        "a failure that is not the site's absence asks nothing more"
    );
}

// The board's work item.

/// The one question's answer of issue `n`, holding nothing beside it.
fn beside_body(n: u64) -> Vec<u8> {
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issue":{{"number":{n},"parent":null,"closes":{{"nodes":[]}},"blockedBy":{{"totalCount":0,"nodes":[]}},"subIssues":{{"totalCount":0,"pageInfo":{{"hasNextPage":false}},"nodes":[]}},"mentions":{{"totalCount":0,"pageInfo":{{"hasNextPage":false}},"nodes":[]}}}}}}}}}}"#
    )
    .into_bytes()
}

/// The work item judges the issue's 404 as the ticket does, answers
/// none of what the queue page does not read, and holds the question's
/// answer to the number asked: a repository the site holds not is
/// `Forbidden` with the read refused; an `IssueFirst` of another number
/// is `Unread(Inconsistent)`; a pull request is `NotFound`; a key that
/// is no number refuses with no request.
#[test]
fn a_work_item_judges_absence_holds_nothing_more_and_keeps_its_number() {
    let repo = recorded("repos-get-widget.json");
    let mut fake = Fake::default();
    fake.answer("issues.get", Err(Outcome::NotFound));
    fake.answer("repos.get", Ok(answered(Vec::new(), repo.clone())));
    let key = wit::TicketKey::Number("7".to_string());
    assert_eq!(
        reads_issue::work_item(&mut fake, &key).unwrap_err(),
        Outcome::NotFound,
        "the repository answers, so the issue's own absence is the word"
    );
    let mut fake = Fake::default();
    fake.answer("issues.get", Err(Outcome::NotFound));
    fake.answer("repos.get", Err(Outcome::NotFound));
    assert_eq!(
        reads_issue::work_item(&mut fake, &key).unwrap_err(),
        Outcome::Forbidden,
        "the read was refused, as the repository is absent too"
    );

    let mut fake = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("IssueFirst", beside_body(21));
    assert_eq!(
        reads_issue::work_item(&mut fake, &key).unwrap_err(),
        Outcome::Unread(Unread::Inconsistent),
        "the question answered another issue"
    );
    assert_eq!(fake.operations(), ["issues.get", "IssueFirst"]);

    let mut fake = Fake::default().with("issues.get", recorded("issues-get-30-pull.json"));
    assert_eq!(
        reads_issue::work_item(&mut fake, &wit::TicketKey::Number("30".to_string())).unwrap_err(),
        Outcome::NotFound,
        "a pull request is no ticket of the board"
    );
    assert_eq!(
        fake.operations(),
        ["issues.get"],
        "the question is not asked"
    );

    let mut fake = Fake::default();
    assert_eq!(
        reads_issue::work_item(&mut fake, &wit::TicketKey::Key("ABC-1".to_string())).unwrap_err(),
        Outcome::Refused(Refusal::Unsupported)
    );
    assert!(fake.asked.is_empty(), "a key of no number asks nothing");
}

// The author's standing beside the ticket digest: how the author of a
// ticket stands to the project, as the site records it with the item,
// carried from the answer's `author_association` word onto the digest
// the served reads answer.

/// A whole digest's author standing, held by its debug text.
fn standing(digest: &wit::TicketDigest) -> String {
    format!("{:?}", digest.author_relation)
}

/// The ticket read answers the author's standing from the word the
/// answer gives: the recording's own word on the digest, none where the
/// answer gives none, unknown where the word is none of the site's, and
/// never outside by default.
#[test]
fn a_ticket_digest_answers_the_authors_standing_from_the_word() {
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("IssueFirst", beside_body(7));
    let t = reads_issue::ticket(
        &mut host,
        &wit::TicketKey::Number("7".to_string()),
        &depth,
        None,
    )
    .expect("the ticket");
    assert_eq!(
        standing(&t.digest),
        format!("{:?}", Some(wit_out::Relation::Collaborator)),
        "the recording names the author a collaborator"
    );
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirst", beside_body(20));
    let t = reads_issue::ticket(
        &mut host,
        &wit::TicketKey::Number("20".to_string()),
        &depth,
        None,
    )
    .expect("the ticket");
    assert_eq!(
        standing(&t.digest),
        format!("{:?}", Some(wit_out::Relation::Member)),
        "the recording names the author a member"
    );
    let mut silent = json("issues-get-20.json");
    silent
        .as_object_mut()
        .expect("an object")
        .remove("author_association");
    let mut host = Fake::default()
        .with("issues.get", silent.to_string().into_bytes())
        .with("IssueFirst", beside_body(20));
    let t = reads_issue::ticket(
        &mut host,
        &wit::TicketKey::Number("20".to_string()),
        &depth,
        None,
    )
    .expect("the ticket");
    assert_eq!(
        standing(&t.digest),
        format!("{:?}", None::<wit_out::Relation>),
        "no word of the site is no standing, not outside"
    );
    let mut odd = json("issues-get-20.json");
    odd["author_association"] = "SURPRISED".into();
    let mut host = Fake::default()
        .with("issues.get", odd.to_string().into_bytes())
        .with("IssueFirst", beside_body(20));
    let t = reads_issue::ticket(
        &mut host,
        &wit::TicketKey::Number("20".to_string()),
        &depth,
        None,
    )
    .expect("the ticket");
    assert_eq!(
        standing(&t.digest),
        format!("{:?}", Some(wit_out::Relation::Unknown)),
        "a word this copy does not know is none of these, fail closed"
    );
}

/// The board's work item carries the author's standing beside its ticket
/// digest too: the same issue read answers both.
#[test]
fn the_work_item_digest_carries_the_authors_standing() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("IssueFirst", beside_body(7));
    let item = reads_issue::work_item(&mut host, &wit::TicketKey::Number("7".to_string()))
        .expect("the item");
    assert_eq!(
        standing(&item.ticket.digest),
        format!("{:?}", Some(wit_out::Relation::Collaborator))
    );
}
