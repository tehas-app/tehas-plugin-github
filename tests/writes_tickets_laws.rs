//! The laws of the tickets realm's writes (`src/writes_tickets.rs`): a
//! ticket closed, a note on it, its title or text edited, a step of
//! those applied in order under the one count its method entry carries,
//! and a ticket filed, with the markers rendered by the plugin from the
//! call's typed markers. Each
//! write is driven through the one [`Writer`] over a fake transport keyed
//! by operation name: the fake names each request by the route of the
//! mapping its method and path template are, answers it from that
//! operation's queue, and keeps what it was asked. The answers are those
//! of `tests/recorded/writes_tickets`, each named in its PROVENANCE.
//!
//! The parity reference is the factory's in-tree adapter: the ticket
//! writes of `console/github/src/port/writes.rs` (135 to 184, 208 to
//! 273), the markers of `console/github/src/markers.rs` (`write`,
//! `edit`, `foreign_text`, `render`) and their cases in
//! `console/github/tests/marker_write.rs` and
//! `console/github/tests/ticket_writes.rs`, copied as data into
//! `tests/recorded/writes_tickets/markers-write.json` and
//! `markers-edit.json` with the file and lines of each.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as out;
use github_adapter::bindings::tehas::adapter::outcome::Sent as WorldSent;
use github_adapter::routes::Call;
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Rule, Transport};
use github_adapter::writes_rest::{self, Field, Write, Writer};
use github_adapter::{markers_edit, writes_marks, writes_tickets};
use serde_json::Value;
use tehas_ports::{Lost, Outcome, Passing, Refusal, Sent, Unread};

// ------------------------------------------------------------ the mapping

/// The committed mapping (src/routes.json), which holds every route
/// this realm sends; the laws read no copy of their own.
fn mapping() -> Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping")
}

const GET: &str = "issues.get";
const UPDATE: &str = "issues.update";
const COMMENT: &str = "issues.comment";
const NOTES: &str = "tickets.notes";
const CREATE: &str = "issues.create";
const ADD: &str = "issue_labels.add";
const REMOVE: &str = "issue_labels.remove";
const MADE: &str = "milestones.create";
const CHANGED: &str = "milestones.update";
const ACCOUNT: &str = "identity.user_by_id";
const ASSIGNEES: &str = "issues.assignees";
const PARENT: &str = "issues.parent";
const SUB_ISSUES: &str = "issues.sub_issues";
const BLOCKED_BY: &str = "issues.blocked_by";
const WAIT: &str = "issues.wait";
const UNWAIT: &str = "issues.unwait";

// --------------------------------------------------------- the recordings

/// The recorded file `name` of `tests/recorded/writes_tickets`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/writes_tickets")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn answer(status: u16, name: &str) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body: recorded(name),
    })
}

fn raw(status: u16, body: &str) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    })
}

/// Issue 7's recording with its title and body set: the rule the
/// factory's `issue_7` (console/github/tests/ticket_writes.rs:711)
/// derives its answers by.
fn issue_7(title: &str, body: &str) -> Result<Answer, Error> {
    let mut v: Value = serde_json::from_slice(&recorded("issue-7.json")).expect("json");
    v["title"] = title.into();
    v["body"] = body.into();
    raw(200, &v.to_string())
}

/// The notes of issue 7 as one page: two earlier comments, then the one
/// `posted`, derived from the recording comment-posted.json by the rule
/// its PROVENANCE row states.
fn notes_with(posted: Option<&str>) -> Result<Answer, Error> {
    let comment: Value = serde_json::from_slice(&recorded("comment-posted.json")).expect("json");
    let mut list = Vec::new();
    for (i, id) in [2_507_000_001_u64, 2_507_000_002].iter().enumerate() {
        let mut c = comment.clone();
        c["id"] = (*id).into();
        c["html_url"] = format!("https://github.com/acme/widget/issues/7#issuecomment-{id}").into();
        c["body"] = format!("An earlier comment, {i}.").into();
        list.push(c);
    }
    if let Some(body) = posted {
        let mut c = comment;
        c["body"] = body.into();
        list.push(c);
    }
    raw(200, &Value::Array(list).to_string())
}

fn timeout() -> Result<Answer, Error> {
    Err(Error::Timeout(WorldSent::Maybe))
}

// --------------------------------------------------------------- the fake

struct Fake {
    routes: Vec<(String, String, String)>,
    answers: BTreeMap<String, VecDeque<Result<Answer, Error>>>,
    asked: Vec<(String, Outbound)>,
    /// The operations the call is made under, where set: on a shared
    /// path template — `identity.user_by_id` and `AccountById` both
    /// answer `GET /user/{id}` — the named route of the set answers, as
    /// the host's gate of the method entry fills it.
    only: Option<Vec<String>>,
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
            only: None,
        }
    }

    /// The fake behind the host's gate of the operations of one method
    /// entry.
    fn under(mut self, operations: &[&str]) -> Self {
        self.only = Some(operations.iter().map(|o| o.to_string()).collect());
        self
    }

    fn on(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
        self
    }

    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _)| op.as_str()).collect()
    }

    fn of(&self, operation: &str) -> Vec<&Outbound> {
        self.asked
            .iter()
            .filter(|(op, _)| op == operation)
            .map(|(_, r)| r)
            .collect()
    }

    /// The JSON body of the one request of `operation`.
    fn body_of(&self, operation: &str) -> Value {
        let sent = self.of(operation);
        assert_eq!(sent.len(), 1, "{operation}: {:?}", self.operations());
        serde_json::from_slice(sent[0].body.as_deref().unwrap_or_default()).expect("json")
    }
}

impl Transport for Fake {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        let rows: Vec<&(String, String, String)> = self
            .routes
            .iter()
            .filter(|(method, path, _)| *method == request.method && *path == request.path)
            .collect();
        let operation = self
            .only
            .as_ref()
            .and_then(|only| rows.iter().find(|(_, _, op)| only.iter().any(|o| o == op)))
            .or_else(|| rows.first())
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

// ------------------------------------------------------------- the calls

fn key(n: &str) -> wit::TicketKey {
    wit::TicketKey::Number(n.to_string())
}

/// The words the export gives a close (adapter_export.rs, `close`).
fn close_words(k: &str) -> Vec<String> {
    vec![k.to_string()]
}

/// The words the export gives a note, with the rendered markers the
/// export adds: the one marker words function, through the one render.
fn note_words(k: &str, body: &str, markers: &[wit::Marker]) -> Vec<String> {
    let mut given = vec![k.to_string(), body.to_string()];
    given.extend(writes_rest::marker_words(
        markers,
        markers_edit::render_words,
    ));
    given
}

/// The words the export gives an edit, with the rendered markers of its
/// set the export adds at landing.
fn edit_words(
    k: &str,
    title: Option<&str>,
    text: Option<&str>,
    edit: &wit::MarkerEdit,
) -> Vec<String> {
    let mut given: Vec<String> = title.into_iter().chain(text).map(str::to_string).collect();
    given.push(k.to_string());
    given.extend(writes_rest::marker_words(
        &edit.set,
        markers_edit::render_words,
    ));
    given
}

fn no_edit() -> wit::MarkerEdit {
    wit::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    }
}

/// An issue's revision as the factory's `text_revision` reads it
/// (console/github/src/port/blueprint_writes.rs:301; the reads'
/// `revision_of`, src/reads_graphql.rs:971).
fn revision(title: &str, body: &str) -> String {
    let title = title.replace(['\r', '\n'], "");
    let body = body.replace('\r', "");
    format!(
        "{}:{}",
        tehas_core::sum::sha256_hex(title.as_bytes()),
        tehas_core::sum::sha256_hex(body.as_bytes())
    )
}

const TITLE_7: &str = "Plan: the widget's settings page";
const BODY_7: &str = "One page for every setting.\r\n\r\n- read them\r\n- save them";
const LINK_7: &str = "https://github.com/acme/widget/issues/7";

fn since_7() -> String {
    revision(TITLE_7, BODY_7)
}

fn invalid<V: std::fmt::Debug>() -> Result<V, Outcome> {
    Err(Outcome::Refused(Refusal::Invalid))
}

fn maybe(why: Passing) -> Outcome {
    Outcome::Unavailable {
        why,
        sent: Sent::Maybe,
    }
}

// ------------------------------------------------- the markers, as data

/// A typed marker of the fixtures' JSON form (gen rule in PROVENANCE).
fn marker(v: &Value) -> wit::Marker {
    let (name, body) = v
        .as_object()
        .and_then(|o| o.iter().next())
        .expect("a one key object");
    let s = |k: &str| body[k].as_str().expect(k).to_string();
    match name.as_str() {
        "question" => wit::Marker::Question(out::MarkerQuestion {
            kind: match body["kind"].as_str() {
                Some("park") => out::QuestionKind::Park,
                Some("plan") => out::QuestionKind::Plan,
                _ => out::QuestionKind::Unknown,
            },
            blueprint: s("issue"),
            turn: body["turn"].as_u64().expect("turn") as u32,
        }),
        "blocked" => wit::Marker::Blocked(out::MarkerBlocked {
            by: body
                .as_array()
                .expect("by")
                .iter()
                .map(|n| {
                    out::RefTicketKey::Here(wit::TicketKey::Number(
                        n.as_str().map_or_else(|| n.to_string(), str::to_string),
                    ))
                })
                .collect(),
        }),
        "hold-cleared" => wit::Marker::HoldCleared,
        "park" => wit::Marker::Park(out::ParkMarker {
            blueprint: s("issue"),
            step: s("step"),
            kind: s("kind"),
            provider: body["provider"].as_bool().expect("provider"),
            sig: s("sig"),
        }),
        "finish" => wit::Marker::Finish(out::FinishMarker {
            blueprint: s("issue"),
            result: match body["result"].as_str() {
                Some("opened") => out::FinishResult::Opened,
                Some("refused") => out::FinishResult::Refused,
                _ => out::FinishResult::Stopped,
            },
            by_poll: body["by_poll"].as_bool().expect("by_poll"),
        }),
        "last-attempt" => wit::Marker::LastAttempt(out::LastAttemptMarker {
            base: s("base"),
            note: s("note"),
        }),
        "millwright" => wit::Marker::Millwright(out::MillwrightMarker {
            blueprint: s("issue"),
            action: match body["action"].as_str() {
                Some("retry") => out::MillwrightAction::Retry,
                Some("change") => out::MillwrightAction::Change,
                Some("answer") => out::MillwrightAction::Answer,
                Some("finish") => out::MillwrightAction::Finish,
                Some("person") => out::MillwrightAction::Person,
                _ => out::MillwrightAction::Ask,
            },
        }),
        "ticket-of" => wit::Marker::TicketOf(out::RefTicketKey::Here(wit::TicketKey::Number(
            body.as_str().expect("ticket").to_string(),
        ))),
        "ticket-of-elsewhere" => {
            wit::Marker::TicketOf(out::RefTicketKey::Elsewhere(out::RefTicketKeyElsewhere {
                project: "acme/other".to_string(),
                item: "3".to_string(),
            }))
        }
        "link" => wit::Marker::Link(out::MarkerLink {
            blueprint: s("blueprint"),
            remove: body["remove"].as_bool().expect("remove"),
        }),
        "declined" => wit::Marker::Declined(out::MarkerDeclined {
            question: body.as_str().expect("question").to_string(),
        }),
        "project" => wit::Marker::Project(out::MarkerProject {
            name: body.as_str().expect("name").to_string(),
            key: None,
            fields: Vec::new(),
        }),
        "unknown" => wit::Marker::Unknown,
        "unreadable" => wit::Marker::Unreadable(out::MarkerUnreadable {
            kind: out::MarkerKind::Park,
        }),
        "bare" => wit::Marker::Bare(out::MarkerBare {
            kind: out::MarkerKind::Blocked,
            read: None,
        }),
        other => panic!("no marker {other}"),
    }
}

fn markers(v: &Value) -> Vec<wit::Marker> {
    v.as_array().expect("a list").iter().map(marker).collect()
}

fn kind(word: &str) -> out::MarkerKind {
    match word {
        "blocked" => out::MarkerKind::Blocked,
        "hold-cleared" => out::MarkerKind::HoldCleared,
        "last-attempt" => out::MarkerKind::LastAttempt,
        other => panic!("no kind {other}"),
    }
}

fn marker_edit(case: &Value) -> wit::MarkerEdit {
    wit::MarkerEdit {
        set: markers(&case["set"]),
        drop: case["drop"]
            .as_array()
            .expect("drop")
            .iter()
            .map(|d| {
                (
                    kind(d[0].as_str().expect("kind")),
                    d[1].as_str().map(str::to_string),
                )
            })
            .collect(),
    }
}

/// The answer a fixture asks: bytes, none (no change), or a refusal.
fn wanted(v: &Value) -> Result<Option<String>, Outcome> {
    match v {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s.clone())),
        Value::Object(o) => match o.get("refused").and_then(Value::as_str) {
            Some("invalid") => Err(Outcome::Refused(Refusal::Invalid)),
            Some("unsupported") => Err(Outcome::Refused(Refusal::Unsupported)),
            _ => panic!("no answer {v}"),
        },
        _ => panic!("no answer {v}"),
    }
}

fn cases(name: &str) -> Vec<Value> {
    serde_json::from_slice(&recorded(name)).expect("the fixtures")
}

// ====================================================== the marker laws

/// Condition 1, the note's half: over every in-tree case of the
/// factory's `markers::write`, the body the plugin renders from the
/// call's text and typed markers is byte equal to the factory's, and
/// what the factory refuses is refused the same way. Two cases depart:
/// a text that quotes a marker in a code span, as a cite of a marker
/// does, is no marker here and is written
/// (tehas-app/tehas-plugin-github#339; marker_write.rs:482-489 and
/// ticket_writes.rs:658-666), the factory's refusal kept beside it.
#[test]
fn a_notes_body_is_the_factorys_written_bytes_for_every_in_tree_case() {
    let all = cases("markers-write.json");
    assert!(all.len() > 80, "the fixtures were cut");
    let mut departures = 0;
    for case in &all {
        let text = case["text"].as_str().expect("text");
        let got = markers_edit::written(text, &markers(&case["markers"]), 7);
        let want = wanted(&case["want"]).map(|b| b.expect("bytes"));
        assert_eq!(got, want, "{}", case["source"]);
        if let Some(in_tree) = case.get("in_tree") {
            assert_eq!(wanted(in_tree), invalid(), "{}", case["source"]);
            assert!(got.is_ok() && text.contains('`'), "{}", case["source"]);
            departures += 1;
        }
    }
    assert_eq!(departures, 2);
}

/// Condition 1, the edit's half: over every in-tree case of the
/// factory's `markers::edit` whose stored body re-renders to its own
/// bytes, the body the plugin re-renders from the parsed markers, the
/// call's text and its marker edit is byte equal to the factory's. A
/// stored body that does not re-render to its own bytes does not parse
/// here: it is refused, and the factory's bytes stay in the
/// fixture as the departure they are.
///
/// In the numbers, a body of CRLF line ends
/// around a marker (ticket_writes.rs:906-915 and 954-962) and a body
/// with text on the line next to a marker (916-921, 922-927, 936-944,
/// 1016-1024) render back with the line ends and the layout read, and
/// keep the factory's bytes, and so does a marker that does not read,
/// alone on its line, kept as the site's bytes (993-1013;
/// tehas-app/tehas-plugin-github#344), and a marker quoted in a code
/// span, which is the text's words (993-1013, 1061-1071;
/// tehas-app/tehas-plugin-github#339). Four stay departures, each for a
/// reason besides its line ends: a marker sharing its line with text
/// (945-953), a marker of no kind the table has or a bare one
/// (993-1013, two), and another item's marker (993-1013).
#[test]
fn an_edits_body_is_the_factorys_edited_bytes_where_the_body_parses() {
    let all = cases("markers-edit.json");
    let (mut parity, mut departures) = (0, 0);
    for case in &all {
        let text = case["text"].as_str();
        let body = case["body"].as_str().expect("body");
        let got = markers_edit::edited(body, text, &marker_edit(case), 7);
        assert_eq!(got, wanted(&case["want"]), "{}", case["source"]);
        match case.get("in_tree") {
            Some(_) => {
                assert_eq!(got, invalid(), "{}", case["source"]);
                departures += 1;
            }
            None => parity += 1,
        }
    }
    assert_eq!((parity, departures), (25, 4));
}

/// A stored body keeps the factory's bytes
/// whatever its line ends, CRLF, LF and a lone CR, mixed in one body
/// too, and wherever its markers stand on their own lines: the first
/// line with text right under it, a line right under text, between two
/// paragraphs. The line ends read are kept, no byte the call did not
/// change is normalised, and the bytes the edit adds are the factory's
/// (a LF, markers.rs:279, 285-287, 425 and 436-442). Each case's bytes
/// are traced by hand from markers::edit, its source naming the lines.
#[test]
fn an_edit_keeps_the_line_ends_and_the_layout_read_as_the_factory_does() {
    let all = cases("markers-edit-layout.json");
    assert_eq!(all.len(), 25, "the layout cases were cut");
    for case in &all {
        let text = case["text"].as_str();
        let body = case["body"].as_str().expect("body");
        let got = markers_edit::edited(body, text, &marker_edit(case), 7);
        assert_eq!(got, wanted(&case["want"]), "{}: {body:?}", case["source"]);
    }
}

