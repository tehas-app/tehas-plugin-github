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

mod real_table;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::reads_rest::issue::{self as reads_issue, Answered, Ask};
use github_adapter::routes::{self, Call};
use github_adapter::web_words::Instance;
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
    /// (tehas-app/tehas-plugin-github#196), the by-number edits walk,
    /// which carries the number and its page mark
    /// (tehas-app/tehas-plugin-github#133), and the board's files
    /// question of the change read, which carries the change's own
    /// number (tehas-app/tehas-plugin-github#305) and its page mark
    /// (tehas-app/tehas-plugin-github#316).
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

    /// The fake with the talk page of these comments, whole.
    fn with_talk(self, items: Vec<serde_json::Value>) -> Self {
        self.with("tickets.notes", talk_page(items))
    }

    /// The fake with one more page of the by-number walk.
    fn with_walk(self, nodes: Vec<serde_json::Value>, more: bool, cursor: Option<&str>) -> Self {
        self.with("IssueCommentEdits", walk_page(nodes, more, cursor))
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
        // save the text document of a read that knows its
        // number, which carries the number with the question
        // (tehas-app/tehas-plugin-github#196), the by-number edits
        // walk, which carries the number and, past the first page,
        // the cursor the last page gave
        // (tehas-app/tehas-plugin-github#133), and the board's files
        // question of the change read, which carries the change's own
        // number (tehas-app/tehas-plugin-github#305) and, past the first
        // page, the mark the last page gave
        // (tehas-app/tehas-plugin-github#316).
        if operation == "IssueText" {
            assert_eq!(
                call.variables.len(),
                1,
                "the text document carries its number alone"
            );
            assert_eq!(
                call.variables[0].0, "number",
                "the carried word is the number"
            );
        } else if operation == "BoardMoreFiles" {
            assert!(
                (1..=2).contains(&call.variables.len())
                    && call.variables[0].0 == "number"
                    && call.variables.get(1).is_none_or(|(k, _)| k == "files"),
                "the files question carries the number and, past the first page, the mark: {:?}",
                call.variables
            );
        } else if operation == "IssueCommentEdits" {
            assert!(
                (1..=2).contains(&call.variables.len())
                    && call.variables[0].0 == "number"
                    && call.variables.get(1).is_none_or(|(k, _)| k == "cursor"),
                "the walk carries the number and, past the first page, the cursor: {:?}",
                call.variables
            );
        } else if operation == "IssueCommentEditsPage" {
            // The smaller page names its size and the versions besides.
            let words: Vec<_> = call.variables.iter().map(|(k, _)| k.as_str()).collect();
            assert!(
                words == ["number", "first", "versions"]
                    || words == ["number", "cursor", "first", "versions"],
                "the smaller page carries its size and the versions: {words:?}"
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

// The by-number comment edits document of tehas-app/tehas-plugin-github#133.

/// An editor the by-number walk names: an account of the site.
fn walk_editor(who: &str) -> serde_json::Value {
    serde_json::json!({ "__typename": "User", "login": who, "databaseId": 5 })
}

/// Our own app, as the by-number walk names it.
fn walk_bot() -> serde_json::Value {
    serde_json::json!({ "__typename": "Bot", "login": "Tehas-Bot[bot]", "databaseId": 9 })
}

/// One version of a node's edit history: text `diff` — None is a
/// version that names no body — edited at `at` by `editor`, standing
/// where `gone` is false and deleted at `at` where it is true
/// (tehas-app/tehas-plugin-github#133).
fn walk_version(
    diff: Option<&str>,
    at: &str,
    editor: Option<serde_json::Value>,
    gone: bool,
) -> serde_json::Value {
    serde_json::json!({
        "diff": diff,
        "editedAt": at,
        "editor": editor,
        "deletedAt": if gone { Some(at) } else { None },
    })
}

/// One node of the by-number document with `versions` as its edit
/// history, newest last as the site's connection gives it. The editor
/// of an edited node counts only where the newest version carries the
/// body the page gave (tehas-app/tehas-plugin-github#133), so a law that wants a deliberate shape —
/// a mismatching text, a deleted newest, a version with none — takes
/// this over [`walk_node`].
fn walk_node_vers(
    id: u64,
    at: Option<&str>,
    editor: Option<serde_json::Value>,
    versions: Vec<serde_json::Value>,
) -> serde_json::Value {
    serde_json::json!({
        "databaseId": id,
        "lastEditedAt": at,
        "editor": editor,
        "userContentEdits": { "totalCount": versions.len() as u64, "nodes": versions },
    })
}

/// One node of the by-number document edited to carry `body` as the
/// text of its newest version, the list standing newest FIRST as the
/// site gives it, behind it an older version of another text stamped
/// before every law's making. A one-version list would hide the fault
/// of trusting the order of the list, so the fakes never give one
/// (tehas-app/tehas-plugin-github#133).
fn walk_node_body(
    id: u64,
    at: Option<&str>,
    editor: Option<serde_json::Value>,
    body: &str,
) -> serde_json::Value {
    let older = format!("Word {id}. made first.");
    let versions: Vec<serde_json::Value> = match (at, &editor) {
        (Some(at), Some(_)) => vec![
            walk_version(Some(body), at, editor.clone(), false),
            walk_version(Some(&older), WALK_BEFORE, editor.clone(), false),
        ],
        _ => Vec::new(),
    };
    walk_node_vers(id, at, editor, versions)
}

/// One node of the by-number document: the comment `id`, last edited at
/// `at` by `editor` — never edited where both stand null. An edited
/// node carries the site's newest-first list of two versions: its text
/// the body the page gives for a comment of that id (`Word {id}.`, the
/// talk page's shape) at the last edit, and an older version of
/// another text behind it, so the editor's hold of
/// tehas-app/tehas-plugin-github#133 reads the stamp and never the
/// place in the list; a page whose comment speaks another body passes
/// it to [`walk_node_body`], and a law that wants a deliberate shape
/// of the history takes [`walk_node_vers`].
fn walk_node(id: u64, at: Option<&str>, editor: Option<serde_json::Value>) -> serde_json::Value {
    walk_node_body(id, at, editor, &format!("Word {id}."))
}

/// One page of the by-number document: the nodes it holds, whether more
/// comments follow, and the mark of the next page.
fn walk_page(nodes: Vec<serde_json::Value>, more: bool, cursor: Option<&str>) -> Vec<u8> {
    serde_json::json!({
        "data": { "repository": { "issueOrPullRequest": {
            "__typename": "Issue",
            "comments": {
                "totalCount": nodes.len() as u64,
                "pageInfo": { "hasNextPage": more, "endCursor": cursor },
                "nodes": nodes,
            },
        }}},
    })
    .to_string()
    .into_bytes()
}

/// The by-number walk's word that these comments were never edited: no
/// last edit and no version. Composed, not recorded at GitHub: a text
/// with a marker is asked whatever its stamps
/// (tehas-app/tehas-plugin-github#320).
fn never_edited(ids: &[u64]) -> Vec<serde_json::Value> {
    ids.iter()
        .map(|id| walk_node_vers(*id, None, None, Vec::new()))
        .collect()
}

/// The two comments of the recorded page of issue seven, each with a
/// marker in its text.
const COMMENTS_7: [u64; 2] = [2501240011, 2501240012];

/// The recorded question comment's number.
const QUESTION: u64 = 2501230002;

/// The moments the touched laws stand at: made, moved on the page, and
/// a last edit the walk tells that stands later than the page's stamp.
const MADE: &str = "2026-11-20T10:00:00Z";
const MOVED: &str = "2026-11-20T11:30:00Z";
const LATER: &str = "2026-11-20T12:00:00Z";

/// A stamp before every law's making, for the older versions the
/// fakes list behind the newest one (the site lists the newest first,
/// tehas-app/tehas-plugin-github#133).
const WALK_BEFORE: &str = "2026-11-20T09:00:00Z";

/// The stamps of the moved question comment and of its walk answer.
const QMOVED: &str = "2026-11-21T11:00:00Z";

/// The stamp of the change's moved conversation comment and of its walk
/// answer.
const PMOVED: &str = "2026-11-21T10:00:00Z";

/// One comment of a conversation page of issue seven: made at `made`,
/// last changed at `changed` (untouched where the two words are one),
/// written by `who`.
fn talk_comment(id: u64, made: &str, changed: &str, who: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "html_url": format!("https://github.com/acme/widget/issues/7#issuecomment-{id}"),
        "body": format!("Word {id}."),
        "created_at": made,
        "updated_at": changed,
        "user": { "login": who, "id": 5, "type": "User" },
    })
}

/// A whole conversation page: these comments, no more.
fn talk_page(items: Vec<serde_json::Value>) -> Vec<u8> {
    serde_json::to_vec(&serde_json::Value::Array(items)).expect("JSON")
}

/// The question comment, moved: its `updated_at` stands at `changed`,
/// so the answer says the comment was touched.
fn question_moved(changed: &str) -> Vec<u8> {
    question_with(&[("updated_at", changed.into())])
}

/// The walk's answer of the moved question comment: its editor and its
/// last edit stand at the page's own stamp `changed`, which the walk may
/// not pass, and its newest version carries the body the comment page
/// gives — our markers stand on the page's body and on the version's
/// text alike, and both are read out on either side of the hold
/// (tehas-app/tehas-plugin-github#133).
fn question_walk(changed: &str) -> Vec<u8> {
    let body = question_comment()["body"]
        .as_str()
        .expect("the question names its body")
        .to_string();
    walk_page(
        vec![walk_node_body(
            2501230002,
            Some(changed),
            Some(walk_editor("Lee")),
            &body,
        )],
        false,
        None,
    )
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

// The ways of merging.

/// The project `owner/name`, as the host names it.
fn project(owner: &str, name: &str) -> Instance {
    Instance::held(&wit::InstanceWords {
        owner: owner.to_string(),
        name: name.to_string(),
    })
    .expect("a held instance")
}

/// The three ways of the live recording, asked once; the restated
/// recording of acme/widget holds none of the three words, and cannot
/// tell.
#[test]
fn merge_ways_are_read_whole_or_not_told() {
    let live = project("Tehas-App", "tehas-rec-releases");
    let mut host = Fake::default().with("repos.get", recorded("repos-get-live.json"));
    let ways = reads_issue::merge_ways(&mut host, &live).expect("the ways read");
    assert!(ways.merge && ways.squash && ways.rebase);
    assert_eq!(host.asked, vec![("repos.get".to_string(), vec![], vec![])]);

    let widget = project("acme", "widget");
    assert_eq!(
        reads_issue::read_merge_ways(&recorded("repos-get-widget.json"), &widget).err(),
        Some(Outcome::Refused(Refusal::Unsupported))
    );
}

#[test]
fn merge_ways_that_do_not_read_are_malformed() {
    let live = project("tehas-app", "tehas-rec-releases");
    for (way, value) in [
        ("allow_merge_commit", Value::Null),
        ("allow_squash_merge", "true".into()),
        ("allow_rebase_merge", 1.into()),
    ] {
        let mut v = json("repos-get-live.json");
        v[way] = value;
        malformed(reads_issue::read_merge_ways(
            v.to_string().as_bytes(),
            &live,
        ));
    }
    for body in [&b"not json"[..], b"[]", b"{}"] {
        malformed(reads_issue::read_merge_ways(body, &live));
    }
}

#[test]
fn merge_ways_of_another_project_are_inconsistent() {
    let body = recorded("repos-get-live.json");
    inconsistent(reads_issue::read_merge_ways(
        &body,
        &project("tehas-app", "tehas"),
    ));
}

/// An answer whose `full_name` is the project's, and whose page, owner or
/// name is another's, tells no merge ways.
#[test]
fn merge_ways_of_an_answer_that_contradicts_itself_are_inconsistent() {
    let live = project("tehas-app", "tehas-rec-releases");
    for (field, value) in [
        ("html_url", "https://github.com/tehas-app/tehas".into()),
        ("owner", serde_json::json!({ "login": "acme" })),
        ("name", "tehas".into()),
    ] {
        let mut v = json("repos-get-live.json");
        v[field] = value;
        inconsistent(reads_issue::read_merge_ways(
            v.to_string().as_bytes(),
            &live,
        ));
    }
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

/// The text of issue 7 as its touched read gives it, beside the last edit
/// `edit` names.
fn text_of(edit: &Value) -> Vec<u8> {
    let issue = json("issues-get-7-touched.json");
    let mut answer = edit.clone();
    for part in ["number", "title", "body"] {
        answer["data"]["repository"]["issue"][part] = issue[part].clone();
    }
    answer.to_string().into_bytes()
}

#[test]
fn a_blueprint_changed_since_it_was_opened_asks_its_last_edit() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7-touched.json"))
        .with("IssueText", text_of(&json("body-edit-7.json")));
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let b = reads_issue::blueprint(&mut host, "7", &depth).expect("the blueprint");
    assert_eq!(host.operations(), vec!["issues.get", "IssueText"]);
    assert!(
        host.asked[1].1.is_empty() && host.asked[1].2.is_empty(),
        "the route takes no argument and no query of the caller"
    );
    assert_eq!(
        host.vars[1],
        (
            "IssueText".to_string(),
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
            "IssueText",
            text_of(&serde_json::json!({"data": {"repository": {"issue":
                {"lastEditedAt": null, "editor": null}}}})),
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
        .with("tickets.notes", recorded("comments-7.json"))
        .with_walk(never_edited(&COMMENTS_7), false, None);
    let depth = wit::Depth::Last(wit_out::DepthLast { notes: 1 });
    let b = reads_issue::blueprint(&mut host, "7", &depth).expect("the blueprint");
    assert_eq!(
        host.asked[..2],
        [
            ("issues.get".to_string(), number("7"), vec![]),
            ("tickets.notes".to_string(), number("7"), page("100", "1")),
        ]
    );
    assert_eq!(
        host.operations(),
        ["issues.get", "tickets.notes", "IssueCommentEdits"],
        "texts with markers are asked of the walk"
    );
    assert_eq!(b.comments.items.len(), 1);
    assert!(b.comments.more);
    assert_eq!(b.comments.items[0].id, "2501240012");

    let mut all = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7.json"))
        .with_walk(never_edited(&COMMENTS_7), false, None);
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
        .with("tickets.notes", long.to_string().into_bytes())
        .with_walk(never_edited(&COMMENTS_7), false, None);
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
        .with("tickets.notes", recorded("comments-7.json"))
        .with_walk(never_edited(&COMMENTS_7), false, None);
    let got = reads_issue::comments(&mut host, "7", 100).expect("the comments");
    assert_eq!(got.len(), 2);
    assert_eq!(
        host.asked[..2],
        [
            ("issues.get".to_string(), number("7"), vec![]),
            ("tickets.notes".to_string(), number("7"), page("100", "1")),
        ]
    );
    assert_eq!(
        host.operations(),
        ["issues.get", "tickets.notes", "IssueCommentEdits"],
        "one page of comments, and the walk for the texts with markers"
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
        .with("tickets.notes", recorded("comments-7.json"))
        .with_walk(never_edited(&COMMENTS_7), false, None);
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

    let mut next = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with_walk(never_edited(&COMMENTS_7), false, None);
    next.answer(
        "tickets.notes",
        Ok(answered(link_next(2), recorded("comments-7.json"))),
    );
    next.answer(
        "tickets.notes",
        Ok(answered(Vec::new(), talk_page(Vec::new()))),
    );
    let got = reads_issue::comments(&mut next, "7", 100).expect("the next page ends the walk");
    assert_eq!(got.len(), 2, "the page that says nothing ends the walk");

    let mut more = json("issues-get-7.json");
    more["comments"] = 0.into();
    let mut drift = Fake::default()
        .with("issues.get", more.to_string().into_bytes())
        .with("tickets.notes", recorded("comments-7.json"))
        .with_walk(never_edited(&COMMENTS_7), false, None);
    assert_eq!(
        reads_issue::comments(&mut drift, "7", 1).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "the page holds more than the bound though the count said none"
    );
    assert_eq!(
        drift.asked[1].2,
        page("100", "1"),
        "the route's own page of a hundred"
    );
}

/// The Link header of a page that names the next.
fn link_next(page: usize) -> Vec<(String, String)> {
    vec![(
        "Link".to_string(),
        format!("<https://api.github.com/x?page={page}>; rel=\"next\""),
    )]
}

/// A page of the planted thousand: a hundred comments, ids from `from`,
/// the Link header naming the next page where one stands.
fn talk_pages(from: u64, next: bool) -> Result<Answered, Outcome> {
    let items = (0..100u64)
        .map(|i| talk_comment(from + i, MADE, MADE, "Lee"))
        .collect();
    let headers = if next { link_next(2) } else { Vec::new() };
    Ok(answered(headers, talk_page(items)))
}

/// The walk of the blueprint's comments: pages of the route's own
/// hundred, the page numbers rising, until a page says nothing follows
/// it. A thousand comments read whole in ten page requests of the
/// call's own hundred, each page asked of a hundred.
#[test]
fn the_walk_of_the_blueprints_comments_reads_a_thousand_in_ten_page_requests() {
    let mut count = json("issues-get-7.json");
    count["comments"] = 1000.into();
    let mut host = Fake::default().with("issues.get", count.to_string().into_bytes());
    for p in 0..10u64 {
        host.answer("tickets.notes", talk_pages(p * 100 + 1, p < 9));
    }
    let got = reads_issue::comments(&mut host, "7", 1000).expect("the thousand read whole");
    assert_eq!(got.len(), 1000, "every comment of the ten pages held");
    let pages: Vec<_> = host
        .asked
        .iter()
        .filter(|(op, _, _)| op == "tickets.notes")
        .collect();
    assert_eq!(pages.len(), 10, "ten page requests, no more");
    for (p, asked) in pages.iter().enumerate() {
        assert_eq!(
            asked.2,
            page("100", &(p + 1).to_string()),
            "the route's hundred"
        );
    }
}

/// A comment the pages tell twice is the read's
/// `Unread(Inconsistent)`: the ids must rise from the one before, and
/// the twice way asks the read once more and the second word stands.
#[test]
fn a_comment_told_twice_by_the_pages_leaves_the_second_inconsistent_standing() {
    let mut count = json("issues-get-7.json");
    count["comments"] = 4.into();
    let mut host = Fake::default().with("issues.get", count.to_string().into_bytes());
    let page = talk_pages(1, true)
        .map(|a| answered(a.headers, a.body))
        .unwrap();
    host.answer("tickets.notes", Ok(page));
    let got = reads_issue::comments(&mut host, "7", 100);
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    let pages = host
        .asked
        .iter()
        .filter(|(op, _, _)| op == "tickets.notes")
        .count();
    assert_eq!(
        pages, 4,
        "the twice way asks the pages once more, no third time"
    );
}

/// The walk cuts at the caller's bound: a page taken past it answers
/// `Unread(Cut)`, never a short list handed over.
#[test]
fn the_walk_of_the_blueprints_comments_cuts_at_the_bound() {
    let mut count = json("issues-get-7.json");
    count["comments"] = 150.into();
    let mut host = Fake::default().with("issues.get", count.to_string().into_bytes());
    host.answer("tickets.notes", talk_pages(1, true));
    host.answer("tickets.notes", talk_pages(101, false));
    let got = reads_issue::comments(&mut host, "7", 150);
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Cut)));
    let pages = host
        .asked
        .iter()
        .filter(|(op, _, _)| op == "tickets.notes")
        .count();
    assert_eq!(pages, 2, "the bound cuts during the walk, never past it");
}

/// The one count of the call is shared by the walk's pages: the
/// hundredth request is never issued, the read that would ask it
/// answers `Unread(Cut)` before the host cuts it off.
#[test]
fn the_walk_spends_the_calls_room_and_the_further_ask_answers_cut() {
    let mut count = json("issues-get-7.json");
    count["comments"] = 100_000.into();
    let mut host = Fake::default().with("issues.get", count.to_string().into_bytes());
    for p in 0..120u64 {
        host.answer("tickets.notes", talk_pages(p * 100 + 1, true));
    }
    let got = reads_issue::comments(&mut host, "7", 100_000);
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Cut)));
    assert_eq!(host.asked.len(), 99, "the read issues no hundredth request");
}

