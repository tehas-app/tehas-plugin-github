//! The blueprint writes' laws (tehas-app/tehas-plugin-github#56): each
//! write of `writes_blueprints` driven through a [`Writer`] over a
//! counting fake host, at the interface, against the in-tree adapter's
//! behaviour (the factory's console/github/src/port/blueprint_writes.rs
//! and console/github/src/markers.rs, cited at each law).
//!
//! The mapping the laws load is `tests/recorded/writes_blueprints/routes.json`:
//! the seven routes these writes and their reads name, as the route
//! table's own work names them, beside the committed origins. The
//! answers are the in-tree adapter's samples, byte for byte; the parity
//! cases are its fixtures, inputs and expected bytes
//! (`tests/recorded/writes_blueprints/PROVENANCE`).

use github_adapter::bindings::exports::tehas::adapter::site as wit_site;
use github_adapter::bindings::tehas::adapter::outcome as wo;
use github_adapter::markers_edit;
use github_adapter::reads_rest::issue as reads_issue;
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use github_adapter::writes_blueprints::{self as wb};
use github_adapter::writes_rest::Writer;
use github_adapter::writes_rest::{Field, Piece};
use serde_json::Value;
use tehas_ports::{Lost, Outcome, Passing, Refusal, Sent, Unread};

// ------------------------------------------------------------ the fakes

/// A counting fake host: every request it is asked, and its replies in
/// turn, the last one again past them.
struct Counting {
    asked: Vec<Outbound>,
    replies: Vec<Result<Answer, Error>>,
}

impl Transport for Counting {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        self.asked.push(request.clone());
        match self.replies.len() {
            0 => Ok(status(599, "")),
            1 => self.replies[0].clone(),
            _ => self.replies.remove(0),
        }
    }
}

fn host(replies: Vec<Result<Answer, Error>>) -> Counting {
    Counting {
        asked: Vec::new(),
        replies,
    }
}

fn status(code: u16, body: &str) -> Answer {
    Answer {
        status: code,
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    }
}

fn ok(code: u16, body: &str) -> Result<Answer, Error> {
    Ok(status(code, body))
}

fn timeout() -> Result<Answer, Error> {
    Err(Error::Timeout(wo::Sent::Maybe))
}

fn mapping() -> Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping")
}

fn sample(name: &str) -> String {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/writes_blueprints")
        .join(name);
    std::fs::read_to_string(at).expect("a sample")
}

/// `sample` with its fields set.
fn with(name: &str, fields: &[(&str, Value)]) -> String {
    let mut v: Value = serde_json::from_str(&sample(name)).expect("json");
    for (k, x) in fields {
        v[*k] = x.clone();
    }
    v.to_string()
}

fn ours() -> wo::Actor {
    wo::Actor::Ours(wo::Scope::Full)
}

/// The factory's account id the in-tree samples carry
/// (comment-7-question.json, its user).
const BOT: u64 = 100001;

/// A comment's revision as both comment reads give it
/// (src/reads_rest.rs, `text_sum`): the sha256 of its body, carriage
/// returns dropped.
fn sum_of(body: &str) -> String {
    tehas_core::sum::sha256_hex(body.replace('\r', "").as_bytes())
}

/// The revision of the question comment with no marker
/// ([`plain_question`]).
fn question_at() -> String {
    sum_of("Which defaults: the shipped ones or the site's?")
}

/// The revision of the question comment as recorded, its marker in.
fn marked_at() -> String {
    let v: Value = serde_json::from_str(&sample("comment-7-question.json")).expect("json");
    sum_of(v["body"].as_str().expect("a body"))
}

/// The body sent by request `i`, as JSON.
fn sent(fake: &Counting, i: usize) -> Value {
    serde_json::from_slice(fake.asked[i].body.as_deref().expect("a body")).expect("json")
}

fn methods(fake: &Counting) -> Vec<String> {
    fake.asked.iter().map(|o| o.method.clone()).collect()
}

/// The revision of a title and a body, as the plugin's reads give it
/// (src/reads_graphql.rs `revision_of`, the factory's `text_revision`).
fn revision_of(title: &str, body: &str) -> String {
    let title = title.replace(['\r', '\n'], "");
    let body = body.replace('\r', "");
    format!(
        "{}:{}",
        tehas_core::sum::sha256_hex(title.as_bytes()),
        tehas_core::sum::sha256_hex(body.as_bytes())
    )
}

fn issue_7_revision() -> String {
    let v: Value = serde_json::from_str(&sample("issue-7.json")).expect("json");
    revision_of(
        v["title"].as_str().unwrap_or_default(),
        v["body"].as_str().unwrap_or_default(),
    )
}

fn new_blueprint(title: &str, body: &str) -> wo::NewBlueprint {
    wo::NewBlueprint {
        title: title.to_string(),
        body: wo::Body::Text(body.to_string()),
        markers: Vec::new(),
    }
}

fn none() -> wo::MarkerEdit {
    wo::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    }
}

fn question(blueprint: &str, turn: u32) -> wo::Marker {
    wo::Marker::Question(wo::MarkerQuestion {
        kind: wo::QuestionKind::Plan,
        blueprint: blueprint.to_string(),
        turn,
    })
}

/// A project's own marker of the kind `name`, with no key or field.
fn project(name: &str) -> wo::Marker {
    wo::Marker::Project(wo::MarkerProject {
        name: name.to_string(),
        key: None,
        fields: Vec::new(),
    })
}

fn invalid<V>() -> Result<V, Outcome> {
    Err(Outcome::Refused(Refusal::Invalid))
}

fn unsupported<V>() -> Result<V, Outcome> {
    Err(Outcome::Refused(Refusal::Unsupported))
}

fn maybe(why: Passing) -> Outcome {
    Outcome::Unavailable {
        why,
        sent: Sent::Maybe,
    }
}

/// Texts holding our marker syntax, as the in-tree laws hold them
/// (blueprint_writes.rs:618 and :1549; markers.rs:254 `foreign_text`):
/// a wrapped marker, a closing wrapper, another case and white space,
/// and a bare marker.
const MARKED: &[&str] = &[
    "Text <!-- tehas:hold-cleared --> here",
    "a closing <!-- /tehas:last-attempt -->",
    "<!--  TEHAS:anything -->",
    "Text.\n\ntehas:blocked by=3",
];

// ------------------------------------------------- (a) open, (e) marks

/// in-tree :28-42: one POST of the title and the body, and the new
/// issue's number and link.
#[test]
fn an_open_makes_one_post_of_its_title_and_body() {
    let m = mapping();
    let mut fake = host(vec![ok(201, &sample("issue-created.json"))]);
    let by = ours();
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        Some(&by),
        vec!["The body.".into(), "A title".into()],
    );
    let got = wb::open_blueprint(&mut w, &new_blueprint("A title", "The body.")).expect("opened");
    assert_eq!(got.id, "42");
    assert_eq!(got.link, "https://github.com/acme/widget/issues/42");
    assert_eq!(methods(&fake), ["POST"]);
    assert_eq!(fake.asked[0].path, "/repos/{owner}/{repo}/issues");
    assert_eq!(
        sent(&fake, 0),
        serde_json::json!({"title": "A title", "body": "The body."})
    );
}

/// in-tree :30-36 and :618: markers given at open are `Unsupported`, a
/// summed body and a marked title or body `Invalid`, each with nothing
/// sent.
#[test]
fn an_open_with_markers_a_summed_body_or_marked_text_sends_nothing() {
    let m = mapping();
    let mut with_marker = new_blueprint("t", "b");
    with_marker.markers = vec![wo::Marker::HoldCleared];
    let summed = wo::NewBlueprint {
        title: "t".into(),
        body: wo::Body::Summed(wo::Sum {
            sha256: "a".repeat(64),
            len: "1".into(),
        }),
        markers: Vec::new(),
    };
    let mut cases = vec![(with_marker, unsupported()), (summed, invalid())];
    for marked in MARKED {
        cases.push((new_blueprint("t", marked), invalid()));
        cases.push((new_blueprint(marked, "b"), invalid()));
    }
    for (new, want) in cases {
        let mut fake = host(vec![ok(201, &sample("issue-created.json"))]);
        let given = vec![new.title.clone(), "t".into(), "b".into()];
        let mut w = Writer::new(&mut fake, Some(&m), None, given);
        let got = wb::open_blueprint(&mut w, &new).map(|_| ());
        assert_eq!(got, want, "{:?}", new.title);
        assert!(fake.asked.is_empty(), "{:?}: sent", new.title);
    }
}

/// in-tree :337-374 (`read_issue`) and :806: an answer whose link names
/// another repository than its own repository field is
/// `Unread(Inconsistent)`; a link of another number too; an answer that
/// does not read is `Unread(Malformed)`.
#[test]
fn an_open_answered_from_another_repository_is_inconsistent() {
    let m = mapping();
    for (answer, want) in [
        (
            with(
                "issue-created.json",
                &[(
                    "html_url",
                    "https://github.com/other/widget/issues/42".into(),
                )],
            ),
            Unread::Inconsistent,
        ),
        (
            with(
                "issue-created.json",
                &[(
                    "repository_url",
                    "https://api.github.com/repos/other/widget".into(),
                )],
            ),
            Unread::Inconsistent,
        ),
        (
            with(
                "issue-created.json",
                &[(
                    "html_url",
                    "https://github.com/acme/widget/issues/43".into(),
                )],
            ),
            Unread::Inconsistent,
        ),
        ("{".to_string(), Unread::Malformed),
        (
            with("issue-created.json", &[("number", Value::Null)]),
            Unread::Malformed,
        ),
    ] {
        let mut fake = host(vec![ok(201, &answer)]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["t".into(), "b".into()]);
        let got = wb::open_blueprint(&mut w, &new_blueprint("t", "b")).map(|_| ());
        assert_eq!(got, Err(Outcome::Unread(want)), "{answer}");
        assert_eq!(fake.asked.len(), 1);
    }
}

/// in-tree :1023: an open that may have landed stays `sent: Maybe`, and
/// nothing reads or sends after it.
#[test]
fn an_open_that_may_have_landed_stays_maybe_and_is_never_resent() {
    let m = mapping();
    for (reply, why) in [
        (timeout(), Passing::Timeout),
        (ok(502, ""), Passing::Server),
    ] {
        let mut fake = host(vec![reply]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["t".into(), "b".into()]);
        let got = wb::open_blueprint(&mut w, &new_blueprint("t", "b")).map(|_| ());
        assert_eq!(got, Err(maybe(why)));
        assert_eq!(methods(&fake), ["POST"]);
    }
}

// -------------------------------------------------------- (c) comment

fn comment_writer<'a>(fake: &'a mut Counting, m: &'a Mapping, body: &str) -> Writer<'a, Counting> {
    Writer::new(fake, Some(m), None, vec!["7".into(), body.into()])
}

/// in-tree :120-135: the issue read first, then one POST of the body;
/// the answer is the comment's id and its link on that issue.
#[test]
fn a_comment_reads_the_issue_then_posts_its_body() {
    let m = mapping();
    let body = "The plan is ready for review.";
    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        ok(201, &sample("comment-created.json")),
    ]);
    let mut w = comment_writer(&mut fake, &m, body);
    let got = wb::comment(&mut w, &"7".to_string(), body, &[]).expect("posted");
    assert_eq!(got.id, "2501234567");
    assert_eq!(
        got.link,
        "https://github.com/acme/widget/issues/7#issuecomment-2501234567"
    );
    assert_eq!(methods(&fake), ["GET", "POST"]);
    assert_eq!(
        fake.asked[1].path,
        "/repos/{owner}/{repo}/issues/{no}/comments"
    );
    assert_eq!(fake.asked[1].args, [("no".to_string(), "7".to_string())]);
    assert_eq!(sent(&fake, 1), serde_json::json!({"body": body}));
}