/// A CR is a line end only where the reader
/// takes one, and never lets marker syntax through. Call text with a CR
/// beside or inside our wrapper is refused before any request; a set
/// marker whose field holds a CR does not render and is refused; a
/// stored body with a CR placed inside a marker's wrapper does not parse
/// and is refused after the one read, nothing sent. A lone CR between
/// lines is read as the in-tree reader reads it (markers.rs:26,
/// 707-711), the layout cases hold its bytes.
#[test]
fn a_cr_placed_to_split_or_forge_a_marker_is_refused() {
    let m = mapping();
    for text in [
        "Note.\r<!-- tehas:hold-cleared -->",
        "<!--\rtehas:hold-cleared -->",
        "a\r<!--/tehas:last-attempt-->",
        "Note.\rtehas:blocked by=3",
    ] {
        assert!(markers_edit::foreign_text(text), "{text:?}");
        assert_eq!(markers_edit::written(text, &[], 7), invalid(), "{text:?}");
        assert_eq!(
            markers_edit::edited("Text.", Some(text), &no_edit(), 7),
            invalid(),
            "{text:?}"
        );
    }
    let base = "0".repeat(64);
    for set in [
        serde_json::json!({"park": {"issue": "7", "step": "re\rview", "kind": "", "provider": false, "sig": "a".repeat(64)}}),
        serde_json::json!({"last-attempt": {"base": base, "note": "Note.\r<!-- /tehas:last-attempt -->"}}),
        serde_json::json!({"ticket-of": "7\r"}),
        serde_json::json!({"declined": "1\r2"}),
        serde_json::json!({"link": {"blueprint": "7\r", "remove": false}}),
        serde_json::json!({"blocked": ["3\r"]}),
    ] {
        let one = marker(&set);
        assert_eq!(markers_edit::render(&one), None, "{set}");
        let edit = wit::MarkerEdit {
            set: vec![one.clone()],
            drop: Vec::new(),
        };
        assert_eq!(
            markers_edit::edited("Text.", Some("New."), &edit, 7),
            invalid(),
            "{set}"
        );
        assert_eq!(
            markers_edit::written("Text.", &[one], 7),
            invalid(),
            "{set}"
        );
    }
    let forged = [
        "Text.\n\n<!-- tehas:blocked\rby=3 -->".to_string(),
        "Text.\n\n<!--\rtehas:hold-cleared -->".to_string(),
        "Text.\n\n<!-- tehas:blocked by=3\r-->".to_string(),
        format!("Text.\n\n<!-- tehas:last-attempt base={base} -->\nNote.\n<!-- /tehas:last-attempt\r-->"),
    ];
    for stored in &forged {
        assert_eq!(
            markers_edit::edited(stored, Some("New."), &no_edit(), 7),
            invalid(),
            "{stored:?}"
        );
        let mut fake = Fake::new(&m).on(GET, issue_7(TITLE_7, stored));
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            edit_words("7", None, Some("New."), &no_edit()),
        );
        let since = revision(TITLE_7, stored);
        assert_eq!(
            writes_tickets::edit(&mut w, &key("7"), None, Some("New."), &no_edit(), &since),
            invalid(),
            "{stored:?}"
        );
        assert_eq!(fake.operations(), [GET], "{stored:?}");
    }
    // A lone CR between two markers' lines is a line end to the in-tree
    // reader too: both read, and the edit keeps every byte but the text.
    let lone = "Text.\r\n\r\n<!-- tehas:blocked by=3 -->\r<!-- tehas:hold-cleared -->";
    assert_eq!(
        markers_edit::edited(lone, Some("New."), &no_edit(), 7),
        Ok(Some(
            "New.\r\n\r\n<!-- tehas:blocked by=3 -->\r<!-- tehas:hold-cleared -->".to_string()
        ))
    );
}

/// `render` is the table's words for one marker: the body of a note of
/// no text and that one marker (marker_write.rs:422-428), and what the
/// export adds to the call's words.
#[test]
fn render_is_the_one_markers_body_and_the_words_the_export_adds() {
    for case in cases("markers-write.json") {
        for m in markers(&case["markers"]) {
            match markers_edit::written("", std::slice::from_ref(&m), 7) {
                Ok(body) => {
                    assert_eq!(markers_edit::render_words(&m), Some(body.clone()));
                    assert_eq!(
                        writes_rest::marker_words(&[m], markers_edit::render_words),
                        vec![body]
                    );
                }
                Err(_) => assert!(
                    markers_edit::render(&m).is_none()
                        || matches!(m, wit::Marker::Millwright(_) | wit::Marker::Park(_)),
                    "{}",
                    case["source"]
                ),
            }
        }
    }
}

/// The note's body leaves as the bytes rendered from its typed markers,
/// those bytes the call's words by the export's hook; with no hook the
/// writer refuses them before the send, so no marker byte reaches a
/// body that the call's typed markers do not render.
#[test]
fn a_notes_marker_bytes_are_the_calls_by_the_hook_and_refused_without_it() {
    let given = [
        marker(
            &serde_json::json!({"park": {"issue": "7", "step": "review", "kind": "", "provider": false, "sig": "a".repeat(64)}}),
        ),
        marker(&serde_json::json!({"question": {"kind": "park", "issue": "7", "turn": 1}})),
    ];
    let text = "Tehas cycle stopped.";
    let want = markers_edit::written(text, &given, 7).expect("written");
    let m = mapping();

    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", text, &given));
    assert!(writes_tickets::note(&mut w, &key("7"), text, &given).is_ok());
    assert_eq!(fake.body_of(COMMENT), serde_json::json!({ "body": want }));

    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".into(), text.into()]);
    assert_eq!(
        writes_tickets::note(&mut w, &key("7"), text, &given).map(|p| p.id),
        invalid()
    );
    assert!(fake.of(COMMENT).is_empty(), "a marker byte left unrendered");
}

/// A marker edit given without
/// text keeps the item's own text and markers, read from the issue, and
/// goes through the same render as an edit with text, byte equal to the
/// factory's `markers::edit` with no text (the cycle's last attempt,
/// console/cycle/src/apply.rs:552-561). The kept bytes reach only the
/// update of the issue they were read from, bound as its `no`.
#[test]
fn a_marker_edit_without_text_keeps_the_items_own_text_for_its_own_update() {
    let m = mapping();
    let set = wit::MarkerEdit {
        set: vec![wit::Marker::HoldCleared],
        drop: Vec::new(),
    };
    let drop = wit::MarkerEdit {
        set: Vec::new(),
        drop: vec![(out::MarkerKind::Blocked, None)],
    };
    let stored = "Old text.\n\n<!-- tehas:blocked by=3 -->";
    for (edit, want) in [
        (
            &set,
            "Old text.\n\n<!-- tehas:blocked by=3 -->\n<!-- tehas:hold-cleared -->",
        ),
        (&drop, "Old text.\n"),
    ] {
        assert_eq!(
            markers_edit::edited(stored, None, edit, 7),
            Ok(Some(want.to_string()))
        );
        let mut fake = Fake::new(&m)
            .on(GET, issue_7(TITLE_7, stored))
            .on(UPDATE, answer(200, "issue-7.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, edit_words("7", None, None, edit));
        let since = revision(TITLE_7, stored);
        assert_eq!(
            writes_tickets::edit(&mut w, &key("7"), None, None, edit, &since),
            Ok(LINK_7.to_string())
        );
        assert_eq!(fake.operations(), [GET, UPDATE]);
        assert_eq!(fake.body_of(UPDATE), serde_json::json!({ "body": want }));
        assert_eq!(fake.of(UPDATE)[0].path, "/repos/{owner}/{repo}/issues/{no}");
        assert_eq!(
            fake.of(UPDATE)[0].args,
            [("no".to_string(), "7".to_string())]
        );
    }

    // The recorded issue, CRLF text and no marker: the marker goes after
    // the text, the text kept as the reader keeps it.
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, edit_words("7", None, None, &set));
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, None, &set, &since_7()),
        Ok(LINK_7.to_string())
    );
    let want = markers_edit::edited(BODY_7, None, &set, 7)
        .expect("edited")
        .expect("a change");
    assert_eq!(fake.body_of(UPDATE), serde_json::json!({ "body": want }));
    assert!(want.starts_with(BODY_7), "{want:?}");

    // A drop of a kind the body does not carry changes nothing: nothing
    // is sent, and the answer is the link.
    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, None, &drop),
    );
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, None, &drop, &since_7()),
        Ok(LINK_7.to_string())
    );
    assert_eq!(fake.operations(), [GET]);
}

/// An edit with text re-renders the body from the parsed markers, the
/// call's text and its marker edit: the PATCH carries the re-rendered
/// bytes. A stored body that does not parse is `Refused(Invalid)` after
/// the one read, nothing sent; a marker parsed from the site goes back
/// only as a kept piece of the same issue, its bytes the stored body's.
#[test]
fn an_edit_with_text_re_renders_the_body_and_never_copies_site_bytes() {
    let m = mapping();
    let set = wit::MarkerEdit {
        set: vec![wit::Marker::HoldCleared],
        drop: Vec::new(),
    };
    let text = "New text.";
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, answer(200, "issue-7.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(text), &set),
    );
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(text), &set, &since_7());
    assert_eq!(got, Ok(LINK_7.to_string()));
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "body": "New text.\n\n<!-- tehas:hold-cleared -->" })
    );

    // A text split by a marker does not stand in the body in one piece,
    // which in-tree refuses (markers.rs:363-364); since
    // tehas-app/tehas-plugin-github#353 the marker stays, its anchor
    // inside the changed lines taking it before the new text, and the
    // edit is one PATCH, the marker set added after the text.
    let stored = "Do it.\n\n<!-- tehas:blocked by=3 -->\nMore text.\r\n";
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, stored))
        .on(UPDATE, answer(200, "issue-7.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(text), &set),
    );
    let since = revision(TITLE_7, stored);
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, Some(text), &set, &since),
        Ok(LINK_7.to_string())
    );
    assert_eq!(fake.operations(), [GET, UPDATE]);
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({
            "body": "<!-- tehas:blocked by=3 -->\nNew text.\n\n<!-- tehas:hold-cleared -->"
        })
    );

    // A stored body that does not parse is refused, with no PATCH.
    for (stored, refusal) in [
        ("Text.\n\n<!-- tehas:nonsense -->", Refusal::Invalid),
        (
            "In a quote:\n\n> <!-- tehas:hold-cleared -->",
            Refusal::Invalid,
        ),
    ] {
        let mut fake = Fake::new(&m).on(GET, issue_7(TITLE_7, stored));
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            edit_words("7", None, Some(text), &set),
        );
        let since = revision(TITLE_7, stored);
        assert_eq!(
            writes_tickets::edit(&mut w, &key("7"), None, Some(text), &set, &since),
            Err(Outcome::Refused(refusal)),
            "{stored}"
        );
        assert_eq!(fake.operations(), [GET], "{stored}");
    }

    // A marker quoted in a code span is the stored text's words
    // (tehas-app/tehas-plugin-github#339): the body parses, and the text
    // replaces it with the marker set.
    let stored = "See `<!-- tehas:hold-cleared -->` in a code span.";
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, stored))
        .on(UPDATE, answer(200, "issue-7.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(text), &set),
    );
    let since = revision(TITLE_7, stored);
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, Some(text), &set, &since),
        Ok(LINK_7.to_string())
    );
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "body": "New text.\n\n<!-- tehas:hold-cleared -->" })
    );

    let stored = "Old text.\n\n<!-- tehas:blocked by=3 -->";
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, stored))
        .on(UPDATE, answer(200, "issue-7.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(text), &set),
    );
    let since = revision(TITLE_7, stored);
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, Some(text), &set, &since),
        Ok(LINK_7.to_string())
    );
    assert_eq!(fake.operations(), [GET, UPDATE]);
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({
            "body": "New text.\n\n<!-- tehas:blocked by=3 -->\n<!-- tehas:hold-cleared -->"
        })
    );
}

/// The ticket 7 edit of `text`, no marker named, over the stored body
/// `stored` at its revision: the outcome and the fake.
fn edit_text_over(stored: &str, text: &str) -> (Result<String, Outcome>, Fake) {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, stored))
        .on(UPDATE, answer(200, "issue-7.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(text), &no_edit()),
    );
    let since = revision(TITLE_7, stored);
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(text), &no_edit(), &since);
    (got, fake)
}

/// tehas-app/tehas-plugin-github#328: over a stored body that holds the
/// ticket's own markers alone, a new text that ends in a line end, or
/// starts with a blank line, goes in one PATCH, the text as the call
/// gave it and the markers kept where they stood; a text that differs
/// from the read text by a line end alone goes too. A text that still
/// cannot be placed, one that would leave the marker in an open code
/// fence, is `Unsupported` after the read, not `Invalid`.
#[test]
fn a_ticket_text_with_a_line_end_around_it_over_its_own_markers_goes() {
    let lead = "<!-- tehas:millwright issue=7 action=retry -->";
    let mut wrong = Vec::new();
    for (stored, text, want) in [
        (
            format!("{lead}\nDo it."),
            "Do it.\n\nEdited.\n",
            format!("{lead}\nDo it.\n\nEdited.\n"),
        ),
        (
            format!("{lead}\nDo it."),
            "\nDo it.\n\nEdited.",
            format!("{lead}\n\nDo it.\n\nEdited."),
        ),
        (
            format!("{lead}\nDo it."),
            "Do it.\n",
            format!("{lead}\nDo it.\n"),
        ),
        (
            "Do it.\n\n<!-- tehas:blocked by=3 -->".to_string(),
            "Edited.\n",
            "Edited.\n\n\n<!-- tehas:blocked by=3 -->".to_string(),
        ),
    ] {
        let (got, fake) = edit_text_over(&stored, text);
        let patched = (fake.operations() == [GET, UPDATE]).then(|| fake.body_of(UPDATE));
        if got.is_err() || patched != Some(serde_json::json!({ "body": want })) {
            wrong.push((stored, text, got, fake.operations().join(" ")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let (got, fake) = edit_text_over("Do it.\n\n<!-- tehas:blocked by=3 -->", "Do it.\n\n```\n");
    assert_eq!(got, Err(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(fake.operations(), [GET]);
}

/// tehas-app/tehas-plugin-github#332, the factory's
/// tehas-app/tehas-factory#5597: a marker alone between two blank lined
/// paragraphs is dropped with one of the blank lines, and the check
/// after the edit reads a run of blank lines as one, so the drop is not
/// refused: in LF and in CRLF bodies, and the blank lines the text
/// already held keep their bytes. A new text with the drop, which the
/// marker amid the old text once had refused, goes since
/// tehas-app/tehas-plugin-github#353: the dropped marker goes with its
/// own line alone and the new text takes the old one's place.
#[test]
fn a_marker_dropped_from_between_blank_lined_paragraphs_goes_with_one_blank_line() {
    let drop = wit::MarkerEdit {
        set: Vec::new(),
        drop: vec![(out::MarkerKind::Blocked, None)],
    };
    for (body, want) in [
        (
            "Do it.\n\n<!-- tehas:blocked by=3 -->\n\nMore.",
            "Do it.\n\nMore.",
        ),
        (
            "Do it.\r\n\r\n<!-- tehas:blocked by=3 -->\r\n\r\nMore.",
            "Do it.\r\n\r\nMore.",
        ),
        (
            "Do it.\n\n\n<!-- tehas:blocked by=3 -->\n\nMore.",
            "Do it.\n\n\nMore.",
        ),
    ] {
        assert_eq!(
            markers_edit::edited(body, None, &drop, 7),
            Ok(Some(want.to_string())),
            "{body:?}"
        );
    }
    assert_eq!(
        markers_edit::edited(
            "Do it.\n\n<!-- tehas:blocked by=3 -->\n\nMore.",
            Some("Not it."),
            &drop,
            7
        ),
        Ok(Some("Not it.".to_string())),
        "a new text with the drop"
    );
}

/// The seeded repository's issue 7 body (tests/recorded/rec-widget/
/// issues-7.json): a paragraph, four markers of its own each alone
/// between blank lines, two of them unreadable, then the plan with a
/// file link and an image.
fn seeded_7_body() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/recorded/rec-widget/issues-7.json");
    let v: Value = serde_json::from_slice(
        &std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .expect("json");
    v["body"].as_str().expect("a body").to_string()
}

/// tehas-app/tehas-plugin-github#344: a ticket whose stored body holds
/// the seeded issue 7's four markers of its own, two of them
/// unreadable, after its text, edited with the text its read gives and
/// a line added, no marker named, is one PATCH: every marker, the
/// unreadable ones too, kept byte for byte where it stood, and read back
/// the new text and the same markers in the same order. The seeded
/// issue 7 itself holds those markers amid its text: that edit goes in
/// one PATCH too (tehas-app/tehas-plugin-github#353), the seeded body
/// with the line added, the text cut at its line ends around the
/// markers kept where they stood. An unreadable marker set by the call
/// is still refused, with nothing sent.
#[test]
fn a_ticket_text_edit_keeps_an_unreadable_marker_byte_for_byte() {
    let seeded = seeded_7_body();
    let (markers, paragraphs): (Vec<&str>, Vec<&str>) = seeded
        .split("\n\n")
        .partition(|p| p.starts_with("<!-- tehas:"));
    let stored = format!("{}\n\n{}", paragraphs.join("\n\n"), markers.join("\n\n"));
    let (read, before) = github_adapter::reads_rest::read_markers_of(&stored, Some(7));
    let shapes = |ms: &[wit::Marker]| ms.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>();
    assert_eq!(before.len(), 4, "{:?}", shapes(&before));
    assert!(
        matches!(before[0], wit::Marker::Unreadable(_))
            && matches!(before[2], wit::Marker::Unreadable(_)),
        "{:?}",
        shapes(&before)
    );
    let text = format!("{read}\n\nA line added.");
    let (got, fake) = edit_text_over(&stored, &text);
    assert_eq!(got, Ok(LINK_7.to_string()), "{:?}", fake.operations());
    assert_eq!(fake.operations(), [GET, UPDATE]);
    let want = stored.replacen(&read, &text, 1);
    assert_ne!(want, stored);
    assert_eq!(fake.body_of(UPDATE), serde_json::json!({ "body": want }));
    let (again, after) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
    assert_eq!(again, text, "the new text read back");
    assert_eq!(shapes(&after), shapes(&before), "the same markers");

    let (read, _) = github_adapter::reads_rest::read_markers_of(&seeded, Some(7));
    let amid = format!("{read}\n\nA line added.");
    let (got, fake) = edit_text_over(&seeded, &amid);
    assert_eq!(
        got,
        Ok(LINK_7.to_string()),
        "the seeded issue 7, its markers amid its text"
    );
    assert_eq!(fake.operations(), [GET, UPDATE]);
    let want = format!("{seeded}\n\nA line added.");
    assert_eq!(fake.body_of(UPDATE), serde_json::json!({ "body": want }));
    let (again, after) = github_adapter::reads_rest::read_markers_of(&want, Some(7));
    assert_eq!(again, amid, "the new text read back");
    assert_eq!(shapes(&after), shapes(&before), "the same markers");

    let m = mapping();
    let set = wit::MarkerEdit {
        set: vec![wit::Marker::Unreadable(out::MarkerUnreadable {
            kind: out::MarkerKind::Blocked,
        })],
        drop: Vec::new(),
    };
    let mut fake = Fake::new(&m).on(GET, issue_7(TITLE_7, &stored));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(&text), &set),
    );
    let since = revision(TITLE_7, &stored);
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, Some(&text), &set, &since),
        invalid()
    );
    assert!(fake.operations().is_empty());
}

/// tehas-app/tehas-plugin-github#339: a cite of a marker, its words
/// quoted as code as the plugin's own `cite` gives them, is no marker in
/// the tickets realm either: a note that holds one is one POST of its
/// bytes, and a ticket's text that holds one is one PATCH, its own
/// marker kept. A live marker in a note is still refused before any
/// request.
#[test]
fn a_note_or_a_ticket_text_holding_a_cited_marker_is_written() {
    let m = mapping();
    let cite = "`<!-- tehas:hold-cleared -->`";
    let body = format!("Cleared by {cite}.");
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", &body, &[]));
    let got = writes_tickets::note(&mut w, &key("7"), &body, &[]).map(|p| p.id);
    assert_eq!(got, Ok("2507654321".to_string()));
    assert_eq!(fake.operations(), [GET, COMMENT]);
    assert_eq!(fake.body_of(COMMENT), serde_json::json!({ "body": body }));

    let (got, fake) = edit_text_over("Do it.\n\n<!-- tehas:blocked by=3 -->", &body);
    assert_eq!(got, Ok(LINK_7.to_string()));
    assert_eq!(fake.operations(), [GET, UPDATE]);
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "body": format!("{body}\n\n<!-- tehas:blocked by=3 -->") })
    );

    for live in [
        "`<!-- tehas:hold-cleared -->",
        "`a` <!-- tehas:hold-cleared --> `b`",
    ] {
        let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", live, &[]));
        assert_eq!(
            writes_tickets::note(&mut w, &key("7"), live, &[]).map(|p| p.id),
            invalid(),
            "{live}"
        );
        assert!(fake.operations().is_empty(), "{live}");
    }
}

