//! An issue that moved to another repository is told as moved, never as
//! a site that passed (tehas-app/tehas-plugin-github#354). GitHub answers
//! the read of such an issue, `GET /repos/{owner}/{repo}/issues/{number}`,
//! with `301 Moved Permanently` and a `location` of
//! `/repositories/{repository_id}/issues/{issue_number}` (GitHub's REST
//! description, "Get an issue", its 301; "Follow redirects" in its best
//! practices). The host follows a redirect only onto a route the calling
//! method lists (tehas-app/tehas-factory#5526), so every method that reads
//! an issue lists that route, and the component reads what the hop
//! answers as the issue gone to another project: the ports'
//! `Conflict(Elsewhere)`. The replay is the documented 301, written for
//! these laws: no live moved issue was recorded.

use super::recorded_transport::{follow, mapping, method_entries, redirect_chains, RedirectChain};
use super::*;
use crate::transport::Transport;

/// The route of the moved issue: the one the host follows the 301 onto.
const MOVED: &str = "issues.moved";

/// The moved issue's chain of the book: the read of issue 41 of the
/// instance, the 301 the site answers it with, and the issue at its new
/// place, number 12 of repository 9876543, which the hop reads.
fn chain() -> RedirectChain {
    redirect_chains()
        .into_iter()
        .find(|c| c.name == "moved issue")
        .expect("the moved issue chain")
}

/// The host of the instance as its gate answers `method`'s calls: the
/// recorded answer of each request, and where the site turns a request
/// aside, the hop the host's rule of tehas-app/tehas-factory#5526
/// rebuilds, answered from the book. A hop the rule refuses is the
/// host's refusal after send, of `redirect`, as the gate tells it.
fn host_of(method: &'static str) -> impl FnMut(&Outbound) -> Result<Answer, Error> {
    let chain = chain();
    let mut all = exchanges();
    all.push(chain.first.clone());
    all.push(chain.follow.clone());
    let mut host = Recorded::new("acme", "widget", &all);
    move |request| {
        let answer = host.request(request)?;
        if !(300..=399).contains(&answer.status) {
            return Ok(answer);
        }
        match follow(
            &mapping(),
            &method_entries(),
            method,
            "acme",
            "widget",
            &answer,
        ) {
            Ok(hop) => host.request(&hop),
            Err(_) => Err(Error::RefusedAfterSend(Rule::Redirect)),
        }
    }
}

/// The ports' word for moved, in the world's words.
fn moved() -> String {
    word(&crate::bindings::outcome_to_world(Outcome::Conflict(
        tehas_ports::Lost::Elsewhere,
    )))
}

/// The ticket read of an issue that moved: the site answers the read
/// with its 301, the host follows it onto the route the ticket's entry
/// lists, and the ticket is told as moved, `Conflict(Elsewhere)`, the
/// ports' one word for a thing gone to another project. The component
/// asked one request, the read of the issue; the hop is the host's.
#[test]
fn a_moved_issue_is_told_as_moved_after_the_documented_301() {
    name_the_instance();
    let (got, asked) = answering("tickets.ticket", host_of("tickets.ticket"), || {
        Tickets::default().ticket(
            wit_site::TicketKey::Number("41".to_string()),
            wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
            None,
        )
    });
    let got = got.expect_err("a moved issue is no ticket here");
    assert_eq!(word(&got), moved(), "the moved issue is told as moved");
    assert_eq!(asked.len(), 1, "the component asks the issue alone");
    assert_eq!(asked[0].path, chain().first.outbound.path);
}

/// Every method entry that reads an issue by number lists the route the
/// 301 names, so the host follows the documented answer in each: the
/// hop of the book's 301 is held to the table for every one of them,
/// and lands on the issue at its new place. No other entry lists it.
#[test]
fn every_method_that_reads_an_issue_follows_its_301() {
    let entries = method_entries();
    let chain = chain();
    let answer = answer_of(&chain.first.recording, Form::Http);
    assert_eq!(answer.status, 301, "the documented answer of a moved issue");
    let readers: Vec<&String> = entries
        .iter()
        .filter(|(_, ops)| ops.contains("issues.get"))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(readers.len(), 22, "the entries that read an issue");
    for name in &readers {
        let hop = follow(&mapping(), &entries, name, "acme", "widget", &answer)
            .map_err(|e| format!("{name}: {e}"))
            .expect("the host follows the 301");
        let want = &chain.follow.outbound;
        assert_eq!(hop.origin, want.origin, "{name}");
        assert_eq!(hop.method, want.method, "{name}");
        assert_eq!(hop.path, want.path, "{name}");
        assert_eq!(
            hop.args, want.args,
            "{name}: the id and number the site named"
        );
        assert!(hop.query.is_empty() && hop.body.is_none(), "{name}");
    }
    let listing: Vec<&String> = entries
        .iter()
        .filter(|(_, ops)| ops.contains(MOVED))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        listing, readers,
        "the route of the moved issue is listed by the readers of an issue alone"
    );
}