/// A comment the page says was touched asks the by-number document
/// beside the page (tehas-app/tehas-plugin-github#133): its editor and
/// its edit stamp come from that answer, never from the page alone, and
/// the read that could not serve a touched comment before now serves
/// it. A comment of a pull request is no blueprint's.
#[test]
fn comments_of_a_touched_page_are_served_from_the_walk_and_of_a_pull_request_not_found() {
    let body = json("comments-7-touched.json")[0]["body"]
        .as_str()
        .expect("the touched comment names its body")
        .to_string();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7-touched.json"))
        .with_walk(
            vec![walk_node_body(
                2501240001,
                Some(MOVED),
                Some(walk_editor("Lee")),
                &body,
            )],
            false,
            None,
        );
    let got =
        reads_issue::comments(&mut host, "7", 100).expect("the walk answers the touched comment");
    assert_eq!(
        got[0]
            .editor
            .as_ref()
            .expect("the walk names the editor")
            .login,
        "lee",
        "the editor comes from the walk, never from the page"
    );
    assert!(got[0].edited.is_some(), "and its edit stamp with it");
    assert!(
        got[1].editor.is_none() && got[1].edited.is_none(),
        "the untouched comment of the page stands untouched"
    );
    assert_eq!(
        host.operations(),
        ["issues.get", "tickets.notes", "IssueCommentEdits"],
        "one page of the walk answers the one touched id, and the walk stops there"
    );
    let mut pull = Fake::default().with("issues.get", recorded("issues-get-30-pull.json"));
    assert_eq!(
        reads_issue::comments(&mut pull, "30", 100).err(),
        Some(Outcome::NotFound)
    );
    assert_eq!(pull.operations(), vec!["issues.get"]);
}