/// Condition 3 and law (f): call text holding marker syntax is handled
/// exactly as in-tree (`markers::foreign_text`): `Refused(Invalid)`
/// before any request, a title or a text of an edit, a note's body.
#[test]
fn call_text_holding_marker_syntax_is_refused_before_any_request() {
    let m = mapping();
    // A marker quoted in a code span is the text's words
    // (tehas-app/tehas-plugin-github#339): one in a span that does not
    // close is marker syntax.
    let foreign = [
        "See `<!-- tehas:millwright issue=7 action=finish --> here",
        "> <!-- tehas:blocked by=3 -->",
        "Text <!-- tehas:hold-cleared --> here",
        "tehas:blocked by=3",
        "a <!--/TEHAS:last-attempt--> b",
    ];
    for text in foreign {
        assert!(markers_edit::foreign_text(text), "{text}");
        let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", text, &[]));
        assert_eq!(
            writes_tickets::note(&mut w, &key("7"), text, &[]).map(|p| p.id),
            invalid(),
            "{text}"
        );
        for (title, body) in [(Some(text), None), (None, Some(text))] {
            let mut w = Writer::new(
                &mut fake,
                Some(&m),
                None,
                edit_words("7", title, body, &no_edit()),
            );
            assert_eq!(
                writes_tickets::edit(&mut w, &key("7"), title, body, &no_edit(), &since_7()),
                invalid(),
                "{text}"
            );
        }
        assert!(fake.asked.is_empty(), "{text}: {:?}", fake.operations());
    }
    for text in [
        "<!-- pi-rukas:handoff issue=7 cap=budget -->\nTehas cycle stopped.",
        "Type `tehas:park` to see the words.",
    ] {
        assert!(!markers_edit::foreign_text(text), "{text}");
    }
}

// ======================================================= the close laws

/// Law (a): closing an issue already closed sends no PATCH and answers
/// its closed_at (the ports' law, console/adapter-api/tests/laws/
/// ticket_writes.rs:54; writes.rs:152-154).
#[test]
fn closing_a_closed_issue_sends_no_patch_and_answers_its_closed_at() {
    let m = mapping();
    for reason in [
        wit::CloseReason::Done,
        wit::CloseReason::NotPlanned,
        wit::CloseReason::Duplicate(key("12")),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7-closed.json"))
            .on(UPDATE, answer(200, "issue-7-closed.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
        // 2026-11-23T10:00:00Z
        assert_eq!(
            writes_tickets::close_at(&mut w, &key("7"), &reason),
            Ok(Some(1_795_428_000))
        );
        let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
        assert_eq!(writes_tickets::close(&mut w, &key("7"), &reason), Ok(()));
        assert_eq!(fake.operations(), [GET, GET]);
    }
}

/// An open issue is closed by one PATCH of its state and the reason
/// GitHub keeps (writes.rs:155-165), and the answer's closed_at is the
/// answer.
#[test]
fn an_open_issue_is_closed_by_one_patch_of_its_state_and_reason() {
    let m = mapping();
    for (reason, word) in [
        (wit::CloseReason::Done, "completed"),
        (wit::CloseReason::NotPlanned, "not_planned"),
        (wit::CloseReason::Duplicate(key("12")), "duplicate"),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(UPDATE, answer(200, "issue-7-closed.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
        assert_eq!(
            writes_tickets::close_at(&mut w, &key("7"), &reason),
            Ok(Some(1_795_428_000))
        );
        assert_eq!(fake.operations(), [GET, UPDATE]);
        assert_eq!(
            fake.body_of(UPDATE),
            serde_json::json!({ "state": "closed", "state_reason": word })
        );
        assert_eq!(fake.of(UPDATE)[0].path, "/repos/{owner}/{repo}/issues/{no}");
    }
}

/// Law (b): an answer for another number is `Unread(Inconsistent)`,
/// the read before the write and the write's own; a PATCH that answers
/// still open is inconsistent too; a pull request is `NotFound`, and a
/// key that is no number is refused, both with no PATCH.
#[test]
fn an_answer_for_another_number_is_inconsistent() {
    let m = mapping();
    let reason = wit::CloseReason::Done;
    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-12.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
    assert_eq!(
        writes_tickets::close_at(&mut w, &key("7"), &reason),
        Err(Outcome::Unread(Unread::Inconsistent))
    );
    assert_eq!(fake.operations(), [GET]);

    // The number alone of another issue, the link still issue 7's; and
    // the link alone of another issue: each is inconsistent.
    let mut v: Value = serde_json::from_slice(&recorded("issue-7.json")).expect("json");
    v["number"] = 12.into();
    let number_only = v.to_string();
    let link_only = String::from_utf8(recorded("issue-7.json"))
        .expect("utf8")
        .replace(
            "github.com/acme/widget/issues/7",
            "github.com/acme/widget/issues/12",
        );
    for answer_of in [number_only, link_only] {
        let mut fake = Fake::new(&m).on(GET, raw(200, &answer_of));
        let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
        assert_eq!(
            writes_tickets::close_at(&mut w, &key("7"), &reason),
            Err(Outcome::Unread(Unread::Inconsistent)),
            "{answer_of}"
        );
        assert_eq!(fake.operations(), [GET]);
    }

    for (patched, want) in [
        ("issue-12.json", Outcome::Unread(Unread::Inconsistent)),
        ("issue-7.json", Outcome::Unread(Unread::Inconsistent)),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(UPDATE, answer(200, patched));
        let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
        assert_eq!(
            writes_tickets::close_at(&mut w, &key("7"), &reason),
            Err(want),
            "{patched}"
        );
    }

    let mut fake = Fake::new(&m).on(GET, answer(200, "pull-8.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, close_words("8"));
    assert_eq!(
        writes_tickets::close_at(&mut w, &key("8"), &reason),
        Err(Outcome::NotFound)
    );
    assert_eq!(fake.operations(), [GET]);

    let mut fake = Fake::new(&m);
    let k = wit::TicketKey::Key("PROJ-1".to_string());
    for bad in [k, key("0"), key("07"), key("x")] {
        let mut w = Writer::new(&mut fake, Some(&m), None, Vec::new());
        assert_eq!(writes_tickets::close_at(&mut w, &bad, &reason), invalid());
    }
    assert!(fake.asked.is_empty());

    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, issue_7("Retitled", "x"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", Some("Retitled"), None, &no_edit()),
    );
    let other = {
        let mut v: Value = serde_json::from_slice(&recorded("issue-12.json")).expect("json");
        v["title"] = "Retitled".into();
        v.to_string()
    };
    let mut fake2 = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, raw(200, &other));
    let mut w2 = Writer::new(
        &mut fake2,
        Some(&m),
        None,
        edit_words("7", Some("Retitled"), None, &no_edit()),
    );
    assert!(writes_tickets::edit(
        &mut w,
        &key("7"),
        Some("Retitled"),
        None,
        &no_edit(),
        &since_7()
    )
    .is_ok());
    assert_eq!(
        writes_tickets::edit(
            &mut w2,
            &key("7"),
            Some("Retitled"),
            None,
            &no_edit(),
            &since_7()
        ),
        Err(Outcome::Unread(Unread::Inconsistent))
    );

    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json")).on(
        COMMENT,
        raw(
            201,
            &String::from_utf8(recorded("comment-posted.json"))
                .expect("utf8")
                .replace("issues/7#", "issues/12#"),
        ),
    );
    let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", "b", &[]));
    assert_eq!(
        writes_tickets::note(&mut w, &key("7"), "b", &[]).map(|p| p.id),
        Err(Outcome::Unread(Unread::Inconsistent))
    );
}

/// A close that may have landed is settled by one read and never sent
/// again: closed is done with its closed_at, still open is sent No.
#[test]
fn a_close_that_may_have_landed_is_settled_by_one_read() {
    let m = mapping();
    for (settle, want) in [
        (answer(200, "issue-7-closed.json"), Ok(Some(1_795_428_000))),
        (
            answer(200, "issue-7.json"),
            Err(Outcome::Unavailable {
                why: Passing::Timeout,
                sent: Sent::No,
            }),
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(GET, settle)
            .on(UPDATE, timeout());
        let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
        assert_eq!(
            writes_tickets::close_at(&mut w, &key("7"), &wit::CloseReason::Done),
            want
        );
        assert_eq!(fake.operations(), [GET, UPDATE, GET]);
    }
}

// ======================================================== the edit laws

/// Law (c): a stale since is `Conflict(Changed)` with no PATCH; an
/// answer with no title has no revision and is `Unread(Malformed)`
/// (writes.rs:223-228).
#[test]
fn a_stale_since_is_a_conflict_and_sends_no_patch() {
    let m = mapping();
    for changed in [
        issue_7("Retitled", BODY_7),
        issue_7(TITLE_7, "Another account's body."),
        issue_7(TITLE_7, &format!("{BODY_7}\n\n<!-- tehas:hold-cleared -->")),
    ] {
        let mut fake = Fake::new(&m).on(GET, changed);
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            edit_words("7", None, Some("x"), &no_edit()),
        );
        assert_eq!(
            writes_tickets::edit(&mut w, &key("7"), None, Some("x"), &no_edit(), &since_7()),
            Err(Outcome::Conflict(Lost::Changed))
        );
        assert_eq!(fake.operations(), [GET]);
    }
    let mut v: Value = serde_json::from_slice(&recorded("issue-7.json")).expect("json");
    v.as_object_mut().expect("object").remove("title");
    let mut fake = Fake::new(&m).on(GET, raw(200, &v.to_string()));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some("x"), &no_edit()),
    );
    assert_eq!(
        writes_tickets::edit(&mut w, &key("7"), None, Some("x"), &no_edit(), &since_7()),
        Err(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(fake.operations(), [GET]);
}

/// Law (d): an unchanged edit sends nothing and answers the issue's
/// link: a title equal to the one there, a text equal to the body, an
/// edit with nothing in it (writes.rs:229-243).
#[test]
fn an_unchanged_edit_sends_nothing() {
    let m = mapping();
    for (title, text) in [
        (Some(TITLE_7), None),
        (None, Some(BODY_7)),
        (Some(TITLE_7), Some(BODY_7)),
        (None, None),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(UPDATE, answer(200, "issue-7.json"));
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            edit_words("7", title, text, &no_edit()),
        );
        assert_eq!(
            writes_tickets::edit(&mut w, &key("7"), title, text, &no_edit(), &since_7()),
            Ok(LINK_7.to_string())
        );
        assert_eq!(fake.operations(), [GET], "{title:?} {text:?}");
    }
}

/// An edit sends one PATCH of what changes, the call's words alone
/// (writes.rs:233-250).
#[test]
fn an_edit_sends_one_patch_of_what_changes() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, issue_7("A new title", "A new text."));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", Some("A new title"), Some("A new text."), &no_edit()),
    );
    assert_eq!(
        writes_tickets::edit(
            &mut w,
            &key("7"),
            Some("A new title"),
            Some("A new text."),
            &no_edit(),
            &since_7()
        ),
        Ok(LINK_7.to_string())
    );
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "title": "A new title", "body": "A new text." })
    );
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, issue_7(TITLE_7, "Only the text."));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", Some(TITLE_7), Some("Only the text."), &no_edit()),
    );
    assert!(writes_tickets::edit(
        &mut w,
        &key("7"),
        Some(TITLE_7),
        Some("Only the text."),
        &no_edit(),
        &since_7()
    )
    .is_ok());
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "body": "Only the text." })
    );
}

/// An edit that may have landed is settled by one read, never sent
/// again: at the revision of what was sent it is done, still at since
/// it was not sent, else it stays Maybe (writes.rs:254-272).
#[test]
fn an_edit_that_may_have_landed_is_settled_by_one_read() {
    let m = mapping();
    for (settle, want) in [
        (issue_7(TITLE_7, "New."), Ok(LINK_7.to_string())),
        (
            answer(200, "issue-7.json"),
            Err(Outcome::Unavailable {
                why: Passing::Timeout,
                sent: Sent::No,
            }),
        ),
        (
            issue_7("Another title", "Another body."),
            Err(maybe(Passing::Timeout)),
        ),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(GET, settle)
            .on(UPDATE, timeout());
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            edit_words("7", None, Some("New."), &no_edit()),
        );
        assert_eq!(
            writes_tickets::edit(
                &mut w,
                &key("7"),
                None,
                Some("New."),
                &no_edit(),
                &since_7()
            ),
            want
        );
        assert_eq!(fake.operations(), [GET, UPDATE, GET]);
    }
}

// ======================================================== the note laws

/// Law (e), the answer: a note reads the issue, then one POST; it
/// answers the comment's REST id and its `#issuecomment` link
/// (writes.rs:175-184, blueprint_writes.rs:378-396).
#[test]
fn a_note_answers_the_rest_id_and_the_issuecomment_link() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", "Done.", &[]));
    let got = writes_tickets::note(&mut w, &key("7"), "Done.", &[]).expect("posted");
    assert_eq!(got.id, "2507654321");
    assert_eq!(
        got.link,
        "https://github.com/acme/widget/issues/7#issuecomment-2507654321"
    );
    assert_eq!(fake.operations(), [GET, COMMENT]);
    assert_eq!(
        fake.body_of(COMMENT),
        serde_json::json!({ "body": "Done." })
    );

    let mut fake = Fake::new(&m).on(GET, answer(200, "pull-8.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, note_words("8", "b", &[]));
    assert_eq!(
        writes_tickets::note(&mut w, &key("8"), "b", &[]).map(|p| p.id),
        Err(Outcome::NotFound)
    );
    assert_eq!(fake.operations(), [GET]);
}

/// Law (e), the time limit: a note's timeout is sent Maybe, settled by
/// one read of the issue's notes at the place the read before it
/// counted, never sent again: the note there with the bytes sent is
/// done with its id; anything else stays Maybe.
#[test]
fn a_note_timeout_is_settled_by_one_read_and_never_resent() {
    let m = mapping();
    let q = marker(&serde_json::json!({"question": {"kind": "park", "issue": "7", "turn": 1}}));
    let text = "Tehas cycle stopped.";
    let sent = markers_edit::written(text, std::slice::from_ref(&q), 7).expect("written");
    for (notes, want) in [
        (notes_with(Some(&sent)), Ok("2507654321".to_string())),
        (notes_with(None), Err(maybe(Passing::Timeout))),
        (
            notes_with(Some("Another body.")),
            Err(maybe(Passing::Timeout)),
        ),
        (raw(500, ""), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(COMMENT, timeout())
            .on(NOTES, notes);
        let given = note_words("7", text, std::slice::from_ref(&q));
        let mut w = Writer::new(&mut fake, Some(&m), None, given);
        let got = writes_tickets::note(&mut w, &key("7"), text, std::slice::from_ref(&q));
        // A second note on the same call past a Maybe sends nothing.
        if got.is_err() {
            assert!(
                writes_tickets::note(&mut w, &key("7"), text, std::slice::from_ref(&q)).is_err()
            );
        }
        assert_eq!(got.map(|p| p.id), want);
        assert_eq!(fake.operations()[..3], [GET, COMMENT, NOTES]);
        let read = fake.of(NOTES)[0].clone();
        assert_eq!(read.method, "GET");
        assert!(read.body.is_none());
        assert_eq!(
            fake.of(COMMENT).len(),
            1,
            "a note that may have landed was sent again"
        );
    }
}

/// The note the settle finds is claimed as ours only where an App
/// account wrote it, `user.type` "Bot" with an id, as the comment edit
/// holds its author: a person, an App account with no id, or no author,
/// who posted the same bytes at the place the read before counted,
/// leaves the note `sent: Maybe`, never done with another's comment.
#[test]
fn a_note_settle_claims_only_an_app_accounts_comment() {
    let m = mapping();
    let text = "Tehas cycle stopped.";
    let sent = markers_edit::written(text, &[], 7).expect("written");
    let authored = |user: Value| {
        let Ok(page) = notes_with(Some(&sent)) else {
            unreachable!("the page is made here")
        };
        let mut v: Value = serde_json::from_slice(&page.body).expect("json");
        v[2]["user"] = user;
        raw(200, &v.to_string())
    };
    for user in [
        serde_json::json!({"login": "mallory", "id": 666, "type": "User"}),
        serde_json::json!({"login": "an-app[bot]", "type": "Bot"}),
        Value::Null,
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, answer(200, "issue-7.json"))
            .on(COMMENT, timeout())
            .on(NOTES, authored(user.clone()));
        let mut w = Writer::new(&mut fake, Some(&m), None, note_words("7", text, &[]));
        let got = writes_tickets::note(&mut w, &key("7"), text, &[]);
        assert_eq!(got.map(|p| p.id), Err(maybe(Passing::Timeout)), "{user}");
        assert_eq!(fake.operations(), [GET, COMMENT, NOTES], "{user}");
    }
}

/// An edit whose text differs from the stored body only by its carriage
/// returns (the body's CRLF made LF) leaves the revision as it was, so it
/// is no change: it answers the issue's link after the one read, with no
/// PATCH, and so can never be answered done from an issue a PATCH that
/// may have landed did not change.
#[test]
fn probe_a_cr_only_edit_that_did_not_land_is_not_done() {
    let m = mapping();
    let lf = BODY_7.replace("\r\n", "\n");
    assert_ne!(lf, BODY_7);
    assert_eq!(revision(TITLE_7, &lf), since_7());
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(UPDATE, timeout());
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(&lf), &no_edit()),
    );
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(&lf), &no_edit(), &since_7());
    assert_eq!(got, Ok(LINK_7.to_string()));
    assert_eq!(fake.operations(), [GET], "a CR only edit was sent");
}