/// in-tree :126-129, :538 and :806: markers on a comment are
/// `Unsupported`, a marked body `Invalid`, both with nothing sent; a
/// pull request's number is `NotFound` after the read alone; a
/// comment's link on another issue or repository is
/// `Unread(Inconsistent)`.
#[test]
fn a_comment_with_markers_marked_text_or_on_a_pull_request_posts_nothing() {
    let m = mapping();
    let mut fake = host(vec![ok(200, &sample("issue-7.json"))]);
    let mut w = comment_writer(&mut fake, &m, "b");
    assert_eq!(
        wb::comment(&mut w, &"7".to_string(), "b", &[wo::Marker::HoldCleared]).map(|_| ()),
        unsupported()
    );
    for marked in MARKED {
        let mut w = comment_writer(&mut fake, &m, marked);
        assert_eq!(
            wb::comment(&mut w, &"7".to_string(), marked, &[]).map(|_| ()),
            invalid(),
            "{marked}"
        );
    }
    assert!(fake.asked.is_empty());

    let mut fake = host(vec![ok(200, &sample("pull-8.json"))]);
    let mut w = Writer::new(&mut fake, Some(&m), None, vec!["8".into(), "b".into()]);
    assert_eq!(
        wb::comment(&mut w, &"8".to_string(), "b", &[]).map(|_| ()),
        Err(Outcome::NotFound)
    );
    assert_eq!(methods(&fake), ["GET"]);

    for link in [
        "https://github.com/other/widget/issues/7#issuecomment-2501234567",
        "https://github.com/acme/widget/issues/8#issuecomment-2501234567",
    ] {
        let mut fake = host(vec![
            ok(200, &sample("issue-7.json")),
            ok(
                201,
                &with("comment-created.json", &[("html_url", link.into())]),
            ),
        ]);
        let mut w = comment_writer(&mut fake, &m, "b");
        assert_eq!(
            wb::comment(&mut w, &"7".to_string(), "b", &[]).map(|_| ()),
            Err(Outcome::Unread(Unread::Inconsistent)),
            "{link}"
        );
    }
}

/// The common rules' send once: a comment that may have landed is never
/// sent again and stays `sent: Maybe`. No read follows it: none gives the
/// comment's id, and an issue that does not show it yet says nothing.
#[test]
fn a_comment_that_may_have_landed_stays_maybe_and_is_never_resent() {
    let m = mapping();
    let before = sample("issue-7.json");
    for (reply, why) in [
        (timeout(), Passing::Timeout),
        (ok(500, ""), Passing::Server),
    ] {
        let mut fake = host(vec![ok(200, &before), reply, ok(200, &before)]);
        let mut w = comment_writer(&mut fake, &m, "b");
        let got = wb::comment(&mut w, &"7".to_string(), "b", &[]).map(|_| ());
        assert_eq!(got, Err(maybe(why)));
        assert_eq!(methods(&fake), ["GET", "POST"], "{why:?}: one post");
    }
}

/// in-tree :467: a read before the write that fails is its outcome,
/// `sent: No`, with no write.
#[test]
fn the_read_before_a_comment_or_an_edit_fails_with_no_write() {
    let m = mapping();
    for (reply, want) in [
        (
            ok(503, ""),
            Outcome::Unavailable {
                why: Passing::Server,
                sent: Sent::No,
            },
        ),
        (ok(404, ""), Outcome::NotFound),
    ] {
        let mut fake = host(vec![reply.clone()]);
        let mut w = comment_writer(&mut fake, &m, "b");
        let got = wb::comment(&mut w, &"7".to_string(), "b", &[]).map(|_| ());
        assert_eq!(got, Err(want.clone()));
        assert_eq!(methods(&fake), ["GET"]);

        let mut fake = host(vec![reply]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["b".into(), "7".into()]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some("b"),
            &none(),
            &issue_7_revision(),
        )
        .map(|_| ());
        assert_eq!(got, Err(want));
        assert_eq!(methods(&fake), ["GET"]);
    }
}

// ----------------------------------------------------------- (b) edit

fn edit_writer<'a>(fake: &'a mut Counting, m: &'a Mapping, words: &[&str]) -> Writer<'a, Counting> {
    let mut given: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    given.push("7".into());
    Writer::new(fake, Some(m), None, given)
}

/// in-tree :52-95: the issue read, its revision held to `since`, then
/// one PATCH of what is given, and the issue's link.
#[test]
fn an_edit_reads_the_issue_then_patches_only_what_it_is_given() {
    let m = mapping();
    for (title, body, want) in [
        (
            Some("New title"),
            Some("New body."),
            serde_json::json!({"title": "New title", "body": "New body."}),
        ),
        (
            None,
            Some("New body."),
            serde_json::json!({"body": "New body."}),
        ),
        (
            Some("New title"),
            None,
            serde_json::json!({"title": "New title"}),
        ),
    ] {
        let words: Vec<&str> = title.into_iter().chain(body).collect();
        let mut fake = host(vec![
            ok(200, &sample("issue-7.json")),
            ok(200, &sample("issue-7.json")),
        ]);
        let mut w = edit_writer(&mut fake, &m, &words);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            title,
            body,
            &none(),
            &issue_7_revision(),
        )
        .expect("edited");
        assert_eq!(got, "https://github.com/acme/widget/issues/7");
        assert_eq!(methods(&fake), ["GET", "PATCH"]);
        assert_eq!(fake.asked[1].path, "/repos/{owner}/{repo}/issues/{no}");
        assert_eq!(fake.asked[1].args, [("no".to_string(), "7".to_string())]);
        assert_eq!(sent(&fake, 1), want);
    }
    // Nothing given: the read alone (in-tree :85-87 and :605).
    let mut fake = host(vec![ok(200, &sample("issue-7.json"))]);
    let mut w = edit_writer(&mut fake, &m, &[]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        None,
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7")
    );
    assert_eq!(methods(&fake), ["GET"]);
}

/// Law (b), in-tree :68-71 and :435: an edit of an issue no longer at
/// `since` is `Conflict(Changed)`, with no PATCH.
#[test]
fn an_edit_at_a_stale_revision_is_a_conflict_with_no_patch() {
    let m = mapping();
    for since in ["stale".to_string(), revision_of("Another title", "x")] {
        let mut fake = host(vec![ok(200, &sample("issue-7.json"))]);
        let mut w = edit_writer(&mut fake, &m, &["New body."]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some("New body."),
            &none(),
            &since,
        );
        assert_eq!(got, Err(Outcome::Conflict(Lost::Changed)));
        assert_eq!(methods(&fake), ["GET"]);
    }
}

/// in-tree :60-64, :72-77, :548, :558 and :587: a marker edit is
/// `Unsupported` and a marked text `Invalid`, with nothing sent; a new
/// body over a site body that holds a marker keeps it where it stood, in
/// one PATCH (the port: "Markers not named in `markers` are kept";
/// tehas-app/tehas-plugin-github#325), and a title alone is made; a pull
/// request is `NotFound`. The law was named
/// `an_edit_with_markers_or_over_a_marked_body_sends_no_patch` while a
/// new body over a marked body was refused; that name is gone with
/// that rule.
#[test]
fn an_edit_with_markers_is_refused_and_a_new_body_keeps_a_stored_marker() {
    let m = mapping();
    let set = wo::MarkerEdit {
        set: vec![wo::Marker::HoldCleared],
        drop: Vec::new(),
    };
    let drop = wo::MarkerEdit {
        set: Vec::new(),
        drop: vec![(wo::MarkerKind::Blocked, None)],
    };
    let mut fake = host(vec![ok(200, &sample("issue-7.json"))]);
    for edit in [set, drop] {
        let mut w = edit_writer(&mut fake, &m, &["b"]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some("b"),
            &edit,
            &issue_7_revision(),
        );
        assert_eq!(got, unsupported());
    }
    for marked in MARKED {
        let mut w = edit_writer(&mut fake, &m, &[marked]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some(marked),
            &none(),
            &issue_7_revision(),
        );
        assert_eq!(got, invalid(), "{marked}");
        let mut w = edit_writer(&mut fake, &m, &[marked]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            Some(marked),
            None,
            &none(),
            &issue_7_revision(),
        );
        assert_eq!(got, invalid(), "{marked}");
    }
    assert!(fake.asked.is_empty());

    let marked_body = "One page.\n\n<!-- tehas:blocked by=3 -->";
    let read = with("issue-7.json", &[("body", marked_body.into())]);
    let at = revision_of("Plan: the widget's settings page", marked_body);
    let mut fake = host(vec![ok(200, &read), ok(200, &read), ok(200, &read)]);
    let mut w = edit_writer(&mut fake, &m, &["b"]);
    let got = wb::edit(&mut w, &"7".to_string(), None, Some("b"), &none(), &at);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({"body": "b\n\n<!-- tehas:blocked by=3 -->"}),
        "the new body keeps the stored body's marker where it stood"
    );
    let mut w = edit_writer(&mut fake, &m, &["t"]);
    let got = wb::edit(&mut w, &"7".to_string(), Some("t"), None, &none(), &at);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH", "GET", "PATCH"]);
    assert_eq!(sent(&fake, 3), serde_json::json!({"title": "t"}));

    let mut fake = host(vec![ok(200, &sample("pull-8.json"))]);
    let mut w = Writer::new(&mut fake, Some(&m), None, vec!["b".into(), "8".into()]);
    let got = wb::edit(
        &mut w,
        &"8".to_string(),
        None,
        Some("b"),
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(got, Err(Outcome::NotFound));
    assert_eq!(methods(&fake), ["GET"]);
}

/// The factory's law blueprints::an_edit_moves_the_revision on the
/// recorded issue 7: the blueprint read through the plugin's own read,
/// its `body` (the port: "without our markers") with a line added, and
/// edited with that body at the read's revision. The port keeps the
/// markers not named, so the round trip is not refused: the issue is
/// read once more and one PATCH goes.
#[test]
fn a_blueprint_read_back_and_edited_is_not_refused() {
    let (text, before) = read_back_7();
    let body = format!("{}\n\nEdited.", before.body);

    let m = mapping();
    let mut fake = host(vec![ok(200, &text), ok(200, &text), ok(200, &text)]);
    let mut w = edit_writer(&mut fake, &m, &[&body]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&body),
        &none(),
        &before.revision,
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "the body read back, edited at the read's revision; asked {:?}",
        methods(&fake)
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({
            "body": "<!-- tehas:link blueprint=7 -->\r\nDo it.\r\n\r\n\
                     <!-- tehas:finish issue=8 result=opened -->\n\nEdited."
        }),
        "the link marker and issue 8's finish kept where they stood"
    );
}