/// Served whole and newest: a blueprint's
/// comment page holding a touched comment is served WHOLE — every
/// comment of the page, each with its own words — and the touched one
/// with the NEWEST: the editor is credited only because the walk's
/// newest version carries the very body the page gave, and the served
/// body is the page's own text, neither the walk's raw version nor a
/// stranger's words (tehas-app/tehas-plugin-github#133).
#[test]
fn a_blueprint_with_a_touched_comment_is_served_whole_and_newest() {
    let body = json("comments-7-touched.json")[0]["body"]
        .as_str()
        .expect("the touched comment names its body")
        .to_string();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7-touched.json"))
        .with_walk(
            vec![walk_node_body(
                2501240001,
                Some(MOVED),
                Some(walk_editor("Lee")),
                &body,
            )],
            false,
            None,
        );
    let got = reads_issue::comments(&mut host, "7", 100).expect("the page is served whole");
    assert_eq!(got.len(), 2, "both comments of the page stand served");
    assert_eq!(
        got[0]
            .editor
            .as_ref()
            .expect("the newest version's text holds the editor to the page's body")
            .login,
        "lee",
        "the editor is credited because the newest version carries the page's body"
    );
    assert!(got[0].edited.is_some(), "with its edit stamp");
    let alone =
        github_adapter::reads_rest::issue_comments(7, &[], &recorded("comments-7-touched.json"))
            .expect("the same page read alone");
    assert_eq!(
        got[0].body, alone.comments[0].body,
        "the served body is the page's own newest text, not the walk's raw version"
    );
    assert_eq!(got[1].body, alone.comments[1].body, "and its neighbour");
    assert!(got[1].editor.is_none() && got[1].edited.is_none());
    assert_eq!(
        host.operations(),
        ["issues.get", "tickets.notes", "IssueCommentEdits"],
        "one walk page answers the one touched id"
    );
}

/// Where the whole document is too large an answer the touched comment is
/// held to the newest versions of a smaller page: its editor is told where
/// one of them is the version of the last edit, and where every version
/// the page gives is of that one second, with more behind them unseen, the
/// answer is inconsistent, never an editor.
#[test]
fn a_touched_comment_is_held_to_the_newest_versions_of_a_smaller_page() {
    let body = json("comments-7-touched.json")[0]["body"]
        .as_str()
        .expect("the touched comment names its body")
        .to_string();
    let lee = || Some(walk_editor("Lee"));
    for (behind, held) in [(WALK_BEFORE, true), (MOVED, false)] {
        let mut node = walk_node_vers(
            2501240001,
            Some(MOVED),
            lee(),
            vec![
                walk_version(Some(&body), MOVED, lee(), false),
                walk_version(Some("Older."), behind, lee(), false),
                walk_version(Some("Oldest."), behind, lee(), false),
            ],
        );
        node["userContentEdits"]["totalCount"] = 40.into();
        let mut host = Fake::default()
            .with("issues.get", recorded("issues-get-7.json"))
            .with("tickets.notes", recorded("comments-7-touched.json"))
            .with("IssueCommentEditsPage", walk_page(vec![node], false, None));
        host.answer("IssueCommentEdits", Err(Outcome::Unread(Unread::TooLarge)));
        let got = reads_issue::comments(&mut host, "7", 100);
        match held {
            true => {
                let got = got.expect("the newest versions hold the comment");
                assert_eq!(got[0].editor.as_ref().expect("the editor").login, "lee");
            }
            false => assert_eq!(got.err(), Some(Outcome::Unread(Unread::Inconsistent))),
        }
        assert_eq!(
            host.operations()[..4],
            [
                "issues.get",
                "tickets.notes",
                "IssueCommentEdits",
                "IssueCommentEditsPage"
            ]
        );
    }
}

/// Whole-read refusal: a touched comment the walk
/// holds not is the read's refusal — never served with `None`, which
/// in the port means unedited.
#[test]
fn comments_of_a_touched_page_the_walk_holds_not_are_refused() {
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7-touched.json"))
        .with_walk(vec![walk_node(2501240099, None, None)], false, None);
    assert_eq!(
        reads_issue::comments(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "a touched comment the walk does not hold refuses the read, not a silent None"
    );
    assert_eq!(
        host.operations(),
        ["issues.get", "tickets.notes", "IssueCommentEdits"],
        "the walk walks its pages and comes back empty of the id"
    );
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
        .with(
            "IssueFirstCounted",
            recorded("../counted/reads_issue/issue-first-20.json"),
        );
    let key = wit::TicketKey::Number("20".to_string());
    let depth = wit::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let t = reads_issue::ticket(&mut host, &key, &depth, None).expect("the ticket");
    assert_eq!(host.operations(), vec!["issues.get", "IssueFirstCounted"]);
    assert_eq!(host.asked[0].1, number("20"));
    // A read of one ticket gives its text whole at the cut depth too.
    let site: serde_json::Value = serde_json::from_slice(&recorded("issues-get-20.json")).unwrap();
    assert_eq!(t.raw.as_deref(), site["body"].as_str());
    assert!(t.raw.is_some());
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
    let mut first = json("../counted/reads_issue/issue-first-20.json");
    first["data"]["repository"]["issue"]["number"] = 7.into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("IssueFirstCounted", first.to_string().into_bytes());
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
    let mut other = json("../counted/reads_issue/issue-first-20.json");
    other["data"]["repository"]["issue"]["number"] = 21.into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirstCounted", other.to_string().into_bytes());
    inconsistent(reads_issue::ticket(&mut host, &key, &cut, None));

    let mut more = json("../counted/reads_issue/issue-first-20.json");
    more["data"]["repository"]["issue"]["mentions"]["pageInfo"]["hasNextPage"] = true.into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirstCounted", more.to_string().into_bytes());
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(Outcome::Unread(Unread::Cut))
    );

    for (total, word) in [(9, Unread::Cut), (3, Unread::Inconsistent)] {
        let mut counted = json("../counted/reads_issue/issue-first-20.json");
        counted["data"]["repository"]["issue"]["mentions"]["totalCount"] = total.into();
        let mut host = Fake::default()
            .with("issues.get", recorded("issues-get-20.json"))
            .with("IssueFirstCounted", counted.to_string().into_bytes());
        assert_eq!(
            reads_issue::ticket(&mut host, &key, &cut, None).err(),
            Some(Outcome::Unread(word)),
            "four mentions on the page, the site counting {total}"
        );
    }

    let none = br#"{"data":{"repository":{"databaseId":7001,"issue":null}},"errors":[{"type":"NOT_FOUND","path":["repository","issue"],"message":"no issue"}]}"#;
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirstCounted", none.to_vec());
    assert_eq!(
        reads_issue::ticket(&mut host, &key, &cut, None).err(),
        Some(Outcome::NotFound)
    );

    let mut no_parent = json("../counted/reads_issue/issue-first-20.json");
    no_parent["data"]["repository"]["issue"]
        .as_object_mut()
        .expect("an object")
        .remove("parent");
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-20.json"))
        .with("IssueFirstCounted", no_parent.to_string().into_bytes());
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
    let mut host = Fake::default()
        .with("comments.get", recorded_question())
        .with_walk(never_edited(&[QUESTION]), false, None);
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
        host.asked[..1],
        [(
            "comments.get".to_string(),
            vec![("id".to_string(), "2501230002".to_string())],
            Vec::new()
        )]
    );
    assert_eq!(
        host.operations(),
        ["comments.get", "IssueCommentEdits"],
        "a text with a marker is asked of the walk"
    );
    // The same answer on the blueprint's page reads as the same comment.
    let page = serde_json::to_vec(&vec![question_comment()]).expect("JSON");
    let on_page = github_adapter::reads_rest::issue_comments(7, &[], &page).expect("the page");
    assert_eq!(format!("{:?}", on_page.comments[0]), format!("{comment:?}"));
}