/// A body that holds a lone carriage return the stored one has not is a
/// change, not a carriage-return difference: the revision sheds every
/// carriage return, so the edit must be known by its bytes, not by the
/// revision. The lone return goes out; the write that may have landed
/// settles on the bytes: the read-back body with its lone return kept
/// is the edit done, and the issue still without it answers that
/// nothing was sent. A body byte equal to the stored one is still no
/// change, lone returns and all.
#[test]
fn a_lone_cr_edit_is_sent_and_settled_by_its_bytes() {
    let m = mapping();
    let lone = BODY_7
        .replace("\r\n", "\n")
        .replace("- read them", "- read\r them");
    assert_ne!(lone.replace("\r\n", "\n"), BODY_7.replace("\r\n", "\n"));

    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(UPDATE, timeout())
        .on(GET, issue_7(TITLE_7, &lone));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(&lone), &no_edit()),
    );
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(&lone), &no_edit(), &since_7());
    assert_eq!(
        got,
        Ok(LINK_7.to_string()),
        "a lone return edit that landed was not done"
    );
    assert_eq!(
        fake.operations(),
        [GET, UPDATE, GET],
        "a lone return edit was not sent"
    );

    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(UPDATE, timeout())
        .on(GET, issue_7(TITLE_7, BODY_7));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(&lone), &no_edit()),
    );
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(&lone), &no_edit(), &since_7());
    assert_eq!(
        got,
        Err(Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::No,
        }),
        "an issue still without the lone return was taken for the edit landed"
    );
    assert_eq!(fake.operations(), [GET, UPDATE, GET]);

    let mut fake = Fake::new(&m).on(GET, issue_7(TITLE_7, BODY_7));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(BODY_7), &no_edit()),
    );
    let got = writes_tickets::edit(
        &mut w,
        &key("7"),
        None,
        Some(BODY_7),
        &no_edit(),
        &since_7(),
    );
    assert_eq!(got, Ok(LINK_7.to_string()));
    assert_eq!(
        fake.operations(),
        [GET],
        "a body byte equal to the stored one was sent"
    );
}

/// The settle of a lone return edit holds the site's keeping, not the
/// sent bytes: a site that turns the lone carriage return it was given
/// into a line feed has landed the edit — the read-back body is the
/// sent bytes with the site's own line end, no longer the one from
/// before the edit — and the edit answers as landed, though its
/// revision stands beside the sent one.
#[test]
fn a_lone_cr_edit_lands_when_the_site_makes_the_return_a_line_feed() {
    let m = mapping();
    let lone = BODY_7
        .replace("\r\n", "\n")
        .replace("- read them", "- read\r them");
    let kept = lone.replace('\r', "\n");
    assert_ne!(kept, lone);
    assert_ne!(
        revision(TITLE_7, &kept),
        since_7(),
        "the site's answer must not stand at the sent revision"
    );
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(UPDATE, timeout())
        .on(GET, issue_7(TITLE_7, &kept));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(&lone), &no_edit()),
    );
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(&lone), &no_edit(), &since_7());
    assert_eq!(
        got,
        Ok(LINK_7.to_string()),
        "the site's own line feed was held against a landed edit"
    );
    assert_eq!(fake.operations(), [GET, UPDATE, GET]);
}

/// And so where the site drops the lone carriage return it was given:
/// the body it answers is the sent bytes shed of it, no longer the one
/// from before the edit, and the edit answers as landed.
#[test]
fn a_lone_cr_edit_lands_when_the_site_drops_the_return() {
    let m = mapping();
    let lone = BODY_7
        .replace("\r\n", "\n")
        .replace("- read them", "- read\r them");
    let dropped = lone.replace('\r', "");
    assert_ne!(dropped, BODY_7);
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(UPDATE, timeout())
        .on(GET, issue_7(TITLE_7, &dropped));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", None, Some(&lone), &no_edit()),
    );
    let got = writes_tickets::edit(&mut w, &key("7"), None, Some(&lone), &no_edit(), &since_7());
    assert_eq!(
        got,
        Ok(LINK_7.to_string()),
        "a shed lone return was held against a landed edit"
    );
    assert_eq!(fake.operations(), [GET, UPDATE, GET]);
}

/// The settle of an edit of the title alone holds the revision, not the
/// body: such an edit never changes the body, so a send that may have
/// landed is Done by one read where the revision answered is the one
/// the edit was to leave and that revision differs from the one before
/// the edit. The body standing unchanged beside it is no bar.
#[test]
fn a_title_alone_edit_is_done_at_the_revision_it_was_to_leave() {
    let m = mapping();
    let retitled = "Plan: the widget settings page";
    assert_ne!(retitled, TITLE_7);
    assert_ne!(
        revision(retitled, BODY_7),
        since_7(),
        "the retitled answer must not stand at the revision before the edit"
    );
    let mut fake = Fake::new(&m)
        .on(GET, issue_7(TITLE_7, BODY_7))
        .on(UPDATE, timeout())
        .on(GET, issue_7(retitled, BODY_7));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        edit_words("7", Some(retitled), None, &no_edit()),
    );
    let got = writes_tickets::edit(
        &mut w,
        &key("7"),
        Some(retitled),
        None,
        &no_edit(),
        &since_7(),
    );
    assert_eq!(
        got,
        Ok(LINK_7.to_string()),
        "the revision the title-alone edit was to leave was held against it"
    );
    assert_eq!(
        fake.operations(),
        [GET, UPDATE, GET],
        "a title-alone edit that landed was not sent once and read once"
    );
}

// ------------------------------------------------------------- the step

/// The words the export gives a step (adapter_export/ticket_writes.rs,
/// `apply`): the note's text, the rendered markers, the label of every
/// mark taken off or put on, and the key.
fn apply_words(
    k: &str,
    note: Option<&str>,
    markers: &[wit::Marker],
    marks: &[&wit::Mark],
) -> Vec<String> {
    let mut given = note.into_iter().map(str::to_string).collect::<Vec<_>>();
    given.extend(writes_rest::marker_words(
        markers,
        markers_edit::render_words,
    ));
    for m in marks {
        given.extend(writes_marks::mark_words(m));
    }
    given.push(k.to_string());
    given
}

/// The word a part reads by, the world's Debug form of the typed mark
/// beside it: the wit values carry no equality, so the laws compare
/// parts by their words.
fn part_word(part: &wit::StepPart) -> String {
    match part {
        wit::StepPart::Note => "Note".to_string(),
        wit::StepPart::Unmark(m) => format!("Unmark({m:?})"),
        wit::StepPart::Mark(m) => format!("Mark({m:?})"),
        wit::StepPart::Close => "Close".to_string(),
    }
}

fn parts(done: &[wit::StepPart]) -> Vec<String> {
    done.iter().map(part_word).collect()
}