/// Blueprint 7 of the recording tests/recorded/reads_issue/issues-get-7.json
/// read through the plugin's own read: the site's answer to the edit's
/// read of it, and the blueprint, whose `body` keeps issue 8's `finish`
/// marker as text.
fn read_back_7() -> (String, wit_site::Blueprint) {
    let recording = {
        let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/recorded/reads_issue/issues-get-7.json");
        std::fs::read(at).expect("the recording")
    };
    let mut asked = Vec::new();
    let mut read_host = |op: &str, _: routes::Call| -> Result<reads_issue::Answered, Outcome> {
        asked.push(op.to_string());
        Ok(reads_issue::Answered {
            headers: Vec::new(),
            body: recording.clone(),
        })
    };
    let depth = wit_site::Depth::Cut(wo::DepthCut { notes: 0 });
    let before = reads_issue::blueprint(&mut read_host, "7", &depth).expect("the blueprint");
    assert_eq!(asked, ["issues.get"]);
    assert_eq!(
        before.body,
        "Do it.\r\n\r\n<!-- tehas:finish issue=8 result=opened -->"
    );
    // The site's answer to the edit's own read: the same issue with the
    // `repository_url` every GitHub issue answer carries and the
    // recording of the read leaves out, which the write holds its link
    // to.
    let mut site: Value = serde_json::from_slice(&recording).expect("json");
    site["repository_url"] = "https://api.github.com/repos/acme/widget".into();
    (site.to_string(), before)
}

/// tehas-app/tehas-plugin-github#325: the read-back body takes back
/// only the other items' markers the stored body holds. A marker of
/// ours the read did not give is forged and `Invalid`, with no PATCH:
/// one of this blueprint, bare or wrapped, or one in a code span that
/// does not close, with no request at all; another item's marker the
/// stored body does not hold, or holds fewer times, after the read
/// alone. A marker quoted in a code span is no marker but the text's
/// words (tehas-app/tehas-plugin-github#339): it forges nothing, and the
/// edit goes in one PATCH.
#[test]
fn a_read_back_body_that_forges_a_marker_is_refused_invalid() {
    let (text, before) = read_back_7();
    let m = mapping();
    let before_read = [
        "<!-- tehas:link blueprint=7 -->",
        "<!-- tehas:finish issue=7 result=opened -->",
        "tehas:finish issue=7 result=opened",
        "`<!-- tehas:link blueprint=7 -->",
        "`a` <!-- tehas:finish issue=8 result=opened --> `b`",
        "<!-- tehas:finish issue=9 result=opened",
        "<!-- tehas:blocked by=3 -->",
        // A link's field names no blueprint of the reader's table, so
        // the reader of 7 reads it as 7's own.
        "<!-- tehas:link blueprint=8 -->",
    ];
    for forged in before_read {
        let body = format!("{}\n\n{forged}", before.body);
        let mut fake = host(vec![ok(200, &text), ok(200, &text)]);
        let mut w = edit_writer(&mut fake, &m, &[&body]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some(&body),
            &none(),
            &before.revision,
        );
        assert_eq!(got, invalid(), "{forged}");
        assert!(fake.asked.is_empty(), "{forged}");
    }
    let after_read = [
        "<!-- tehas:finish issue=9 result=opened -->",
        "<!-- tehas:finish issue=8 result=opened -->",
        "<!-- tehas:park issue=8 -->",
    ];
    for forged in after_read {
        let body = format!("{}\n\n{forged}", before.body);
        let mut fake = host(vec![ok(200, &text), ok(200, &text)]);
        let mut w = edit_writer(&mut fake, &m, &[&body]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some(&body),
            &none(),
            &before.revision,
        );
        assert_eq!(got, invalid(), "{forged}");
        assert_eq!(methods(&fake), ["GET"], "{forged}");
    }
    let cited = "`<!-- tehas:finish issue=8 result=opened -->`";
    let body = format!("{}\n\n{cited}", before.body);
    let mut fake = host(vec![ok(200, &text), ok(200, &text)]);
    let mut w = edit_writer(&mut fake, &m, &[&body]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&body),
        &none(),
        &before.revision,
    );
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({
            "body": format!(
                "<!-- tehas:link blueprint=7 -->\r\nDo it.\r\n\r\n\
                 <!-- tehas:finish issue=8 result=opened -->\n\n{cited}"
            )
        })
    );
}

/// tehas-app/tehas-plugin-github#325: markers named in `markers` with
/// the read-back body are `Unsupported`, with nothing sent, as before.
#[test]
fn a_read_back_body_with_markers_named_is_unsupported() {
    let (text, before) = read_back_7();
    let m = mapping();
    let body = format!("{}\n\nEdited.", before.body);
    let set = wo::MarkerEdit {
        set: vec![wo::Marker::HoldCleared],
        drop: Vec::new(),
    };
    let drop = wo::MarkerEdit {
        set: Vec::new(),
        drop: vec![(wo::MarkerKind::Link, None)],
    };
    for edit in [set, drop] {
        let mut fake = host(vec![ok(200, &text), ok(200, &text)]);
        let mut w = edit_writer(&mut fake, &m, &[&body]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some(&body),
            &edit,
            &before.revision,
        );
        assert_eq!(got, unsupported());
        assert!(fake.asked.is_empty());
    }
}

/// The title of the sample issue 7, for the revision of a body put in
/// its place.
const TITLE_7: &str = "Plan: the widget's settings page";

/// Blueprint 7 edited to `body` over a stored body `stored`, at the
/// stored body's revision: the outcome and the site's fake.
fn edit_over(stored: &str, body: &str) -> (Result<String, Outcome>, Counting) {
    let m = mapping();
    let read = with("issue-7.json", &[("body", stored.into())]);
    let at = revision_of(TITLE_7, stored);
    let mut fake = host(vec![ok(200, &read), ok(200, &read), ok(200, &read)]);
    let mut w = edit_writer(&mut fake, &m, &[body]);
    let got = wb::edit(&mut w, &"7".to_string(), None, Some(body), &none(), &at);
    (got, fake)
}