/// One comment read four ways, by its number, on the page of a blueprint, in
/// the list of a ticket's comments and among a ticket's newest, names its
/// writer by one login and one kind: an App by its bare name, however the
/// site spells it, and a person as the site names them.
#[test]
fn every_read_of_a_comment_spells_its_writer_one_way() {
    let writers = [
        ("Tehas-Factory[bot]", "Bot", "tehas-factory"),
        ("tehas-factory", "Bot", "tehas-factory"),
        ("Octo-Dev", "User", "octo-dev"),
        ("robot", "User", "robot"),
    ];
    for (login, kind, want) in writers {
        let mut row = question_comment();
        row["user"] = serde_json::json!({"login": login, "id": 42, "type": kind});
        let page = serde_json::to_vec(&vec![row.clone()]).expect("JSON");
        let actor = serde_json::json!({"__typename": kind, "login": login, "databaseId": 42});
        let node = serde_json::json!({
            "databaseId": 2501230002u64, "body": row["body"], "createdAt": row["created_at"],
            "lastEditedAt": row["created_at"], "author": actor, "editor": actor,
        });
        let newest = serde_json::json!({"data": {"repository": {"issue": {"number": 7, "comments": {
            "totalCount": 1, "nodes": [node],
            "pageInfo": {"hasPreviousPage": false, "startCursor": null}}}}}});
        let newest = newest.to_string().into_bytes();

        let mut host = Fake::default()
            .with("comments.get", serde_json::to_vec(&row).expect("JSON"))
            .with_walk(never_edited(&[QUESTION]), false, None);
        let mut by_id = reads_issue::comments_by_id(&mut host, &["2501230002".to_string()]);
        let by_id = by_id.remove(0).1.expect("the comment by its number");
        let on_page = github_adapter::reads_rest::issue_comments(7, &[], &page).expect("the page");
        let listed = github_adapter::reads_rest::comments(&[], &page).expect("the list");
        let newest =
            github_adapter::reads_open_work::notes_page(&newest, 7, "https://github.com/a/b")
                .expect("the newest");
        let ways = [
            ("by its number", by_id.author),
            ("on the page", on_page.comments[0].author.clone()),
            ("in the list", listed.items[0].author.clone()),
            ("among the newest", newest.items[0].author.clone()),
            ("as the editor", newest.items[0].editor.clone()),
        ];
        let kind = match kind {
            "Bot" => wit_out::AccountKind::Bot,
            _ => wit_out::AccountKind::Person,
        };
        for (way, account) in ways {
            let account = account.expect("a writer");
            assert_eq!(
                (account.login.as_str(), account.kind),
                (want, kind),
                "{login} {way}"
            );
        }
    }
}

fn recorded_question() -> Vec<u8> {
    serde_json::to_vec(&question_comment()).expect("JSON")
}

/// One call asks at most as many comments as one page of the
/// blueprint's comments holds, 100: past that, each id asked answers
/// `Refused(Invalid)` and no request is made; at 100 the shared count
/// of the call ([`Counted`], tehas-app/tehas-plugin-github#133) has
/// spent its ninety-ninth and the hundredth request is never issued:
/// the last id answers `Unread(Cut)`, the caller's word and not a
/// refusal in the middle.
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
    // A text with no marker, so each id costs its one request.
    let plain = question_with(&[("body", "Which defaults?".into())]);
    let mut host = Fake::default().with("comments.get", plain);
    let got = reads_issue::comments_by_id(&mut host, &ids[..100]);
    for (id, answer) in got.iter().take(99) {
        assert_eq!(id, "2501230002");
        assert!(
            answer.is_ok(),
            "the ninety-ninth request of the call still stands"
        );
    }
    assert_eq!(
        got[99].1.as_ref().err(),
        Some(&Outcome::Unread(Unread::Cut)),
        "the read that would ask the hundredth answers the cut"
    );
    assert_eq!(
        host.asked.len(),
        99,
        "not one request past the ninety-ninth"
    );
}

/// Each answer is held to the comment asked: an id that is no REST
/// number is `NotFound` with no request; an answer of another number,
/// or whose links name another issue or repository than its own API
/// link, is `Unread(Inconsistent)`; a comment on a pull request is no
/// blueprint's, `NotFound`; the site's failure is that comment's own
/// outcome. No comment is skipped: every id asked has its answer, in
/// the order asked. A touched comment is no refusal here — it asks the
/// by-number walk, its laws beside these (tehas-app/tehas-plugin-github#133).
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
        (b"[]".to_vec(), Outcome::Unread(Unread::Malformed)),
    ];
    for (body, want) in cases {
        let mut host = Fake::default().with("comments.get", body);
        let got = reads_issue::comments_by_id(&mut host, &["2501230002".to_string()]);
        assert_eq!(got[0].1.as_ref().err(), Some(&want));
        assert_eq!(host.operations(), ["comments.get"]);
    }
    // A missing comment is its own answer, and the next is still read.
    let mut host = Fake::default().with_walk(never_edited(&[QUESTION]), false, None);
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
    assert_eq!(
        host.operations(),
        ["comments.get", "comments.get", "IssueCommentEdits"]
    );
}

/// A touched comment read by its number costs two requests: its own
/// `comments.get` and one page of the by-number walk of its issue
/// (tehas-app/tehas-plugin-github#133). The walk's words answer the
/// editor and the stamp the rest answer withholds.
#[test]
fn comments_by_id_walks_a_touched_comment_and_serves_its_editor() {
    let mut host = Fake::default()
        .with("comments.get", question_moved(QMOVED))
        .with("IssueCommentEdits", question_walk(QMOVED));
    let got = reads_issue::comments_by_id(&mut host, &["2501230002".to_string()]);
    let comment = got[0]
        .1
        .as_ref()
        .expect("the walk answers the touched comment");
    assert_eq!(
        comment
            .editor
            .as_ref()
            .expect("the walk names the editor")
            .login,
        "lee",
        "the editor of the touched comment, asked at its source"
    );
    assert!(comment.edited.is_some(), "and the stamp of the last edit");
    assert_eq!(
        host.operations(),
        ["comments.get", "IssueCommentEdits"],
        "two requests for the touched comment, one for the untouched"
    );
}

/// The same by its id: a touched comment the walk holds
/// not, or holds edited with no editor the site names, is refused for
/// that id alone — the other ids of the call answer their own, so the
/// answer of the call says which comment.
#[test]
fn comments_by_id_refuses_a_touched_id_the_walk_holds_not_for_that_id_alone() {
    let mut host = Fake::default()
        .with(
            "comments.get",
            question_with(&[("body", "Which defaults?".into())]),
        )
        .with("comments.get", question_moved(QMOVED))
        .with_walk(vec![walk_node(2501239999, None, None)], false, None);
    let got = reads_issue::comments_by_id(
        &mut host,
        &["2501230002".to_string(), "2501230002".to_string()],
    );
    assert_eq!(got.len(), 2);
    assert!(got[0].1.is_ok(), "the untouched id answers its own");
    assert_eq!(
        got[1].1.as_ref().err(),
        Some(&Outcome::Refused(Refusal::Unsupported)),
        "the refusal stands on the touched id alone: the answer says which comment"
    );
    assert_eq!(
        host.operations(),
        ["comments.get", "comments.get", "IssueCommentEdits"],
        "the untouched id asked no walk"
    );
}

/// The same for the edit that names no editor: the id is served with
/// the site's account for nobody, never refused for it (#293).
#[test]
fn comments_by_id_answers_a_touched_id_whose_edit_names_no_editor_with_the_ghost() {
    let q = question_comment();
    let body = q["body"].as_str().expect("its body").to_string();
    let mut host = Fake::default()
        .with("comments.get", question_moved(QMOVED))
        .with_walk(ghost_nodes(2501230002, QMOVED, &body), false, None);
    let got = reads_issue::comments_by_id(&mut host, &["2501230002".to_string()]);
    let c = got[0].1.as_ref().expect("a deleted note answers the ghost");
    assert_eq!(c.editor.as_ref().expect("never None").login, "ghost");
    assert_eq!(host.operations(), ["comments.get", "IssueCommentEdits"]);
}

