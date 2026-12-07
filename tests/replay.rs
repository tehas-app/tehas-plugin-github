//! The replay law: every exchange the adapter can make on today's seam is
//! replayed from its recording under `tests/recorded`. The pure core
//! builds the world's `Outbound` (`routes::request` over the committed
//! `src/routes.json`), the recorded transport plays the host and answers
//! it through `transport::Transport`, and a request no recording holds
//! fails the test. The exchanges are data, `tests/replay/exchanges.json`:
//! each names the operation and the call's words, the `Outbound` it must
//! build, the request the host sends for it, and the recording that
//! answers that request.

#[path = "recorded_transport/mod.rs"]
mod recorded_transport;

use github_adapter::routes;
use github_adapter::transport::{Outbound, Transport};
use recorded_transport::{answer_of, exchanges, key, recorded_root, Form, Recorded};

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
    for x in exchanges() {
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
        assert!(
            body.is_array(),
            "{}: a list read answers a list",
            x.recording
        );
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
    for x in exchanges() {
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