/// tehas-app/tehas-plugin-github#325: a stored body that holds marker
/// syntax the read leaves in its text and the edit could not give back
/// (a wrapper in a quote or between two code spans, another item's
/// wrapper left open, an industry wrapper on a later line) is
/// `Unsupported` after the read, with no PATCH, as before the read-back
/// edit: the PATCH would take those bytes out. Every case is tried
/// before the law fails, so a failure names each one. A wrapper quoted
/// in a code span is the text's words, which the edit can give back
/// (tehas-app/tehas-plugin-github#339): the edit goes in one PATCH, the
/// new text in place of the old, the item's own marker kept.
#[test]
fn a_stored_body_with_marker_syntax_the_edit_cannot_give_back_is_unsupported() {
    let mut wrong = Vec::new();
    for stored in [
        "Do it.\n\n`a` <!-- tehas:link blueprint=7 --> `b`",
        "Do it.\n\n<!-- tehas:finish issue=8 result=opened",
        "Do it.\n\n> <!-- tehas:finish issue=8 result=opened -->",
        "<!-- tehas:link blueprint=7 -->\nDo it.\n\n`a` <!-- tehas:finish issue=8 result=opened --> `b`",
        "<!-- tehas:link blueprint=7 -->\nDo it.\n\n<!-- tehas:finish issue=8 result=opened",
        "Do it.\n\n<!-- industry:hold -->",
        "<!-- tehas:link blueprint=7 -->\nDo it.\n\n<!-- industry:hold -->",
    ] {
        let (got, fake) = edit_over(stored, "New");
        if got != unsupported() || methods(&fake) != ["GET"] {
            wrong.push((stored, got, methods(&fake)));
        }
    }
    for (stored, want) in [
        ("Do it.\n\n`<!-- tehas:link blueprint=7 -->`", "New"),
        (
            "<!-- tehas:link blueprint=7 -->\nDo it.\n\n`<!-- tehas:finish issue=8 result=opened -->`",
            "<!-- tehas:link blueprint=7 -->\nNew",
        ),
    ] {
        let (got, fake) = edit_over(stored, "New");
        let patched = (methods(&fake) == ["GET", "PATCH"]).then(|| sent(&fake, 1));
        if got.is_err() || patched != Some(serde_json::json!({ "body": want })) {
            wrong.push((stored, got, methods(&fake)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// tehas-app/tehas-plugin-github#325: the read-back body with a line
/// added that ends in a line end, or with a blank line ahead of it, is
/// the text the read trims it to: it goes in one PATCH, the markers
/// kept where they stood, the text as the call gave it.
#[test]
fn a_read_back_body_with_a_line_end_or_a_blank_line_around_it_goes() {
    let (text, before) = read_back_7();
    let m = mapping();
    for (body, want) in [
        (
            format!("{}\n\nEdited.\n", before.body),
            "<!-- tehas:link blueprint=7 -->\r\nDo it.\r\n\r\n\
             <!-- tehas:finish issue=8 result=opened -->\n\nEdited.\n",
        ),
        (
            format!("\n{}\n\nEdited.", before.body),
            "<!-- tehas:link blueprint=7 -->\r\n\nDo it.\r\n\r\n\
             <!-- tehas:finish issue=8 result=opened -->\n\nEdited.",
        ),
    ] {
        let mut fake = host(vec![ok(200, &text), ok(200, &text), ok(200, &text)]);
        let mut w = edit_writer(&mut fake, &m, &[&body]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some(&body),
            &none(),
            &before.revision,
        );
        assert_eq!(
            got.as_deref(),
            Ok("https://github.com/acme/widget/issues/7"),
            "{body:?}"
        );
        assert_eq!(methods(&fake), ["GET", "PATCH"], "{body:?}");
        assert_eq!(
            sent(&fake, 1),
            serde_json::json!({ "body": want }),
            "{body:?}"
        );
    }
    // The read-back body with only a line end added is no change.
    let body = format!("{}\n", before.body);
    let mut fake = host(vec![ok(200, &text), ok(200, &text)]);
    let mut w = edit_writer(&mut fake, &m, &[&body]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&body),
        &none(),
        &before.revision,
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7")
    );
    assert_eq!(methods(&fake), ["GET"]);
}

/// tehas-app/tehas-plugin-github#325, changed on purpose by
/// tehas-app/tehas-plugin-github#353: where another item's marker
/// stands, a stored body with a marker of the item amid its text is no
/// longer refused. The marker's anchor is the first line the edit
/// changes, so it stays at the start of the change, before the new
/// text, and the edit goes in one PATCH.
#[test]
fn a_marker_of_the_item_amid_a_text_beside_another_items_marker_is_kept_in_place() {
    let stored = "<!-- tehas:finish issue=8 result=opened -->\n\n\
                  <!-- tehas:blocked by=3 -->\n\nDo it.";
    let (got, fake) = edit_over(
        stored,
        "<!-- tehas:finish issue=8 result=opened -->\n\nNew.",
    );
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({
            "body": "<!-- tehas:finish issue=8 result=opened -->\n\n\
                     <!-- tehas:blocked by=3 -->\nNew."
        })
    );
}

/// tehas-app/tehas-plugin-github#353: a text edit of a body whose
/// markers of the item stand amid its text keeps each marker's bytes
/// and puts the new text around them, cut only at line ends. A marker
/// in the unchanged leading lines stays at its line, one in the
/// unchanged trailing lines moves with them, and the markers inside the
/// changed lines go, in their order, to the start of the change. So a
/// marker inside a rewritten paragraph goes before it, a run of blank
/// lines an editor collapsed takes the markers that stood in it to its
/// start, a CRLF body edited with LF or CRLF lines keeps the marker at
/// its line, and a text cut short before a marker leaves the marker
/// after it on its own line. Each goes in one PATCH. A new text that
/// would change how a kept marker reads, here a fence opened ahead of
/// it, is still `Unsupported` after the read, with no PATCH. Every case
/// is tried before the law fails, so a failure names each one.
#[test]
fn a_text_edit_keeps_the_markers_amid_the_text_where_they_stood() {
    let seeded = {
        let v: Value = serde_json::from_str(&seeded_7()).expect("json");
        v["body"].as_str().expect("a body").to_string()
    };
    let (read, _) = github_adapter::reads_rest::read_markers_of(&seeded, Some(7));
    let collapsed = read.replace("\n\n\n\n\n\n", "\n\n");
    assert_ne!(collapsed, read, "the seeded text holds the blank run");
    let seeded_markers = [
        "<!-- tehas:blocked by=x -->",
        "<!-- tehas:blocked by=1 -->",
        "<!-- tehas:blocked by=01 -->",
        "<!-- tehas:hold-cleared -->",
    ]
    .join("\n");
    let collapsed_want = seeded.replacen(
        &seeded
            [seeded.find("<!--").unwrap_or_default()..seeded.find("The plan:").unwrap_or_default()],
        &format!("{seeded_markers}\n"),
        1,
    );
    let blocked = "<!-- tehas:blocked by=3 -->";
    let finish = "<!-- tehas:finish issue=8 result=opened -->";
    let mut wrong = Vec::new();
    for (case, stored, text, want) in [
        (
            "a marker inside a rewritten paragraph",
            format!("First line.\n{blocked}\nSecond line.\n\nKept."),
            "A new paragraph.\n\nKept.".to_string(),
            format!("{blocked}\nA new paragraph.\n\nKept."),
        ),
        (
            "a marker inside a rewritten paragraph beside another item's marker",
            format!("{finish}\nFirst.\n{blocked}\nSecond."),
            format!("{finish}\nRewritten."),
            format!("{finish}\n{blocked}\nRewritten."),
        ),
        (
            "a collapsed blank run",
            seeded.clone(),
            collapsed.clone(),
            collapsed_want.clone(),
        ),
        (
            "CRLF edited with LF lines",
            format!("One.\r\n{blocked}\r\nTwo.\r\n\r\nThree."),
            "One.\nTwo.\n\nThree.\n\nFour.".to_string(),
            format!("One.\n{blocked}\r\nTwo.\n\nThree.\n\nFour."),
        ),
        (
            "CRLF edited with CRLF lines",
            format!("One.\r\n{blocked}\r\nTwo.\r\n\r\nThree."),
            "One.\r\nTwo.\r\n\r\nThree.\r\n\r\nFour.".to_string(),
            format!("One.\r\n{blocked}\r\nTwo.\r\n\r\nThree.\r\n\r\nFour."),
        ),
        (
            "a text cut short before a marker",
            format!("One.\nTwo.\n{blocked}\nThree."),
            "One.\nTwo.".to_string(),
            format!("One.\nTwo.\n{blocked}\n"),
        ),
    ] {
        let (got, fake) = edit_over(&stored, &text);
        let patched = (methods(&fake) == ["GET", "PATCH"]).then(|| sent(&fake, 1));
        if got.is_err() || patched != Some(serde_json::json!({ "body": want })) {
            wrong.push((case, got, patched));
            continue;
        }
        let (again, _) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
        let (_, before) = github_adapter::reads_rest::read_markers_of(&stored, Some(7));
        let (_, after) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
        let shapes = |ms: &[wo::Marker]| ms.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>();
        if shapes(&before) != shapes(&after) || again.trim_end() != text.trim_end() {
            wrong.push((case, Ok(again), None));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let (got, fake) = edit_over(&format!("One.\n{blocked}\nTwo."), "```\nOne.\nTwo.");
    assert_eq!(got, unsupported(), "a fence opened ahead of the marker");
    assert_eq!(methods(&fake), ["GET"]);
}

/// tehas-app/tehas-plugin-github#325: a new text that changes how the
/// kept site bytes read, here one that ends in an open code fence ahead
/// of the item's own marker, which would then stand in code, is
/// `Unsupported` after the read, with no PATCH.
#[test]
fn a_new_text_that_reshapes_the_kept_markers_is_unsupported() {
    let stored = "Do it.\n\n<!-- tehas:finish issue=8 result=opened -->\n\n\
                  <!-- tehas:blocked by=3 -->";
    let body = "Do it.\n\n<!-- tehas:finish issue=8 result=opened -->\n\n```";
    let (got, fake) = edit_over(stored, body);
    assert_eq!(got, unsupported());
    assert_eq!(methods(&fake), ["GET"]);
    // The same stored body with an ordinary text goes, the marker kept.
    let body = "Do it.\n\n<!-- tehas:finish issue=8 result=opened -->\n\nNew.";
    let (got, fake) = edit_over(stored, body);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({"body": format!("{body}\n\n<!-- tehas:blocked by=3 -->")})
    );
}

/// tehas-app/tehas-plugin-github#328: over a stored body that holds the
/// blueprint's own markers and no other item's, a new text that ends in
/// a line end, or starts with a blank line, is no marker and changes no
/// marker. It goes in one PATCH, the text as the call gave it and the
/// markers kept where they stood; a text that differs from the read text
/// by a line end alone goes too. A text that still cannot be placed,
/// here one that would leave the marker in an open code fence, is
/// `Unsupported` after the read, not `Invalid`. Every case is tried
/// before the law fails, so a failure names each one.
#[test]
fn a_text_with_a_line_end_around_it_over_a_body_of_own_markers_goes() {
    let mut wrong = Vec::new();
    for (stored, body, want) in [
        (
            "<!-- tehas:link blueprint=7 -->\nDo it.",
            "Do it.\n\nEdited.\n",
            "<!-- tehas:link blueprint=7 -->\nDo it.\n\nEdited.\n",
        ),
        (
            "<!-- tehas:link blueprint=7 -->\nDo it.",
            "\nDo it.\n\nEdited.",
            "<!-- tehas:link blueprint=7 -->\n\nDo it.\n\nEdited.",
        ),
        (
            "<!-- tehas:link blueprint=7 -->\nDo it.",
            "Do it.\n",
            "<!-- tehas:link blueprint=7 -->\nDo it.\n",
        ),
        (
            "Do it.\n\n<!-- tehas:blocked by=3 -->",
            "Edited.\n",
            "Edited.\n\n\n<!-- tehas:blocked by=3 -->",
        ),
    ] {
        let (got, fake) = edit_over(stored, body);
        let patched = (methods(&fake) == ["GET", "PATCH"]).then(|| sent(&fake, 1));
        if got.is_err() || patched != Some(serde_json::json!({ "body": want })) {
            wrong.push((stored, body, got, methods(&fake)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let (got, fake) = edit_over("Do it.\n\n<!-- tehas:blocked by=3 -->", "Do it.\n\n```\n");
    assert_eq!(got, unsupported());
    assert_eq!(methods(&fake), ["GET"]);
}

/// The seeded repository's blueprint 7 as the site answers it
/// (tests/recorded/rec-widget/issues-7.json): a paragraph, four markers
/// of its own each alone between blank lines, two of them unreadable,
/// then the plan with a file link and an image.
fn seeded_7() -> String {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/rec-widget/issues-7.json");
    std::fs::read_to_string(at).expect("the recording")
}

/// The seeded body with its marker paragraphs moved after its text, in
/// their order: the same text and the same markers, none amid the text.
fn markers_after_text(seeded: &str) -> String {
    let (markers, text): (Vec<&str>, Vec<&str>) = seeded
        .split("\n\n")
        .partition(|p| p.starts_with("<!-- tehas:"));
    format!("{}\n\n{}", text.join("\n\n"), markers.join("\n\n"))
}

/// The blueprint 7 the site answers with `body`, read through the
/// plugin's own read: the site's answer and the blueprint. The issue was
/// edited after it was opened, so the read asks its text with the last edit
/// too, answered by the same text beside the seeded recording of the edit.
fn read_seeded_7(body: &str) -> (String, wit_site::Blueprint) {
    let mut v: Value = serde_json::from_str(&seeded_7()).expect("json");
    v["body"] = body.into();
    let site = v.to_string();
    let edit_7 = {
        let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/recorded/rec-widget/g-BodyEdit-7.json");
        let edit = std::fs::read(at).expect("the recording");
        let mut edit: Value = serde_json::from_slice(&edit).expect("json");
        for part in ["number", "title", "body"] {
            edit["data"]["repository"]["issue"][part] = v[part].clone();
        }
        edit.to_string().into_bytes()
    };
    let mut asked = Vec::new();
    let mut read_host = |op: &str, _: routes::Call| -> Result<reads_issue::Answered, Outcome> {
        asked.push(op.to_string());
        Ok(reads_issue::Answered {
            headers: Vec::new(),
            body: match op {
                reads_issue::ISSUE_TEXT => edit_7.clone(),
                _ => site.as_bytes().to_vec(),
            },
        })
    };
    let depth = wit_site::Depth::Cut(wo::DepthCut { notes: 0 });
    let before = reads_issue::blueprint(&mut read_host, "7", &depth).expect("the blueprint");
    assert_eq!(asked[0], "issues.get");
    (site, before)
}

/// tehas-app/tehas-plugin-github#344: a blueprint whose body holds the
/// seeded blueprint 7's four markers of its own, two of them
/// unreadable, after its text, read through the plugin's own read and
/// edited with its own text and a line added at the read's revision, no
/// marker named, is one PATCH: the port keeps the markers not named,
/// and an unreadable marker is a marker the read gives. Every marker,
/// the two unreadable ones too, stays byte for byte where it stood, and
/// read back the body gives the new text and the same four markers in
/// the same order.
///
/// The seeded blueprint 7 itself holds those markers amid its text. That
/// edit goes too, in one PATCH, since tehas-app/tehas-plugin-github#353:
/// the text goes in cuts at its line ends (`writes_rest::Piece::Cut`)
/// around the markers kept where they stood, so the body sent is the
/// seeded body with the line added, and read back it gives the new text
/// and the same four markers in the same order.
#[test]
fn a_text_edit_keeps_an_unreadable_marker_byte_for_byte() {
    let v: Value = serde_json::from_str(&seeded_7()).expect("json");
    let seeded = v["body"].as_str().expect("a body").to_string();
    let stored = markers_after_text(&seeded);
    let (site, before) = read_seeded_7(&stored);
    let shapes = |ms: &[wo::Marker]| ms.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>();
    assert_eq!(before.markers.len(), 4, "{:?}", shapes(&before.markers));
    assert!(
        matches!(before.markers[0], wo::Marker::Unreadable(_))
            && matches!(before.markers[2], wo::Marker::Unreadable(_)),
        "{:?}",
        shapes(&before.markers)
    );

    let body = format!("{}\n\nA line added.", before.body);
    let m = mapping();
    let mut fake = host(vec![ok(200, &site), ok(200, &site), ok(200, &site)]);
    let mut w = edit_writer(&mut fake, &m, &[&body]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&body),
        &none(),
        &before.revision,
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "asked {:?}",
        methods(&fake)
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    let want = stored.replacen(&before.body, &body, 1);
    assert_ne!(want, stored);
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
    let (text, markers) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
    assert_eq!(text, body, "the new text read back");
    assert_eq!(
        shapes(&markers),
        shapes(&before.markers),
        "the same markers"
    );

    let (site, before) = read_seeded_7(&seeded);
    let body = format!("{}\n\nA line added.", before.body);
    let mut fake = host(vec![ok(200, &site), ok(200, &site)]);
    let mut w = edit_writer(&mut fake, &m, &[&body]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&body),
        &none(),
        &before.revision,
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "the seeded blueprint 7, its markers amid its text"
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    let want = format!("{seeded}\n\nA line added.");
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
    let (text, markers) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
    assert_eq!(text, body, "the new text read back");
    assert_eq!(
        shapes(&markers),
        shapes(&before.markers),
        "the same markers"
    );
}

/// tehas-app/tehas-plugin-github#353, the comment's twin: our comment
/// whose body is the seeded blueprint 7's, its four markers amid its
/// text, two of them unreadable, edited with the text its read gives and
/// a line added, no marker named, is one PATCH of the seeded body with
/// the line added: every marker byte for byte where it stood. An
/// unreadable marker set by the call is still refused, with nothing
/// sent.
#[test]
fn a_comment_text_edit_keeps_the_markers_amid_its_text_where_they_stood() {
    let v: Value = serde_json::from_str(&seeded_7()).expect("json");
    let seeded = v["body"].as_str().expect("a body").to_string();
    let (read, before) = github_adapter::reads_rest::read_markers_of(&seeded, Some(7));
    assert_eq!(before.len(), 4);
    let text = format!("{read}\n\nA line added.");
    let want = format!("{seeded}\n\nA line added.");
    let m = mapping();
    let by = ours();
    let stored = with(
        "comment-7-question.json",
        &[("body", seeded.clone().into())],
    );
    let landed = with("comment-7-question.json", &[("body", want.clone().into())]);
    let mut fake = host(vec![ok(200, &stored), ok(200, &landed)]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, &text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        &text,
        &none(),
        &sum_of(&seeded),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002"),
        "asked {:?}",
        methods(&fake)
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
    let (again, after) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
    let shapes = |ms: &[wo::Marker]| ms.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>();
    assert_eq!(again, text, "the new text read back");
    assert_eq!(shapes(&after), shapes(&before), "the same markers");

    let set = wo::MarkerEdit {
        set: vec![wo::Marker::Unreadable(wo::MarkerUnreadable {
            kind: wo::MarkerKind::Blocked,
        })],
        drop: Vec::new(),
    };
    let mut fake = host(vec![ok(200, &stored)]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, &text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        &text,
        &set,
        &sum_of(&seeded),
    );
    assert!(got.is_err(), "an unreadable marker set is refused");
    assert!(!methods(&fake).contains(&"PATCH".to_string()));
}

/// tehas-app/tehas-plugin-github#339: a cite of a marker, the marker's
/// words quoted as code as the plugin's own `cite` gives them, is no
/// marker, nor is a marker in fenced code. A comment that holds one is
/// posted on the seeded blueprint 7 in one POST of its bytes, and read
/// back it gives no marker and holds the cite's words. A blueprint's
/// text that holds a cite is edited in one PATCH, its own marker kept,
/// and so is a stored body that holds one.
#[test]
fn a_comment_or_a_text_holding_a_cited_marker_is_written() {
    let cite = github_adapter::web_words::cite(
        &wit_site::Cite::Marker(wo::Marker::HoldCleared),
        markers_edit::render_words,
    );
    assert_eq!(cite, "`<!-- tehas:hold-cleared -->`");
    let m = mapping();
    for body in [
        cite.clone(),
        format!("Cleared by {cite}."),
        "```\n<!-- tehas:hold-cleared -->\n```".to_string(),
    ] {
        let mut fake = host(vec![
            ok(200, &seeded_7()),
            ok(201, &sample("comment-created.json")),
        ]);
        let mut w = comment_writer(&mut fake, &m, &body);
        let got = wb::comment(&mut w, &"7".to_string(), &body, &[]);
        assert!(got.is_ok(), "{body:?}: {got:?}");
        assert_eq!(methods(&fake), ["GET", "POST"], "{body:?}");
        assert_eq!(sent(&fake, 1), serde_json::json!({ "body": body }));
        let (text, markers) = github_adapter::reads_rest::read_markers_of(&body, Some(7));
        assert!(markers.is_empty(), "{body:?} reads a marker");
        assert_eq!(text, body, "the cite's words read back");
    }

    let stored = "Do it.\n\n<!-- tehas:blocked by=3 -->";
    let body = format!("See {cite}.");
    let (got, fake) = edit_over(stored, &body);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({ "body": format!("{body}\n\n<!-- tehas:blocked by=3 -->") })
    );
    let stored = format!("See {cite}.\n\n<!-- tehas:blocked by=3 -->");
    let (got, fake) = edit_over(&stored, "New.");
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        sent(&fake, 1),
        serde_json::json!({ "body": "New.\n\n<!-- tehas:blocked by=3 -->" })
    );
}

/// tehas-app/tehas-plugin-github#339, what is kept: a text that would be
/// read as a live marker is still `Refused(Invalid)` on a comment, with
/// nothing sent: a marker outside code, a wrapper outside code, a code
/// span that does not close, a marker between two code spans, a cite
/// in a quote, a bare marker.
#[test]
fn a_comment_holding_a_live_marker_is_still_refused() {
    let m = mapping();
    for body in [
        "<!-- tehas:hold-cleared -->",
        "Cleared: <!-- tehas:hold-cleared -->",
        "a closing <!-- /tehas:last-attempt -->",
        "`<!-- tehas:hold-cleared -->",
        "<!-- tehas:hold-cleared -->`",
        "`a` <!-- tehas:hold-cleared --> `b`",
        "> `<!-- tehas:hold-cleared -->`",
        "Text.\n\ntehas:blocked by=3",
    ] {
        let mut fake = host(vec![ok(200, &seeded_7())]);
        let mut w = comment_writer(&mut fake, &m, body);
        assert_eq!(
            wb::comment(&mut w, &"7".to_string(), body, &[]).map(|_| ()),
            invalid(),
            "{body:?}"
        );
        assert!(fake.asked.is_empty(), "{body:?}");
    }
}

/// in-tree :98-113 and :973: an edit that may have landed is settled by
/// one read and never sent again: at the revision of what was sent it is
/// done, else `sent: Maybe`, still at `since` too.
#[test]
fn an_edit_that_may_have_landed_settles_with_one_read() {
    let m = mapping();
    let landed = with("issue-7.json", &[("body", "New body.".into())]);
    let other = with("issue-7.json", &[("body", "Another's.".into())]);
    for (again, want) in [
        (
            ok(200, &landed),
            Ok("https://github.com/acme/widget/issues/7".to_string()),
        ),
        (
            ok(200, &sample("issue-7.json")),
            Err(maybe(Passing::Timeout)),
        ),
        (ok(200, &other), Err(maybe(Passing::Timeout))),
        (ok(503, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = host(vec![ok(200, &sample("issue-7.json")), timeout(), again]);
        let mut w = edit_writer(&mut fake, &m, &["New body."]);
        let got = wb::edit(
            &mut w,
            &"7".to_string(),
            None,
            Some("New body."),
            &none(),
            &issue_7_revision(),
        );
        assert_eq!(got, want);
        assert_eq!(methods(&fake), ["GET", "PATCH", "GET"]);
    }
}

/// A body that differs from the stored one only by its carriage returns
/// (the CRLF of issue 7 made LF) leaves the revision as it was, so the
/// edit is no change: the issue's link after the one read, with no
/// PATCH, never done from an issue a PATCH that may have landed did not
/// change.
#[test]
fn a_cr_only_blueprint_edit_is_not_sent() {
    let m = mapping();
    let v: Value = serde_json::from_str(&sample("issue-7.json")).expect("json");
    let stored = v["body"].as_str().expect("a body");
    let lf = stored.replace("\r\n", "\n");
    assert_ne!(lf, stored);
    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        timeout(),
        ok(200, &sample("issue-7.json")),
    ]);
    let mut w = edit_writer(&mut fake, &m, &[&lf]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&lf),
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7")
    );
    assert_eq!(methods(&fake), ["GET"], "a CR only edit was sent");
}

/// A body that holds a lone carriage return the stored one has not is a
/// change, not a carriage-return difference: the revision sheds every
/// carriage return, so the edit is known by its bytes. The lone return
/// goes out, and the write that may have landed settles on the bytes:
/// the read-back body with its lone return kept is the edit done, and
/// the issue still without it answers that nothing was sent.
#[test]
fn a_lone_cr_blueprint_edit_is_sent_and_settled_by_its_bytes() {
    let m = mapping();
    let v: Value = serde_json::from_str(&sample("issue-7.json")).expect("json");
    let stored = v["body"].as_str().expect("a body");
    let lone = stored
        .replace("\r\n", "\n")
        .replace("- read them", "- read\r them");
    assert_ne!(lone.replace("\r\n", "\n"), stored.replace("\r\n", "\n"));

    let landed = with("issue-7.json", &[("body", lone.clone().into())]);
    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        timeout(),
        ok(200, &landed),
    ]);
    let mut w = edit_writer(&mut fake, &m, &[&lone]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&lone),
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "a lone return edit that landed was not done"
    );
    assert_eq!(
        methods(&fake),
        ["GET", "PATCH", "GET"],
        "a lone return edit was not sent"
    );

    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        timeout(),
        ok(200, &sample("issue-7.json")),
    ]);
    let mut w = edit_writer(&mut fake, &m, &[&lone]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&lone),
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got,
        Err(maybe(Passing::Timeout)),
        "an issue still without the lone return was taken for the edit landed"
    );
    assert_eq!(methods(&fake), ["GET", "PATCH", "GET"]);
}