/// The price of the walk in this read: two requests for each touched
/// comment of one issue of its own, so the shared
/// count of the call runs out near the fiftieth touched id and every
/// id past it answers `Unread(Cut)` (tehas-app/tehas-plugin-github#133).
#[test]
fn comments_by_id_cuts_near_the_fiftieth_touched_id_of_its_own_issue() {
    let ids: Vec<String> = (0..60).map(|_| "2501230002".to_string()).collect();
    let mut host = Fake::default()
        .with("comments.get", question_moved(QMOVED))
        .with("IssueCommentEdits", question_walk(QMOVED));
    let got = reads_issue::comments_by_id(&mut host, &ids);
    assert_eq!(got.len(), 60, "no id is skipped, before the cut or past it");
    for (id, answer) in got.iter().take(49) {
        assert_eq!(id, "2501230002");
        assert!(
            answer.is_ok(),
            "id past the forty-ninth still stood answered: {answer:?}"
        );
    }
    for (n, (_, answer)) in got.iter().enumerate().skip(49) {
        assert_eq!(
            answer.as_ref().err(),
            Some(&Outcome::Unread(Unread::Cut)),
            "id {n} stands past the count of the call"
        );
    }
    assert_eq!(
        host.asked.len(),
        99,
        "two requests each for the forty-nine served, one more for the fiftieth: the hundredth never goes"
    );
    let walks = host
        .operations()
        .iter()
        .filter(|op| **op == "IssueCommentEdits")
        .count();
    assert_eq!(walks, 49, "the fiftieth touched id fell at its walk ask");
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
    // The two persisted questions give no argument and no query of the
    // call; the board's files carry the change's own number as their
    // one variable, and the editors' question carries nothing at all,
    // its number the word of the route's argument that the host fills.
    for (op, arguments, query) in &host.asked {
        if op == "BoardMoreFiles" || op == "ChangeEdits" {
            assert!(
                arguments.is_empty() && query.is_empty(),
                "{op}: a persisted question gives no argument and no query"
            );
        }
    }
    let files = host
        .vars
        .iter()
        .find(|(op, _)| op == "BoardMoreFiles")
        .expect("the files question was asked");
    assert_eq!(
        files.1,
        vec![("number".to_string(), "7".to_string())],
        "the board's files carry the change's own number"
    );
    let edits = host
        .vars
        .iter()
        .find(|(op, _)| op == "ChangeEdits")
        .expect("the editors' question was asked");
    assert!(
        edits.1.is_empty(),
        "the editors' question carries no word: the host fills its number"
    );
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

/// The files run to a second page and the first names no mark to ask it
/// by: the read is the cut, and it does not answer half the files as the
/// whole.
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

/// The files pages of a change of `total` files, a hundred a page, each
/// but the last naming the mark of the next.
fn files_pages(total: usize) -> Vec<Vec<u8>> {
    let last = total.div_ceil(100);
    (1..=last)
        .map(|page| {
            let nodes: Vec<Value> = ((page - 1) * 100..total.min(page * 100))
                .map(|n| serde_json::json!({ "path": format!("src/f{n}.rs"), "additions": 1, "deletions": 0 }))
                .collect();
            serde_json::to_vec(&serde_json::json!({
                "data": { "repository": { "pullRequest": { "files": {
                    "totalCount": total,
                    "pageInfo": { "hasNextPage": page < last, "endCursor": format!("F{page}") },
                    "nodes": nodes,
                }}}}
            }))
            .expect("JSON")
        })
        .collect()
}

/// The fake of a change of `total` files, its files on their pages and
/// the rest of it whole.
fn change_of_files(total: usize) -> Fake {
    let pull = pull_body(&[("changed_files", serde_json::json!(total))]);
    let mut host = Fake::default()
        .with("pulls.get", pull)
        .with("tickets.notes", notes_body(2, 901))
        .with("pulls.reviews", reviews_body())
        .with("pulls.review_comments", review_notes_body())
        .with("ChangeEdits", edits_body(HEAD, "2026-11-03T11:00:00Z"));
    for page in files_pages(total) {
        host = host.with("BoardMoreFiles", page);
    }
    host
}

/// The files of a change are read to their last page, each page after
/// the first by the mark the page before gave, and over more than one
/// page the pull request is read again
/// (tehas-app/tehas-plugin-github#316): a hundred files are one page, a
/// hundred and one are two, and the most the read takes are thirty.
#[test]
fn a_change_is_read_with_every_page_of_its_files() {
    for (total, pages, pulls) in [(100, 1, 1), (101, 2, 2), (2999, 30, 2)] {
        let mut host = change_of_files(total);
        let change = reads_issue::change(&mut host, "7", 5000)
            .unwrap_or_else(|why| panic!("{total} files: {why:?}"));
        let paths: Vec<String> = change.files.into_iter().map(|f| f.path).collect();
        let want: Vec<String> = (0..total).map(|n| format!("src/f{n}.rs")).collect();
        assert!(paths == want, "{total} files, in the site's order");
        let asked = |name: &str| host.operations().iter().filter(|op| **op == name).count();
        assert_eq!(asked("BoardMoreFiles"), pages, "{total} files");
        assert_eq!(asked("pulls.get"), pulls, "{total} files");
        let marks: Vec<Option<String>> = host
            .vars
            .iter()
            .filter(|(op, _)| op == "BoardMoreFiles")
            .map(|(_, words)| words.get(1).map(|(_, mark)| mark.clone()))
            .collect();
        let want: Vec<Option<String>> = (0..pages)
            .map(|page| (page > 0).then(|| format!("F{page}")))
            .collect();
        assert_eq!(marks, want, "{total} files");
    }
}

/// GitHub lists at most 3000 files, so a change that has as many may
/// have more: it is the cut, with no page asked.
#[test]
fn a_change_of_as_many_files_as_the_site_lists_is_cut() {
    let mut host = change_of_files(3000);
    assert_eq!(
        reads_issue::change(&mut host, "7", 5000).err(),
        Some(Outcome::Unread(Unread::Cut))
    );
    assert_eq!(host.operations(), ["pulls.get"]);
}

/// A page of the files that fails in the middle fails the change with
/// its own word, and no page is asked after it.
#[test]
fn a_change_whose_files_fail_in_the_middle_is_not_answered() {
    let mut host = change_of_files(250);
    let queue = host.answers.get_mut("BoardMoreFiles").expect("the pages");
    queue[1] = Err(Outcome::Forbidden);
    assert_eq!(
        reads_issue::change(&mut host, "7", 5000).err(),
        Some(Outcome::Forbidden)
    );
    assert_eq!(
        host.operations(),
        [
            "pulls.get",
            "tickets.notes",
            "BoardMoreFiles",
            "BoardMoreFiles"
        ]
    );
}

/// The change's conversation page of one comment, moved after it was
/// written: the page's stamp stands at the eleventh of November.
fn pull_note_moved() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!([{
        "id": 901,
        "html_url": "https://github.com/acme/widget/pull/7#issuecomment-901",
        "body": "Edited.",
        "created_at": MADE,
        "updated_at": PMOVED,
        "user": { "login": "Robin", "id": 5, "type": "User" },
    }]))
    .unwrap()
}

/// The change read wires the walk too (tehas-app/tehas-plugin-github#133):
/// a conversation comment whose `updated_at` moved asks the by-number
/// document beside the page, and is served with that answer's editor and
/// stamp instead of the refusal of the departed node-id question.
#[test]
fn a_change_with_an_edited_conversation_comment_is_served_from_the_walk() {
    let mut host = Fake::default()
        .with(
            "pulls.get",
            pull_body(&[("comments", serde_json::json!(1))]),
        )
        .with("tickets.notes", pull_note_moved())
        .with_walk(
            vec![walk_node_body(
                901,
                Some(PMOVED),
                Some(walk_editor("Lee")),
                "Edited.",
            )],
            false,
            None,
        )
        .with("BoardMoreFiles", files_body(2, false))
        .with("pulls.reviews", reviews_body())
        .with("pulls.review_comments", review_notes_body())
        .with("ChangeEdits", edits_body(HEAD, "2026-11-03T11:00:00Z"));
    let change =
        reads_issue::change(&mut host, "7", 100).expect("the walk answers the edited comment");
    assert_eq!(change.comments.len(), 1);
    assert_eq!(
        change.comments[0]
            .editor
            .as_ref()
            .expect("the walk names the editor")
            .login,
        "lee",
        "the editor of the moved comment, asked at its source"
    );
    assert!(change.comments[0].edited.is_some());
    assert_eq!(
        host.operations(),
        [
            "pulls.get",
            "tickets.notes",
            "IssueCommentEdits",
            "BoardMoreFiles",
            "pulls.reviews",
            "pulls.review_comments",
            "ChangeEdits",
        ],
        "the walk is asked with the pages, before the files the question seals"
    );
}

/// The same read refuses its whole answer when the walk holds the
/// touched comment not: no comment of a change is ever served with an
/// editor left None under a touched stamp.
#[test]
fn a_change_whose_edited_comment_the_walk_holds_not_is_refused() {
    let mut host = Fake::default()
        .with(
            "pulls.get",
            pull_body(&[("comments", serde_json::json!(1))]),
        )
        .with("tickets.notes", pull_note_moved())
        .with_walk(vec![walk_node(999, None, None)], false, None);
    assert_eq!(
        reads_issue::change(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "a touched comment the walk does not hold is the change read's refusal"
    );
    assert_eq!(
        host.operations(),
        ["pulls.get", "tickets.notes", "IssueCommentEdits"],
        "the read stops at the comment it cannot answer whole"
    );
}

/// Untouched stands unasked: a whole change
/// with NOT ONE touched conversation comment sends not one request
/// more than it did before this unit — the walk asks only where a stamp
/// moved, and an untouched read stands without it.
#[test]
fn a_change_with_untouched_conversation_sends_not_one_request_more() {
    let mut host = Fake::default()
        .with(
            "pulls.get",
            pull_body(&[("comments", serde_json::json!(1))]),
        )
        .with("tickets.notes", notes_body(1, 901))
        .with("BoardMoreFiles", files_body(2, false))
        .with("pulls.reviews", reviews_body())
        .with("pulls.review_comments", review_notes_body())
        .with("ChangeEdits", edits_body(HEAD, "2026-11-03T11:00:00Z"));
    let change =
        reads_issue::change(&mut host, "7", 100).expect("the untouched conversation reads whole");
    assert_eq!(change.comments.len(), 1);
    assert!(
        change.comments[0].editor.is_none() && change.comments[0].edited.is_none(),
        "an untouched comment stands untouched, walk unasked"
    );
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
        "not one IssueCommentEdits ask where no stamp moved"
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

// The touched comments of the reads, answered by the by-number walk
// (tehas-app/tehas-plugin-github#133): each rule of the hold, each with
// its law, over the conversation read that pages its talk.

/// A stamp that passes the page's own, in its refusal shape: body and editor come from
/// two reads, and a stranger's text must never be credited to a later
/// editor. The last edit told by the walk stands later than the stamp
/// the page itself gave for that comment: the read makes both again
/// once, and a second such is no answer. The page holds the text of a
/// stranger and the walk names our bot with the later stamp.
#[test]
fn a_touched_comment_whose_last_edit_passes_its_stamp_is_made_once_more_then_no_answer() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node(901, Some(LATER), Some(walk_bot()))],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "a stranger's text is never credited to the bot the walk names at a later stamp"
    );
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "page and walk are made once more together, and no further"
    );
}

