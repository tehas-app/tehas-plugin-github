//! The laws of the tickets realm's writes (`src/writes_tickets.rs`): a
//! ticket closed, a note on it, and its title or text edited, with the
//! markers rendered by the plugin from the call's typed markers. Each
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
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Rule, Transport};
use github_adapter::writes_rest::{self, Writer};
use github_adapter::{markers_edit, writes_tickets};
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
/// what the factory refuses is refused the same way.
#[test]
fn a_notes_body_is_the_factorys_written_bytes_for_every_in_tree_case() {
    let all = cases("markers-write.json");
    assert!(all.len() > 80, "the fixtures were cut");
    for case in &all {
        let text = case["text"].as_str().expect("text");
        let got = markers_edit::written(text, &markers(&case["markers"]), 7);
        let want = wanted(&case["want"]).map(|b| b.expect("bytes"));
        assert_eq!(got, want, "{}", case["source"]);
    }
}

/// Condition 1, the edit's half: over every in-tree case of the
/// factory's `markers::edit` whose stored body re-renders to its own
/// bytes, the body the plugin re-renders from the parsed markers, the
/// call's text and its marker edit is byte equal to the factory's. A
/// stored body that does not re-render to its own bytes does not parse
/// (decision 1146): it is refused, and the factory's bytes stay in the
/// fixture as the departure they are.
///
/// The numbers are decision 1164's and 1170's: a body of CRLF line ends
/// around a marker (ticket_writes.rs:906-915 and 954-962) and a body
/// with text on the line next to a marker (916-921, 922-927, 936-944,
/// 1016-1024) render back with the line ends and the layout read, and
/// keep the factory's bytes. Seven stay departures, each for a reason
/// besides its line ends: a marker sharing its line with text (945-953),
/// a marker that does not read or a bare one (993-1013, three), another
/// item's marker (993-1013), and marker syntax in a code span
/// (993-1013, 1061-1071).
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
    assert_eq!((parity, departures), (22, 7));
}

/// Decisions 1164 and 1170: a stored body keeps the factory's bytes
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

/// Decision 1164, point 5: a CR is a line end only where the reader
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

/// Condition 2, carried (decision 1163): a marker edit given without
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
/// only as a kept piece of the same issue, its bytes the stored body's
/// (decision 1163).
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

    // A text split by a marker does not stand in the body in one piece:
    // `Refused(Unsupported)`, as in-tree (markers.rs:363-364).
    for (stored, refusal) in [
        (
            "Do it.\n\n<!-- tehas:blocked by=3 -->\nMore text.\r\n",
            Refusal::Unsupported,
        ),
        ("Text.\n\n<!-- tehas:nonsense -->", Refusal::Invalid),
        (
            "See `<!-- tehas:hold-cleared -->` in a code span.",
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

/// Condition 3 and law (f): call text holding marker syntax is handled
/// exactly as in-tree (`markers::foreign_text`): `Refused(Invalid)`
/// before any request, a title or a text of an edit, a note's body.
#[test]
fn call_text_holding_marker_syntax_is_refused_before_any_request() {
    let m = mapping();
    let foreign = [
        "See `<!-- tehas:millwright issue=7 action=finish -->` here",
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
