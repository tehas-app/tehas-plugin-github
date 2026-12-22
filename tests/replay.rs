//! The replay law: every exchange the adapter can make on today's seam is
//! replayed from its recording under `tests/recorded`. The pure core
//! builds the world's `Outbound` (`routes::request` over the committed
//! `src/routes.json`), the recorded transport plays the host and answers
//! it through `transport::Transport`, and a request no recording holds
//! fails the test. The exchanges are data, `tests/replay/exchanges.json`:
//! each names the operation and the call's words, the `Outbound` it must
//! build, the request the host sends for it, and the recording that
//! answers that request. A graphql exchange is keyed by the body the
//! host sends once it fills the persisted operation's variables, its
//! `operationName` and `variables` compared as JSON (the key form is in
//! `tests/replay/README.md`).

#[path = "recorded_transport/mod.rs"]
mod recorded_transport;

use github_adapter::routes;
use github_adapter::transport::{Outbound, Transport};
use recorded_transport::{
    answer_of, exchanges, host_body, host_body_in, key, recorded_root, Exchange, Form, Recorded,
};

/// The rest exchanges, in order.
fn rest() -> Vec<Exchange> {
    exchanges()
        .into_iter()
        .filter(|x| x.graphql.is_none())
        .collect()
}

/// The graphql exchanges, in order.
fn graphql() -> Vec<Exchange> {
    exchanges()
        .into_iter()
        .filter(|x| x.graphql.is_some())
        .collect()
}

/// The committed mapping, as the component compiles it in.
fn mapping() -> routes::Mapping {
    routes::parse(include_str!("../src/routes.json")).expect("the committed mapping reads")
}

#[test]
fn there_are_exchanges_to_replay() {
    assert!(!exchanges().is_empty(), "no exchange is listed");
}

/// Each exchange's words build, through the pure core, exactly the
/// `Outbound` its recording answered, field by field: the origin id, the
/// method, the route's template, the caller's values of its variables,
/// the query pairs, no header and no body.
#[test]
fn each_exchange_builds_the_recorded_outbound() {
    let m = mapping();
    for x in rest() {
        let built = routes::request(&m, &x.operation, &x.call())
            .unwrap_or_else(|why| panic!("{}: {why}", x.recording));
        let want = &x.outbound;
        assert_eq!(built.origin, want.origin, "{}: origin", x.recording);
        assert_eq!(built.method, want.method, "{}: method", x.recording);
        assert_eq!(built.path, want.path, "{}: template", x.recording);
        assert_eq!(built.args, want.args, "{}: args", x.recording);
        assert_eq!(built.query, want.query, "{}: query", x.recording);
        assert!(built.headers.is_empty(), "{}: headers", x.recording);
        assert!(
            built.body.is_none(),
            "{}: a read sends no body",
            x.recording
        );
    }
}