/// The same suspect answered by the one re-read, in the shape the rule
/// takes: the page reads the comment at T1 and the walk names
/// the bot's later edit of T2 — a suspect — and the re-read makes BOTH
/// again: the fresh page now carries the T2 stamp and the walk answers
/// T2 with a version carrying the fresh page's text, so the second fill
/// runs on the fresh page's own touched list and the comment is served
/// from that second pass. An honest edit between the two reads recovers.
#[test]
fn a_touched_comment_answered_by_the_reread_is_served_from_it() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_talk(vec![talk_comment(901, MADE, LATER, "octo-dev")])
        .with_walk(
            vec![walk_node(901, Some(LATER), Some(walk_bot()))],
            false,
            None,
        )
        .with_walk(
            vec![walk_node(901, Some(LATER), Some(walk_bot()))],
            false,
            None,
        );
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("the one re-read answers the suspect at the fresh page's stamp");
    assert_eq!(talk.len(), 1);
    assert_eq!(
        talk[0]
            .editor
            .as_ref()
            .expect("the second pass names the editor")
            .login,
        "tehas-bot",
        "the served words are the second pass's: the bot at the fresh page's own stamp"
    );
    assert!(talk[0].edited.is_some());
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "both reads once more, together, exactly once"
    );
}

/// The same rule, its neighbour half: a comment
/// first touched BETWEEN the two pages stands in no first list, so
/// under the first page's list it would go out with a stranger's body
/// and no editor — the second fill runs on the FRESH page's own touched
/// list, which holds the neighbour, and the second walk answers it too.
#[test]
fn a_neighbour_touched_between_the_two_pages_is_answered_by_the_second_walk() {
    let mut host = Fake::default()
        .with_talk(vec![
            talk_comment(901, MADE, MOVED, "octo-dev"),
            talk_comment(902, MADE, MADE, "ada"),
        ])
        .with_talk(vec![
            talk_comment(901, MADE, LATER, "octo-dev"),
            talk_comment(902, MADE, LATER, "ada"),
        ])
        .with_walk(
            vec![walk_node(901, Some(LATER), Some(walk_bot()))],
            false,
            None,
        )
        .with_walk(
            vec![
                walk_node(901, Some(LATER), Some(walk_bot())),
                walk_node(902, Some(LATER), Some(walk_editor("Robin"))),
            ],
            false,
            None,
        );
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("the fresh page's own list answers the neighbour too");
    assert_eq!(talk.len(), 2);
    assert_eq!(
        talk[0]
            .editor
            .as_ref()
            .expect("the second pass answers the suspect")
            .login,
        "tehas-bot"
    );
    assert_eq!(
        talk[1]
            .editor
            .as_ref()
            .expect(
                "the neighbour first touched between the pages is answered, not served nameless"
            )
            .login,
        "robin",
        "the second fill judges the fresh page's own touched list"
    );
    assert!(talk[1].edited.is_some(), "and the neighbour stands edited");
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "one walk answers the fresh list of two, and no further"
    );
}

/// The race inside one second:
/// the page reads the comment's stamp at s, our bot edited at s as
/// well, and the walk names the bot at that very stamp — the stamp
/// alone cannot tell the bot's edit from the stranger's before it. The
/// hold is the text: the newest version carries another text, so the
/// comment is a suspect, both reads are made once more, and a second
/// such mismatch is `Unread(Inconsistent)` — never the bot's name under
/// a stranger's words.
#[test]
fn a_same_second_edit_with_another_newest_text_is_no_answer() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_bot()),
                vec![walk_version(
                    Some("Not what the page holds."),
                    MOVED,
                    Some(walk_bot()),
                    false,
                )],
            )],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "a bot at the page's own stamp over a newest version of another text is a suspect twice over"
    );
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "the suspect is judged by the one re-read of both, and no further"
    );
}

/// The markers are the very thing a program trusts, so they are part of
/// the hold (tehas-app/tehas-plugin-github#133): a stranger writes an
/// approval marker into a comment, the page reads it, and our bot takes
/// it out in the very same second. The newest version then says the
/// same words without the marker and the page says them with it, and
/// the words alone cannot tell the two apart. The marker half must be
/// held too: same words, one marker more on the page, one second, is
/// `Unread(Inconsistent)` after the one re-read, and never the bot's
/// name under the stranger's marker.
#[test]
fn a_marker_the_newest_version_lacks_is_no_answer() {
    let raw = "<!-- tehas:finish issue=7 result=opened -->\nWord 901.";
    let mut page = talk_comment(901, MADE, MOVED, "octo-dev");
    page["body"] = raw.into();
    let mut host = Fake::default().with_talk(vec![page]).with_walk(
        vec![walk_node_vers(
            901,
            Some(MOVED),
            Some(walk_bot()),
            vec![
                walk_version(Some("Word 901."), MOVED, Some(walk_bot()), false),
                walk_version(Some(raw), WALK_BEFORE, Some(walk_bot()), false),
            ],
        )],
        false,
        None,
    );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "same words under the markers, one marker more on the page, the same second: never the bot"
    );
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "the suspect stands judged by the one re-read, and the bot is never named"
    );
}

/// A comment edited in the second it was made keeps its two stamps
/// equal, so the stamps cannot tell it from one never edited
/// (tehas-app/tehas-plugin-github#320). Where its text holds a marker,
/// the thing a program trusts, equal stamps are no proof: the by-number
/// document is asked. A second version names the edit and its editor; a
/// second version by another account in that one second cannot say
/// whose the words are, and the read has no answer, never the author's
/// own; no last edit and no version leaves it unedited. The fixtures
/// are composed, not recorded at GitHub.
#[test]
fn a_marked_comment_edited_in_its_own_second_is_read_as_edited() {
    let raw = "<!-- tehas:finish issue=7 result=opened -->\nWord 901.";
    let mut page = talk_comment(901, MADE, MADE, "octo-dev");
    page["body"] = raw.into();
    let walk = |editor: &str| {
        vec![walk_node_vers(
            901,
            Some(MADE),
            Some(walk_editor(editor)),
            vec![
                walk_version(Some(raw), MADE, Some(walk_editor(editor)), false),
                walk_version(
                    Some("Word 901."),
                    MADE,
                    Some(walk_editor("octo-dev")),
                    false,
                ),
            ],
        )]
    };

    let mut host =
        Fake::default()
            .with_talk(vec![page.clone()])
            .with_walk(walk("octo-dev"), false, None);
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("the walk answers the comment of equal stamps");
    assert_eq!(
        talk[0]
            .editor
            .as_ref()
            .expect("equal stamps beside a second version are an edit")
            .login,
        "octo-dev"
    );
    assert!(talk[0].edited.is_some());
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);

    let mut host =
        Fake::default()
            .with_talk(vec![page.clone()])
            .with_walk(walk("robin"), false, None);
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "another account's edit in the same second is never the author's own words"
    );

    let mut host = Fake::default().with_talk(vec![page]).with_walk(
        vec![walk_node_vers(901, None, None, Vec::new())],
        false,
        None,
    );
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("the walk answers the comment of equal stamps");
    assert!(
        talk[0].editor.is_none() && talk[0].edited.is_none(),
        "equal stamps and no other version: unedited"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// The list's order is no word to trust (the site lists the newest
/// version FIRST, `versions_of` reverses the answer to oldest first;
/// tehas-app/tehas-plugin-github#133): the newest version is the one
/// stamped at the comment's last edit, never a place in the list. The
/// same two-version history, written in the site's order and in the
/// other order, judges the same: served with the editor whose version
/// stands stamped at the last edit and carries the page's text.
#[test]
fn the_edited_history_judges_the_same_whichever_way_the_list_is_ordered() {
    let newest = walk_version(Some("Word 901."), MOVED, Some(walk_editor("Lee")), false);
    let older = walk_version(
        Some("Word 901. made first."),
        WALK_BEFORE,
        Some(walk_editor("Lee")),
        false,
    );
    for order in [
        vec![newest.clone(), older.clone()],
        vec![older.clone(), newest.clone()],
    ] {
        let mut host = Fake::default()
            .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
            .with_walk(
                vec![walk_node_vers(
                    901,
                    Some(MOVED),
                    Some(walk_editor("Lee")),
                    order,
                )],
                false,
                None,
            );
        let talk = reads_issue::conversation(&mut host, "7", 100)
            .expect("the stamp judges the history, not the order of the list");
        assert_eq!(
            talk[0]
                .editor
                .as_ref()
                .expect("the version stamped at the last edit names the editor")
                .login,
            "lee"
        );
        assert!(talk[0].edited.is_some());
        assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
    }
}

/// A single version stamped at the last second must name the account
/// the comment's own edit names, as the shapes of more than one do
/// (tehas-app/tehas-plugin-github#133): a version that names another
/// account than the comment is words that disagree with themselves,
/// whatever text they carry. One version, another name: no answer, and
/// no name goes out under it.
#[test]
fn a_single_version_that_names_another_account_is_no_answer() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_editor("Lee")),
                vec![walk_version(
                    Some("Word 901."),
                    MOVED,
                    Some(walk_editor("Ada")),
                    false,
                )],
            )],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "one version at the last second naming another account is no answer, though its text is the page's own"
    );
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "the suspect is judged by the one re-read of both, and no further"
    );
}

/// Two edits of one second (tehas-app/tehas-plugin-github#133): where
/// the versions stand stamped at the comment's last edit and name one
/// account together, the page's own words among their texts answer for
/// that account: the editor is served and no second read is made.
#[test]
fn two_versions_at_the_last_second_of_one_editor_answer_the_page() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_editor("Lee")),
                vec![
                    walk_version(
                        Some("Word 901. redone."),
                        MOVED,
                        Some(walk_editor("Lee")),
                        false,
                    ),
                    walk_version(Some("Word 901."), MOVED, Some(walk_editor("Lee")), false),
                ],
            )],
            false,
            None,
        );
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("two versions of one editor hold the page's words");
    assert_eq!(
        talk[0]
            .editor
            .as_ref()
            .expect("the versions of the second name the editor together")
            .login,
        "lee"
    );
    assert!(talk[0].edited.is_some());
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// Two versions stamped at the last second naming two accounts answer
/// for neither (tehas-app/tehas-plugin-github#133): which text the
/// page carries cannot tell which hand wrote it, so the editor counts
/// only where all of them name one account. The comment is a suspect,
/// judged once more by the re-read of page and walk, and a second such
/// disagreement is `Unread(Inconsistent)`.
#[test]
fn two_versions_at_the_last_second_of_two_editors_answer_none() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_editor("Lee")),
                vec![
                    walk_version(Some("Word 901."), MOVED, Some(walk_editor("Ada")), false),
                    walk_version(
                        Some("Word 901. redone."),
                        MOVED,
                        Some(walk_editor("Lee")),
                        false,
                    ),
                ],
            )],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "two accounts at one second name no editor, whatever text the page carries"
    );
    assert_eq!(
        host.operations(),
        [
            "tickets.notes",
            "IssueCommentEdits",
            "tickets.notes",
            "IssueCommentEdits",
        ],
        "the suspect is judged by the one re-read of both, and no further"
    );
}

