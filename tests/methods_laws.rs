//! The methods map held to the code: each served write
//! method's entry in `src/routes.json` names exactly the routes its
//! realm function sends, no more and no fewer. Each method is driven over
//! a fake host through every path that sends a route (the read before,
//! the write, a write that may have landed and its one settle read, a
//! conditional write after its 422), and the routes it asked are held
//! to its entry's operations.
//!
//! The reads are held to the map by tests/test_methods.py, which reads
//! the served reads out of src/adapter_export.rs (`SERVED_READS`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome::{self as out, Sent as WorldSent, State};
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Rule, Transport};
use github_adapter::writes_rest::{Did, Writer};
use github_adapter::{
    markers_edit, writes_blueprints, writes_change, writes_marks, writes_propose, writes_tickets,
};
use serde_json::Value;

fn mapping() -> Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping")
}

/// The committed methods map: each entry's operations.
fn entries() -> BTreeMap<String, BTreeSet<String>> {
    let v: Value = serde_json::from_str(include_str!("../src/routes.json")).expect("JSON");
    v["methods"]
        .as_object()
        .expect("a methods map")
        .iter()
        .map(|(name, entry)| {
            let ops = entry["operations"]
                .as_array()
                .expect("operations")
                .iter()
                .map(|o| o.as_str().expect("an operation").to_string())
                .collect();
            (name.clone(), ops)
        })
        .collect()
}

/// A recorded answer of `tests/recorded/<dir>/<name>`.
fn recorded(dir: &str, name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded")
        .join(dir)
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn ok(status: u16, body: Vec<u8>) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body,
    })
}

fn timeout() -> Result<Answer, Error> {
    Err(Error::Timeout(WorldSent::Maybe))
}

/// A fake host keyed by operation: each request is named by the route
/// of the mapping whose method and path template it carries, and each
/// operation answers from its queue in turn, the last again past it.
struct Fake {
    routes: Vec<(String, String, String)>,
    answers: BTreeMap<String, Vec<Result<Answer, Error>>>,
    asked: Vec<String>,
    /// The host's gate, where it is set: the operations of the one
    /// method entry the call is made under. Any other route is refused
    /// before it is sent, as the host refuses it.
    gate: Option<BTreeSet<String>>,
}

impl Fake {
    fn new(m: &Mapping) -> Self {
        Fake {
            routes: m
                .routes
                .iter()
                .filter_map(|r| Some((r.method.clone()?, r.path.clone()?, r.operation.clone())))
                .collect(),
            answers: BTreeMap::new(),
            asked: Vec::new(),
            gate: None,
        }
    }

    /// The fake behind the host's gate of method entry `name`.
    fn under(mut self, name: &str) -> Self {
        self.gate = Some(entries()[name].clone());
        self
    }

    fn on(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push(answer);
        self
    }

    /// The fake with `operation` answering `answer` and nothing else:
    /// the answer takes the place of what was set before.
    fn instead(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        *self.answers.entry(operation.to_string()).or_default() = vec![answer];
        self
    }
}

impl Transport for Fake {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        // A request is the route of the mapping that carries its method
        // and path template. Two rows may share a template — the
        // committed `git.create_ref` and the propose entry's `git.ref`
        // both answer `POST /git/refs` — so behind a gate the named
        // route of the entry's own operations answers, and with no gate
        // the first row does, as the host's table fills it.
        let rows: Vec<&(String, String, String)> = self
            .routes
            .iter()
            .filter(|(m, p, _)| *m == request.method && *p == request.path)
            .collect();
        let Some((_, _, op)) = self.gate.as_ref().map_or_else(
            || rows.first(),
            |g| rows.iter().find(|(_, _, op)| g.contains(op)),
        ) else {
            return Err(Error::Refused(Rule::Route));
        };
        let op = op.clone();
        if self.gate.as_ref().is_some_and(|g| !g.contains(&op)) {
            return Err(Error::Refused(Rule::Route));
        }
        self.asked.push(op.clone());
        match self.answers.get_mut(&op) {
            Some(list) if list.len() > 1 => list.remove(0),
            Some(list) if !list.is_empty() => list[0].clone(),
            _ => Err(Error::Refused(Rule::Route)),
        }
    }
}