/// Every listed exchange replays: the `Outbound` the core builds is
/// carried by the recorded transport of its instance, which answers with
/// the recording whole, and no listed recording is left unasked.
#[test]
fn every_recorded_exchange_replays_through_the_transport() {
    let m = mapping();
    let all = exchanges();
    let mut fakes: Vec<Recorded> = Vec::new();
    for x in &all {
        let at = match fakes
            .iter()
            .position(|f| f.owner() == x.owner && f.repo() == x.repo)
        {
            Some(at) => at,
            None => {
                fakes.push(Recorded::new(&x.owner, &x.repo, &all));
                fakes.len() - 1
            }
        };
        let request = routes::request(&m, &x.operation, &x.call())
            .unwrap_or_else(|why| panic!("{}: {why}", x.recording));
        if let Some(g) = &x.graphql {
            fakes[at].in_flight(g.filled.clone());
        }
        let Ok(answer) = fakes[at].request(&request) else {
            panic!("{}: the recorded transport answered an error", x.recording);
        };
        let want = answer_of(&x.recording, x.form);
        assert_eq!(answer.status, want.status, "{}: status", x.recording);
        assert_eq!(answer.headers, want.headers, "{}: headers", x.recording);
        assert_eq!(answer.body, want.body, "{}: body", x.recording);
        assert_eq!(want.status, 200, "{}", x.recording);
        let body: serde_json::Value = serde_json::from_slice(&want.body)
            .unwrap_or_else(|e| panic!("{}: the body does not read: {e}", x.recording));
        if x.graphql.is_some() {
            assert!(
                body["data"].is_object(),
                "{}: a graphql answer holds its data",
                x.recording
            );
        } else if matches!(
            x.operation.as_str(),
            "repos.get"
                | "issues.get"
                | "issues.parent"
                | "code_host.release"
                | "code_host.latest_release"
                | "pulls.get"
                | "labels.get"
                | "identity.permission"
                | "commits.check_runs"
                | "commits.statuses"
                | "actions.workflow_runs"
                | "AccountById"
                | "AccountByLogin"
        ) {
            assert!(
                body.is_object(),
                "{}: a read of one item answers its object",
                x.recording
            );
        } else {
            assert!(
                body.is_array(),
                "{}: a list read answers a list",
                x.recording
            );
        }
    }
    let unasked: Vec<String> = fakes.iter().flat_map(Recorded::unasked).collect();
    assert_eq!(unasked, Vec::<String>::new(), "recordings never asked");
}

/// A request no recording holds is never answered: the test fails.
#[test]
#[should_panic(expected = "no recording of GET api /repos/acme/widget/issues/8/comments")]
fn a_request_no_recording_holds_fails_the_test() {
    let mut transport = Recorded::new("acme", "widget", &exchanges());
    let _ = transport.request(&Outbound {
        origin: "api".into(),
        method: "GET".into(),
        path: "/repos/{owner}/{repo}/issues/{number}/comments".into(),
        args: vec![("number".into(), "8".into())],
        query: vec![
            ("per_page".into(), "100".into()),
            ("page".into(), "1".into()),
        ],
        headers: Vec::new(),
        body: None,
    });
}

/// The fake plays the host: the request it keys a recording by is the
/// template filled with the call's values and its own owner and repo,
/// and the query joined in order, as each exchange names it.
#[test]
fn the_host_fills_the_template_as_each_exchange_was_sent() {
    for x in rest() {
        let fake = Recorded::new(&x.owner, &x.repo, &[]);
        let request = routes::request(&mapping(), &x.operation, &x.call())
            .unwrap_or_else(|why| panic!("{}: {why}", x.recording));
        assert_eq!(
            fake.sent(&request),
            (x.sent_path.clone(), x.sent_query.clone()),
            "{}",
            x.recording
        );
    }
}

/// A whole HTTP recording is named by the request the host sent: its
/// path and query, every byte that is not a letter or a digit an
/// underscore, as the recording was taken.
#[test]
fn an_http_recording_is_named_by_its_request() {
    for x in exchanges().into_iter().filter(|x| x.form == Form::Http) {
        assert_eq!(
            x.recording,
            format!("anonymous/{}", key(&x.sent_path, &x.sent_query)),
        );
    }
}

/// Each exchange names a recording that moved here, listed in the copy's
/// digests.
#[test]
fn every_exchange_names_a_copied_recording() {
    let sums = std::fs::read_to_string(recorded_root().join("SHA256SUMS")).expect("SHA256SUMS");
    for x in exchanges() {
        assert!(
            recorded_root().join(&x.recording).is_file(),
            "{}",
            x.recording
        );
        assert!(
            sums.lines()
                .any(|l| l.ends_with(&format!("  {}", x.recording))),
            "{}: not in SHA256SUMS",
            x.recording
        );
    }
}