fn stopped_words(stopped: Option<(wit::StepPart, Outcome)>) -> Option<(String, Outcome)> {
    stopped.map(|(p, o)| (part_word(&p), o))
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

/// The four parts of a whole step: the note, the mark off, the mark on,
/// the close.
fn whole_step(off: &wit::Mark, on: &wit::Mark) -> wit::Step {
    wit::Step {
        note: Some("Note.".to_string()),
        markers: Vec::new(),
        unmark: vec![off.clone()],
        mark: vec![on.clone()],
        close: Some(wit::CloseReason::Done),
    }
}

/// The step applies its parts in the order the world gives: the note
/// with its markers, each mark taken off, each put on, the close; the
/// answer names the parts done, nothing stopped, and the note's id
/// (the industry's `apply`, crates/github-client/src/ports/ticket_writes.rs:695-770).
#[test]
fn the_step_applies_its_parts_in_the_order_the_world_gives() {
    let m = mapping();
    let off = wit::Mark::Project("needs-work".to_string());
    let on = wit::Mark::Project("area-ui".to_string());
    let step = whole_step(&off, &on);
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"))
        .on(REMOVE, raw(200, "{}"))
        .on(ADD, raw(201, "{}"))
        .on(UPDATE, answer(200, "issue-7-closed.json"));
    let words = apply_words("7", Some("Note."), &[], &[&off, &on]);
    let mut w = Writer::new(&mut fake, Some(&m), None, words);
    let (done, stopped, posted) = writes_tickets::apply(&mut w, &key("7"), &step, 4).expect("step");
    assert_eq!(stopped_words(stopped), None, "a whole step stopped");
    assert_eq!(
        parts(&done),
        [
            "Note",
            &format!("Unmark({off:?})"),
            &format!("Mark({on:?})"),
            "Close",
        ]
    );
    assert_eq!(posted.map(|p| p.id), Some("2507654321".to_string()));
    assert_eq!(fake.operations(), [GET, COMMENT, REMOVE, ADD, GET, UPDATE]);
}

/// A step that would ask more writes than its method entry carries is
/// refused as a whole before its first request, with nothing done and
/// nothing sent (the count of the entry, held first).
#[test]
fn a_step_past_the_entrys_count_is_refused_before_the_first_send() {
    let m = mapping();
    let one = wit::Mark::Project("needs-work".to_string());
    let step = wit::Step {
        note: Some("Note.".to_string()),
        markers: Vec::new(),
        unmark: vec![one.clone(), one.clone(), one.clone()],
        mark: vec![one.clone()],
        close: Some(wit::CloseReason::Done),
    };
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"));
    let words = apply_words("7", Some("Note."), &[], &[&one, &one, &one, &one]);
    let mut w = Writer::new(&mut fake, Some(&m), None, words);
    let got = writes_tickets::apply(&mut w, &key("7"), &step, 4);
    assert!(
        matches!(got, Err(Outcome::Refused(Refusal::Unsupported))),
        "{got:?}"
    );
    assert!(
        fake.operations().is_empty(),
        "the refused step sent: {:?}",
        fake.operations()
    );
}

/// A cap that trips after a write has already gone on the call stops
/// the step at a write that may have landed, never at the refusal of a
/// write that sent nothing: the note went out under the cap of one the
/// call holds, the unmark part meets the cap, and the step answers its
/// part as `Unavailable { sent: Maybe }`, the note done and posted.
#[test]
fn a_cap_that_trips_after_a_write_stops_the_step_as_maybe_landed() {
    let m = mapping();
    let off = wit::Mark::Project("needs-work".to_string());
    let step = wit::Step {
        note: Some("Note.".to_string()),
        markers: Vec::new(),
        unmark: vec![off.clone()],
        mark: Vec::new(),
        close: None,
    };
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"))
        .on(REMOVE, raw(200, "{}"));
    let words = apply_words("7", Some("Note."), &[], &[&off]);
    let mut w = Writer::new(&mut fake, Some(&m), None, words).capped(1);
    let (done, stopped, posted) = writes_tickets::apply(&mut w, &key("7"), &step, 8).expect("step");
    assert_eq!(parts(&done), ["Note"]);
    assert_eq!(
        stopped_words(stopped),
        Some((format!("Unmark({off:?})"), maybe(Passing::Unreachable)))
    );
    assert_eq!(posted.map(|p| p.id), Some("2507654321".to_string()));
    assert_eq!(
        fake.operations(),
        [GET, COMMENT],
        "the capped part sent after all"
    );
}

/// A part that fails on its own answer stops the step: the parts done
/// before it stay done, the note keeps its answer, and the one part
/// that stopped it carries the outcome it met.
#[test]
fn a_part_that_fails_stops_the_step_and_keeps_what_went_before() {
    let m = mapping();
    let off = wit::Mark::Project("needs-work".to_string());
    let step = wit::Step {
        note: Some("Note.".to_string()),
        markers: Vec::new(),
        unmark: vec![off.clone()],
        mark: Vec::new(),
        close: Some(wit::CloseReason::Done),
    };
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(COMMENT, answer(201, "comment-posted.json"))
        .on(REMOVE, raw(403, "{}"))
        .on(UPDATE, answer(200, "issue-7-closed.json"));
    let words = apply_words("7", Some("Note."), &[], &[&off]);
    let mut w = Writer::new(&mut fake, Some(&m), None, words);
    let (done, stopped, posted) = writes_tickets::apply(&mut w, &key("7"), &step, 4).expect("step");
    assert_eq!(parts(&done), ["Note"]);
    assert_eq!(
        stopped_words(stopped),
        Some((format!("Unmark({off:?})"), Outcome::Forbidden))
    );
    assert_eq!(posted.map(|p| p.id), Some("2507654321".to_string()));
    assert_eq!(fake.operations(), [GET, COMMENT, REMOVE]);
}

/// A step with no part at all applies nothing and stops at nothing, and
/// a step without the close sends no PATCH: the close is a part only
/// when the step carries it (the industry chains it from `step.close`).
#[test]
fn a_step_without_a_part_sends_nothing() {
    let m = mapping();
    let none = wit::Step {
        note: None,
        markers: Vec::new(),
        unmark: Vec::new(),
        mark: Vec::new(),
        close: None,
    };
    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, apply_words("7", None, &[], &[]));
    let (done, stopped, posted) = writes_tickets::apply(&mut w, &key("7"), &none, 4).expect("step");
    assert!(done.is_empty() && stopped.is_none() && posted.is_none());
    assert!(fake.operations().is_empty());

    let off = wit::Mark::Project("needs-work".to_string());
    let no_close = wit::Step {
        note: None,
        markers: Vec::new(),
        unmark: vec![off.clone()],
        mark: Vec::new(),
        close: None,
    };
    let mut fake = Fake::new(&m).on(REMOVE, raw(200, "{}"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        apply_words("7", None, &[], &[&off]),
    );
    let (done, stopped, posted) =
        writes_tickets::apply(&mut w, &key("7"), &no_close, 4).expect("step");
    assert_eq!(parts(&done), [format!("Unmark({off:?})")]);
    assert!(stopped.is_none() && posted.is_none());
    assert_eq!(
        fake.operations(),
        [REMOVE],
        "a close was sent with no close"
    );
}

// ------------------------------------------------------------- the filing

/// The words the export gives a filing (adapter_export/ticket_writes.rs,
/// `file`): the title, the text, the rendered markers, every mark's
/// label, a project's own type by its name, and the target's word.
fn file_words(new: &wit::NewTicket) -> Vec<String> {
    let mut given = vec![new.title.clone()];
    if let out::Body::Text(text) = &new.text {
        given.push(text.clone());
    }
    given.extend(writes_rest::marker_words(
        &new.markers,
        markers_edit::render_words,
    ));
    for mark in &new.marks {
        given.extend(writes_marks::mark_words(mark));
    }
    if let Some(wit::Kind::Other(name)) = &new.kind {
        given.push(name.clone());
    }
    if let Some(target) = &new.target {
        given.push(target.clone());
    }
    given
}

fn new_ticket() -> wit::NewTicket {
    wit::NewTicket {
        title: "A plan".to_string(),
        text: out::Body::Text("Body.".to_string()),
        markers: Vec::new(),
        marks: Vec::new(),
        kind: None,
        priority: out::Priority::Normal,
        target: None,
        parent: None,
    }
}

/// A filed ticket is one POST of `issues.create`: its title and its
/// body with the typed markers laid beside the text, its marks as the
/// labels GitHub spells them, its type and its milestone as the call
/// gives them; the answer's number and its own page make the key
/// (the industry's `file_ticket`, crates/github-client/src/ports/edit_writes.rs:249-301).
/// The milestone goes as the word the call gave it: this writer holds
/// no number but words.
#[test]
fn a_filed_ticket_is_one_post_holding_the_call_its_words() {
    let m = mapping();
    let mut new = new_ticket();
    new.markers = vec![wit::Marker::HoldCleared];
    new.marks = vec![
        wit::Mark::Project("needs-work".to_string()),
        wit::Mark::State(out::State::Escalated),
    ];
    new.kind = Some(wit::Kind::Bug);
    new.target = Some("12".to_string());
    let mut fake = Fake::new(&m).on(CREATE, answer(201, "issue-filed.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, file_words(&new));
    let got = writes_tickets::file(&mut w, &new).map(|posted| {
        let id = match posted.id {
            wit::TicketKey::Number(word) | wit::TicketKey::Key(word) => word,
        };
        (id, posted.link)
    });
    assert_eq!(
        got,
        Ok((
            "42".to_string(),
            "https://github.com/acme/widget/issues/42".to_string()
        ))
    );
    assert_eq!(fake.operations(), [CREATE]);
    assert_eq!(fake.of(CREATE)[0].path, "/repos/{owner}/{repo}/issues");
    let body = fake.body_of(CREATE);
    assert_eq!(body["title"], "A plan");
    let sent = body["body"].as_str().expect("a body");
    assert!(sent.starts_with("Body."), "{sent:?}");
    assert!(sent.ends_with("<!-- tehas:hold-cleared -->"), "{sent:?}");
    assert_eq!(
        body["labels"],
        serde_json::json!(["needs-work", "tehas:millwright-escalated"])
    );
    assert_eq!(body["milestone"], "12");
    assert_eq!(body["type"], "Bug");
}

/// The guards of a filing, each before any request: a summed text, an
/// empty title, a mark no label is and a kind this copy does not know
/// are `Refused(Invalid)`; a target that is no milestone's number is
/// `NotFound`; an urgent priority and a parent are `Refused(Unsupported)`
/// (the industry's `file_ticket` guards, edit_writes.rs:232-241). A
/// marker that names another blueprint is refused here where the
/// in-tree adapter files it: this realm writes the markers of the new
/// ticket beside the unnumbered item 0, its one stand-in for the
/// in-tree `None` item, and a marker of another blueprint names an
/// item this call cannot hold.
#[test]
fn a_filing_guard_refuses_before_any_request() {
    let m = mapping();
    let summed = wit::NewTicket {
        text: out::Body::Summed(out::Sum {
            sha256: "0".repeat(64),
            len: "1".to_string(),
        }),
        ..new_ticket()
    };
    let cases: Vec<(wit::NewTicket, Outcome)> = vec![
        (summed, Outcome::Refused(Refusal::Invalid)),
        (
            wit::NewTicket {
                title: "   ".to_string(),
                ..new_ticket()
            },
            Outcome::Refused(Refusal::Invalid),
        ),
        (
            wit::NewTicket {
                priority: out::Priority::Urgent,
                ..new_ticket()
            },
            Outcome::Refused(Refusal::Unsupported),
        ),
        (
            wit::NewTicket {
                parent: Some(key("3")),
                ..new_ticket()
            },
            Outcome::Refused(Refusal::Unsupported),
        ),
        (
            wit::NewTicket {
                marks: vec![wit::Mark::Project("bad!name".to_string())],
                ..new_ticket()
            },
            Outcome::Refused(Refusal::Invalid),
        ),
        (
            wit::NewTicket {
                kind: Some(wit::Kind::Unknown),
                ..new_ticket()
            },
            Outcome::Refused(Refusal::Invalid),
        ),
        (
            wit::NewTicket {
                target: Some("7a".to_string()),
                ..new_ticket()
            },
            Outcome::NotFound,
        ),
        (
            wit::NewTicket {
                target: Some("0".to_string()),
                ..new_ticket()
            },
            Outcome::NotFound,
        ),
        (
            wit::NewTicket {
                markers: vec![wit::Marker::Question(out::MarkerQuestion {
                    kind: out::QuestionKind::Plan,
                    blueprint: "99".to_string(),
                    turn: 1,
                })],
                ..new_ticket()
            },
            Outcome::Refused(Refusal::Invalid),
        ),
    ];
    for (new, want) in cases {
        let mut fake = Fake::new(&m).on(CREATE, answer(201, "issue-filed.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, file_words(&new));
        let got = writes_tickets::file(&mut w, &new);
        assert_eq!(got.as_ref().err().cloned(), Some(want), "{new:?}");
        assert!(
            fake.operations().is_empty(),
            "a refused filing sent: {:?}",
            fake.operations()
        );
    }
}

/// Once the answer names the number and its own page, the ticket stands
/// and its key is the answer; an answer with no number that reads is
/// `Unread(Malformed)` and a link that is no web link, or not that
/// issue's page, is `Unread(Inconsistent)` (the industry's `FiledKey`
/// and `issue_link`, edit_writes.rs:189-202).
#[test]
fn a_filed_answer_without_its_number_or_its_own_page_is_unread() {
    let m = mapping();
    let new = new_ticket();
    for (body, want) in [
        (
            r#"{"html_url":"https://github.com/acme/widget/issues/42"}"#,
            malformed(),
        ),
        (
            r#"{"number":0,"html_url":"https://github.com/acme/widget/issues/0"}"#,
            malformed(),
        ),
        (
            r#"{"number":42,"html_url":"https://github.com/acme/widget/issues/43"}"#,
            Outcome::Unread(Unread::Inconsistent),
        ),
        (
            r#"{"number":42,"html_url":"http://github.com/acme/widget/issues/42"}"#,
            Outcome::Unread(Unread::Inconsistent),
        ),
    ] {
        let mut fake = Fake::new(&m).on(CREATE, raw(201, body));
        let mut w = Writer::new(&mut fake, Some(&m), None, file_words(&new));
        let got = writes_tickets::file(&mut w, &new);
        assert_eq!(got.as_ref().err().cloned(), Some(want), "{body}");
        assert_eq!(fake.operations(), [CREATE]);
    }
}

// ------------------------------------------------------- the write list

/// Every write method the export passes to its handle's funnel, one
/// list: the names each realm module is driven by, and the law below
/// holds it to the methods table both ways.
const WRITE_METHODS: &[&str] = &[
    "blueprint-writes.comment",
    "blueprint-writes.edit",
    "blueprint-writes.edit_comment",
    "blueprint-writes.open",
    "code-host-writes.close_change",
    "code-host-writes.comment_change",
    "code-host-writes.edit_change",
    "code-host-writes.mark_change",
    "code-host-writes.merge",
    "code-host-writes.merge_as",
    "code-host-writes.open_change",
    "code-host-writes.propose",
    "code-host-writes.tag",
    "code-host-writes.unmark_change",
    "ticket-writes.add_part",
    "ticket-writes.apply",
    "ticket-writes.assign",
    "ticket-writes.close",
    "ticket-writes.close_at",
    "ticket-writes.edit",
    "ticket-writes.ensure_mark",
    "ticket-writes.file",
    "ticket-writes.mark",
    "ticket-writes.note",
    "ticket-writes.edit_target",
    "ticket-writes.new_target",
    "ticket-writes.prepare",
    "ticket-writes.prepare_one",
    "ticket-writes.set_kind",
    "ticket-writes.set_target",
    "ticket-writes.stop_waiting",
    "ticket-writes.unmark",
    "ticket-writes.wait_on",
];

/// Every name of the list holds writes of at least one in the methods
/// table, and every entry of the table that carries a writes count is
/// in the list: the table and the code name one and the same set of
/// writes.
#[test]
fn the_write_list_holds_the_table_and_the_table_holds_the_list() {
    let v: Value = serde_json::from_str(include_str!("../src/routes.json")).expect("JSON");
    let methods = v["methods"].as_object().expect("a methods map");
    for name in WRITE_METHODS {
        let entry = methods
            .get(*name)
            .unwrap_or_else(|| panic!("{name}: no entry of the methods map"));
        assert!(
            entry["writes"].as_u64().unwrap_or(0) >= 1,
            "{name}: a write method with no writes"
        );
    }
    let named: std::collections::BTreeSet<&str> = WRITE_METHODS.iter().copied().collect();
    let carried: std::collections::BTreeSet<&str> = methods
        .iter()
        .filter(|(_, e)| e["writes"].as_u64().unwrap_or(0) >= 1)
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(
        named, carried,
        "the list and the table name different writes"
    );
}

// ====================================================== kind and target

/// The issue as GitHub answers a write to it, its figures set as the
/// laws ask: number 7 on its own page, with the type and the milestone
/// the write was asked to leave on it.
fn patched(type_: Value, milestone: Value) -> Result<Answer, Error> {
    let mut v: Value = serde_json::from_slice(&recorded("issue-7.json")).expect("json");
    v["type"] = type_;
    v["milestone"] = milestone;
    raw(200, &v.to_string())
}

fn milestone(n: u64) -> Value {
    serde_json::json!({ "number": n, "title": "v2", "state": "open" })
}

/// The words the export gives a kind set: the key and, for a project's
/// own type, its name.
fn set_kind_words(k: &str, kind: Option<&wit::Kind>) -> Vec<String> {
    let mut given = vec![k.to_string()];
    if let Some(wit::Kind::Other(name)) = kind {
        given.push(name.clone());
    }
    given
}

fn not_applied() -> Outcome {
    Outcome::Forbidden
}

/// A kind is GitHub's issue type, set by its name through the module's
/// own naming or taken off with null: one `PATCH` of the issue, with no
/// read before it, and the type the answer shows held against the one
/// asked by name, case and white space aside.
#[test]
fn a_kind_is_one_patch_whose_answer_shows_the_type_asked() {
    let m = mapping();
    for (kind, want) in [
        (Some(wit::Kind::Bug), serde_json::json!("Bug")),
        (
            Some(wit::Kind::Other("Incident".to_string())),
            serde_json::json!("Incident"),
        ),
        (None, Value::Null),
    ] {
        // The body carries the word; the answer shows GitHub's issue
        // type object, its name the word.
        let shown = want
            .as_str()
            .map_or_else(|| want.clone(), |w| serde_json::json!({ "name": w }));
        let mut fake = Fake::new(&m).on(UPDATE, patched(shown, Value::Null));
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            set_kind_words("7", kind.as_ref()),
        );
        assert_eq!(
            writes_tickets::set_kind(&mut w, &key("7"), kind.as_ref()),
            Ok(()),
            "{kind:?}"
        );
        assert_eq!(fake.operations(), [UPDATE], "{kind:?}");
        assert_eq!(fake.body_of(UPDATE), serde_json::json!({ "type": want }));
    }
    // A type answered in another case, with white space around it, is
    // the one asked.
    let mut fake = Fake::new(&m).on(
        UPDATE,
        patched(serde_json::json!({ "name": " bug " }), Value::Null),
    );
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        set_kind_words("7", Some(&wit::Kind::Bug)),
    );
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("7"), Some(&wit::Kind::Bug)),
        Ok(())
    );
}

/// An answered type that is not the one asked is `Forbidden`: GitHub
/// gave a 2xx to a write it did not apply. An answer of another number
/// is `Unread(Inconsistent)`, and a kind this copy does not know is
/// `Refused(Invalid)` with no request.
#[test]
fn an_answered_kind_that_is_not_the_one_asked_is_forbidden() {
    let m = mapping();
    for answered in [
        serde_json::json!(null),
        serde_json::json!({"name": "Task"}),
        serde_json::json!({"name": "Feature"}),
    ] {
        let mut fake = Fake::new(&m).on(UPDATE, patched(answered.clone(), Value::Null));
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            set_kind_words("7", Some(&wit::Kind::Bug)),
        );
        assert_eq!(
            writes_tickets::set_kind(&mut w, &key("7"), Some(&wit::Kind::Bug)),
            Err(not_applied()),
            "{answered}"
        );
        assert_eq!(fake.operations(), [UPDATE], "{answered}");
    }
    // Asked none, answered one.
    let mut fake = Fake::new(&m).on(
        UPDATE,
        patched(serde_json::json!({"name": "Bug"}), Value::Null),
    );
    let mut w = Writer::new(&mut fake, Some(&m), None, set_kind_words("7", None));
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("7"), None),
        Err(not_applied())
    );

    // The answer of another number.
    let mut fake = Fake::new(&m).on(UPDATE, answer(200, "issue-12.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        set_kind_words("7", Some(&wit::Kind::Bug)),
    );
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("7"), Some(&wit::Kind::Bug)),
        Err(Outcome::Unread(Unread::Inconsistent))
    );

    // A kind this copy does not know, and a key that is no number: both
    // refused before any request.
    let unknown = Some(wit::Kind::Unknown);
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        set_kind_words("7", unknown.as_ref()),
    );
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("7"), unknown.as_ref()),
        invalid()
    );
    assert!(fake.asked.is_empty());
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, Vec::new());
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("0"), Some(&wit::Kind::Bug)),
        invalid()
    );
    assert!(fake.asked.is_empty());
}

/// A milestone as GitHub answers a make or a change of it: the recorded
/// milestone, its figures set as the laws ask, by the rule its
/// PROVENANCE row states.
fn milestone_answer(number: u64, title: &str, state: &str, due_on: Value) -> Result<Answer, Error> {
    let mut v: Value = serde_json::from_slice(&recorded("milestone.json")).expect("json");
    v["number"] = number.into();
    v["title"] = title.into();
    v["state"] = state.into();
    v["due_on"] = due_on;
    raw(201, &v.to_string())
}

/// A target made is one `POST` of the repository's milestones, its
/// title the call's word and its due date the day asked at noon UTC;
/// once the answer names a number that reads, the target stands and its
/// id is the answer, whatever else the answer holds.
#[test]
fn a_target_made_is_one_post_of_the_title_and_noon_of_the_day() {
    let m = mapping();
    let due = 1_768_578_300_i64; // 2026-01-16T17:45:00Z
    let mut fake = Fake::new(&m).on(
        MADE,
        milestone_answer(4, "v2.1", "open", serde_json::json!("2026-01-16T23:00:00Z")),
    );
    let given = vec!["v2.1".to_string(), "2026-01-16T12:00:00Z".to_string()];
    let mut w = Writer::new(&mut fake, Some(&m), None, given);
    assert_eq!(
        writes_tickets::new_target(&mut w, "v2.1", Some(due)),
        Ok("4".to_string())
    );
    assert_eq!(fake.operations(), [MADE]);
    assert_eq!(fake.of(MADE)[0].path, "/repos/{owner}/{repo}/milestones");
    assert_eq!(
        fake.body_of(MADE),
        serde_json::json!({ "title": "v2.1", "due_on": "2026-01-16T12:00:00Z" })
    );
    // No date asked: no due_on in the body.
    let mut fake = Fake::new(&m).on(MADE, milestone_answer(5, "v3", "open", Value::Null));
    let mut w = Writer::new(&mut fake, Some(&m), None, vec!["v3".to_string()]);
    assert_eq!(
        writes_tickets::new_target(&mut w, "v3", None),
        Ok("5".to_string())
    );
    assert_eq!(fake.body_of(MADE), serde_json::json!({ "title": "v3" }));
    // A made milestone that answers another title, a closed state or a
    // date a day off: the target stands anyway, whatever else holds.
    let mut fake = Fake::new(&m).on(
        MADE,
        milestone_answer(
            9,
            " v2.1 ",
            "closed",
            serde_json::json!("2026-01-18T09:00:00Z"),
        ),
    );
    let mut w = Writer::new(&mut fake, Some(&m), None, vec!["v2.1".to_string()]);
    assert_eq!(
        writes_tickets::new_target(&mut w, "v2.1", None),
        Ok("9".to_string())
    );
}

/// The guards and the unread answers of a target made: an empty title
/// is `Refused(Invalid)` with no request, a year no calendar reaches
/// too, and a 2xx with no number that reads is `Unread(Malformed)`.
#[test]
fn a_target_made_guard_refuses_before_any_request() {
    let m = mapping();
    for title in ["", "   "] {
        let mut fake = Fake::new(&m).on(MADE, milestone_answer(4, title, "open", Value::Null));
        let mut w = Writer::new(&mut fake, Some(&m), None, vec![title.to_string()]);
        assert_eq!(writes_tickets::new_target(&mut w, title, None), invalid());
        assert!(fake.asked.is_empty(), "an empty title was sent");
    }
    let far = 253_402_300_800_i64; // 9999-12-31T12:00:00Z, and a day past it
    for at in [far + 86_400, -30_000_000_000] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["v9".to_string()]);
        assert_eq!(
            writes_tickets::new_target(&mut w, "v9", Some(at)),
            invalid()
        );
        assert!(fake.asked.is_empty(), "an unreadable day was sent");
    }
    for body in ["{}", r#"{"number":0}"#, "not json"] {
        let mut fake = Fake::new(&m).on(MADE, raw(201, body));
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["v2.1".to_string()]);
        assert_eq!(
            writes_tickets::new_target(&mut w, "v2.1", None),
            Err(malformed()),
            "{body}"
        );
        assert_eq!(fake.operations(), [MADE]);
    }
}

/// The words the export gives a target's change: its id and, for a
/// retitle and a due date, the text and the day as the realm sends them.
fn edit_target_words(id: &str, edit: &wit::TargetEdit) -> Vec<String> {
    let mut given = vec![id.to_string()];
    if let wit::TargetEdit::Retitle(title) = edit {
        given.push(title.clone());
    }
    if let wit::TargetEdit::Due(Some(at)) = edit {
        given.push(writes_tickets::due_text(*at).expect("a readable day"));
    }
    given
}