/// The settle of a lone return edit holds the site's keeping, not the
/// sent bytes: a site that turns the lone carriage return it was given
/// into a line feed has landed the edit — the read-back body is the
/// sent bytes with the site's own line end, no longer the one from
/// before the edit — and the edit answers as landed, though its
/// revision stands beside the sent one.
#[test]
fn a_lone_cr_blueprint_edit_lands_when_the_site_makes_the_return_a_line_feed() {
    let m = mapping();
    let v: Value = serde_json::from_str(&sample("issue-7.json")).expect("json");
    let stored = v["body"].as_str().expect("a body");
    let lone = stored
        .replace("\r\n", "\n")
        .replace("- read them", "- read\r them");
    let kept = lone.replace('\r', "\n");
    assert_ne!(kept, lone);
    assert_ne!(
        revision_of(v["title"].as_str().unwrap_or_default(), &kept),
        issue_7_revision(),
        "the site's answer must not stand at the sent revision"
    );
    let landed = with("issue-7.json", &[("body", kept.into())]);
    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        timeout(),
        ok(200, &landed),
    ]);
    let mut w = edit_writer(&mut fake, &m, &[&lone]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&lone),
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "the site's own line feed was held against a landed edit"
    );
    assert_eq!(methods(&fake), ["GET", "PATCH", "GET"]);
}

/// And so where the site drops the lone carriage return it was given:
/// the body it answers is the sent bytes shed of it, no longer the one
/// from before the edit, and the edit answers as landed.
#[test]
fn a_lone_cr_blueprint_edit_lands_when_the_site_drops_the_return() {
    let m = mapping();
    let v: Value = serde_json::from_str(&sample("issue-7.json")).expect("json");
    let stored = v["body"].as_str().expect("a body");
    let lone = stored
        .replace("\r\n", "\n")
        .replace("- read them", "- read\r them");
    let dropped = lone.replace('\r', "");
    assert_ne!(dropped, stored);
    let landed = with("issue-7.json", &[("body", dropped.into())]);
    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        timeout(),
        ok(200, &landed),
    ]);
    let mut w = edit_writer(&mut fake, &m, &[&lone]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        None,
        Some(&lone),
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "a shed lone return was held against a landed edit"
    );
    assert_eq!(methods(&fake), ["GET", "PATCH", "GET"]);
}