/// Each graphql exchange is what the component asks and the host sends:
/// the core builds `POST api /graphql` with exactly the body the gate
/// takes, `{"operation": <name>, "variables": {...}}` — the operation's
/// name and the `adapter` words the row gives, no more, no document,
/// no payload of its own — no path value, no query and no header; the
/// exchange's key is the body the host fills from its instance, the
/// port call's words and the words the component spoke, every variable
/// of the route present; and the document's sha256 is the persisted
/// one's.
#[test]
fn each_graphql_exchange_is_keyed_by_the_body_the_host_sends() {
    let m = mapping();
    let all = graphql();
    assert!(!all.is_empty(), "no graphql exchange is listed");
    for x in all {
        let g = x.graphql.as_ref().expect("a graphql exchange");
        let call = x.call();
        let built = routes::request(&m, &x.operation, &call)
            .unwrap_or_else(|why| panic!("{}: {why}", x.recording));
        assert_eq!(
            (
                built.origin.as_str(),
                built.method.as_str(),
                built.path.as_str()
            ),
            ("api", "POST", "/graphql"),
            "{}",
            x.recording
        );
        assert!(built.args.is_empty() && built.query.is_empty() && built.headers.is_empty());
        let given: serde_json::Value =
            serde_json::from_slice(built.body.as_deref().expect("a graphql body"))
                .expect("the body reads");
        let words: serde_json::Map<String, serde_json::Value> = call
            .variables
            .iter()
            .map(|(name, word)| (name.clone(), serde_json::Value::String(word.clone())))
            .collect();
        assert_eq!(
            given,
            serde_json::json!({ "operation": x.operation, "variables": words }),
            "{}",
            x.recording
        );
        let want = &x.outbound;
        assert_eq!(
            (
                want.origin.as_str(),
                want.method.as_str(),
                want.path.as_str()
            ),
            ("api", "POST", "/graphql"),
            "{}",
            x.recording
        );
        assert!(want.args.is_empty() && want.query.is_empty());
        assert_eq!(
            (x.sent_path.as_str(), x.sent_query.as_str()),
            ("/graphql", "")
        );
        assert_eq!(
            g.body,
            recorded_transport::host_body_words(
                &mapping(),
                &x.owner,
                &x.repo,
                &x.operation,
                &g.filled,
                &x.words(),
            ),
            "{}: the key is not the host's filled body",
            x.recording
        );
        let doc = github_adapter::corpus::document(&x.operation).expect("a persisted operation");
        assert_eq!(g.query_sha256, doc.sha256, "{}", x.recording);
    }
}

/// No two graphql exchanges of one instance share a key, and each key
/// names its own operation: the replay never answers one request with
/// two recordings.
#[test]
fn no_two_graphql_exchanges_share_a_key() {
    let all = graphql();
    for (i, x) in all.iter().enumerate() {
        let g = x.graphql.as_ref().expect("a graphql exchange");
        assert_eq!(g.body["operationName"], x.operation.as_str());
        for y in &all[i + 1..] {
            let h = y.graphql.as_ref().expect("a graphql exchange");
            assert!(
                (x.owner.as_str(), x.repo.as_str(), &g.body)
                    != (y.owner.as_str(), y.repo.as_str(), &h.body),
                "{} and {} answer the same request",
                x.recording,
                y.recording
            );
        }
    }
}

/// The rest fields of an exchange: its origin id, its method, the path
/// the host fills and the query joined. Every graphql exchange shares
/// them (`api`, `POST`, `/graphql`, no query).
fn rest_fields(x: &Exchange) -> (&str, &str, &str, &str) {
    (
        x.outbound.origin.as_str(),
        x.outbound.method.as_str(),
        x.sent_path.as_str(),
        x.sent_query.as_str(),
    )
}