/// A target changed is one `PATCH` of that milestone alone, only what
/// is asked, with no read before it: the title by its bytes but for the
/// white space around it, the state whole, the due date by its day
/// alone, a day GitHub shifts by one still the day asked.
#[test]
fn a_target_changed_is_one_patch_of_that_milestone_alone() {
    let m = mapping();
    let due = 1_768_578_300_i64; // 2026-01-16T17:45:00Z, sent as its noon
    let cases: Vec<(wit::TargetEdit, Value, Result<Answer, Error>)> = vec![
        (
            wit::TargetEdit::Retitle("v2.2".to_string()),
            serde_json::json!({ "title": "v2.2" }),
            milestone_answer(3, " v2.2 ", "open", Value::Null),
        ),
        (
            wit::TargetEdit::Due(Some(due)),
            serde_json::json!({ "due_on": "2026-01-16T12:00:00Z" }),
            milestone_answer(3, "v2", "open", serde_json::json!("2026-01-15T23:00:00Z")),
        ),
        (
            wit::TargetEdit::Due(None),
            serde_json::json!({ "due_on": null }),
            milestone_answer(3, "v2", "open", Value::Null),
        ),
        (
            wit::TargetEdit::Close,
            serde_json::json!({ "state": "closed" }),
            milestone_answer(3, "v2", "closed", Value::Null),
        ),
        (
            wit::TargetEdit::Reopen,
            serde_json::json!({ "state": "open" }),
            milestone_answer(3, "v2", "open", Value::Null),
        ),
    ];
    for (edit, want_body, answer) in cases {
        let mut fake = Fake::new(&m).on(CHANGED, answer);
        let mut w = Writer::new(&mut fake, Some(&m), None, edit_target_words("3", &edit));
        assert_eq!(
            writes_tickets::edit_target(&mut w, &"3".to_string(), &edit),
            Ok(()),
            "{edit:?}"
        );
        assert_eq!(fake.operations(), [CHANGED], "{edit:?}");
        assert_eq!(
            fake.of(CHANGED)[0].path,
            "/repos/{owner}/{repo}/milestones/{id}"
        );
        assert_eq!(
            fake.of(CHANGED)[0].args,
            [("id".to_string(), "3".to_string())]
        );
        assert_eq!(fake.body_of(CHANGED), want_body, "{edit:?}");
    }
}

/// A target change held to its answer: an answer of another milestone is
/// `Unread(Inconsistent)`, and a 2xx that does not show what was asked
/// is `Forbidden`: the title not the one sent, a state not the one
/// asked, a date not the day asked. An empty retitle and an id that is
/// no milestone's number refuse before any request.
#[test]
fn a_target_change_answered_other_than_asked_is_held() {
    let m = mapping();
    // Another milestone answered.
    let mut fake = Fake::new(&m).on(CHANGED, milestone_answer(8, "v2.2", "open", Value::Null));
    let edit = wit::TargetEdit::Retitle("v2.2".to_string());
    let mut w = Writer::new(&mut fake, Some(&m), None, edit_target_words("3", &edit));
    assert_eq!(
        writes_tickets::edit_target(&mut w, &"3".to_string(), &edit),
        Err(Outcome::Unread(Unread::Inconsistent))
    );
    // A 2xx that did not apply the change.
    for (edit, answer) in [
        (
            wit::TargetEdit::Retitle("v2.2".to_string()),
            milestone_answer(3, "v2.1", "open", Value::Null),
        ),
        (
            wit::TargetEdit::Close,
            milestone_answer(3, "v2", "open", Value::Null),
        ),
        (
            wit::TargetEdit::Due(Some(1_768_578_300)),
            milestone_answer(3, "v2", "open", serde_json::json!("2026-03-01T09:00:00Z")),
        ),
        (
            wit::TargetEdit::Due(None),
            milestone_answer(3, "v2", "open", serde_json::json!("2026-01-16T12:00:00Z")),
        ),
    ] {
        let mut fake = Fake::new(&m).on(CHANGED, answer);
        let mut w = Writer::new(&mut fake, Some(&m), None, edit_target_words("3", &edit));
        assert_eq!(
            writes_tickets::edit_target(&mut w, &"3".to_string(), &edit),
            Err(not_applied()),
            "{edit:?}"
        );
    }
    // A retitle that is no title, and an id that is no number: refused,
    // nothing sent.
    for (id, edit) in [
        ("3".to_string(), wit::TargetEdit::Retitle("  ".to_string())),
        ("v2".to_string(), wit::TargetEdit::Close),
        ("0".to_string(), wit::TargetEdit::Close),
        (String::new(), wit::TargetEdit::Close),
    ] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec![id.clone()]);
        assert_eq!(
            writes_tickets::edit_target(&mut w, &id, &edit).expect_err("a refusal"),
            if id.is_empty() || id == "v2" || id == "0" {
                Outcome::NotFound
            } else {
                Outcome::Refused(Refusal::Invalid)
            },
            "{id} {edit:?}"
        );
        assert!(fake.asked.is_empty(), "{id} {edit:?}");
    }
}

/// The read-before-set of a target: the issue's milestone is read first,
/// the target it has already is done with nothing sent, and taking the
/// target off answers null. An id that is no milestone's number is
/// `NotFound` before the read.
#[test]
fn a_target_set_reads_the_milestone_first() {
    let m = mapping();
    // The target it has already: done with nothing sent.
    let mut fake = Fake::new(&m).on(GET, patched(Value::Null, milestone(12)));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        vec!["7".to_string(), "12".to_string()],
    );
    assert_eq!(
        writes_tickets::set_target(&mut w, &key("7"), Some(&"12".to_string())),
        Ok(())
    );
    assert_eq!(fake.operations(), [GET]);
    // None asked where the issue holds none: done, nothing sent.
    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
    assert_eq!(writes_tickets::set_target(&mut w, &key("7"), None), Ok(()));
    assert_eq!(fake.operations(), [GET]);
    // Another target asked: the read, then one PATCH of the number.
    let mut fake = Fake::new(&m)
        .on(GET, patched(Value::Null, milestone(12)))
        .on(UPDATE, patched(Value::Null, milestone(13)));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        vec!["7".to_string(), "13".to_string()],
    );
    assert_eq!(
        writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())),
        Ok(())
    );
    assert_eq!(fake.operations(), [GET, UPDATE]);
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "milestone": "13" })
    );
    // The target taken off: null, and no read of an issue that holds none.
    let mut fake = Fake::new(&m)
        .on(GET, patched(Value::Null, milestone(12)))
        .on(UPDATE, patched(Value::Null, Value::Null));
    let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
    assert_eq!(writes_tickets::set_target(&mut w, &key("7"), None), Ok(()));
    assert_eq!(fake.operations(), [GET, UPDATE]);
    assert_eq!(
        fake.body_of(UPDATE),
        serde_json::json!({ "milestone": null })
    );
    // An id that is no milestone's number: NotFound before the read.
    for id in ["v2", "", "0", "3a"] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["7".to_string(), id.to_string()],
        );
        assert_eq!(
            writes_tickets::set_target(&mut w, &key("7"), Some(&id.to_string())),
            Err(Outcome::NotFound),
            "{id}"
        );
        assert!(fake.asked.is_empty(), "{id}: a request went out");
    }
}

/// The answered figures of a target set are held to the ones asked: a
/// 2xx whose milestone is not the one asked is `Forbidden`, an answer of
/// another number `Unread(Inconsistent)`.
#[test]
fn an_answered_target_that_is_not_the_one_asked_is_held() {
    let m = mapping();
    for answered in [Value::Null, milestone(12)] {
        let mut fake = Fake::new(&m)
            .on(GET, patched(Value::Null, Value::Null))
            .on(UPDATE, patched(Value::Null, answered.clone()));
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["7".to_string(), "13".to_string()],
        );
        assert_eq!(
            writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())),
            Err(not_applied()),
            "{answered}"
        );
        assert_eq!(fake.operations(), [GET, UPDATE], "{answered}");
    }
    // Asked none, answered one.
    let mut fake = Fake::new(&m)
        .on(GET, patched(Value::Null, milestone(12)))
        .on(UPDATE, patched(Value::Null, milestone(12)));
    let mut w = Writer::new(&mut fake, Some(&m), None, close_words("7"));
    assert_eq!(
        writes_tickets::set_target(&mut w, &key("7"), None),
        Err(not_applied())
    );
    // The answer of another number.
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-7.json"))
        .on(UPDATE, answer(200, "issue-12.json"));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        vec!["7".to_string(), "13".to_string()],
    );
    assert_eq!(
        writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())),
        Err(Outcome::Unread(Unread::Inconsistent))
    );
}

/// A target set that may have landed is settled by one read of the
/// issue again and never sent again: the milestone the read shows as
/// asked is done, anything else stays `sent: Maybe`, and no second call
/// of the method sends past it.
#[test]
fn a_target_set_that_may_have_landed_is_settled_by_one_read() {
    let m = mapping();
    for (settle, want) in [
        (patched(Value::Null, milestone(13)), Ok(())),
        (
            patched(Value::Null, milestone(12)),
            Err(maybe(Passing::Timeout)),
        ),
        (answer(200, "issue-12.json"), Err(maybe(Passing::Timeout))),
    ] {
        let mut fake = Fake::new(&m)
            .on(GET, patched(Value::Null, Value::Null))
            .on(GET, settle)
            .on(UPDATE, timeout());
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["7".to_string(), "13".to_string()],
        );
        assert_eq!(
            writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())),
            want
        );
        // The same writer sends nothing further past an unsettled set:
        // the second call may read the issue again, but its one write
        // is the latch's answer, never a request.
        let again = want
            .is_err()
            .then(|| writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())));
        drop(w);
        let want_ops: Vec<&str> = if want.is_err() {
            vec![GET, UPDATE, GET, GET]
        } else {
            vec![GET, UPDATE, GET]
        };
        assert_eq!(fake.operations(), want_ops);
        if let Some(again) = again {
            assert!(again.is_err(), "an unsettled set answered done: {again:?}");
            assert_eq!(
                fake.of(UPDATE).len(),
                1,
                "a set that may have landed was sent again"
            );
        }
    }
}

/// The cap of each of the four calls: the method entry names one write,
/// and a second write on the same call answers a write that may have
/// landed, with nothing sent beyond the one that went.
#[test]
fn each_kind_and_target_call_holds_to_its_one_write() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .on(
            UPDATE,
            patched(serde_json::json!({ "name": "Bug" }), Value::Null),
        )
        .on(MADE, milestone_answer(4, "v2", "open", Value::Null))
        .on(CHANGED, milestone_answer(3, "v2", "open", Value::Null));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        set_kind_words("7", Some(&wit::Kind::Bug)),
    )
    .capped(1);
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("7"), Some(&wit::Kind::Bug)),
        Ok(())
    );
    assert_eq!(
        writes_tickets::set_kind(&mut w, &key("7"), Some(&wit::Kind::Bug)),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        writes_tickets::new_target(&mut w, "v2", None),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        writes_tickets::edit_target(&mut w, &"3".to_string(), &wit::TargetEdit::Close),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        fake.operations(),
        [UPDATE],
        "a second write went past the cap"
    );

    // A set under the cap of one: the read is no write, the PATCH is.
    let mut fake = Fake::new(&m)
        .on(GET, patched(Value::Null, Value::Null))
        .on(UPDATE, patched(Value::Null, milestone(13)));
    let mut w = Writer::new(
        &mut fake,
        Some(&m),
        None,
        vec!["7".to_string(), "13".to_string()],
    )
    .capped(1);
    assert_eq!(
        writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())),
        Ok(())
    );
    assert_eq!(
        writes_tickets::set_target(&mut w, &key("7"), Some(&"13".to_string())),
        Err(maybe(Passing::Unreachable))
    );
    // The second call reads the issue, as it does on any call; the cap
    // stops its write before the request.
    assert_eq!(fake.operations(), [GET, UPDATE, GET]);
}

// ========================================== the assign and the part

/// The words the export gives an assign (adapter_export/ticket_writes.rs,
/// `assign`): the key and the id the call named.
fn assign_words(k: &str, who: &str) -> Vec<String> {
    vec![k.to_string(), who.to_string()]
}

/// The words the export gives a part added: the two keys.
fn add_part_words(up: &str, down: &str) -> Vec<String> {
    vec![up.to_string(), down.to_string()]
}

/// The account answer made by rule from the recording: the id, the login
/// and the type the laws ask, as the issue_7 rule sets fields of a
/// sample.
fn account_of(id: u64, login: &str, type_: &str) -> Result<Answer, Error> {
    let mut v: Value = serde_json::from_slice(&recorded("user-102.json")).expect("json");
    v["id"] = id.into();
    v["login"] = login.into();
    v["type"] = type_.into();
    raw(200, &v.to_string())
}

/// The assignees answer made by rule from the recording: issue 7 with
/// the list the laws ask.
fn assignees_of(list: Value) -> Result<Answer, Error> {
    let mut v: Value = serde_json::from_slice(&recorded("assignees-7.json")).expect("json");
    v["assignees"] = list;
    raw(201, &v.to_string())
}

/// The parent answer of an issue number, and the one of a pull request
/// standing as a parent.
fn parent_of_no(number: u64) -> Result<Answer, Error> {
    raw(200, &serde_json::json!({ "number": number }).to_string())
}

/// The assign reads the account first and posts the login that read
/// answered, once, as the one item of the assignees list: the write
/// never rests on its status alone, and a bot, an organisation and an
/// answer that drops the assignee without a word are all refused. An id
/// that is no account id is refused before any request.
#[test]
fn an_assign_reads_the_account_and_posts_the_login_it_answered() {
    let m = mapping();
    // The person: the read, then the post of the login it answered.
    let mut fake = Fake::new(&m)
        .under(&[ACCOUNT, ASSIGNEES])
        .on(ACCOUNT, answer(200, "user-102.json"))
        .on(ASSIGNEES, answer(201, "assignees-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, assign_words("7", "102"));
    assert_eq!(writes_tickets::assign(&mut w, &key("7"), "102"), Ok(()));
    assert_eq!(fake.operations(), [ACCOUNT, ASSIGNEES]);
    assert_eq!(
        fake.body_of(ASSIGNEES),
        serde_json::json!({ "assignees": ["Bob"] })
    );
    // The answer that drops the assignee without a word, by an empty
    // list or by holding none: refused, the post having gone.
    for dropped in [
        assignees_of(Value::Array(Vec::new())),
        answer(201, "issue-7.json"),
        assignees_of(serde_json::json!([{ "id": 999, "login": "Bob" }])),
    ] {
        let mut fake = Fake::new(&m)
            .under(&[ACCOUNT, ASSIGNEES])
            .on(ACCOUNT, answer(200, "user-102.json"))
            .on(ASSIGNEES, dropped);
        let mut w = Writer::new(&mut fake, Some(&m), None, assign_words("7", "102"));
        assert_eq!(
            writes_tickets::assign(&mut w, &key("7"), "102"),
            invalid(),
            "a write rested on its status alone"
        );
        assert_eq!(fake.operations(), [ACCOUNT, ASSIGNEES]);
    }
    // A bot and an organisation are not assignable: the read alone,
    // nothing sent.
    for (who, holder) in [
        ("900", answer(200, "user-900.json")),
        ("102", account_of(102, "tehas-co", "Organization")),
    ] {
        let mut fake = Fake::new(&m)
            .under(&[ACCOUNT, ASSIGNEES])
            .on(ACCOUNT, holder);
        let mut w = Writer::new(&mut fake, Some(&m), None, assign_words("7", who));
        assert_eq!(
            writes_tickets::assign(&mut w, &key("7"), who),
            invalid(),
            "{who}"
        );
        assert_eq!(fake.operations(), [ACCOUNT], "a post went for a holder");
    }
    // An id that is no account id: refused before any request.
    for who in ["someone", "", "0", "01", "+7"] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(&mut fake, Some(&m), None, assign_words("7", who));
        assert_eq!(
            writes_tickets::assign(&mut w, &key("7"), who),
            invalid(),
            "{who}"
        );
        assert!(fake.asked.is_empty(), "{who}: a request went out");
    }
    // A key that is no number: refused before any request.
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, assign_words("v2", "102"));
    assert_eq!(writes_tickets::assign(&mut w, &key("v2"), "102"), invalid());
    assert!(fake.asked.is_empty());
}

/// The cap of the assign: the entry names one write; a second on the
/// same call answers a write that may have landed with nothing sent
/// beyond the one that went, and the read of the refused call asks
/// nothing past its cap.
#[test]
fn an_assign_holds_to_the_one_write_its_entry_names() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[ACCOUNT, ASSIGNEES])
        .on(ACCOUNT, answer(200, "user-102.json"))
        .on(ASSIGNEES, answer(201, "assignees-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, assign_words("7", "102")).capped(1);
    assert_eq!(writes_tickets::assign(&mut w, &key("7"), "102"), Ok(()));
    assert_eq!(
        writes_tickets::assign(&mut w, &key("7"), "102"),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        fake.operations(),
        [ACCOUNT, ASSIGNEES, ACCOUNT],
        "a second post went past the cap"
    );
}

/// A part added reads the child's parent and the child, and posts the
/// figure the child's own read answered once: the parent asked is done
/// with the read alone, another parent and a pull request standing as
/// one are refused and the child never moves, a pull request as the
/// child is its failure with nothing posted, and the cycle of a ticket
/// asked to be its own part is refused before any request.
#[test]
fn a_part_added_reads_the_parent_and_the_child_before_its_post() {
    let m = mapping();
    let no_parent = || {
        Fake::new(&m)
            .under(&[PARENT, GET, SUB_ISSUES])
            .on(PARENT, raw(404, r#"{"message":"Not Found"}"#))
    };
    // No parent: the child read, then the post of its figure.
    let mut fake = no_parent()
        .on(GET, answer(200, "issue-12.json"))
        .on(SUB_ISSUES, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("12")),
        Ok(())
    );
    assert_eq!(fake.operations(), [PARENT, GET, SUB_ISSUES]);
    assert_eq!(
        fake.body_of(SUB_ISSUES),
        serde_json::json!({ "sub_issue_id": 3001230012u64 })
    );
    // The parent asked is already the parent: done with the reads, the
    // child's own read held first to name the repository the parent
    // must share.
    let mut fake = Fake::new(&m)
        .under(&[PARENT, GET, SUB_ISSUES])
        .on(PARENT, parent_of_no(7))
        .on(GET, answer(200, "issue-12.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("12")),
        Ok(())
    );
    assert_eq!(fake.operations(), [PARENT, GET], "beyond the reads");
    // Another parent, and a pull request standing as one: refused, the
    // child never moved.
    for other in [
        parent_of_no(9),
        raw(
            200,
            r#"{"number":9,"pull_request":{"url":"https://github.com/acme/widget/pull/9"}}"#,
        ),
    ] {
        let mut fake = Fake::new(&m)
            .under(&[PARENT, GET, SUB_ISSUES])
            .on(PARENT, other);
        let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
        assert_eq!(
            writes_tickets::add_part(&mut w, &key("7"), &key("12")),
            invalid(),
            "the child moved from another parent"
        );
        assert_eq!(fake.operations(), [PARENT]);
    }
    // A failure of the parent read that is no absence: its outcome,
    // with nothing sent.
    let mut fake = Fake::new(&m)
        .under(&[PARENT, GET, SUB_ISSUES])
        .on(PARENT, timeout());
    let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("12")),
        Err(Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::No,
        })
    );
    assert_eq!(fake.operations(), [PARENT]);
    // A pull request as the child: its failure with the reads, nothing
    // posted.
    let mut fake = no_parent().on(GET, answer(200, "pull-8.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("12")),
        Err(Outcome::NotFound)
    );
    assert_eq!(fake.operations(), [PARENT, GET]);
    // The cycle, and keys that are no numbers: refused unasked.
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "7"));
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("7")),
        Err(Outcome::Refused(Refusal::Cycle))
    );
    assert!(fake.asked.is_empty(), "the cycle asked the host");
    for (up, down) in [("v2", "12"), ("7", "0"), ("7", "07"), ("7", "x")] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words(up, down));
        assert_eq!(
            writes_tickets::add_part(&mut w, &key(up), &key(down)),
            invalid(),
            "{up} {down}"
        );
        assert!(fake.asked.is_empty(), "{up} {down}: a request went out");
    }
}