/// The settle of a blueprint edit of the title alone holds the
/// revision, not the body: such an edit never changes the body, so a
/// send that may have landed is Done by one read where the revision
/// answered is the one the edit was to leave and that revision differs
/// from the one before the edit. The body standing unchanged beside it
/// is no bar.
#[test]
fn a_title_alone_blueprint_edit_is_done_at_the_revision_it_was_to_leave() {
    let m = mapping();
    let retitled = "Plan: the widget settings page";
    let v: Value = serde_json::from_str(&sample("issue-7.json")).expect("json");
    assert_ne!(retitled, v["title"].as_str().unwrap_or_default());
    assert_ne!(
        revision_of(retitled, v["body"].as_str().unwrap_or_default()),
        issue_7_revision(),
        "the retitled answer must not stand at the revision before the edit"
    );
    let landed = with("issue-7.json", &[("title", retitled.into())]);
    let mut fake = host(vec![
        ok(200, &sample("issue-7.json")),
        timeout(),
        ok(200, &landed),
    ]);
    let mut w = edit_writer(&mut fake, &m, &[retitled]);
    let got = wb::edit(
        &mut w,
        &"7".to_string(),
        Some(retitled),
        None,
        &none(),
        &issue_7_revision(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7"),
        "the revision the title-alone edit was to leave was held against it"
    );
    assert_eq!(
        methods(&fake),
        ["GET", "PATCH", "GET"],
        "a title-alone edit that landed was not sent once and read once"
    );
}

// ------------------------------------------------ (b) the comment edit

const QUESTION_ID: &str = "2501230002";

fn comment_edit_writer<'a>(
    fake: &'a mut Counting,
    m: &'a Mapping,
    by: &'a wo::Actor,
    body: &str,
) -> Writer<'a, Counting> {
    Writer::new(
        fake,
        Some(m),
        Some(by),
        vec![QUESTION_ID.into(), body.into()],
    )
}

/// The question comment with no marker: its body the plain text.
fn plain_question() -> String {
    with(
        "comment-7-question.json",
        &[(
            "body",
            "Which defaults: the shipped ones or the site's?".into(),
        )],
    )
}

/// in-tree :178-230, the world's `edit-comment`: through a handle of
/// any actor but `ours`, every comment is `Forbidden` with nothing sent;
/// through ours, a handle that cannot tell the factory's account id
/// (`edit_comment_as` given none), or a comment another account wrote, is
/// `Forbidden` after the read alone.
#[test]
fn only_our_own_comment_is_edited_and_only_through_ours() {
    let m = mapping();
    for by in [
        wo::Actor::Operator,
        wo::Actor::Given("k".into()),
        wo::Actor::Person("k".into()),
    ] {
        let mut fake = host(vec![ok(200, &plain_question())]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, Err(Outcome::Forbidden), "{by:?}");
        assert!(fake.asked.is_empty(), "{by:?}");
    }
    let by = ours();
    let mut fake = host(vec![ok(200, &plain_question())]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
    let got = wb::edit_comment_as(
        &mut w,
        None,
        &QUESTION_ID.to_string(),
        "x",
        &none(),
        &question_at(),
    );
    assert_eq!(got, Err(Outcome::Forbidden));
    assert_eq!(methods(&fake), ["GET"]);
    // The switch's own `false` arm, lawful as it stands: the refusal is
    // answered and nothing is asked, through any handle.
    for by in [ours(), wo::Actor::Operator] {
        let mut fake = host(vec![ok(200, &plain_question())]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_switched(
            false,
            &mut w,
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, unsupported(), "{by:?}");
        assert!(fake.asked.is_empty(), "{by:?}");
    }
    for user in [
        serde_json::json!({"login": "someone", "id": 5, "type": "User"}),
        serde_json::json!({"login": "tehas-bot[bot]", "id": BOT, "type": "User"}),
        serde_json::json!({"login": "other[bot]", "id": 7, "type": "Bot"}),
        Value::Null,
    ] {
        let read = with("comment-7-question.json", &[("user", user.clone())]);
        let mut fake = host(vec![ok(200, &read)]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, Err(Outcome::Forbidden), "{user}");
        assert_eq!(methods(&fake), ["GET"], "{user}");
    }
}

/// The law back from the park (tehas-app/tehas-plugin-github#57, the
/// factory's rule tehas-app/tehas-factory#4681): only the factory's own
/// comment is edited. The recorded read answers the comment as written
/// by the factory's own bot under the id the caller gives (a `Bot`
/// account of that id), and through [`wb::edit_comment_as`] given that
/// id the edit goes, one GET and the one PATCH of the rendered body; a
/// second case records a person's comment under that same id (a `User`
/// account) and reads the refusal, `Forbidden` after the read with no
/// PATCH.
#[test]
fn only_its_own_comment_is_edited() {
    let m = mapping();
    let by = ours();
    let text = "Which defaults: the shipped ones.";
    let want =
        "<!-- tehas:question kind=plan issue=7 turn=1 -->\r\nWhich defaults: the shipped ones.";
    // The factory's own bot under the id the caller gives: the edit
    // goes, one GET and the one PATCH of the body the render makes.
    let bot = serde_json::json!({"login": "tehas-bot[bot]", "id": BOT, "type": "Bot"});
    let mut fake = host(vec![
        ok(200, &with("comment-7-question.json", &[("user", bot)])),
        ok(
            200,
            &with("comment-7-question.json", &[("body", want.into())]),
        ),
    ]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &marked_at(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002")
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
    // A person's comment under that same id is no comment of ours:
    // `Forbidden` after the read, with no PATCH.
    let person = serde_json::json!({"login": "octo-dev", "id": BOT, "type": "User"});
    let mut fake = host(vec![ok(
        200,
        &with("comment-7-question.json", &[("user", person)]),
    )]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &marked_at(),
    );
    assert_eq!(got, Err(Outcome::Forbidden));
    assert_eq!(methods(&fake), ["GET"]);
}

/// Law (b), in-tree :198-200 and :1379: a comment no longer at `since`
/// is `Conflict(Changed)` with no PATCH; an id that names no comment is
/// `NotFound` with no request (in-tree :400-410).
#[test]
fn a_comment_edit_at_a_stale_revision_is_a_conflict_with_no_patch() {
    let m = mapping();
    let by = ours();
    let mut fake = host(vec![ok(200, &plain_question())]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        "x",
        &none(),
        &"2026-11-19T00:00:00Z".to_string(),
    );
    assert_eq!(got, Err(Outcome::Conflict(Lost::Changed)));
    assert_eq!(methods(&fake), ["GET"]);

    for id in ["", "0", "IC_kwDOAbCdEf6VFm0002", "-1", "12a"] {
        let mut fake = host(vec![ok(200, &plain_question())]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &id.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, Err(Outcome::NotFound), "{id:?}");
        assert!(fake.asked.is_empty(), "{id:?}");
    }
}

/// The revision the comment edit takes is the one both comment reads
/// give (in-tree bw.rs:305-309): the sum of the comment's body. A
/// revision read through `blueprints.comments` or through
/// `comments-by-id`, passed as `since`, edits the comment with one
/// PATCH; a body changed since that read is `Conflict(Changed)` with no
/// PATCH, whatever its update time says.
/// The one comment of a by-id read, asked over a fake that holds its
/// `comments.get` answer and a walk that says it was never edited (the touched walk of
/// tehas-app/tehas-plugin-github#133 rides this read, so it asks a
/// host and no bare body).
struct ByIdHost {
    body: String,
}

impl github_adapter::reads_rest::issue::Ask for ByIdHost {
    fn ask(
        &mut self,
        operation: &str,
        call: routes::Call,
    ) -> Result<github_adapter::reads_rest::issue::Answered, Outcome> {
        if operation == "IssueCommentEdits" {
            // The question's text holds a marker, so the walk is asked
            // whatever its stamps (tehas-app/tehas-plugin-github#320); this
            // composed answer says it was never edited.
            let node = serde_json::json!({
                "databaseId": QUESTION_ID.parse::<u64>().expect("a number"),
                "lastEditedAt": null, "editor": null,
                "userContentEdits": {"totalCount": 0, "nodes": []},
            });
            let page = serde_json::json!({"data": {"repository": {"issueOrPullRequest": {
                "__typename": "Issue",
                "comments": {"totalCount": 1,
                    "pageInfo": {"hasNextPage": false, "endCursor": null},
                    "nodes": [node]},
            }}}});
            return Ok(github_adapter::reads_rest::issue::Answered {
                headers: Vec::new(),
                body: page.to_string().into_bytes(),
            });
        }
        assert_eq!(
            operation, "comments.get",
            "the by-id read asks its one comment"
        );
        assert_eq!(
            call.arguments,
            vec![("id".to_string(), QUESTION_ID.to_string())],
            "the number asked travels with the question"
        );
        Ok(github_adapter::reads_rest::issue::Answered {
            headers: Vec::new(),
            body: self.body.as_bytes().to_vec(),
        })
    }
}

#[test]
fn a_revision_either_comment_read_gives_is_the_one_the_comment_edit_takes() {
    let m = mapping();
    let by = ours();
    let read = sample("comment-7-question.json");
    let mut byhost = ByIdHost { body: read.clone() };
    let by_id =
        github_adapter::reads_rest::issue::comments_by_id(&mut byhost, &[QUESTION_ID.to_string()])
            .into_iter()
            .next()
            .expect("one answer")
            .1
            .expect("the comment by id")
            .revision;
    let page = github_adapter::reads_rest::issue_comments(7, &[], format!("[{read}]").as_bytes())
        .expect("the blueprint's comments");
    assert_eq!(page.comments.len(), 1);
    let listed = page.comments[0].revision.clone();
    assert_eq!(by_id, listed);
    let text = "Which defaults: the shipped ones.";
    let want =
        "<!-- tehas:question kind=plan issue=7 turn=1 -->\r\nWhich defaults: the shipped ones.";
    for since in [&by_id, &listed] {
        let mut fake = host(vec![
            ok(200, &read),
            ok(
                200,
                &with("comment-7-question.json", &[("body", want.into())]),
            ),
        ]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, text);
        let got =
            wb::edit_comment_switched(true, &mut w, &QUESTION_ID.to_string(), text, &none(), since);
        assert_eq!(
            got.as_deref(),
            Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002")
        );
        assert_eq!(methods(&fake), ["GET", "PATCH"]);
        assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));

        // The body changed since the read, its update time the same.
        let changed = with("comment-7-question.json", &[("body", "Another's.".into())]);
        let mut fake = host(vec![ok(200, &changed)]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, text);
        let got =
            wb::edit_comment_switched(true, &mut w, &QUESTION_ID.to_string(), text, &none(), since);
        assert_eq!(got, Err(Outcome::Conflict(Lost::Changed)));
        assert_eq!(methods(&fake), ["GET"]);
    }
}

/// in-tree :185-188 and :1549, condition 3: a body holding our marker
/// syntax, or a marker set that cannot be written, is `Invalid` before
/// any request.
#[test]
fn a_comment_edit_with_marked_text_is_refused_before_any_request() {
    let m = mapping();
    let by = ours();
    let unwritable = wo::MarkerEdit {
        set: vec![wo::Marker::Unknown],
        drop: Vec::new(),
    };
    let mut cases: Vec<(&str, wo::MarkerEdit)> = MARKED.iter().map(|t| (*t, none())).collect();
    cases.push((
        "<!-- tehas:question kind=plan issue=7 turn=2 -->\nAgain?",
        none(),
    ));
    cases.push(("b", unwritable));
    for (body, edit) in cases {
        let mut fake = host(vec![ok(200, &plain_question())]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, body);
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &QUESTION_ID.to_string(),
            body,
            &edit,
            &question_at(),
        );
        assert_eq!(got, invalid(), "{body}");
        assert!(fake.asked.is_empty(), "{body}");
    }
}

/// Every refusal of the marker guard is kept before the comment's read:
/// a marker set the guard answers `Refused(Unsupported)`, a project's
/// own marker, is that refusal with no request, as a marker set it
/// answers `Refused(Invalid)` is.
#[test]
fn a_comment_edit_the_guard_refuses_unsupported_asks_nothing() {
    let m = mapping();
    let by = ours();
    let project = wo::MarkerEdit {
        set: vec![project("x")],
        drop: Vec::new(),
    };
    let mut fake = host(vec![ok(200, &plain_question())]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, "b");
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        "b",
        &project,
        &question_at(),
    );
    assert_eq!(got, unsupported());
    assert!(fake.asked.is_empty(), "{:?}", methods(&fake));
}