/// No two exchanges share a key unless both are graphql and their
/// bodies differ: a rest exchange is keyed by its rest fields alone, a
/// graphql one by its rest fields and the body the host sends. Every
/// graphql exchange shares the rest fields, so a reader keying on them
/// alone gets one key for all of them, and the body tells them apart.
#[test]
fn no_two_exchanges_share_a_key_unless_both_are_graphql_with_bodies_that_differ() {
    let all = exchanges();
    for (i, x) in all.iter().enumerate() {
        for y in &all[i + 1..] {
            if rest_fields(x) != rest_fields(y) {
                continue;
            }
            match (&x.graphql, &y.graphql) {
                (Some(g), Some(h)) => assert_ne!(
                    g.body, h.body,
                    "{} and {} share a key",
                    x.recording, y.recording
                ),
                _ => panic!("{} and {} share a key", x.recording, y.recording),
            }
        }
    }
    let graphql: Vec<&Exchange> = all.iter().filter(|x| x.graphql.is_some()).collect();
    assert!(graphql.len() > 1, "fewer than two graphql exchanges");
    assert!(
        graphql
            .iter()
            .all(|x| rest_fields(x) == ("api", "POST", "/graphql", "")),
        "a graphql exchange whose rest fields are not the one key"
    );
}

/// The key form is written once, in `tests/replay/README.md` under "The
/// key": the `key` of `exchanges.json` points there, and the README says
/// a graphql exchange is keyed by its body and never that a reader of
/// the rest fields alone reads the file.
#[test]
fn the_key_form_is_written_once() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/replay");
    let file: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("exchanges.json")).expect("exchanges.json"),
    )
    .expect("exchanges.json reads");
    assert_eq!(file["key"], "see tests/replay/README.md, The key");
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    assert!(
        readme.contains("## The key"),
        "README.md has no key section"
    );
    assert!(
        readme.contains("is keyed by its body"),
        "README.md does not key a graphql exchange by its body"
    );
    assert!(
        !readme.contains("still reads"),
        "README.md says a reader of the rest fields alone reads the file"
    );
}

/// A graphql request the port call in flight fills to a body no
/// exchange holds is never answered: the test fails.
#[test]
#[should_panic(expected = "no recording of POST api /graphql")]
fn a_graphql_request_no_exchange_holds_fails_the_test() {
    let mut transport = Recorded::new("acme", "widget", &exchanges());
    transport.in_flight(serde_json::json!({ "number": 8, "types": ["CLOSED_EVENT"] }));
    let request = routes::request(
        &mapping(),
        "IssueEvents",
        &routes::Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        },
    )
    .expect("the request builds");
    let _ = transport.request(&request);
}

/// The committed mapping with the route of `operation` giving its
/// variable `variable` the word `ty`, its document unchanged.
fn retyped(operation: &str, variable: &str, ty: &str) -> routes::Mapping {
    let mut m = mapping();
    let route = m
        .routes
        .iter_mut()
        .find(|r| r.operation == operation)
        .unwrap_or_else(|| panic!("{operation}: no route"));
    let v = route
        .variables
        .iter_mut()
        .find(|v| v.name == variable)
        .unwrap_or_else(|| panic!("{operation}: no variable {variable}"));
    v.ty = ty.to_string();
    m
}

/// The history of ticket 7 asked of the recorded host of acme/widget
/// under the routes of `m`, the port call in flight naming the number
/// and every item type, as its exchange names them.
fn ask_history(m: routes::Mapping) {
    let all = exchanges();
    let x = all
        .iter()
        .find(|x| x.operation == "IssueEvents")
        .expect("the history exchange");
    let g = x.graphql.as_ref().expect("a graphql exchange");
    let mut transport = Recorded::with_mapping(&x.owner, &x.repo, &all, m);
    transport.in_flight(g.filled.clone());
    let request = routes::request(&mapping(), &x.operation, &x.call()).expect("the request builds");
    let answer = transport.request(&request);
    assert!(answer.is_ok(), "the recorded history answers");
}

/// The host fills each variable from the route's `ty`, never from the
/// document: on the committed routes the history of ticket 7 answers,
/// and a route that names its `$number` (an `Int!`) a `text(255)` sends
/// the number as a string, which the transport refuses rather than key
/// the document's number.
#[test]
#[should_panic(
    expected = "IssueEvents: the route's ty text(255) fills $number = \"7\", not a Int!"
)]
fn a_route_type_its_document_disagrees_with_fails_in_the_transport() {
    ask_history(mapping());
    ask_history(retyped("IssueEvents", "number", "text(255)"));
}