/// The route of the moved issue is not held to the instance's
/// repository: it names a repository by its id. The component never
/// sends it: the shell refuses a request on it before the host is
/// asked, so the only way onto it is the host following a 301 the site
/// answered to a read of the instance's own issue, to the id that
/// answer named.
#[test]
fn the_component_never_asks_the_moved_route_itself() {
    let hop = Outbound {
        origin: "api".to_string(),
        method: "GET".to_string(),
        path: "/repositories/{repository_id}/issues/{issue_number}".to_string(),
        args: vec![
            ("repository_id".to_string(), "9876543".to_string()),
            ("issue_number".to_string(), "12".to_string()),
        ],
        query: Vec::new(),
        headers: Vec::new(),
        body: None,
    };
    let elsewhere = answer_of(&chain().follow.recording, Form::Http);
    let (got, asked) = through(vec![Ok(elsewhere)], || shell(None).request(&hop));
    assert!(
        matches!(got, Err(Error::Refused(Rule::Route))),
        "the shell refuses the route as a first request: {got:?}"
    );
    assert!(asked.is_empty(), "nothing reached the host");
}

/// The answer of an issue read is held to the instance: the issue the
/// hop reads names another repository, and the read is told as moved,
/// while an issue that names the instance's repository in another case
/// is the issue here, as GitHub holds names without regard to case.
#[test]
fn an_issue_answer_of_another_repository_is_told_as_moved() {
    name_the_instance();
    let call = || Call {
        arguments: vec![("number".to_string(), "41".to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let ask = || IssueAsk {
        port: "tickets",
        caller: None,
    };
    let elsewhere = answer_of(&chain().follow.recording, Form::Http);
    let (got, _) = through(vec![Ok(elsewhere.clone())], || {
        crate::reads_rest::issue::Ask::ask(&mut ask(), "issues.get", call())
    });
    let got = got.err().expect("the issue of another repository");
    assert_eq!(
        word(&crate::bindings::outcome_to_world(got)),
        moved(),
        "told as moved"
    );
    let here = String::from_utf8(elsewhere.body)
        .expect("the recording is text")
        .replace("octo/elsewhere", "ACME/Widget");
    let (got, _) = through(vec![answered(200, &[], here.as_bytes())], || {
        crate::reads_rest::issue::Ask::ask(&mut ask(), "issues.get", call())
    });
    assert!(got.is_ok(), "the instance's own issue in another case");
}

/// With no instance named by the host, an issue answer cannot be held
/// to the instance, and the hop the host follows does not wait on the
/// naming: so no 2xx answer of an issue read is handed on. The issue of
/// another repository the hop brings back is refused, as the host
/// refused the hop before the route of the moved issue was listed, and
/// so is an issue that names the instance's words, for the shell knows
/// them not: the answer fails closed and no reader sees its body.
#[test]
fn an_issue_answer_is_not_handed_on_while_no_instance_is_named() {
    let call = || Call {
        arguments: vec![("number".to_string(), "41".to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let ask = || IssueAsk {
        port: "tickets",
        caller: None,
    };
    let refused = word(&crate::bindings::outcome_to_world(
        crate::transport::failure(Error::RefusedAfterSend(Rule::Redirect)).outcome,
    ));
    let elsewhere = answer_of(&chain().follow.recording, Form::Http);
    let here = String::from_utf8(elsewhere.body.clone())
        .expect("the recording is text")
        .replace("octo/elsewhere", "acme/widget");
    for body in [elsewhere.body.clone(), here.into_bytes()] {
        let (got, asked) = through(vec![answered(200, &[], &body)], || {
            crate::reads_rest::issue::Ask::ask(&mut ask(), "issues.get", call())
        });
        let got = got.err().expect("no issue is handed on unnamed");
        assert_eq!(
            word(&crate::bindings::outcome_to_world(got)),
            refused,
            "the answer is refused as the hop it may be"
        );
        assert_eq!(asked.len(), 1, "the issue read alone was asked");
    }
}