/// A number alone names no issue, nor a parent: the asked number in
/// another repository (the answer's own `repository` says so) is
/// another parent, `Refused(Invalid)`, and the asked number named in
/// this project's own repository is the parent already held. The
/// child's own read names the home both are compared in.
#[test]
fn a_parent_of_another_repository_is_another_parent() {
    let m = mapping();
    // The asked number in another repository: another parent, refused
    // after the child read has named the home, and the child never moves.
    // GitHub names the parent's repository by its `repository` object
    // and the `repository_url` beside it, or by the url alone.
    for foreign in [issue_in(7, "other/thing"), issue_by_url(7, "other/thing")] {
        let mut fake = Fake::new(&m)
            .under(&[PARENT, GET, SUB_ISSUES])
            .on(PARENT, raw(200, &foreign.to_string()))
            .on(GET, answer(200, "issue-12.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
        assert_eq!(
            writes_tickets::add_part(&mut w, &key("7"), &key("12")),
            invalid(),
            "the foreign seven was no parent of acme/widget: {foreign}"
        );
        assert_eq!(fake.operations(), [PARENT, GET], "no post went: {foreign}");
    }
    // The asked number named in this repository, as GitHub names it, in
    // any case of its letters: the parent already held, done with the
    // reads.
    for here in [
        issue_in(7, "acme/widget"),
        issue_by_url(7, "acme/widget"),
        issue_in(7, "Acme/Widget"),
    ] {
        let mut fake = Fake::new(&m)
            .under(&[PARENT, GET, SUB_ISSUES])
            .on(PARENT, raw(200, &here.to_string()))
            .on(GET, answer(200, "issue-12.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
        assert_eq!(
            writes_tickets::add_part(&mut w, &key("7"), &key("12")),
            Ok(()),
            "{here}"
        );
        assert_eq!(
            fake.operations(),
            [PARENT, GET],
            "a post went for a parent already held here: {here}"
        );
    }
}

/// GitHub's published description of the post that adds a part answers
/// 201 with one issue and does not say which, the parent or the part:
/// either is the write done. A list, the shape of the read beside it, and
/// an issue without its figure or its number are no such answer,
/// `Unread(Malformed)` with the post asked once.
#[test]
fn a_part_added_is_answered_by_one_issue() {
    let m = mapping();
    for (answered, want) in [
        (answer(201, "issue-7.json"), Ok(())),
        (answer(201, "issue-12.json"), Ok(())),
        (
            raw(201, r#"{"id":3001230009,"number":9}"#),
            Err(Outcome::Unread(Unread::Inconsistent)),
        ),
        (
            raw(201, r#"[{"id":3001230012,"number":12}]"#),
            Err(malformed()),
        ),
        (raw(201, r#"{"number":12}"#), Err(malformed())),
        (
            raw(201, r#"{"id":3001230012,"number":0}"#),
            Err(malformed()),
        ),
        (raw(201, ""), Err(malformed())),
    ] {
        let mut fake = Fake::new(&m)
            .under(&[PARENT, GET, SUB_ISSUES])
            .on(PARENT, raw(404, r#"{"message":"Not Found"}"#))
            .on(GET, answer(200, "issue-12.json"))
            .on(SUB_ISSUES, answered.clone());
        let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12"));
        assert_eq!(
            writes_tickets::add_part(&mut w, &key("7"), &key("12")),
            want,
            "{answered:?}"
        );
        assert_eq!(fake.operations(), [PARENT, GET, SUB_ISSUES]);
    }
}

/// The cap of the part added: the entry names one write; the second
/// call's post answers a write that may have landed before the request,
/// its reads alone having gone.
#[test]
fn a_part_added_holds_to_the_one_write_its_entry_names() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[PARENT, GET, SUB_ISSUES])
        .on(PARENT, raw(404, r#"{"message":"Not Found"}"#))
        .on(GET, answer(200, "issue-12.json"))
        .on(SUB_ISSUES, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, add_part_words("7", "12")).capped(1);
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("12")),
        Ok(())
    );
    assert_eq!(
        writes_tickets::add_part(&mut w, &key("7"), &key("12")),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        fake.operations(),
        [PARENT, GET, SUB_ISSUES, PARENT, GET],
        "a second post went past the cap"
    );
}

// ============================================== the wait

/// The words the export gives a wait begun (adapter_export/ticket_writes.rs,
/// `wait_on`): the key and, for a ticket, the key of the item it waits on.
fn wait_words(k: &str, on: &str) -> Vec<String> {
    vec![k.to_string(), on.to_string()]
}

/// The waiting list of an issue, as the blocked-by read answers it:
/// one member per number asked, its figure beside its number.
fn waiting(numbers: &[u64]) -> Result<Answer, Error> {
    let list: Vec<Value> = numbers
        .iter()
        .map(|n| serde_json::json!({ "id": 3_001_230_000u64 + n, "number": n }))
        .collect();
    raw(200, &Value::Array(list).to_string())
}

/// An issue as GitHub's published REST description gives it, named in
/// its repository `owner/name`: the `repository_url` the issue schema
/// requires, and beside it the `repository` object (its `name`,
/// `full_name` and `owner.login`) the description names.
fn issue_in(number: u64, repo: &str) -> Value {
    let (owner, name) = repo.split_once('/').expect("owner/name");
    serde_json::json!({
        "id": 3_001_230_000u64 + number,
        "number": number,
        "html_url": format!("https://github.com/{repo}/issues/{number}"),
        "repository_url": format!("https://api.github.com/repos/{repo}"),
        "repository": {
            "id": 1_296_269,
            "name": name,
            "full_name": repo,
            "owner": { "login": owner, "id": 1, "type": "Organization" },
        },
    })
}

/// The same issue with no `repository` object: GitHub's issue schema
/// requires only the `repository_url` beside it.
fn issue_by_url(number: u64, repo: &str) -> Value {
    let mut v = issue_in(number, repo);
    v.as_object_mut().expect("object").remove("repository");
    v
}

/// The same list with each member named in one repository as GitHub
/// names it ([`issue_in`]).
fn waiting_in(numbers: &[(u64, &str)]) -> Result<Answer, Error> {
    let list: Vec<Value> = numbers.iter().map(|(n, repo)| issue_in(*n, repo)).collect();
    raw(200, &Value::Array(list).to_string())
}

/// The list of numbers with the site promising a next page beside it:
/// the Link of a first page of thirty, more waits following.
fn waiting_more(numbers: &[u64]) -> Result<Answer, Error> {
    let list: Vec<Value> = numbers
        .iter()
        .map(|n| serde_json::json!({ "id": 3_001_230_000u64 + n, "number": n }))
        .collect();
    Ok(Answer {
        status: 200,
        headers: vec![(
            "link".to_string(),
            "<https://api.github.com/repos/acme/widget/issues/7/blocked_by?per_page=30&page=2>; rel=\"next\", \
             <https://api.github.com/repos/acme/widget/issues/7/blocked_by?per_page=30&page=1>; rel=\"first\""
                .to_string(),
        )],
        body: Value::Array(list).to_string().into_bytes(),
    })
}

/// One page of a waiting list of a hundred to a page, the Link
/// promising page `next` where one follows, as GitHub pages it.
fn waiting_paged(numbers: &[u64], next: Option<u32>) -> Result<Answer, Error> {
    let list: Vec<Value> = numbers
        .iter()
        .map(|n| serde_json::json!({ "id": 3_001_230_000u64 + n, "number": n }))
        .collect();
    let headers = next
        .map(|n| {
            vec![(
                "link".to_string(),
                format!(
                    "<https://api.github.com/repositories/7001/issues/7/dependencies/blocked_by?per_page=100&page={n}>; rel=\"next\", \
                     <https://api.github.com/repositories/7001/issues/7/dependencies/blocked_by?per_page=100&page={n}>; rel=\"last\""
                ),
            )]
        })
        .unwrap_or_default();
    Ok(Answer {
        status: 200,
        headers,
        body: Value::Array(list).to_string().into_bytes(),
    })
}

/// The item the laws ask: a ticket by its number.
fn ticket_on(n: &str) -> wit::Item {
    wit::Item::Ticket(key(n))
}

/// The wait begun reads both issues and both waiting lists before any
/// send, and posts once to the issue's blocked-by list, carrying the
/// figure the other issue's read answered its `id` by: a wait already
/// there is done with the reads alone, and the post's answer must be one
/// issue, anything else `Unread(Malformed)` past the send.
#[test]
fn a_wait_begun_reads_both_issues_and_posts_the_figure_the_other_answered() {
    let m = mapping();
    let no_waits = || {
        Fake::new(&m)
            .under(&[GET, BLOCKED_BY, WAIT])
            .on(GET, answer(200, "issue-7.json"))
            .on(BLOCKED_BY, waiting(&[]))
    };
    // The reads go in order: the waiting issue, the blocking issue, and
    // each one's list; the post carries the figure of the blocking one.
    let mut fake = no_waits()
        .on(GET, answer(200, "issue-12.json"))
        .on(WAIT, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(fake.operations(), [GET, GET, BLOCKED_BY, BLOCKED_BY, WAIT]);
    assert_eq!(
        fake.body_of(WAIT),
        serde_json::json!({ "issue_id": 3_001_230_012u64 })
    );
    // A wait already there is done with nothing sent, the reads of both
    // issues and both lists having gone.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[12]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY],
        "a post went for a wait already there"
    );
    // GitHub answers one issue and its description does not say which of
    // the two: either is done. The pair of issues its GraphQL payload
    // names, a list and an empty object are no such answer, refused past
    // the send, the write never resting on its status alone.
    for (answer_, want) in [
        (answer(201, "issue-7.json"), Ok(())),
        (answer(201, "issue-12.json"), Ok(())),
        (
            raw(201, r#"{"id":3001230009,"number":9}"#),
            Err(Outcome::Unread(Unread::Inconsistent)),
        ),
        (
            raw(
                201,
                r#"{"issue":{"number":7},"blocking_issue":{"number":12}}"#,
            ),
            Err(malformed()),
        ),
        (
            raw(201, r#"[{"id":3001230012,"number":12}]"#),
            Err(malformed()),
        ),
        (raw(201, "{}"), Err(malformed())),
    ] {
        let mut fake = no_waits()
            .on(GET, answer(200, "issue-12.json"))
            .on(WAIT, answer_.clone());
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
        assert_eq!(
            writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
            want,
            "{answer_:?}"
        );
        assert_eq!(fake.operations(), [GET, GET, BLOCKED_BY, BLOCKED_BY, WAIT]);
    }
}

/// What a ticket waits on is read a page at a time while a Link
/// promises another page: a list that still promises more past the ten
/// pages one read walks says the site holds more waits than the read
/// took, and the read is the ports' `Unread(Cut)`, past the cap — a
/// wait beyond the cap is never told as gone, and nothing is sent on a
/// half-read list.
#[test]
fn a_waiting_list_the_site_promises_more_of_is_cut_and_never_told_gone() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting_more(&[]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Unread(Unread::Cut)),
        "the empty page of a promised longer list says nothing of the waits past it"
    );
    let mut walked = vec![GET, GET];
    walked.extend([BLOCKED_BY; 10]);
    assert_eq!(
        fake.operations(),
        walked,
        "the walk stops at the cut list past its ten pages, nothing posts"
    );
}

/// What a ticket waits on is read past its first page
/// (tehas-app/tehas-plugin-github#314): each page asks a hundred by
/// `per_page` and `page`, and while the Link promises a next page the
/// read walks on, so a wait that stands on the second page is a wait
/// already there, and nothing is sent. The other issue's list is read
/// from its first page.
#[test]
fn a_waiting_list_past_its_first_page_is_read_whole() {
    let m = mapping();
    let first: Vec<u64> = (100..200).collect();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting_paged(&first, Some(2)))
        .on(BLOCKED_BY, waiting(&[12]))
        .on(BLOCKED_BY, waiting(&[]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(()),
        "the wait on the second page is already there"
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, BLOCKED_BY],
        "two pages of the ticket's list, one of the other's, nothing posts"
    );
    let pages: Vec<Vec<(String, String)>> = fake
        .of(BLOCKED_BY)
        .iter()
        .map(|r| r.query.clone())
        .collect();
    let page = |n: &str| {
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), n.to_string()),
        ]
    };
    assert_eq!(pages, [page("1"), page("2"), page("1")]);
}

/// A list read past its first page keeps its waits whole: the stop of
/// a wait that stands on the second page takes it off, by the figure
/// of the other issue's read.
#[test]
fn a_wait_on_the_second_page_is_taken_off() {
    let m = mapping();
    let first: Vec<u64> = (100..200).collect();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, UNWAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting_paged(&first, Some(2)))
        .on(BLOCKED_BY, waiting(&[12]))
        .on(BLOCKED_BY, waiting(&[]))
        .on(UNWAIT, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, BLOCKED_BY, UNWAIT],
        "the wait found on the second page is taken off"
    );
}

/// A number alone names no issue: a waiting member of another
/// repository carrying the blocking issue's number is no wait this
/// ticket already holds, and the wait is asked of the site. A member
/// the site names in this project's own repository is held by its
/// number, the wait already there.
#[test]
fn a_waiting_member_of_another_repository_is_no_wait_already_there() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting_in(&[(12, "other/thing")]))
        .on(BLOCKED_BY, waiting(&[]))
        .on(WAIT, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, WAIT],
        "the foreign twelve was no wait of acme/widget"
    );
    // The same number named in the waiting issue's own repository is
    // the wait already there: held by owner, name and number.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting_in(&[(12, "acme/widget")]))
        .on(BLOCKED_BY, waiting(&[]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY],
        "a post went for a wait already there in its own repository"
    );
}

/// A waiting member GitHub names by its `repository_url` alone is held
/// to that repository: of another one, it is no wait already there and
/// the post goes; of this one, it is. A member whose repository is of
/// no shape GitHub gives is that member's `Unread(Malformed)` alone,
/// left out, and the list beside it stands.
#[test]
fn a_waiting_member_is_held_to_the_repository_its_url_names_and_an_odd_one_alone_is_left_out() {
    let m = mapping();
    let list = |members: Vec<Value>| raw(200, &Value::Array(members).to_string());
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, list(vec![issue_by_url(12, "other/thing")]))
        .on(BLOCKED_BY, waiting(&[]))
        .on(WAIT, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, WAIT],
        "the foreign twelve its url names was taken as the wait already there"
    );

    let mut odd = issue_in(5, "acme/widget");
    odd["repository"] = serde_json::json!({ "id": 1_296_269 });
    odd.as_object_mut()
        .expect("object")
        .remove("repository_url");
    for members in [
        vec![issue_by_url(12, "acme/widget")],
        vec![odd.clone(), issue_in(12, "acme/widget")],
    ] {
        let mut fake = Fake::new(&m)
            .under(&[GET, BLOCKED_BY, WAIT])
            .on(GET, answer(200, "issue-7.json"))
            .on(GET, answer(200, "issue-12.json"))
            .on(BLOCKED_BY, list(members.clone()))
            .on(BLOCKED_BY, waiting(&[]));
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
        assert_eq!(
            writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
            Ok(()),
            "{members:?}"
        );
        assert_eq!(
            fake.operations(),
            [GET, GET, BLOCKED_BY, BLOCKED_BY],
            "the wait already there was not read: {members:?}"
        );
    }
}

/// An issue's recording named in the repository `repo`, `owner/name`:
/// every link of the recording that names `acme/widget` names `repo`.
/// With `by_link`, the `repository_url` is taken out and the issue's
/// own link alone names its home.
fn issue_named_in(name: &str, repo: &str, by_link: bool) -> Result<Answer, Error> {
    let text = String::from_utf8(recorded(name))
        .expect("utf-8")
        .replace("/acme/widget", &format!("/{repo}"));
    let mut v: Value = serde_json::from_str(&text).expect("json");
    if by_link {
        v.as_object_mut().expect("object").remove("repository_url");
    }
    raw(200, &v.to_string())
}