/// The same holds for every kind the host fills: a `bool` route sends a
/// JSON boolean and a `number` route a JSON number, whatever the call's
/// word looks like, and a route of text sends text where the document
/// declares a `Boolean!`.
#[test]
fn the_host_fills_each_value_from_the_route_type() {
    let m = retyped("PullsByNumber", "use0", "text(8)");
    let mut words = serde_json::Map::new();
    for k in 0..10 {
        let (n, used) = if k == 0 {
            ("21", "true")
        } else {
            ("0", "false")
        };
        words.insert(format!("n{k}"), n.into());
        words.insert(format!("use{k}"), used.into());
    }
    let words = serde_json::Value::Object(words);
    let committed = host_body("acme", "widget", "PullsByNumber", &words);
    assert_eq!(committed["variables"]["n0"], serde_json::json!(21));
    assert_eq!(committed["variables"]["use0"], serde_json::json!(true));
    let refused =
        std::panic::catch_unwind(|| host_body_in(&m, "acme", "widget", "PullsByNumber", &words));
    let why = refused.expect_err("a text route of a Boolean! is refused");
    let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(
        why.contains("the route's ty text(8) fills $use0 = \"true\", not a Boolean!"),
        "{why}"
    );
}

/// The adapter's own body is never the key: a request that hands the
/// gate anything but `{"operation": <name>, "variables": {}}` fails the
/// test before any recording is looked up.
#[test]
#[should_panic(expected = "the adapter's body is not the one the gate takes")]
fn a_graphql_body_the_gate_does_not_take_fails_the_test() {
    let mut transport = Recorded::new("acme", "widget", &exchanges());
    let _ = transport.request(&Outbound {
        origin: "api".into(),
        method: "POST".into(),
        path: "/graphql".into(),
        args: Vec::new(),
        query: Vec::new(),
        headers: Vec::new(),
        body: Some(br#"{"operation":"IssueList","variables":{"cursor":null}}"#.to_vec()),
    });
}

/// The rows of `tests/replay/NOT_SERVED.md`: each a subject, a reason
/// and an issue.
fn not_served() -> Vec<(String, String, String)> {
    let at =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/replay/NOT_SERVED.md");
    let text = std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    text.lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| subject ") && !l.starts_with("| ---"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
            match cells.as_slice() {
                [subject, reason, issue] => {
                    (subject.to_string(), reason.to_string(), issue.to_string())
                }
                _ => panic!("{l:?} is not a row of a subject, a reason and an issue"),
            }
        })
        .collect()
}

/// Every row of the list of what is not served names its subject, a
/// reason, and an issue: a factory or a plugin issue in full, by its
/// repository and number. Every cursor page it names
/// (tehas-app/tehas-factory#4607) is a recording here, and no exchange
/// names one: the host fills no cursor, so no second page is replayed.
#[test]
fn what_is_not_served_names_a_reason_and_an_issue() {
    let rows = not_served();
    assert!(!rows.is_empty(), "NOT_SERVED.md lists nothing");
    let asked: Vec<String> = exchanges().into_iter().map(|x| x.recording).collect();
    for (subject, reason, issue) in &rows {
        assert!(!subject.is_empty() && !reason.is_empty(), "{subject:?}");
        let numbered = ["tehas-app/tehas-factory#", "tehas-app/tehas-plugin-github#"]
            .iter()
            .any(|repo| {
                issue
                    .strip_prefix(repo)
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            });
        assert!(numbered, "{subject}: {issue:?} names no issue");
        if issue == "tehas-app/tehas-factory#4607" {
            let file = subject.split(" (").next().unwrap_or_default();
            assert!(
                recorded_root().join(file).is_file(),
                "{file}: no such recording"
            );
            assert!(
                !asked.iter().any(|r| r == file),
                "{file}: a cursor page is replayed"
            );
        }
    }
}