/// `law` run over `fake` with a writer of `words` and `by`: the routes
/// it asked.
fn asked(
    m: &Mapping,
    fake: Fake,
    by: Option<&wit::Actor>,
    words: Vec<String>,
    law: impl FnOnce(&mut Writer<'_, Fake>),
) -> Vec<String> {
    let mut fake = fake;
    {
        let mut w = Writer::new(&mut fake, Some(m), by, words);
        law(&mut w);
    }
    fake.asked
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

/// Every served write method, each with the routes its code asked over
/// every path that sends one.
fn sent() -> BTreeMap<&'static str, BTreeSet<String>> {
    let m = mapping();
    let mut out: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    let mut add = |name: &'static str, ops: Vec<String>| {
        out.entry(name).or_default().extend(ops);
    };
    let issue_7 = || recorded("writes_tickets", "issue-7.json");
    let seven = || wit::TicketKey::Number("7".to_string());

    // The tickets: each read first, its write timing out, then settled.
    let fake = || {
        Fake::new(&m)
            .on("issues.get", ok(200, issue_7()))
            .on("issues.update", timeout())
            .on("issues.comment", timeout())
            .on("tickets.notes", ok(200, b"[]".to_vec()))
    };
    add(
        "ticket-writes.close",
        asked(&m, fake(), None, strings(&["7"]), |w| {
            let _ = writes_tickets::close(w, &seven(), &wit::CloseReason::Done);
        }),
    );
    add(
        "ticket-writes.close_at",
        asked(&m, fake(), None, strings(&["7"]), |w| {
            let _ = writes_tickets::close_at(w, &seven(), &wit::CloseReason::NotPlanned);
        }),
    );
    add(
        "ticket-writes.note",
        asked(&m, fake(), None, strings(&["7", "Note."]), |w| {
            let _ = writes_tickets::note(w, &seven(), "Note.", &[]);
        }),
    );
    let since = {
        let v: Value = serde_json::from_slice(&issue_7()).expect("JSON");
        let title = v["title"]
            .as_str()
            .expect("a title")
            .replace(['\r', '\n'], "");
        let body = v["body"].as_str().expect("a body").replace('\r', "");
        format!(
            "{}:{}",
            tehas_core::sum::sha256_hex(title.as_bytes()),
            tehas_core::sum::sha256_hex(body.as_bytes())
        )
    };
    let no_edit = || wit::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    };
    add(
        "ticket-writes.edit",
        asked(&m, fake(), None, strings(&["7", "New title"]), |w| {
            let _ = writes_tickets::edit(w, &seven(), Some("New title"), None, &no_edit(), &since);
        }),
    );

    // The kind and the target: the kind is the issue's one PATCH, the
    // target the read before it and its timing-out PATCH settled by one
    // read of the issue again; the milestone made asks its one POST and
    // changed its one PATCH of that milestone alone.
    add(
        "ticket-writes.set_kind",
        asked(&m, fake(), None, strings(&["7", "Bug"]), |w| {
            let _ = writes_tickets::set_kind(w, &seven(), Some(&wit::Kind::Bug));
        }),
    );
    add(
        "ticket-writes.set_target",
        asked(&m, fake(), None, strings(&["7", "13"]), |w| {
            let _ = writes_tickets::set_target(w, &seven(), Some(&"13".to_string()));
        }),
    );
    add(
        "ticket-writes.new_target",
        asked(
            &m,
            Fake::new(&m).on("milestones.create", ok(201, br#"{"number":5}"#.to_vec())),
            None,
            strings(&["v2.1", "2026-01-16T12:00:00Z"]),
            |w| {
                let _ = writes_tickets::new_target(w, "v2.1", Some(1_768_578_300));
            },
        ),
    );
    add(
        "ticket-writes.edit_target",
        asked(
            &m,
            Fake::new(&m).on(
                "milestones.update",
                ok(
                    200,
                    br#"{"number":3,"title":"v2","state":"open","due_on":null}"#.to_vec(),
                ),
            ),
            None,
            strings(&["3"]),
            |w| {
                let _ = writes_tickets::edit_target(w, &"3".to_string(), &wit::TargetEdit::Close);
            },
        ),
    );

    // The assign, the part and the wait: the account read then the
    // assignees post; the parent read (finding none), the child read
    // and the sub-issues post; the two issue reads, the two waiting
    // lists and the blocked-by post.
    add(
        "ticket-writes.assign",
        asked(
            &m,
            Fake::new(&m)
                .under("ticket-writes.assign")
                .on(
                    "identity.user_by_id",
                    ok(200, recorded("identity", "user-102.json")),
                )
                .on(
                    "issues.assignees",
                    ok(201, recorded("writes_tickets", "assignees-7.json")),
                ),
            None,
            strings(&["7", "102"]),
            |w| {
                let _ = writes_tickets::assign(w, &seven(), "102");
            },
        ),
    );
    add(
        "ticket-writes.add_part",
        asked(
            &m,
            Fake::new(&m)
                .under("ticket-writes.add_part")
                .on("issues.parent", ok(404, b"{}".to_vec()))
                .on(
                    "issues.get",
                    ok(200, recorded("writes_tickets", "issue-12.json")),
                )
                .on(
                    "issues.sub_issues",
                    ok(201, recorded("writes_tickets", "issue-7.json")),
                ),
            None,
            strings(&["7", "12"]),
            |w| {
                let _ = writes_tickets::add_part(
                    w,
                    &seven(),
                    &wit::TicketKey::Number("12".to_string()),
                );
            },
        ),
    );
    add(
        "ticket-writes.wait_on",
        asked(
            &m,
            Fake::new(&m)
                .under("ticket-writes.wait_on")
                .on(
                    "issues.get",
                    ok(200, recorded("writes_tickets", "issue-7.json")),
                )
                .on(
                    "issues.get",
                    ok(200, recorded("writes_tickets", "issue-12.json")),
                )
                .on("issues.blocked_by", ok(200, b"[]".to_vec()))
                .on(
                    "issues.wait",
                    ok(201, recorded("writes_tickets", "issue-7.json")),
                ),
            None,
            strings(&["7", "12"]),
            |w| {
                let _ = writes_tickets::wait_on(
                    w,
                    &seven(),
                    &wit::Item::Ticket(wit::TicketKey::Number("12".to_string())),
                );
            },
        ),
    );
    add(
        "ticket-writes.stop_waiting",
        asked(
            &m,
            Fake::new(&m)
                .under("ticket-writes.stop_waiting")
                .on(
                    "issues.get",
                    ok(200, recorded("writes_tickets", "issue-7.json")),
                )
                .on(
                    "issues.get",
                    ok(200, recorded("writes_tickets", "issue-12.json")),
                )
                .on(
                    "issues.blocked_by",
                    ok(200, br#"[{"id":3001230012,"number":12}]"#.to_vec()),
                )
                .on(
                    "issues.unwait",
                    ok(200, recorded("writes_tickets", "issue-7.json")),
                ),
            None,
            strings(&["7", "12"]),
            |w| {
                let _ = writes_tickets::stop_waiting(
                    w,
                    &seven(),
                    &wit::Item::Ticket(wit::TicketKey::Number("12".to_string())),
                );
            },
        ),
    );

    // The step: four drives, one part each, held together by the entry:
    // the note's POST timing out settles on the notes, the mark and the
    // unmark send their one label write, the close PATCHes after its
    // read; the four ask every route the entry names between them.
    let step_fake = || {
        Fake::new(&m)
            .on("issues.get", ok(200, issue_7()))
            .on("issues.comment", timeout())
            .on("tickets.notes", ok(200, b"[]".to_vec()))
            .on("issue_labels.add", ok(201, b"{}".to_vec()))
            .on("issue_labels.remove", ok(200, b"{}".to_vec()))
            .on("issues.update", timeout())
    };
    let step = |note: Option<&str>,
                unmark: Vec<wit::Mark>,
                mark: Vec<wit::Mark>,
                close: Option<wit::CloseReason>| wit::Step {
        note: note.map(str::to_string),
        markers: Vec::new(),
        unmark,
        mark,
        close,
    };
    let escalated = wit::Mark::State(State::Escalated);
    let mut step_words = writes_marks::mark_words(&escalated);
    step_words.push("7".to_string());
    step_words.push("Note.".to_string());
    let drive = |part: wit::Step| {
        asked(&m, step_fake(), None, step_words.clone(), move |w| {
            let _ = writes_tickets::apply(w, &seven(), &part, 4);
        })
    };
    for part in [
        step(
            Some("Note."),
            Vec::new(),
            Vec::new(),
            Some(wit::CloseReason::Done),
        ),
        step(None, vec![escalated.clone()], Vec::new(), None),
        step(None, Vec::new(), vec![escalated.clone()], None),
        step(None, Vec::new(), Vec::new(), Some(wit::CloseReason::Done)),
    ] {
        add("ticket-writes.apply", drive(part));
    }

    // The filing: one POST, its answer the new issue.
    let filed = wit::NewTicket {
        title: "Plan".to_string(),
        text: out::Body::Text("Body.".to_string()),
        markers: Vec::new(),
        marks: vec![wit::Mark::Project("needs-work".to_string())],
        kind: Some(wit::Kind::Bug),
        priority: out::Priority::Normal,
        target: Some("12".to_string()),
        parent: None,
    };
    add(
        "ticket-writes.file",
        asked(
            &m,
            Fake::new(&m).on(
                "issues.create",
                ok(201, recorded("writes_blueprints", "issue-created.json")),
            ),
            None,
            strings(&["Plan", "Body.", "needs-work", "12"]),
            |w| {
                let _ = writes_tickets::file(w, &filed);
            },
        ),
    );

    // The marks.
    let escalated = wit::Mark::State(State::Escalated);
    let twenty = || wit::TicketKey::Number("20".to_string());
    let marks = || {
        Fake::new(&m)
            .on("issue_labels.add", timeout())
            .on("issue_labels.remove", timeout())
            .on(
                "issues.get",
                ok(200, recorded("writes_marks", "issues-get-20.json")),
            )
            .on(
                "labels.get",
                ok(
                    200,
                    recorded("writes_marks", "labels-get-escalated-colour.json"),
                ),
            )
            .on(
                "labels.create",
                ok(422, recorded("writes_marks", "labels-create-exists.json")),
            )
            .on("labels.update", ok(200, b"{}".to_vec()))
            .on(
                "pulls.get",
                ok(200, recorded("writes_marks", "pulls-get-21-open.json")),
            )
    };
    let mut words = writes_marks::mark_words(&escalated);
    words.push("20".to_string());
    add(
        "ticket-writes.mark",
        asked(&m, marks(), None, words.clone(), |w| {
            let _ = writes_marks::mark(w, &twenty(), &escalated);
        }),
    );
    add(
        "ticket-writes.unmark",
        asked(&m, marks(), None, words, |w| {
            let _ = writes_marks::unmark(w, &twenty(), &escalated);
        }),
    );
    let spec = wit::MarkSpec {
        name: "area-ui".to_string(),
        colour: Some("ff0000".to_string()),
        about: Some("The UI".to_string()),
    };
    add(
        "ticket-writes.ensure_mark",
        asked(
            &m,
            marks(),
            None,
            strings(&["area-ui", "ff0000", "The UI"]),
            |w| {
                let _ = writes_marks::ensure_mark(w, &spec);
            },
        ),
    );
    add(
        "ticket-writes.prepare_one",
        asked(
            &m,
            marks(),
            None,
            writes_marks::mark_words(&escalated),
            |w| {
                let _ = writes_marks::prepare_one(w, &escalated);
            },
        ),
    );
    add(
        "ticket-writes.prepare",
        asked(&m, marks(), None, writes_marks::prepare_words(), |w| {
            let _ = writes_marks::prepare(w);
        }),
    );
    let area = wit::Mark::Project("area-ui".to_string());
    add(
        "code-host-writes.mark_change",
        asked(&m, marks(), None, strings(&["area-ui", "21"]), |w| {
            let _ = writes_marks::mark_change(w, &"21".to_string(), &area);
        }),
    );
    let bug = wit::Mark::Project("bug".to_string());
    add(
        "code-host-writes.unmark_change",
        asked(&m, marks(), None, strings(&["bug", "21"]), |w| {
            let _ = writes_marks::unmark_change(w, &"21".to_string(), &bug);
        }),
    );

    // The blueprints.
    let blue = || {
        Fake::new(&m)
            .on(
                "issues.create",
                ok(201, recorded("writes_blueprints", "issue-created.json")),
            )
            .on(
                "issues.get",
                ok(200, recorded("writes_blueprints", "issue-7.json")),
            )
            .on("issues.update", timeout())
            .on("issues.comment", timeout())
            .on(
                "comments.get",
                ok(
                    200,
                    recorded("writes_blueprints", "comment-7-question.json"),
                ),
            )
            .on("comments.update", timeout())
    };
    let new = wit::NewBlueprint {
        title: "Plan".to_string(),
        body: out::Body::Text("Body.".to_string()),
        markers: Vec::new(),
    };
    add(
        "blueprint-writes.open",
        asked(&m, blue(), None, strings(&["Plan", "Body."]), |w| {
            let _ = writes_blueprints::open_blueprint(w, &new);
        }),
    );
    add(
        "blueprint-writes.comment",
        asked(&m, blue(), None, strings(&["7", "A comment."]), |w| {
            let _ = writes_blueprints::comment(w, &"7".to_string(), "A comment.", &[]);
        }),
    );
    let blue_since = {
        let v: Value =
            serde_json::from_slice(&recorded("writes_blueprints", "issue-7.json")).expect("JSON");
        let title = v["title"]
            .as_str()
            .expect("a title")
            .replace(['\r', '\n'], "");
        let body = v["body"].as_str().unwrap_or_default().replace('\r', "");
        format!(
            "{}:{}",
            tehas_core::sum::sha256_hex(title.as_bytes()),
            tehas_core::sum::sha256_hex(body.as_bytes())
        )
    };
    add(
        "blueprint-writes.edit",
        asked(&m, blue(), None, strings(&["7", "New title"]), |w| {
            let _ = writes_blueprints::edit(
                w,
                &"7".to_string(),
                Some("New title"),
                None,
                &no_edit(),
                &blue_since,
            );
        }),
    );
    let ours = wit::Actor::Ours(out::Scope::Full);
    let text = "Which defaults: the shipped ones.";
    // The comment's revision, the sum of its body, as both comment
    // reads give it.
    let comment_since = {
        let v: Value =
            serde_json::from_slice(&recorded("writes_blueprints", "comment-7-question.json"))
                .expect("JSON");
        let body = v["body"].as_str().expect("a body").replace('\r', "");
        tehas_core::sum::sha256_hex(body.as_bytes())
    };
    add(
        "blueprint-writes.edit_comment",
        asked(
            &m,
            blue(),
            Some(&ours),
            strings(&["2501230002", text]),
            |w| {
                let _ = writes_blueprints::edit_comment_switched(
                    true,
                    w,
                    &"2501230002".to_string(),
                    text,
                    &no_edit(),
                    &comment_since,
                );
            },
        ),
    );

    // The changes.
    let change = || {
        Fake::new(&m)
            .on(
                "repos.get",
                ok(200, recorded("writes_change", "repos-get-widget.json")),
            )
            .on(
                "pulls.by_head",
                ok(200, recorded("writes_change", "pulls-of-head-none.json")),
            )
            .on("pulls.create", timeout())
            .on(
                "pulls.get",
                ok(200, recorded("writes_change", "pull-8-open.json")),
            )
            .on("issues.comment", timeout())
            .on("tickets.notes", ok(200, b"[]".to_vec()))
    };
    let opened = wit::NewChange {
        head: "topic".to_string(),
        base: "main".to_string(),
        title: "A change".to_string(),
        body: out::Body::Text("Body.".to_string()),
        draft: false,
        closes: Vec::new(),
    };
    add(
        "code-host-writes.open_change",
        asked(
            &m,
            change(),
            None,
            strings(&["topic", "main", "A change", "Body."]),
            |w| {
                let _ = writes_change::open_change(w, &opened);
            },
        ),
    );
    add(
        "code-host-writes.comment_change",
        asked(&m, change(), None, strings(&["8", "A comment."]), |w| {
            let _ = writes_change::comment_change(w, &"8".to_string(), "A comment.", &[]);
        }),
    );
    // The edit, the close, the merge and the tag: each read first (the
    // tag's read answering no ref), its write timing out, the settle
    // then settling or not on what the read gives again.
    let writing = || {
        Fake::new(&m)
            .on(
                "pulls.get",
                ok(200, recorded("writes_change", "pull-8-open.json")),
            )
            .on("pulls.update", timeout())
            .on("pulls.merge", timeout())
            .on("git.get_ref", ok(404, b"{}".to_vec()))
            .on("git.create_ref", timeout())
    };
    let at = "e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1";
    add(
        "code-host-writes.edit_change",
        asked(
            &m,
            writing(),
            None,
            strings(&["8", "A new title", "A new body."]),
            |w| {
                let _ = writes_change::edit_change(
                    w,
                    &"8".to_string(),
                    Some("A new title"),
                    Some("A new body."),
                    &no_edit(),
                );
            },
        ),
    );
    add(
        "code-host-writes.close_change",
        asked(&m, writing(), None, strings(&["8"]), |w| {
            let _ = writes_change::close_change(w, &"8".to_string());
        }),
    );
    // The edit and the close with issues write alone
    // (tehas-app/tehas-factory#5661): GitHub refuses `pulls.update` by
    // its 403 of an integration, a hand-made answer in the form GitHub
    // documents, to be replaced by a recording with
    // tehas-app/tehas-plugin-github#347; the same fields then go by
    // `issues.update`, timing out, the settle reading the change again.
    let issues_write_alone = || {
        Fake::new(&m)
            .on(
                "pulls.get",
                ok(200, recorded("writes_change", "pull-8-open.json")),
            )
            .on(
                "pulls.update",
                ok(
                    403,
                    br#"{"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/pulls/pulls#update-a-pull-request","status":"403"}"#
                        .to_vec(),
                ),
            )
            .on("issues.update", timeout())
    };
    add(
        "code-host-writes.edit_change",
        asked(
            &m,
            issues_write_alone(),
            None,
            strings(&["8", "A new title"]),
            |w| {
                let _ = writes_change::edit_change(
                    w,
                    &"8".to_string(),
                    Some("A new title"),
                    None,
                    &no_edit(),
                );
            },
        ),
    );
    add(
        "code-host-writes.close_change",
        asked(&m, issues_write_alone(), None, strings(&["8"]), |w| {
            let _ = writes_change::close_change(w, &"8".to_string());
        }),
    );
    add(
        "code-host-writes.merge",
        asked(&m, writing(), None, strings(&["8", at]), |w| {
            let _ =
                writes_change::merge(w, &"8".to_string(), &at.to_string(), wit::MergeHow::Squash);
        }),
    );
    add(
        "code-host-writes.tag",
        asked(&m, writing(), None, strings(&["v1", at]), |w| {
            let _ = writes_change::tag(w, &"v1".to_string(), &at.to_string());
        }),
    );

    // The proposal: the reads, the tree carrying the file as content,
    // the commit, the branch made and the change opened over the absent
    // branch; the one blob of the file the tree's body will not carry;
    // over a standing branch a `same-shape` rule may not move, the
    // compare; and the move of the standing branch the rule may take.
    // The files answer through the realm's `Files` seam by their sums,
    // the bytes each sum promises.
    let base = "d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4";
    let branch = "tehas/finish-7";
    let propose_change = || wit::NewChange {
        head: branch.to_string(),
        base: "main".to_string(),
        title: "Finish issue #7 from a stopped cycle".to_string(),
        body: out::Body::Text("B".to_string()),
        draft: true,
        closes: Vec::new(),
    };
    let proposal = |takeover: out::Takeover| wit::Proposal {
        base: base.to_string(),
        branch: branch.to_string(),
        files: vec![(
            "src/widget.rs".to_string(),
            out::Sum {
                sha256: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                    .to_string(),
                len: "8".to_string(),
            },
        )],
        message: "Propose finish 7".to_string(),
        change: propose_change(),
        takeover,
    };
    let propose_words = || {
        strings(&[
            "B",
            branch,
            "main",
            "Finish issue #7 from a stopped cycle",
            base,
            branch,
            "Propose finish 7",
            "src/widget.rs",
            "big.bin",
        ])
    };
    let propose_fake = || {
        Fake::new(&m)
            .on(
                "repos.get",
                ok(200, recorded("writes_propose", "repos-get-widget.json")),
            )
            .on("pulls.by_head", ok(200, b"[]".to_vec()))
            .on("git.ref.get", ok(404, b"{}".to_vec()))
            .on(
                "git.blob",
                ok(201, recorded("writes_propose", "blob-created.json")),
            )
            .on(
                "git.tree",
                ok(201, recorded("writes_propose", "tree-created.json")),
            )
            .on(
                "git.commit",
                ok(201, recorded("writes_propose", "commit-created.json")),
            )
            .on(
                "git.ref",
                ok(201, recorded("writes_propose", "ref-at-commit.json")),
            )
            .on(
                "git.ref.update",
                ok(200, recorded("writes_propose", "ref-at-commit.json")),
            )
            .on(
                "pulls.create",
                ok(201, recorded("writes_propose", "pull-41-created.json")),
            )
    };
    let propose_asked = |mut fake: Fake, p: &wit::Proposal| {
        let most = m.writes_of("code-host-writes.propose").unwrap_or(0);
        let _ = writes_propose::propose(&mut fake, &m, &propose_words(), p, &mut OneFile, most);
        fake.asked
    };
    add(
        "code-host-writes.propose",
        propose_asked(
            propose_fake().under("code-host-writes.propose"),
            &proposal(out::Takeover::Never),
        ),
    );
    // The standing branch a `same-shape` rule may not move: the compare
    // is read, finds nothing to move, and the branch is refused.
    add(
        "code-host-writes.propose",
        propose_asked(
            propose_fake()
                .instead(
                    "git.ref.get",
                    ok(200, recorded("writes_propose", "ref-there.json")),
                )
                .on("git.compare", ok(200, b"{\"commits\":[]}".to_vec()))
                .under("code-host-writes.propose"),
            &proposal(out::Takeover::SameShape(out::TakeoverSameShape {
                message: "Propose finish 7".to_string(),
            })),
        ),
    );
    // The file the tree's one body will not carry goes as the call's
    // one blob before the tree names it by its sha.
    let mut blobbed = proposal(out::Takeover::Never);
    blobbed.files = vec![(
        "big.bin".to_string(),
        out::Sum {
            sha256: "1c".repeat(32),
            len: "3500000".to_string(),
        },
    )];
    add(
        "code-host-writes.propose",
        propose_asked(propose_fake().under("code-host-writes.propose"), &blobbed),
    );
    // The standing branch the `same-shape` rule may move: the compare
    // finds the one commit of the proposal's message, and the branch is
    // moved by the force update.
    add(
        "code-host-writes.propose",
        propose_asked(
            propose_fake()
                .instead(
                    "git.ref.get",
                    ok(200, recorded("writes_propose", "ref-there.json")),
                )
                .on(
                    "git.compare",
                    ok(200, recorded("writes_propose", "compare-one.json")),
                )
                .under("code-host-writes.propose"),
            &proposal(out::Takeover::SameShape(out::TakeoverSameShape {
                message: "Propose finish 7".to_string(),
            })),
        ),
    );
    out
}

/// The realm's `Files` seam for the method drives: every sum asked
/// answers the bytes it promises, whatever their length, so a file of
/// any promised size is read whole.
struct OneFile;

impl writes_propose::Files for OneFile {
    fn read(&mut self, _: &out::Sum, _: u32, len: u32) -> Did<Vec<u8>> {
        Ok(vec![b'x'; usize::try_from(len).unwrap_or(usize::MAX)])
    }
}

/// The routes the entry `name` names that the host follows on its own,
/// the `followed` of its expectation under tests/methods.
fn followed(name: &str) -> BTreeSet<String> {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/methods")
        .join(format!("{name}.json"));
    let v: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display())),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    v["followed"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|o| o.as_str().expect("a followed route").to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Each served write method's entry names exactly the routes its code
/// sends: none it never sends, and none it sends unnamed; and every
/// write entry of the map is driven here, so a write the map names and
/// the code does not serve fails.
#[test]
fn each_write_entry_names_exactly_the_routes_its_code_sends() {
    let entries = entries();
    let sent = sent();
    let writes: BTreeSet<&str> = entries
        .keys()
        .filter(|k| k.contains("-writes."))
        .map(String::as_str)
        .collect();
    assert_eq!(writes, sent.keys().copied().collect::<BTreeSet<_>>());
    for (name, ops) in &sent {
        let listed = &entries[*name];
        let unlisted: Vec<&String> = ops.iter().filter(|o| !listed.contains(*o)).collect();
        assert!(
            unlisted.is_empty(),
            "{name}: sends routes its entry does not name: {unlisted:?}"
        );
        // A route the host follows on its own, as the 301 of a moved
        // issue (tehas-app/tehas-plugin-github#354), is named by the
        // entry and sent by no code: the `followed` of the method's
        // expectation under tests/methods, and never one the code sends.
        let followed = followed(name);
        let sent_followed: Vec<&String> = ops.iter().filter(|o| followed.contains(*o)).collect();
        assert!(
            sent_followed.is_empty(),
            "{name}: sends routes only the host follows: {sent_followed:?}"
        );
        let unsent: Vec<&String> = listed
            .iter()
            .filter(|o| !ops.contains(*o) && !followed.contains(*o))
            .collect();
        assert!(
            unsent.is_empty(),
            "{name}: names routes its code never sends: {unsent:?}"
        );
    }
    // The one render is the one the writes use.
    assert!(markers_edit::render(&wit::Marker::HoldCleared).is_some());
}

/// The one list of the write method names the export calls, held to the
/// map both ways: each name on the list has its entry in the `methods`
/// map with a count of writes of one or more, and every entry of the
/// map with writes is on the list. A name the export dropped or a write
/// entry the export never calls turns this law red.
#[test]
fn the_write_methods_are_the_entries_of_writes() {
    let m = mapping();
    for name in github_adapter::routes::WRITE_METHODS {
        assert!(
            m.writes_of(name).is_some_and(|most| most >= 1),
            "{name}: no entry of writes in the map"
        );
    }
    let v: Value = serde_json::from_str(include_str!("../src/routes.json")).expect("JSON");
    for (name, entry) in v["methods"].as_object().expect("a methods map") {
        if entry["writes"].as_u64().expect("a count of writes") >= 1 {
            assert!(
                github_adapter::routes::WRITE_METHODS.contains(&name.as_str()),
                "{name}: the map counts writes for it, no export call names it"
            );
        }
    }
}

/// The comments of issue 7 as `tickets.notes` answers them: two earlier
/// comments, then the one posted with `body`.
fn notes_of_7(body: &str) -> Vec<u8> {
    let posted: Value =
        serde_json::from_slice(&recorded("writes_tickets", "comment-posted.json")).expect("JSON");
    let mut list = Vec::new();
    for (i, id) in [2_507_000_001_u64, 2_507_000_002].iter().enumerate() {
        let mut c = posted.clone();
        c["id"] = (*id).into();
        c["html_url"] = format!("https://github.com/acme/widget/issues/7#issuecomment-{id}").into();
        c["body"] = format!("An earlier comment, {i}.").into();
        list.push(c);
    }
    let mut c = posted;
    c["body"] = body.into();
    list.push(c);
    Value::Array(list).to_string().into_bytes()
}

/// A note and a change comment that may have landed are settled by one
/// read of the issue's comments, `tickets.notes`, which their entries
/// in the methods map name: behind the host's gate of each entry the
/// settle read is sent and answered, and the comment found there is
/// done with its id, not left `sent: Maybe`.
#[test]
fn the_comment_settles_reach_the_issues_comments_through_the_table() {
    let m = mapping();
    let text = "Tehas cycle stopped.";
    let sent = markers_edit::written(text, &[], 7).expect("written");
    let mut fake = Fake::new(&m)
        .under("ticket-writes.note")
        .on(
            "issues.get",
            ok(200, recorded("writes_tickets", "issue-7.json")),
        )
        .on("issues.comment", timeout())
        .on("tickets.notes", ok(200, notes_of_7(&sent)));
    let got = {
        let mut w = Writer::new(&mut fake, Some(&m), None, strings(&["7", text]));
        writes_tickets::note(&mut w, &wit::TicketKey::Number("7".to_string()), text, &[])
            .map(|p| p.id)
    };
    assert_eq!(got, Ok("2507654321".to_string()));
    assert_eq!(
        fake.asked,
        ["issues.get", "issues.comment", "tickets.notes"]
    );

    let body = "The refresh is done.";
    let mut fake = Fake::new(&m)
        .under("code-host-writes.comment_change")
        .on(
            "pulls.get",
            ok(200, recorded("writes_change", "pull-8-open.json")),
        )
        .on("issues.comment", timeout())
        .on(
            "tickets.notes",
            ok(200, recorded("writes_change", "notes-8-page-1.json")),
        );
    let got = {
        let mut w = Writer::new(&mut fake, Some(&m), None, strings(&["8", body]));
        writes_change::comment_change(&mut w, &"8".to_string(), body, &[]).map(|p| p.id)
    };
    assert_eq!(got, Ok("2502345678".to_string()));
    assert_eq!(fake.asked, ["pulls.get", "issues.comment", "tickets.notes"]);
}