/// in-tree :201-211 and :1350: our comment, at `since`, read then one
/// PATCH of the new body, and the comment's link; a body that would not
/// change sends nothing (in-tree :1574).
#[test]
fn our_comment_is_read_then_patched_once() {
    let m = mapping();
    let by = ours();
    let text = "Which defaults: the shipped ones.";
    let mut fake = host(vec![
        ok(200, &plain_question()),
        ok(
            200,
            &with("comment-7-question.json", &[("body", text.into())]),
        ),
    ]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &question_at(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002")
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        fake.asked[1].path,
        "/repos/{owner}/{repo}/issues/comments/{id}"
    );
    assert_eq!(
        fake.asked[1].args,
        [("id".to_string(), QUESTION_ID.to_string())]
    );
    assert_eq!(sent(&fake, 1), serde_json::json!({"body": text}));

    let same = "Which defaults: the shipped ones or the site's?";
    let mut fake = host(vec![ok(200, &plain_question())]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, same);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        same,
        &none(),
        &question_at(),
    );
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET"]);
}

/// The built `edit-comment`, the switch on: the author is held to an App
/// account, since no word of the call gives the factory's own id.
/// Through any handle but `ours` it is `Forbidden` with nothing sent;
/// through ours the comment is read once (`comments.get`), and one whose
/// author is missing or is no App account (a person's) is `Forbidden`
/// with no PATCH; the factory's comment is edited by one PATCH of the
/// body the one render makes, its marker kept; one that may have landed
/// is settled by one read. The switch, `EDIT_COMMENT_SERVED`, is on in
/// this release (tehas-app/tehas-plugin-github#57 served the read of a
/// comment's editor): the method is served, and NOT_SERVED.md no longer
/// names it.
#[test]
fn the_served_comment_edit_goes_through_ours_and_the_one_render() {
    let m = mapping();
    for by in [
        wo::Actor::Operator,
        wo::Actor::Given("k".into()),
        wo::Actor::Person("k".into()),
    ] {
        let mut fake = host(vec![ok(200, &plain_question())]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_switched(
            true,
            &mut w,
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, Err(Outcome::Forbidden), "{by:?}");
        assert!(fake.asked.is_empty(), "{by:?}");
    }
    let by = ours();
    let person = serde_json::json!({"login": "octo-dev", "id": 5001, "type": "User"});
    for read in [
        with("comment-7-question.json", &[("user", person)]),
        with("comment-7-question.json", &[("user", Value::Null)]),
    ] {
        let mut fake = host(vec![ok(200, &read)]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_switched(
            true,
            &mut w,
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, Err(Outcome::Forbidden));
        assert_eq!(methods(&fake), ["GET"]);
    }
    let text = "Which defaults: the shipped ones.";
    let want =
        "<!-- tehas:question kind=plan issue=7 turn=1 -->\r\nWhich defaults: the shipped ones.";
    assert_eq!(
        markers_edit::edited(
            serde_json::from_str::<Value>(&sample("comment-7-question.json")).expect("json")
                ["body"]
                .as_str()
                .expect("a body"),
            Some(text),
            &none(),
            7
        ),
        Ok(Some(want.to_string()))
    );
    let mut fake = host(vec![
        ok(200, &sample("comment-7-question.json")),
        ok(
            200,
            &with("comment-7-question.json", &[("body", want.into())]),
        ),
    ]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment(
        &mut w,
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &marked_at(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002")
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(
        fake.asked[1].path,
        "/repos/{owner}/{repo}/issues/comments/{id}"
    );
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
    // A PATCH that may have landed is settled by one read: the body
    // sent read back is done.
    let mut fake = host(vec![
        ok(200, &sample("comment-7-question.json")),
        timeout(),
        ok(
            200,
            &with("comment-7-question.json", &[("body", want.into())]),
        ),
    ]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment_switched(
        true,
        &mut w,
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &marked_at(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002")
    );
    assert_eq!(methods(&fake), ["GET", "PATCH", "GET"]);

    // The switch is on, and NOT_SERVED.md no longer names the method.
    let not_served = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/replay/NOT_SERVED.md"),
    )
    .expect("NOT_SERVED.md");
    let row = not_served
        .lines()
        .any(|l| l.starts_with("| blueprint_writes.edit-comment |"));
    assert!(!row, "NOT_SERVED.md still names the served method");
}

/// The question comment, its marker in, edited (in-tree :1350): the body
/// [`wb::edit_body`] makes is the in-tree bytes (the parity law's first
/// case), its marker a rendered piece, and the one PATCH carries those
/// bytes.
#[test]
fn a_comment_edit_keeping_its_marker_sends_only_through_a_rendered_piece() {
    let m = mapping();
    let by = ours();
    let text = "Which defaults: the shipped ones.";
    let read = sample("comment-7-question.json");
    let want =
        "<!-- tehas:question kind=plan issue=7 turn=1 -->\r\nWhich defaults: the shipped ones.";
    let mut fake = host(vec![
        ok(200, &read),
        ok(
            200,
            &with("comment-7-question.json", &[("body", want.into())]),
        ),
    ]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &marked_at(),
    );
    assert_eq!(
        got.as_deref(),
        Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002")
    );
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
}

/// in-tree :213, :216-230 and :1623: a comment edit that may have landed
/// is settled by one read, never sent again: the body sent read back is
/// done, else `sent: Maybe`, the comment still at `since` too;
/// a comment deleted between the read and the PATCH is `Conflict(Gone)`.
#[test]
fn a_comment_edit_that_may_have_landed_settles_with_one_read() {
    let m = mapping();
    let by = ours();
    let text = "New words.";
    let landed = with(
        "comment-7-question.json",
        &[
            ("body", text.into()),
            ("updated_at", "2026-11-23T00:00:00Z".into()),
        ],
    );
    let other = with(
        "comment-7-question.json",
        &[
            ("body", "Another's.".into()),
            ("updated_at", "2026-11-23T00:00:00Z".into()),
        ],
    );
    for (again, want) in [
        (
            ok(200, &landed),
            Ok("https://github.com/acme/widget/issues/7#issuecomment-2501230002".to_string()),
        ),
        (ok(200, &plain_question()), Err(maybe(Passing::Server))),
        (ok(200, &other), Err(maybe(Passing::Server))),
    ] {
        let mut fake = host(vec![ok(200, &plain_question()), ok(502, ""), again]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, text);
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &QUESTION_ID.to_string(),
            text,
            &none(),
            &question_at(),
        );
        assert_eq!(got, want);
        assert_eq!(methods(&fake), ["GET", "PATCH", "GET"]);
    }
    let mut fake = host(vec![ok(200, &plain_question()), ok(404, "")]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, text);
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        text,
        &none(),
        &question_at(),
    );
    assert_eq!(got, Err(Outcome::Conflict(Lost::Gone)));
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
}

/// in-tree :1517 (`comment_issue`, :466-484): a comment on a pull request
/// is `NotFound`, another comment or another repository's
/// `Unread(Inconsistent)`, each with no PATCH.
#[test]
fn a_comment_of_a_pull_request_or_another_comment_is_not_edited() {
    let m = mapping();
    let by = ours();
    for (fields, want) in [
        (
            vec![(
                "html_url",
                Value::from("https://github.com/acme/widget/pull/7#issuecomment-2501230002"),
            )],
            Outcome::NotFound,
        ),
        (
            vec![("id", Value::from(2501230003u64))],
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            vec![(
                "url",
                Value::from("https://api.github.com/repos/other/widget/issues/comments/2501230002"),
            )],
            Outcome::Unread(Unread::Inconsistent),
        ),
    ] {
        let mut read: Value = serde_json::from_str(&plain_question()).expect("json");
        for (k, v) in &fields {
            read[*k] = v.clone();
        }
        let mut fake = host(vec![ok(200, &read.to_string())]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &question_at(),
        );
        assert_eq!(got, Err(want), "{fields:?}");
        assert_eq!(methods(&fake), ["GET"]);
    }
}

// ---------------------------------------------------- the marker laws

/// The parity cases of tests/recorded/writes_blueprints/parity.json.
fn parity_cases() -> Vec<Value> {
    let v: Value = serde_json::from_str(&sample("parity.json")).expect("json");
    v["cases"].as_array().expect("cases").clone()
}

fn marker_of(v: &Value) -> wo::Marker {
    let (kind, x) = v
        .as_object()
        .and_then(|o| o.iter().next())
        .expect("one kind");
    match kind.as_str() {
        "last-attempt" => wo::Marker::LastAttempt(wo::LastAttemptMarker {
            base: x["base"].as_str().unwrap_or_default().into(),
            note: x["note"].as_str().unwrap_or_default().into(),
        }),
        "blocked" => wo::Marker::Blocked(wo::MarkerBlocked {
            by: x
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .map(|n| {
                    wo::RefTicketKey::Here(wo::TicketKey::Number(
                        n.as_str().unwrap_or_default().into(),
                    ))
                })
                .collect(),
        }),
        other => panic!("no parity kind {other}"),
    }
}

fn kind_of(word: &str) -> wo::MarkerKind {
    match word {
        "hold-cleared" => wo::MarkerKind::HoldCleared,
        "blocked" => wo::MarkerKind::Blocked,
        other => panic!("no parity kind {other}"),
    }
}

/// Condition 1, the parity law: over the in-tree fixtures, the body the
/// plugin renders from the read's typed markers, the call's text and its
/// marker edit is byte equal to what in-tree `markers::edit` makes of
/// the same inputs (None where it sends nothing).
#[test]
fn the_rendered_body_is_byte_equal_to_the_in_tree_edit() {
    let cases = parity_cases();
    assert!(cases.len() >= 8);
    for case in cases {
        let edit = wo::MarkerEdit {
            set: case["set"]
                .as_array()
                .expect("set")
                .iter()
                .map(marker_of)
                .collect(),
            drop: case["drop"]
                .as_array()
                .expect("drop")
                .iter()
                .map(|d| {
                    (
                        kind_of(d[0].as_str().expect("kind")),
                        d[1].as_str().map(str::to_string),
                    )
                })
                .collect(),
        };
        let item: u64 = case["item"]
            .as_str()
            .and_then(|i| i.parse().ok())
            .expect("item");
        let got = markers_edit::edited(
            case["body"].as_str().expect("body"),
            Some(case["text"].as_str().expect("text")),
            &edit,
            item,
        );
        let want = case["want"].as_str().map(str::to_string);
        assert_eq!(got, Ok(want), "{}", case["from"]);
    }
}

/// One marker of each kind the table writes, with its row's words
/// (host/markers.tsv, table.rs:136-163), optional fields left out with
/// their space.
fn written_markers() -> Vec<(wo::Marker, String)> {
    let sha = "ab".repeat(32);
    vec![
        (
            question("7", 1),
            "<!-- tehas:question kind=plan issue=7 turn=1 -->".into(),
        ),
        (
            wo::Marker::Blocked(wo::MarkerBlocked {
                by: vec![
                    wo::RefTicketKey::Here(wo::TicketKey::Number("3".into())),
                    wo::RefTicketKey::Here(wo::TicketKey::Number("12".into())),
                ],
            }),
            "<!-- tehas:blocked by=3,12 -->".into(),
        ),
        (
            wo::Marker::HoldCleared,
            "<!-- tehas:hold-cleared -->".into(),
        ),
        (
            wo::Marker::Park(wo::ParkMarker {
                blueprint: "7".into(),
                step: "develop".into(),
                kind: "time".into(),
                provider: true,
                sig: sha.clone(),
            }),
            format!("<!-- tehas:park issue=7 step=develop kind=time provider=1 sig={sha} -->"),
        ),
        (
            wo::Marker::Finish(wo::FinishMarker {
                blueprint: "7".into(),
                result: wo::FinishResult::Opened,
                by_poll: false,
            }),
            "<!-- tehas:finish issue=7 result=opened -->".into(),
        ),
        (
            wo::Marker::Finish(wo::FinishMarker {
                blueprint: "7".into(),
                result: wo::FinishResult::Stopped,
                by_poll: true,
            }),
            "<!-- tehas:finish issue=7 result=stopped by=poll -->".into(),
        ),
        (
            wo::Marker::LastAttempt(wo::LastAttemptMarker {
                base: sha.clone(),
                note: "Note.".into(),
            }),
            format!("<!-- tehas:last-attempt base={sha} -->\nNote.\n<!-- /tehas:last-attempt -->"),
        ),
        (
            wo::Marker::Millwright(wo::MillwrightMarker {
                blueprint: "7".into(),
                action: wo::MillwrightAction::Retry,
            }),
            "<!-- tehas:millwright issue=7 action=retry -->".into(),
        ),
        (
            wo::Marker::TicketOf(wo::RefTicketKey::Here(wo::TicketKey::Key("ABC-12".into()))),
            "<!-- tehas:ticket-of ticket=ABC-12 -->".into(),
        ),
        (
            wo::Marker::Link(wo::MarkerLink {
                blueprint: "9".into(),
                remove: true,
            }),
            "<!-- tehas:link blueprint=9 remove=1 -->".into(),
        ),
        (
            wo::Marker::Declined(wo::MarkerDeclined {
                question: "2501230002".into(),
            }),
            "<!-- tehas:declined question=2501230002 -->".into(),
        ),
    ]
}

/// Markers the table cannot write (in-tree marker.rs:461 `writable`).
fn unwritten_markers() -> Vec<wo::Marker> {
    let sha = "ab".repeat(32);
    vec![
        question("07", 1),
        question("0", 1),
        question("7", 0),
        wo::Marker::Blocked(wo::MarkerBlocked { by: Vec::new() }),
        wo::Marker::Unknown,
        wo::Marker::LastAttempt(wo::LastAttemptMarker {
            base: "x".into(),
            note: "n".into(),
        }),
        wo::Marker::LastAttempt(wo::LastAttemptMarker {
            base: sha.clone(),
            note: "<!-- /tehas:last-attempt -->".into(),
        }),
        // Writable field by field, but its words do not read back as
        // itself: the reader takes a lone CR before the close line off
        // the note (src/reads_rest.rs), so the one render refuses it.
        wo::Marker::LastAttempt(wo::LastAttemptMarker {
            base: sha.clone(),
            note: "Note.\r".into(),
        }),
    ]
}

/// Condition 1, the render: each marker's words are its row of the
/// in-tree table (host/markers.tsv, table.rs:136-163), optional fields
/// left out with their space.
#[test]
fn each_marker_renders_its_table_row() {
    for (m, want) in written_markers() {
        let got = markers_edit::render(&m).map(|r| r.as_str().to_string());
        assert_eq!(got.as_deref(), Some(want.as_str()), "{m:?}");
    }
    // A marker that is not writable renders nothing.
    for m in unwritten_markers() {
        assert!(markers_edit::render(&m).is_none(), "{m:?}");
    }
}

/// `site.marker-text` answers the words the component writes for each
/// marker kind it writes, the one render's bytes, and `""` for a marker
/// the table cannot write, a project's own among them (wit/adapter.wit,
/// `marker-text`).
#[test]
fn the_marker_text_is_the_words_the_component_writes() {
    use github_adapter::adapter_export::Site;
    use github_adapter::bindings::exports::tehas::adapter::site::Guest;
    for (m, want) in written_markers() {
        assert_eq!(<Site as Guest>::marker_text(m.clone()), want, "{m:?}");
    }
    let mut unwritten = unwritten_markers();
    unwritten.push(project("needs-work"));
    for m in unwritten {
        assert_eq!(<Site as Guest>::marker_text(m.clone()), "", "{m:?}");
    }
}

/// A site body that does not parse into typed markers,
/// the item's text and line ends (a marker that shares a line, one of no
/// kind the table has, another item's marker) is `Refused(Invalid)`,
/// with no PATCH. A text split by a marker parses under the one layout
/// and, since tehas-app/tehas-plugin-github#353, is no longer refused
/// though it does not stand in the body in one piece: the marker, its
/// anchor inside the changed lines, goes before the new text, and the
/// comment's text edit is one PATCH. A marker that does not read, alone
/// on its line, parses since tehas-app/tehas-plugin-github#344: it is
/// kept as the site's bytes, and the comment's text edit is one PATCH.
#[test]
fn a_site_body_that_does_not_parse_is_refused_with_nothing_sent() {
    let m = mapping();
    let by = ours();
    for (body, refusal) in [
        ("A. <!-- tehas:blocked by=3 --> B.", Refusal::Invalid),
        ("Text.\n\n<!-- tehas:nonsense -->", Refusal::Invalid),
        (
            "Split.\n\n<!-- tehas:millwright issue=8 action=retry -->",
            Refusal::Invalid,
        ),
    ] {
        let got = markers_edit::edited(body, Some("x"), &none(), 7);
        assert_eq!(got, Err(Outcome::Refused(refusal)), "{body:?}");
        let read = with("comment-7-question.json", &[("body", body.into())]);
        let mut fake = host(vec![ok(200, &read)]);
        let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
        let got = wb::edit_comment_as(
            &mut w,
            Some(BOT),
            &QUESTION_ID.to_string(),
            "x",
            &none(),
            &sum_of(body),
        );
        assert_eq!(got, Err(Outcome::Refused(refusal)), "{body:?}");
        assert_eq!(methods(&fake), ["GET"], "{body:?}");
    }

    for (body, want) in [
        (
            "Do it.\n\n<!-- tehas:blocked by=3 -->\nMore text.",
            "<!-- tehas:blocked by=3 -->\nx",
        ),
        (
            "Text.\n\n<!-- tehas:blocked by=03 -->",
            "x\n\n<!-- tehas:blocked by=03 -->",
        ),
    ] {
        assert_eq!(
            markers_edit::edited(body, Some("x"), &none(), 7),
            Ok(Some(want.to_string())),
            "{body:?}"
        );
    }
    let body = "Do it.\n\n<!-- tehas:blocked by=3 -->\nMore text.";
    let want = "<!-- tehas:blocked by=3 -->\nx";
    let read = with("comment-7-question.json", &[("body", body.into())]);
    let mut fake = host(vec![ok(200, &read), ok(200, &read)]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        "x",
        &none(),
        &sum_of(body),
    );
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));

    let body = "Text.\n\n<!-- tehas:blocked by=03 -->";
    let want = "x\n\n<!-- tehas:blocked by=03 -->";
    assert_eq!(
        markers_edit::edited(body, Some("x"), &none(), 7),
        Ok(Some(want.to_string()))
    );
    let read = with("comment-7-question.json", &[("body", body.into())]);
    let mut fake = host(vec![ok(200, &read), ok(200, &read)]);
    let mut w = comment_edit_writer(&mut fake, &m, &by, "x");
    let got = wb::edit_comment_as(
        &mut w,
        Some(BOT),
        &QUESTION_ID.to_string(),
        "x",
        &none(),
        &sum_of(body),
    );
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(methods(&fake), ["GET", "PATCH"]);
    assert_eq!(sent(&fake, 1), serde_json::json!({ "body": want }));
}

/// The item's own text is never carried:
/// the body an edit leaves is pieces of the call's text, line ends and
/// typed markers alone, and the item's old text is in none of them. A
/// marker edit always comes with its text here: `edit-comment` takes a
/// body, and the blueprint `edit` refuses every marker edit.
#[test]
fn the_items_own_text_reaches_no_body() {
    let old = "OLD-TEXT-SENTINEL";
    let body = format!(
        "<!-- tehas:question kind=plan issue=7 turn=1 -->\n{old}\n\n<!-- tehas:hold-cleared -->"
    );
    let edit = wo::MarkerEdit {
        set: vec![question("7", 2)],
        drop: vec![(wo::MarkerKind::HoldCleared, None)],
    };
    for text in ["New.", ""] {
        let (bytes, field) = markers_edit::edit_body(&body, Some(text), &edit, 7)
            .expect("edited")
            .expect("changed");
        let Field::Text(pieces) = field else {
            panic!("a text field")
        };
        for p in &pieces {
            match p {
                Piece::Given(t) => assert!(!t.contains(old), "{t:?}"),
                Piece::Word(w) => assert!(!w.contains(old), "{w:?}"),
                Piece::Kept(k) => assert!(!k.contains(old), "{k:?}"),
                Piece::Cut(c) => assert!(!c.contains(old), "{c:?}"),
            }
        }
        assert!(!bytes.contains(old), "{text:?}");
    }
}

/// Condition 3, law (e): a marker of ours in the call's text is
/// `Refused(Invalid)` whatever the write, as in-tree `foreign_text`
/// finds one; a text with none is no marker.
#[test]
fn call_text_with_marker_syntax_is_refused_as_in_tree() {
    for marked in MARKED {
        assert!(markers_edit::foreign_text(marked), "{marked}");
        assert_eq!(
            markers_edit::edited("Old.", Some(marked), &none(), 7),
            invalid(),
            "{marked}"
        );
    }
    for plain in ["", "Plain words.", "<!-- a comment -->", "tehas is a word"] {
        assert!(!markers_edit::foreign_text(plain), "{plain}");
    }
}