/// A repository is read from its url by the url's fixed shape, from
/// its end: a repository named `issues`, whose link holds `/issues/`
/// twice, and one owned by the login `repos`, whose `repository_url`
/// holds `/repos/` twice, each keep their own waits. A member of the
/// same repository, named by its `repository` object or by its
/// `repository_url`, is the wait already there and nothing is posted,
/// whether the waiting issue names its home by its `repository_url` or
/// by its own link alone.
#[test]
fn a_repository_named_issues_or_owned_by_repos_keeps_its_own_waits() {
    let m = mapping();
    let list = |members: Vec<Value>| raw(200, &Value::Array(members).to_string());
    for repo in ["acme/issues", "repos/widget", "repos/issues"] {
        for by_link in [false, true] {
            for member in [issue_in(12, repo), issue_by_url(12, repo)] {
                let mut fake = Fake::new(&m)
                    .under(&[GET, BLOCKED_BY, WAIT])
                    .on(GET, issue_named_in("issue-7.json", repo, by_link))
                    .on(GET, issue_named_in("issue-12.json", repo, by_link))
                    .on(BLOCKED_BY, list(vec![member.clone()]))
                    .on(BLOCKED_BY, waiting(&[]));
                let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
                assert_eq!(
                    writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
                    Ok(()),
                    "{repo}, by link {by_link}: {member}"
                );
                assert_eq!(
                    fake.operations(),
                    [GET, GET, BLOCKED_BY, BLOCKED_BY],
                    "{repo}, by link {by_link}: the wait already there was lost: {member}"
                );
            }
        }
    }
}

/// The refusals of the wait begun, all of them before any request: a
/// change, which GitHub lets no issue wait on, is `Refused(Unsupported)`;
/// a ticket waiting on itself is `Refused(Cycle)`; a key that is no
/// number is `Refused(Invalid)`. Nothing is asked of the host.
#[test]
fn a_wait_refused_before_the_reads_asks_nothing() {
    let m = mapping();
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "31"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &wit::Item::Change("31".to_string())),
        Err(Outcome::Refused(Refusal::Unsupported))
    );
    assert!(fake.asked.is_empty(), "the change asked the host");
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "7"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("7")),
        Err(Outcome::Refused(Refusal::Cycle))
    );
    assert!(fake.asked.is_empty(), "the self-wait asked the host");
    for (no, on) in [("v2", "12"), ("7", "0"), ("7", "07"), ("7", "x")] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words(no, on));
        assert_eq!(
            writes_tickets::wait_on(&mut w, &key(no), &ticket_on(on)),
            invalid(),
            "{no} {on}"
        );
        assert!(fake.asked.is_empty(), "{no} {on}: a request went out");
    }
}

/// The cycle of a wait closed at any remove: the asked issue among
/// what the other waits on, at the first remove or a deeper one, is
/// `Refused(Cycle)` with nothing sent; the walk of more issues than it
/// goes is `Unread(Cut)`.
#[test]
fn a_wait_that_would_close_a_loop_is_refused_and_never_posts() {
    let m = mapping();
    // The other waits on the asked issue itself.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(BLOCKED_BY, waiting(&[7]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Refused(Refusal::Cycle))
    );
    assert_eq!(fake.operations(), [GET, GET, BLOCKED_BY, BLOCKED_BY]);
    // A remove deeper: the other waits on 9, and 9 waits on the asked
    // issue; the walk asks the next lists and stops at the loop.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(BLOCKED_BY, waiting(&[9]))
        .on(BLOCKED_BY, waiting(&[7]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Refused(Refusal::Cycle))
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, BLOCKED_BY]
    );
    // The walk of more issues than it goes: a hundred and one issues at
    // the first remove cut it before their lists are asked.
    let many: Vec<u64> = (100..201).collect();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(BLOCKED_BY, waiting(&many));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Unread(Unread::Cut))
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY],
        "the walk went past its bound"
    );
}

/// The reads of the wait begun fail closed, with nothing sent: a
/// passing failure of any read is its outcome with `sent: No`, a
/// blocking issue gone is `NotFound`, an answer that does not read is
/// `Unread(Malformed)`, and an issue gone inside the walk is a dead
/// end the wait posts past.
#[test]
fn a_read_of_the_wait_begun_fails_closed_with_nothing_sent() {
    let m = mapping();
    // A time limit on the first read: its outcome, nothing asked after.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, timeout());
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::No,
        })
    );
    assert_eq!(fake.operations(), [GET]);
    // The blocking issue gone: `NotFound` with nothing sent.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, raw(404, r#"{"message":"Not Found"}"#));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::NotFound)
    );
    assert_eq!(fake.operations(), [GET, GET]);
    // A pull request standing as the blocking issue: its failure, the
    // reads never reaching the lists.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "pull-8.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::NotFound)
    );
    assert_eq!(fake.operations(), [GET, GET]);
    // A list whose member names no number does not read.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, raw(200, r#"[{"id":1}]"#));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(fake.operations(), [GET, GET, BLOCKED_BY]);
    // An issue read whose answer holds no figure of its `id`: refused,
    // the read before the send never reaching a word for the body.
    let mut fake = Fake::new(&m).under(&[GET, BLOCKED_BY, WAIT]).on(
        GET,
        raw(
            200,
            r#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7"}"#,
        ),
    );
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(fake.operations(), [GET]);
    // An issue gone inside the walk is a dead end: its list is not
    // there, the walk moves on, and the wait posts.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(BLOCKED_BY, waiting(&[9]))
        .on(BLOCKED_BY, raw(404, r#"{"message":"Not Found"}"#))
        .on(WAIT, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, BLOCKED_BY, WAIT]
    );
}

/// The cap of the wait begun: the entry names one write; the second
/// call's post answers a write that may have landed before the request,
/// its reads alone having gone.
#[test]
fn a_wait_begun_holds_to_the_one_write_its_entry_names() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(WAIT, answer(201, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12")).capped(1);
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, WAIT, GET, GET, BLOCKED_BY, BLOCKED_BY],
        "a second post went past the cap"
    );
}

// ============================================ taking a wait off

/// The read of the issue `n` the fold laws ask by hand.
fn issue_read(n: &str) -> Call {
    Call {
        arguments: vec![("number".to_string(), n.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The account read the fold laws ask by hand, by the id `id`.
fn account_read(id: &str) -> Call {
    Call {
        arguments: vec![("id".to_string(), id.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The remove of the waiting list the fold laws send by hand: issue 7
/// dropping a figure, with any arguments and body the laws add.
fn remove_write(
    figure: &str,
    extra: &[(&str, &str)],
    body: Option<Vec<(&'static str, Field)>>,
) -> Write {
    let mut arguments = vec![
        ("no".to_string(), "7".to_string()),
        ("issue_id".to_string(), figure.to_string()),
    ];
    arguments.extend(
        extra
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string())),
    );
    Write {
        operation: UNWAIT,
        arguments,
        body,
        trigger: None,
        taken: None,
    }
}

/// The take off of a wait reads both issues and both waiting lists
/// before any send, and sends once to the waiting list, its path
/// carrying the figure the other issue's read answered its `id` by: a
/// wait that is not there is done with the reads alone, and the
/// remove's answer must be one issue, anything else `Unread(Malformed)`
/// past the send.
#[test]
fn the_take_off_reads_both_issues_and_removes_the_figure_the_other_answered() {
    let m = mapping();
    let remove_ready = || {
        Fake::new(&m)
            .under(&[GET, BLOCKED_BY, UNWAIT])
            .on(GET, answer(200, "issue-7.json"))
            .on(GET, answer(200, "issue-12.json"))
            .on(BLOCKED_BY, waiting(&[12]))
            .on(BLOCKED_BY, waiting(&[]))
    };
    // The reads go in order: the waiting issue, the blocking issue, and
    // each one's list; the remove carries the figure of the blocking
    // one on its path, whole, with no body.
    let mut fake = remove_ready().on(UNWAIT, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, UNWAIT]
    );
    let sent = fake.of(UNWAIT);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "DELETE");
    assert_eq!(
        sent[0].path,
        "/repos/{owner}/{repo}/issues/{no}/dependencies/blocked_by/{issue_id}"
    );
    assert!(sent[0].body.is_none(), "the remove carries a body");
    // A wait that is not there is done with nothing sent, the reads of
    // both issues and both lists having gone.
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, UNWAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(BLOCKED_BY, waiting(&[7]));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY],
        "a remove went for a wait that is not there"
    );
    // GitHub answers one issue and its description does not say which of
    // the two: either is done. The pair of issues its GraphQL payload
    // names, a list and an empty object are no such answer, refused past
    // the send, the write never resting on its status alone.
    for (answer_, want) in [
        (answer(200, "issue-7.json"), Ok(())),
        (answer(200, "issue-12.json"), Ok(())),
        (
            raw(200, r#"{"id":3001230009,"number":9}"#),
            Err(Outcome::Unread(Unread::Inconsistent)),
        ),
        (
            raw(
                200,
                r#"{"issue":{"number":7},"blocking_issue":{"number":12}}"#,
            ),
            Err(malformed()),
        ),
        (
            raw(200, r#"[{"id":3001230012,"number":12}]"#),
            Err(malformed()),
        ),
        (raw(200, "{}"), Err(malformed())),
    ] {
        let mut fake = remove_ready().on(UNWAIT, answer_.clone());
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
        assert_eq!(
            writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
            want,
            "{answer_:?}"
        );
        assert_eq!(
            fake.operations(),
            [GET, GET, BLOCKED_BY, BLOCKED_BY, UNWAIT]
        );
    }
}

/// The refusals of the take off, all of them before any request: a
/// change is `Refused(Unsupported)` before even the first read; a
/// ticket named as its own wait is `Refused(Cycle)`; a key that is no
/// number is `Refused(Invalid)`. Nothing is asked of the host.
#[test]
fn a_take_off_refused_before_the_reads_asks_nothing() {
    let m = mapping();
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "31"));
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &wit::Item::Change("31".to_string())),
        Err(Outcome::Refused(Refusal::Unsupported))
    );
    assert!(fake.asked.is_empty(), "the change asked the host");
    let mut fake = Fake::new(&m);
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "7"));
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("7")),
        Err(Outcome::Refused(Refusal::Cycle))
    );
    assert!(fake.asked.is_empty(), "the self-wait asked the host");
    for (no, on) in [("v2", "12"), ("7", "0"), ("7", "07"), ("7", "x")] {
        let mut fake = Fake::new(&m);
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words(no, on));
        assert_eq!(
            writes_tickets::stop_waiting(&mut w, &key(no), &ticket_on(on)),
            invalid(),
            "{no} {on}"
        );
        assert!(fake.asked.is_empty(), "{no} {on}: a request went out");
    }
}

/// The cap of the take off: the entry names one write; the second
/// call's remove answers a write that may have landed before the
/// request, its reads alone having gone.
#[test]
fn a_take_off_holds_to_the_one_write_its_entry_names() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, UNWAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[12]))
        .on(UNWAIT, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12")).capped(1);
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
        Ok(())
    );
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
        Err(maybe(Passing::Unreachable))
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, UNWAIT, GET, GET, BLOCKED_BY, BLOCKED_BY],
        "a second remove went past the cap"
    );
}

/// The post GitHub will not make: its 422 is taken by the write and
/// read as the ports' `Refused(Invalid)`, the answer of the wait
/// never read, and nothing further asked (tehas-app/tehas-plugin-github#290).
#[test]
fn a_wait_the_site_refuses_with_its_post_answer_is_invalid() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, WAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[]))
        .on(WAIT, raw(422, "{}"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::wait_on(&mut w, &key("7"), &ticket_on("12")),
        invalid(),
        "a 422 of the post came back as anything else"
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, WAIT],
        "the refusal asked the host again"
    );
}

/// The remove GitHub will not make: its 400 is taken by the write and
/// read as the ports' `Refused(Invalid)`, the answer of the wait never
/// read, and nothing further asked. GitHub's description names 400
/// there and no 422 (tehas-app/tehas-plugin-github#290).
#[test]
fn a_take_off_the_site_refuses_with_its_remove_answer_is_invalid() {
    let m = mapping();
    let mut fake = Fake::new(&m)
        .under(&[GET, BLOCKED_BY, UNWAIT])
        .on(GET, answer(200, "issue-7.json"))
        .on(GET, answer(200, "issue-12.json"))
        .on(BLOCKED_BY, waiting(&[12]))
        .on(BLOCKED_BY, waiting(&[]))
        .on(UNWAIT, raw(400, "{}"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert_eq!(
        writes_tickets::stop_waiting(&mut w, &key("7"), &ticket_on("12")),
        invalid(),
        "a 400 of the remove came back as anything else"
    );
    assert_eq!(
        fake.operations(),
        [GET, GET, BLOCKED_BY, BLOCKED_BY, UNWAIT],
        "the refusal asked the host again"
    );
}

/// The fold of the carried figure at the laws' own seam: the remove
/// carries only the whole decimal word its row-named reading answered,
/// of the other item alone. The bound item's own reading, a second
/// reading asked by the same arguments and answering another figure, a
/// word that is no canonical figure above zero, an argument beside the
/// pair and a body each refuse the send whole; and the three body rows
/// bind their word to their row-named reading the same way, so a
/// reading of the item the write itself binds answers none.
#[test]
fn the_carried_figure_binds_to_its_reading_at_the_laws_seam() {
    let m = mapping();
    let taken = |_: u16, _: &[(String, String)], _: &[u8]| Ok(());
    // The figure the bound item's own reading answered: the word of
    // one item never travels the other item's remove.
    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "7"));
    assert!(w.read(GET, &issue_read("7"), taken).is_ok());
    assert_eq!(
        w.send(&remove_write("3001230007", &[], None), taken),
        Err(Outcome::Refused(Refusal::Invalid)),
        "the bound item's own figure travelled"
    );
    assert_eq!(fake.operations(), [GET], "the remove went after all");
    // Two readings the row names, asked by the same arguments and
    // answering different figures: no send, whichever is asked.
    let mut fake = Fake::new(&m)
        .on(GET, answer(200, "issue-12.json"))
        .on(GET, raw(200, r#"{"id": 3001230013, "number": 12}"#));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert!(w.read(GET, &issue_read("12"), taken).is_ok());
    assert!(w.read(GET, &issue_read("12"), taken).is_ok());
    for figure in ["3001230012", "3001230013"] {
        assert_eq!(
            w.send(&remove_write(figure, &[], None), taken),
            Err(Outcome::Refused(Refusal::Invalid)),
            "{figure} travelled on a disputed reading"
        );
    }
    assert_eq!(fake.operations(), [GET, GET], "the remove went after all");
    // A word that is no canonical decimal figure above zero, though a
    // reading held it: a string id, a zero, and a leading zero all
    // refuse, the path admits the word of a JSON number alone.
    for (answer_, figure) in [
        (
            raw(200, r#"{"id": "3001230012", "number": 12}"#),
            "3001230012",
        ),
        (raw(200, r#"{"id": 0, "number": 12}"#), "0"),
        (answer(200, "issue-12.json"), "03001230012"),
    ] {
        let mut fake = Fake::new(&m).on(GET, answer_);
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
        assert!(w.read(GET, &issue_read("12"), taken).is_ok());
        assert_eq!(
            w.send(&remove_write(figure, &[], None), taken),
            Err(Outcome::Refused(Refusal::Invalid)),
            "{figure}"
        );
        assert_eq!(fake.operations(), [GET], "{figure} went out after all");
    }
    // An argument beside the pair, though the call gave it, and a
    // body, refuse the remove whole: the row's argument set is the
    // whole write.
    let mut fake = Fake::new(&m).on(GET, answer(200, "issue-12.json"));
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
    assert!(w.read(GET, &issue_read("12"), taken).is_ok());
    assert_eq!(
        w.send(
            &remove_write("3001230012", &[("number", "12")], None),
            taken
        ),
        Err(Outcome::Refused(Refusal::Invalid)),
        "a third argument travelled"
    );
    assert_eq!(
        w.send(
            &remove_write(
                "3001230012",
                &[],
                Some(vec![("issue_id", Field::Given("3001230012".to_string()))])
            ),
            taken
        ),
        Err(Outcome::Refused(Refusal::Invalid)),
        "a body travelled on the remove"
    );
    assert_eq!(fake.operations(), [GET], "the remove went after all");
    // The three body rows bind their word to their row-named reading:
    // a reading of the very item the write binds answers none, and the
    // read it holds is all the host ever sees.
    let mut fake = Fake::new(&m).under(&[ACCOUNT]).on(
        ACCOUNT,
        raw(200, r#"{"id": 7, "login": "Bob", "type": "User"}"#),
    );
    let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "102"));
    assert!(w.read(ACCOUNT, &account_read("7"), taken).is_ok());
    let assign = Write {
        operation: ASSIGNEES,
        arguments: vec![("no".to_string(), "7".to_string())],
        body: Some(vec![("assignees", Field::Login("Bob".to_string()))]),
        trigger: None,
        taken: None,
    };
    assert_eq!(
        w.send(&assign, taken),
        Err(Outcome::Refused(Refusal::Invalid)),
        "a login answered by a reading of the bound item travelled"
    );
    assert_eq!(fake.operations(), [ACCOUNT], "the post went after all");
    for (operation, key) in [(SUB_ISSUES, "sub_issue_id"), (WAIT, "issue_id")] {
        let mut fake = Fake::new(&m).on(GET, answer(200, "issue-7.json"));
        let mut w = Writer::new(&mut fake, Some(&m), None, wait_words("7", "12"));
        assert!(w.read(GET, &issue_read("7"), taken).is_ok());
        let post = Write {
            operation,
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![(key, Field::Figure(3001230007))]),
            trigger: None,
            taken: None,
        };
        assert_eq!(
            w.send(&post, taken),
            Err(Outcome::Refused(Refusal::Invalid)),
            "{operation} took a figure answered by a reading of the item it binds"
        );
        assert_eq!(fake.operations(), [GET], "{operation} went after all");
    }
}