/// Versions that stand nowhere near the last edit answer nothing
/// (tehas-app/tehas-plugin-github#133): with no version stamped at the
/// comment's last second there is no newest version and no editor to
/// name, so the shape is refused outright — not served on the strength
/// of the stamp, not left silent, and a page word matching an older
/// version's text is no answer either.
#[test]
fn no_version_stamped_at_the_last_edit_answers_no_editor() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_editor("Lee")),
                vec![
                    walk_version(
                        Some("Word 901."),
                        WALK_BEFORE,
                        Some(walk_editor("Lee")),
                        false,
                    ),
                    walk_version(
                        Some("Word 901. made first."),
                        WALK_BEFORE,
                        Some(walk_editor("Lee")),
                        false,
                    ),
                ],
            )],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "no version at the last second is no answer: the read refuses, not a silent None"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// A newest version that is deleted answers no editor: the comment is
/// refused, and with it the read (the whole reads) or that id alone
/// (the by-id read) — never served on the strength of the stamp
/// (tehas-app/tehas-plugin-github#133).
#[test]
fn a_touched_comment_whose_newest_version_is_deleted_is_refused() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_bot()),
                vec![walk_version(
                    Some("Word 901."),
                    MOVED,
                    Some(walk_bot()),
                    true,
                )],
            )],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "a deleted newest version is no answer: the read refuses, not a silent None"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// The same for the newest version that names no body: a wordless
/// version answers no editor either, and the refusal stands
/// (tehas-app/tehas-plugin-github#133).
#[test]
fn a_touched_comment_whose_newest_version_names_no_text_is_refused() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(
            vec![walk_node_vers(
                901,
                Some(MOVED),
                Some(walk_editor("Lee")),
                vec![walk_version(None, MOVED, Some(walk_editor("Lee")), false)],
            )],
            false,
            None,
        );
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "a newest version with no body is no answer either"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// The nodes of the walk page are
/// judged for the ids it asked alone, so a ghost editor — an edit time
/// with no editor, the shape of a deleted account's note — on a comment
/// the read did NOT ask means nothing: the asked comment is served. The
/// asked ghost is told as the site's account for nobody, beside these
/// (`comments_by_id_answers_a_touched_id_whose_edit_names_no_editor_with_the_ghost`).
#[test]
fn a_ghost_editor_on_an_unasked_comment_of_the_walk_page_means_nothing() {
    let mut host = Fake::default()
        .with_talk(vec![
            talk_comment(901, MADE, MOVED, "octo-dev"),
            talk_comment(902, MADE, MADE, "ada"),
        ])
        .with_walk(
            vec![
                walk_node(901, Some(MOVED), Some(walk_editor("Lee"))),
                walk_node(902, Some(MOVED), None),
            ],
            false,
            None,
        );
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("a ghost on a comment the read did not ask stops nothing");
    assert_eq!(talk.len(), 2);
    assert_eq!(
        talk[0]
            .editor
            .as_ref()
            .expect("the asked comment stands served")
            .login,
        "lee"
    );
    assert!(
        talk[1].editor.is_none() && talk[1].edited.is_none(),
        "the untouched comment of the page stands untouched, ghost or no ghost beside it"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// A fault of the site at the
/// walk passes as it came — it is the site's word, not a refusal that
/// looks lasting. The walk answers with the site's unreadable page and
/// the read fails with THAT outcome, never `Refused(Unsupported)`.
#[test]
fn a_failing_walk_ask_passes_its_own_word_to_the_read() {
    let mut host = Fake::default().with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")]);
    host.answer("IssueCommentEdits", Err(Outcome::Unread(Unread::Malformed)));
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Unread(Unread::Malformed)),
        "the site's own word stands: a fault of the walk is passed on, not turned into a refusal"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// A comment the page calls touched and the walk
/// gives with no last edit is unedited — the stamp moves for other
/// reasons too — both words None, and the read stands.
#[test]
fn a_touched_comment_the_walk_gives_unedited_is_served_without_editor_or_stamp() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(vec![walk_node(901, None, None)], false, None);
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("a stamp without an edit is no refusal");
    assert_eq!(talk.len(), 1);
    assert!(
        talk[0].editor.is_none() && talk[0].edited.is_none(),
        "unedited: both words None, and None means unedited in the port"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// The fake of the talk of one moved comment, with these walk nodes.
fn moved_walk(nodes: Vec<serde_json::Value>) -> Fake {
    Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(nodes, false, None)
}

/// The walk's nodes for a note the site's deleted account edited.
fn ghost_nodes(id: u64, at: &str, body: &str) -> Vec<serde_json::Value> {
    let v = walk_version(Some(body), at, None, false);
    vec![walk_node_vers(id, Some(at), None, vec![v])]
}

/// One node of the moved comment 901 of Lee, these versions, newest first.
fn lee_vers(vers: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    let who = walk_editor("Lee");
    vec![walk_node_vers(901, Some(MOVED), Some(who), vers)]
}

/// One of Lee's versions at `at`, standing, carrying `diff`.
fn lee_ver(diff: &str, at: &str) -> serde_json::Value {
    walk_version(Some(diff), at, Some(walk_editor("Lee")), false)
}

/// The login of the editor the read served for the comment `n`.
fn talk_login(talk: &[wit::Comment], n: usize) -> String {
    let editor = talk[n].editor.as_ref().expect("the walk names the editor");
    editor.login.clone()
}

fn refused<T: std::fmt::Debug>(got: Result<T, Outcome>) {
    assert_eq!(got.err(), Some(Outcome::Refused(Refusal::Unsupported)));
}

/// The suspect made once more with the page, and a second such is no answer.
fn suspect_twice(nodes: Vec<serde_json::Value>) {
    let mut host = moved_walk(nodes);
    inconsistent(reads_issue::conversation(&mut host, "7", 100));
    assert_eq!(host.operations(), SUSPECT_OPS);
}

/// The operations of the suspect judged by the one re-read.
const SUSPECT_OPS: [&str; 4] = [
    "tickets.notes",
    "IssueCommentEdits",
    "tickets.notes",
    "IssueCommentEdits",
];

/// An edit with no editor named is a deleted account's note, told as
/// made by the site's account for nobody; the read goes on, and a
/// marker inside such a comment counts for nothing (#293).
/// The ghost is of no id, of no known kind, and never our own account.
#[test]
fn an_edit_with_no_editor_named_answers_the_site_account_for_nobody() {
    let raw = "<!-- tehas:finish issue=7 result=opened -->\nWord 901.";
    let mut page = talk_comment(901, MADE, MOVED, "octo-dev");
    page["body"] = raw.into();
    let nodes = ghost_nodes(901, MOVED, raw);
    let mut host = Fake::default()
        .with_talk(vec![page])
        .with_walk(nodes, false, None);
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("a note whose editor is gone answers the ghost, and the read goes on");
    assert_eq!(talk_login(&talk, 0), "ghost");
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
    let ghost = talk[0].editor.as_ref().expect("the ghost names the note");
    assert_eq!(ghost.id, None, "the ghost carries no id");
    assert_eq!(ghost.kind, wit_out::AccountKind::Unknown);
    assert_ne!(ghost.login, "tehas-bot", "never our own account");
}

/// Words that disagree with themselves twice over are no answer: no
/// last edit beside versions, and one second none of whose versions is
/// the page's text; each ends `Unread(Inconsistent)` (#293, #133).
#[test]
fn a_suspect_answer_twice_over_is_no_answer() {
    let v = walk_version(Some("Word 901."), MOVED, Some(walk_editor("Lee")), false);
    suspect_twice(vec![walk_node_vers(901, None, None, vec![v])]);
    suspect_twice(lee_vers(vec![
        lee_ver("Another word.", MOVED),
        lee_ver("Yet another.", MOVED),
    ]));
}

/// Carriage returns drop on both sides of the hold: the version's
/// carriage returns still hold (#133).
#[test]
fn carriage_returns_that_differ_between_the_version_and_the_page_still_hold() {
    let mut host = moved_walk(lee_vers(vec![
        lee_ver("Word 901.\r", MOVED),
        lee_ver("Word 901. first.", WALK_BEFORE),
    ]));
    let talk = reads_issue::conversation(&mut host, "7", 100).expect("the words still hold");
    assert_eq!(talk_login(&talk, 0), "lee");
}

/// A deleted version beside a live one at the last second is judged by the live one (#293).
#[test]
fn a_deleted_version_beside_a_live_one_at_the_last_second_is_judged_by_the_live_one() {
    let mut host = moved_walk(lee_vers(vec![
        lee_ver("Word 901.", MOVED),
        walk_version(Some("Word 901. gone."), MOVED, None, true),
    ]));
    let talk = reads_issue::conversation(&mut host, "7", 100).expect("the live one judges");
    assert_eq!(talk_login(&talk, 0), "lee");
}

/// A refusal shape on the second read of the suspect refuses the read (#133).
#[test]
fn a_refusal_shape_on_the_second_read_refuses() {
    let second = lee_vers(vec![
        lee_ver("Word 901.", WALK_BEFORE),
        lee_ver("first words", WALK_BEFORE),
    ]);
    let mut host = moved_walk(vec![walk_node(901, Some(LATER), Some(walk_bot()))])
        .with_walk(second, false, None);
    refused(reads_issue::conversation(&mut host, "7", 100));
    assert_eq!(host.operations().len(), 4);
}

/// The blueprint read: its touched comment asks the walk and answers the editor (#133).
#[test]
fn the_blueprint_read_answers_the_editor_of_an_edited_comment() {
    let talk = json("comments-7-touched.json");
    let body = talk[0]["body"].as_str().expect("its body").to_string();
    let node = walk_node_body(2501240001, Some(MOVED), Some(walk_editor("Lee")), &body);
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7-touched.json"))
        .with_walk(vec![node], false, None);
    let b = reads_issue::blueprint(&mut host, "7", &wit::Depth::All)
        .expect("the blueprint answers its edited comment");
    let c = &b.comments.items[0];
    assert_eq!(c.editor.as_ref().expect("editor").login, "lee");
    assert_eq!(host.operations().len(), 3);
}

/// Over the conversation, whole-read: a
/// touched comment the walk holds not is the read's refusal, with the
/// pages walked to their end and no silent None among the comments.
#[test]
fn a_touched_comment_the_walk_holds_not_refuses_the_conversation() {
    let mut host = Fake::default()
        .with_talk(vec![talk_comment(901, MADE, MOVED, "octo-dev")])
        .with_walk(vec![walk_node(999, None, None)], false, None);
    assert_eq!(
        reads_issue::conversation(&mut host, "7", 100).err(),
        Some(Outcome::Refused(Refusal::Unsupported)),
        "the walk comes back without the id and the read refuses it whole"
    );
    assert_eq!(host.operations(), ["tickets.notes", "IssueCommentEdits"]);
}

/// The newest comments tail of a long issue costs
/// its pages and no more. The walk asks from the start of the list, and
/// stops as soon as every touched id asked for stands answered — the
/// site saying more pages follow does not draw a third ask.
#[test]
fn the_edits_walk_asks_from_the_start_and_stops_at_the_last_touched_id() {
    let mut host = Fake::default()
        .with_talk(vec![
            talk_comment(
                901,
                "2026-11-20T10:00:00Z",
                "2026-11-20T11:00:00Z",
                "octo-dev",
            ),
            talk_comment(
                905,
                "2026-11-20T10:05:00Z",
                "2026-11-20T11:05:00Z",
                "octo-dev",
            ),
        ])
        .with_walk(
            vec![walk_node(
                901,
                Some("2026-11-20T11:00:00Z"),
                Some(walk_editor("Lee")),
            )],
            true,
            Some("c1"),
        )
        .with_walk(
            vec![walk_node(
                905,
                Some("2026-11-20T11:05:00Z"),
                Some(walk_editor("Robin")),
            )],
            true,
            Some("c2"),
        );
    let talk = reads_issue::conversation(&mut host, "7", 100)
        .expect("both touched ids stand answered in two pages");
    assert_eq!(talk.len(), 2);
    assert_eq!(
        talk[0]
            .editor
            .as_ref()
            .expect("the first page answered the first id")
            .login,
        "lee"
    );
    assert_eq!(
        talk[1]
            .editor
            .as_ref()
            .expect("the second page answered the second id")
            .login,
        "robin"
    );
    let walks: Vec<&Vec<(String, String)>> = host
        .vars
        .iter()
        .filter(|(op, _)| op == "IssueCommentEdits")
        .map(|(_, vars)| vars)
        .collect();
    assert_eq!(
        walks.len(),
        2,
        "the walk stops as soon as every touched id stands found, though the site said more follow"
    );
    assert_eq!(
        *walks[0],
        vec![("number".to_string(), "7".to_string())],
        "the walk asks from the start of the list, not from the tail"
    );
    assert_eq!(
        *walks[1],
        vec![
            ("number".to_string(), "7".to_string()),
            ("cursor".to_string(), "c1".to_string()),
        ],
        "the next page carries the mark the last page gave"
    );
}

/// An issue with no touched comment sends not one
/// request more than before the walk — the count of the call sees no
/// edits ask at all.
#[test]
fn an_untouched_read_asks_not_one_edits_walk() {
    // Texts with no marker: a marker is asked whatever its stamps
    // (tehas-app/tehas-plugin-github#320).
    let mut plain = json("comments-7.json");
    plain[0]["body"] = "Opened the change.".into();
    plain[1]["body"] = "Copied from the other plan.".into();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", plain.to_string().into_bytes());
    reads_issue::comments(&mut host, "7", 100).expect("the untouched page reads");
    assert!(
        !host.operations().contains(&"IssueCommentEdits"),
        "no touched comment, no walk: {:?}",
        host.operations()
    );
    let mut host = Fake::default().with("tickets.notes", notes_body(2, 901));
    reads_issue::conversation(&mut host, "7", 100).expect("the untouched talk reads");
    assert!(
        !host.operations().contains(&"IssueCommentEdits"),
        "no touched comment, no walk: {:?}",
        host.operations()
    );
    // The walk stands unoffered here: were it asked, the host's refusal
    // of a route it does not hold would fall into the read's answer.
    let mut host = Fake::default().with_talk(vec![talk_comment(901, MADE, MADE, "octo-dev")]);
    reads_issue::conversation(&mut host, "7", 100).expect("an untouched talk never asks the walk");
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
        r#"{{"data":{{"repository":{{"databaseId":7001,"issue":{{"number":{n},"parent":null,"closes":{{"nodes":[]}},"issueDependenciesSummary":{{"blockedBy":0}},"blockedBy":{{"totalCount":0,"nodes":[]}},"subIssuesSummary":{{"total":0,"completed":0}},"subIssues":{{"totalCount":0,"pageInfo":{{"hasNextPage":false}},"nodes":[]}},"mentions":{{"totalCount":0,"pageInfo":{{"hasNextPage":false}},"nodes":[]}}}}}}}}}}"#
    )
    .into_bytes()
}

/// The work item judges the issue's 404 as the ticket does, answers
/// none of what the queue page does not read, and holds the question's
/// answer to the number asked: a repository the site holds not is
/// `Forbidden` with the read refused; an `IssueFirstCounted` of another number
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
        .with("IssueFirstCounted", beside_body(21));
    assert_eq!(
        reads_issue::work_item(&mut fake, &key).unwrap_err(),
        Outcome::Unread(Unread::Inconsistent),
        "the question answered another issue"
    );
    assert_eq!(fake.operations(), ["issues.get", "IssueFirstCounted"]);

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
        .with("IssueFirstCounted", beside_body(7));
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
        .with("IssueFirstCounted", beside_body(20));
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
        .with("IssueFirstCounted", beside_body(20));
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
        .with("IssueFirstCounted", beside_body(20));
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
        .with("IssueFirstCounted", beside_body(7));
    let item = reads_issue::work_item(&mut host, &wit::TicketKey::Number("7".to_string()))
        .expect("the item");
    assert_eq!(
        standing(&item.ticket.digest),
        format!("{:?}", Some(wit_out::Relation::Collaborator))
    );
}

/// The real-table law of the blueprint walk: every send of a touched
/// comment page stands under the entry that serves the blueprint,
/// judged against the generated table. The pages of the talk and the
/// editors' walk carry only words the table lets the component give,
/// each of the kind the table names, and no word of the instance or
/// of the call leaves with them (tehas-app/tehas-plugin-github#305).
#[test]
fn the_blueprint_walk_sends_only_words_of_the_table() {
    let body = json("comments-7-touched.json")[0]["body"]
        .as_str()
        .expect("the touched comment names its body")
        .to_string();
    let mut host = Fake::default()
        .with("issues.get", recorded("issues-get-7.json"))
        .with("tickets.notes", recorded("comments-7-touched.json"))
        .with_walk(
            vec![walk_node_body(
                2501240001,
                Some(MOVED),
                Some(walk_editor("Lee")),
                &body,
            )],
            false,
            None,
        );
    reads_issue::comments(&mut host, "7", 100).expect("the page is served whole");
    assert_eq!(
        host.operations(),
        ["issues.get", "tickets.notes", "IssueCommentEdits"],
        "the walk asks its three questions"
    );
    let table = real_table::table();
    for (at, (operation, arguments, query)) in host.asked.iter().enumerate() {
        let send = real_table::Send {
            arguments,
            query,
            variables: &host.vars[at].1,
        };
        real_table::judge(&table, "blueprints.several", operation, &send).unwrap_or_else(|why| {
            panic!("the blueprint walk falls the table law on {operation}: {why}")
        });
    }
}

/// The real-table law over the whole change read: every send of the
/// read stands under the entry that serves the change, judged against
/// the generated table: the pull read, the notes read, the reviews,
/// the comments, the board's files and the editors' question
/// (tehas-app/tehas-plugin-github#305). The board's files carry the
/// change's own number, the adapter word the route demands of the
/// component; only a cursor of a walk's first page may stand unwritten,
/// and no other adapter word of a route may. As a red record this law
/// falls the moment that number leaves the files ask.
#[test]
fn the_change_read_sends_only_words_of_the_table() {
    let mut host = Fake::default()
        .with("pulls.get", pull_body(&[]))
        .with("tickets.notes", notes_body(2, 901))
        .with("BoardMoreFiles", files_body(2, false))
        .with("pulls.reviews", reviews_body())
        .with("pulls.review_comments", review_notes_body())
        .with("ChangeEdits", edits_body(HEAD, "2026-11-03T11:00:00Z"));
    reads_issue::change(&mut host, "7", 100).expect("the change reads whole");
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
        "the six questions of the whole read, the last the editors'"
    );
    let table = real_table::table();
    for (at, (operation, arguments, query)) in host.asked.iter().enumerate() {
        let send = real_table::Send {
            arguments,
            query,
            variables: &host.vars[at].1,
        };
        real_table::judge(&table, "code-host.change", operation, &send).unwrap_or_else(|why| {
            panic!("the change read falls the table law on {operation}: {why}")
        });
    }
}
