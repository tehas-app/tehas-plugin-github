//! The recorded transport: a fake of `transport::Transport` that plays the
//! host. It takes the world's `Outbound`, fills the route's template with
//! the call's values and its own configured owner and repo, joins the
//! query, and answers with the recording of that request under
//! `tests/recorded`. A request no recording holds fails the test. It
//! never reaches a network.
//!
//! A graphql request is keyed by the body the host sends once it fills
//! the persisted operation's variables, never by the adapter's body; the
//! law names the port call in flight with [`Recorded::in_flight`]. The
//! key form is written once, in `tests/replay/README.md`, The key.
//!
//! The exchanges it knows are data, `tests/replay/exchanges.json`. A
//! recording is in one of two forms. `body` is GitHub's answer body as it
//! was taken on success, which is a 200 with no header kept. `http` is the
//! whole answer as it was taken: the status line, the headers and, after
//! the blank line, the body; it is named by the request's path and query
//! (see [`key`]), and a write's also by its method and body
//! ([`write_key`]). The http form holds any status: a write's 201, and a
//! 404 or a 422 as the site answered it.
//!
//! A write is keyed as a read is, and by its body besides: the JSON the
//! host sends, compared as JSON, which the exchange names as `body`
//! (a rest exchange's `body` is its payload; a graphql exchange's is the
//! filled body the host sends). The host fills each path value and joins
//! the query as it does on the road: a path value percent-encoded as one
//! segment, a mark's slash and space inside it, the last text segment
//! of a file's path or a ref in its folders, and the query in the form
//! encoding (see [`Recorded::sent`]).

// Two crates include this file, the replay law and the component's own
// unit laws, and each uses a part of it.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use github_adapter::bindings::tehas::adapter::outcome::Sent;
use github_adapter::routes::{self, Call};
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use serde_json::{Map, Value};

/// The form of one recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The body alone, of a 200.
    Body,
    /// The whole answer: status line, headers, blank line, body.
    Http,
}

/// The `Outbound` an exchange must build, field by field.
#[derive(Clone, Debug)]
pub struct Want {
    pub origin: String,
    pub method: String,
    pub path: String,
    pub args: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
}

/// One exchange: the instance it runs in, the operation and the words of
/// its call, the `Outbound` the core must build for it, the request the
/// host sends for that, and the recording that answers it. A graphql
/// exchange also names the words of the port call in flight the host
/// fills the operation's variables from (`filled`), the body the host
/// sends, its key (`body`), and the sha256 of the document's text.
#[derive(Clone, Debug)]
pub struct Exchange {
    pub owner: String,
    pub repo: String,
    pub operation: String,
    arguments: Vec<(String, String)>,
    query: Vec<(String, String)>,
    /// The `adapter` words the component gives this request: the marks
    /// and numbers it speaks itself, which the host holds to the route
    /// and sends as the request gave them.
    adapter_words: Vec<(String, String)>,
    pub outbound: Want,
    pub sent_path: String,
    pub sent_query: String,
    pub recording: String,
    pub form: Form,
    pub graphql: Option<Graphql>,
    /// The payload of a write, as the host sends it: none for a read and
    /// for a graphql exchange.
    pub payload: Option<Value>,
    /// Whether the book marks the exchange as booked for the factory's
    /// port laws alone (`"laws": "factory"`): no unit law of the
    /// component asks it, and the replay law replays it all the same.
    pub factory: bool,
}

/// What a graphql exchange adds: the port call's words, the filled body
/// the host sends (its `operationName` and `variables`), and the sha256
/// of the persisted document's text.
#[derive(Clone, Debug)]
pub struct Graphql {
    pub filled: Value,
    pub body: Value,
    pub query_sha256: String,
}

impl Exchange {
    /// The call the core builds the request from: the caller's words
    /// only, never the host's owner and repo.
    pub fn call(&self) -> Call {
        Call {
            arguments: self.arguments.clone(),
            query: self.query.clone(),
            variables: self.adapter_words.clone(),
            body: self.payload.as_ref().map(keyed),
            trigger: None,
        }
    }

    /// The `adapter` words of the row, as the host reads them from the
    /// request body.
    pub fn words(&self) -> Map<String, Value> {
        self.adapter_words
            .iter()
            .map(|(name, word)| (name.clone(), Value::String(word.clone())))
            .collect()
    }
}

/// Where the recordings are.
pub fn recorded_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/recorded")
}

/// The text field `name` of `v`.
fn text(v: &Value, name: &str) -> String {
    v[name]
        .as_str()
        .unwrap_or_else(|| panic!("{name}: not text in {v}"))
        .to_string()
}

/// A list of pairs of text, `[["k", "v"], ...]`, in its order.
fn pairs(v: &Value, what: &str) -> Vec<(String, String)> {
    v.as_array()
        .unwrap_or_else(|| panic!("{what}: not a list"))
        .iter()
        .map(|p| match p.as_array().map(Vec::as_slice) {
            Some([k, v]) => match (k.as_str(), v.as_str()) {
                (Some(k), Some(v)) => (k.to_string(), v.to_string()),
                _ => panic!("{what}: {p} is not a pair of text"),
            },
            _ => panic!("{what}: {p} is not a pair"),
        })
        .collect()
}

/// One exchange row of `tests/replay/exchanges.json`, read whole: an
/// exchange of the `exchanges` list or one half of a redirect chain.
fn row(x: &Value) -> Exchange {
    let out = &x["outbound"];
    let sent = &x["sent"];
    // A graphql exchange is the one of `/graphql`; its `body` is the
    // filled body the host sends. Any other exchange's `body` is the
    // payload of a write.
    let graphql = text(out, "path") == "/graphql";
    Exchange {
        owner: text(&x["instance"], "owner"),
        repo: text(&x["instance"], "repo"),
        operation: text(x, "operation"),
        arguments: pairs(&x["arguments"], "arguments"),
        query: pairs(&x["query"], "query"),
        adapter_words: x
            .get("variables")
            .map(|v| pairs(v, "variables"))
            .unwrap_or_default(),
        outbound: Want {
            origin: text(out, "origin"),
            method: text(out, "method"),
            path: text(out, "path"),
            args: pairs(&out["args"], "outbound.args"),
            query: pairs(&out["query"], "outbound.query"),
        },
        sent_path: text(sent, "path"),
        sent_query: text(sent, "query"),
        recording: text(x, "recording"),
        form: match text(x, "form").as_str() {
            "body" => Form::Body,
            "http" => Form::Http,
            other => panic!("{other}: no such form"),
        },
        graphql: x.get("body").filter(|_| graphql).map(|body| Graphql {
            filled: x["filled"].clone(),
            body: body.clone(),
            query_sha256: text(x, "query_sha256"),
        }),
        payload: x.get("body").filter(|_| !graphql).cloned(),
        factory: match x.get("laws").map(|l| l.as_str()) {
            None => false,
            Some(Some("factory")) => true,
            Some(other) => panic!("{other:?}: no laws the book names"),
        },
    }
}

/// The exchanges of `tests/replay/exchanges.json`, in order.
pub fn exchanges() -> Vec<Exchange> {
    exchanges_file()["exchanges"]
        .as_array()
        .expect("an exchanges list")
        .iter()
        .map(row)
        .collect()
}

/// The whole of `tests/replay/exchanges.json`.
fn exchanges_file() -> Value {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/replay/exchanges.json");
    serde_json::from_str(
        &std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display())),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", at.display()))
}

/// One recorded redirect: what the call is named for, the port method
/// that makes it, the request the component builds, and the store
/// request the host follows the redirect with. Both halves are exchange
/// rows; the chain replays first to its `first` recording (a 302) and
/// then to its `follow` recording (the stored bytes).
#[derive(Clone, Debug)]
pub struct RedirectChain {
    pub name: String,
    pub method: String,
    pub first: Exchange,
    pub follow: Exchange,
}

/// The chains of the `redirects` array of `tests/replay/exchanges.json`,
/// in order: the three downloads the site hands on to a signed store
/// address (tehas-app/tehas-factory#5526).
pub fn redirect_chains() -> Vec<RedirectChain> {
    exchanges_file()["redirects"]
        .as_array()
        .expect("a redirects list")
        .iter()
        .map(|c| RedirectChain {
            name: text(c, "name"),
            method: text(c, "method"),
            first: row(&c["first"]),
            follow: row(&c["follow"]),
        })
        .collect()
}

/// The committed methods map: each entry's operations, as the host's
/// gate lists the routes one calling method may reach.
pub fn method_entries() -> BTreeMap<String, BTreeSet<String>> {
    let v: Value =
        serde_json::from_str(include_str!("../../src/routes.json")).expect("the mapping reads");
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

/// The committed mapping, as the component compiles it in.
pub fn mapping() -> routes::Mapping {
    routes::parse(include_str!("../../src/routes.json")).expect("the committed mapping reads")
}

/// The JSON kind a document declares a variable as: the text after its
/// `$name:` up to the next `,` or `)` of the operation's head, a list
/// when it opens with `[`.
fn declared(operation: &str, variable: &str) -> String {
    let doc = github_adapter::corpus::document(operation)
        .unwrap_or_else(|| panic!("{operation}: no persisted operation"));
    let head = doc.text.split_once('{').map_or("", |(h, _)| h);
    let at = head
        .find(&format!("${variable}:"))
        .unwrap_or_else(|| panic!("{operation} declares no ${variable}"));
    let rest = &head[at + variable.len() + 2..];
    let end = rest
        .char_indices()
        .scan(0i32, |depth, (i, c)| {
            match c {
                '[' => *depth += 1,
                ']' => *depth -= 1,
                _ => {}
            }
            Some((i, c, *depth))
        })
        .find(|(_, c, depth)| *depth == 0 && (*c == ',' || *c == ')'))
        .map_or(rest.len(), |(i, _, _)| i);
    rest[..end].trim().to_string()
}

/// Whether `value` is of the JSON kind a document's `ty` names: null for
/// any type but one that ends in `!`, an array for a list, a number for
/// an `Int`, a boolean for a `Boolean`, a string for every other.
fn of_type(value: &Value, ty: &str) -> bool {
    if value.is_null() {
        return !ty.ends_with('!');
    }
    let ty = ty.trim_end_matches('!');
    if let Some(inner) = ty.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
        return value
            .as_array()
            .is_some_and(|items| items.iter().all(|v| !v.is_null() && of_type(v, inner)));
    }
    match ty {
        "Int" => value.is_u64(),
        "Boolean" => value.is_boolean(),
        _ => value.is_string(),
    }
}

/// The word of the port call a value of `filled` carries: text as it
/// is, a number or a boolean as its JSON text. Any other value is no
/// word of a call and fails the test.
fn word(value: &Value, what: &str) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => panic!("{what} = {other}: no word of the port call"),
    }
}

/// Whether `word` is a value of the route's base word `ty`, as the
/// host's gate holds a typed argument before it fills it: a `number` of
/// at most ten digits, a `bigid` of at most twenty, a `bool` true or
/// false, a `text(N)` of at most N bytes and no control character, and
/// every other word some text with no control character.
fn typed(word: &str, ty: &str) -> bool {
    let digits =
        |max: usize| (1..=max).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_digit());
    let plain = !word.chars().any(char::is_control);
    match ty {
        "number" => digits(10),
        "bigid" => digits(20),
        "bool" => word == "true" || word == "false",
        _ => match ty
            .strip_prefix("text(")
            .and_then(|n| n.strip_suffix(')'))
            .and_then(|n| n.parse::<usize>().ok())
        {
            Some(max) => word.len() <= max && plain,
            None => !word.is_empty() && plain,
        },
    }
}

/// One typed word as the host fills it in the body it sends: a JSON
/// number for a `number`, a JSON boolean for a `bool`, and a JSON string
/// for every other word, whatever the document declares.
fn filled_word(word: &str, ty: &str, what: &str) -> Value {
    assert!(typed(word, ty), "{what} = {word:?} is no {ty}");
    match ty {
        "number" => Value::from(
            word.parse::<u64>()
                .unwrap_or_else(|e| panic!("{what} = {word:?}: {e}")),
        ),
        "bool" => Value::Bool(word == "true"),
        _ => Value::String(word.to_string()),
    }
}

/// The value the host fills a variable with from the route's `ty`, as
/// its `operation_body` does: null where the port call gives none, a
/// list of filled words for `list(..)`, else one filled word. The
/// document's type plays no part: a route whose `ty` disagrees with its
/// document sends the value the document does not declare.
fn fill(ty: &str, value: &Value, what: &str) -> Value {
    if value.is_null() {
        return Value::Null;
    }
    let bare = ty.strip_suffix('?').unwrap_or(ty);
    match bare.strip_prefix("list(").and_then(|r| r.strip_suffix(')')) {
        Some(item) => Value::Array(
            value
                .as_array()
                .unwrap_or_else(|| panic!("{what} = {value}: a {ty} is a list of words"))
                .iter()
                .map(|v| filled_word(&word(v, what), item, what))
                .collect(),
        ),
        None => filled_word(&word(value, what), bare, what),
    }
}

/// How the host fills an optional `argument` variable the port call
/// gives no value. Before tehas-app/tehas-factory#5729 it sent a null,
/// which GitHub reads as a filter of its own (a null milestone is "no
/// milestone"); from that change on it leaves the variable out. The
/// book keeps rows of both forms, because the factory's laws run
/// against hosts on either side of that change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostForm {
    /// An optional argument with no value goes out as null.
    Null,
    /// An optional argument with no value is left out of the variables.
    LeftOut,
}

impl Exchange {
    /// The host form this graphql exchange was sent in: `LeftOut` where
    /// its body leaves out a variable of its route, else `Null` (a body
    /// with no argument the call left empty is the same in both forms).
    pub fn host_form(&self, m: &routes::Mapping) -> HostForm {
        let Some(g) = &self.graphql else {
            return HostForm::Null;
        };
        let route = m
            .route(&self.operation)
            .unwrap_or_else(|| panic!("{}: no route", self.operation));
        let sent = g.body["variables"].as_object();
        if route
            .variables
            .iter()
            .any(|v| !sent.is_some_and(|o| o.contains_key(&v.name)))
        {
            HostForm::LeftOut
        } else {
            HostForm::Null
        }
    }
}

/// The body the host sends for `operation` in the instance `owner`/`repo`
/// with the port call's words `filled`, on the committed mapping
/// ([`host_body_in`]).
pub fn host_body(owner: &str, repo: &str, operation: &str, filled: &Value) -> Value {
    host_body_in(&mapping(), owner, repo, operation, filled)
}

/// The body the host sends for `operation` in the instance `owner`/`repo`
/// with the port call's words `filled`, under the routes of `m`: the
/// operation's name and every variable of its route, `owner` and `name`
/// from the instance and every other from `filled`, a variable the call
/// does not fill null. Each value is filled from the route's `ty`, as
/// the host fills it, and then held to the type the document declares:
/// a word that is no variable of the route, a word not of its route's
/// `ty`, a filled value the document does not declare (a route whose
/// `ty` disagrees with its document), or a variable the document
/// requires left null fails the test. The document's text is the host's
/// and is not part of the key.
pub fn host_body_in(
    m: &routes::Mapping,
    owner: &str,
    repo: &str,
    operation: &str,
    filled: &Value,
) -> Value {
    host_body_words(m, owner, repo, operation, filled, &Map::new())
}

/// As [`host_body_in`], with the words the component gave its request:
/// the mirror of the host's fill (its `dist::read_adapter`,
/// console/adapter/src/host/table.rs at
/// tehas-app/tehas-factory@26425dc4720a55227defc1c94be01fa2849c7a24),
/// which takes every `adapter` variable from the plugin's own body —
/// a word the plugin does not give stands null — and every `argument`
/// variable from the port call in flight. The key of an exchange is the
/// body the host sends after this fill, so a walked page is a row of
/// its own by the cursor the component spoke.
pub fn host_body_words(
    m: &routes::Mapping,
    owner: &str,
    repo: &str,
    operation: &str,
    filled: &Value,
    adapter: &Map<String, Value>,
) -> Value {
    host_body_words_in(HostForm::Null, m, owner, repo, operation, filled, adapter)
}

/// As [`host_body_words`], by the host of `form`: under
/// [`HostForm::LeftOut`] an `argument` variable the port call gives no
/// value is left out of the variables, not filled null.
pub fn host_body_words_in(
    form: HostForm,
    m: &routes::Mapping,
    owner: &str,
    repo: &str,
    operation: &str,
    filled: &Value,
    adapter: &Map<String, Value>,
) -> Value {
    let route = m
        .route(operation)
        .unwrap_or_else(|| panic!("{operation}: no route"));
    let given = filled
        .as_object()
        .unwrap_or_else(|| panic!("{operation}: the port call's words are not an object"));
    // The port call in flight may carry words of other reads of the
    // same read (the board's states and head ride every question of
    // the open changes read); the host fills only the route's own
    // argument variables and leaves the rest of the call's words
    // unused. A word the component speaks is held to the route where
    // it is asked, not here.
    let mut variables = Map::new();
    for v in &route.variables {
        let value = match (v.source.as_str(), v.name.as_str()) {
            ("instance", "owner") => Value::String(owner.to_string()),
            ("instance", "name") => Value::String(repo.to_string()),
            ("instance", other) => panic!("{operation}: {other} is no instance word"),
            ("adapter", _) => match adapter.get(&v.name) {
                Some(word) => fill(&v.ty, word, &v.name),
                None => Value::Null,
            },
            _ => fill(&v.ty, given.get(&v.name).unwrap_or(&Value::Null), &v.name),
        };
        let ty = declared(operation, &v.name);
        let left_out = form == HostForm::LeftOut && v.source == "argument" && value.is_null();
        assert!(
            of_type(&value, &ty),
            "{operation}: the route's ty {} fills ${} = {value}, not a {ty}",
            v.ty,
            v.name
        );
        if left_out {
            continue;
        }
        variables.insert(v.name.clone(), value);
    }
    serde_json::json!({ "operationName": operation, "variables": variables })
}

/// The section of `tests/replay/NOT_SERVED.md` that names the graphql
/// requests of the plugin's own laws no recording answers.
pub const LAW_REQUESTS: &str = "## Requests of the plugin's laws no recording answers";

/// The graphql requests the plugin's own laws make that no recording of
/// the document's shape answers, as the rows of [`LAW_REQUESTS`] name
/// them: each row's subject is the instance and the filled body the
/// host sends, each in backquotes, `` `owner/repo` `{...}` ``, then the
/// laws that ask it. The recorded host answers such a request as the
/// site not reached, and fails the law on any other request no exchange
/// holds.
pub fn not_served_requests() -> Vec<(String, String, Value)> {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/replay/NOT_SERVED.md");
    let text = std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    let Some((_, section)) = text.split_once(LAW_REQUESTS) else {
        return Vec::new();
    };
    let section = section.split("\n## ").next().unwrap_or_default();
    section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let quoted: Vec<&str> = l.split('`').skip(1).step_by(2).collect();
            let (Some(instance), Some(body)) = (quoted.first(), quoted.get(1)) else {
                panic!("{l:?}: no instance and body");
            };
            let (owner, repo) = instance
                .split_once('/')
                .unwrap_or_else(|| panic!("{instance}: no owner/repo"));
            let body: Value = serde_json::from_str(body).unwrap_or_else(|e| panic!("{body}: {e}"));
            (owner.to_string(), repo.to_string(), body)
        })
        .collect()
}

/// The section of `tests/replay/NOT_SERVED.md` that names the filters
/// and asks of served reads the component refuses.
pub const REFUSED_ASKS: &str = "## Filters and asks of served reads the component refuses";

/// The rows of [`REFUSED_ASKS`]: each a subject and its issue.
pub fn refused_ask_rows() -> Vec<(String, String)> {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/replay/NOT_SERVED.md");
    let text = std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    let Some((_, section)) = text.split_once(REFUSED_ASKS) else {
        return Vec::new();
    };
    let section = section.split("\n## ").next().unwrap_or_default();
    section
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| subject ") && !l.starts_with("| ---"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
            match cells.as_slice() {
                [subject, _, issue] => (subject.to_string(), issue.to_string()),
                _ => panic!("{l:?} is not a row"),
            }
        })
        .collect()
}

/// The adapter's body of a graphql request, held to the one form the
/// host's gate takes: exactly `{"operation": <name>, "variables": {...}}`
/// of plain values — the operation's name and the `adapter` words this
/// component speaks ([`host_body_words`], the mirror of the host's
/// fill); no document text, no payload of its own. Any other body fails
/// the test.
fn adapter_request(body: &[u8]) -> (String, Map<String, Value>) {
    let given: Value = serde_json::from_slice(body).expect("the adapter's body is JSON");
    let name = given["operation"]
        .as_str()
        .unwrap_or_else(|| panic!("{given}: names no operation"))
        .to_string();
    let variables = given["variables"]
        .as_object()
        .unwrap_or_else(|| panic!("{given}: no variables of the adapter"))
        .clone();
    assert_eq!(
        given
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect::<Vec<_>>()),
        Some(vec!["operation", "variables"]),
        "the adapter's body is not the one the gate takes"
    );
    for value in variables.values() {
        assert!(
            value.is_string(),
            "the adapter's body is not the one the gate takes: {given}"
        );
    }
    (name, variables)
}

/// The bytes a filled body is keyed by: the JSON written with its keys in
/// order, so two bodies equal as JSON are one key.
fn keyed(body: &Value) -> Vec<u8> {
    serde_json::to_vec(body).expect("a body writes")
}

/// The name a whole recording was taken under: the request's path and
/// query, without the leading slash, each byte that is not an ASCII
/// letter or digit an underscore.
pub fn key(path: &str, query: &str) -> String {
    let whole = if query.is_empty() {
        path.trim_start_matches('/').to_string()
    } else {
        format!("{}?{query}", path.trim_start_matches('/'))
    };
    whole
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// The name a whole recording of a write was taken under: its method,
/// the [`key`] of its path and query, and the first twelve hex digits of
/// the sha256 of its body as the host sends it, keyed as JSON, so two
/// writes of one path are two recordings.
pub fn write_key(method: &str, path: &str, query: &str, body: &Value) -> String {
    let sum = tehas_core::sum::sha256_hex(&keyed(body));
    format!("{method}_{}_{}", key(path, query), &sum[..12])
}

/// The answer a recording holds, read straight from its file.
pub fn answer_of(recording: &str, form: Form) -> Answer {
    let at = recorded_root().join(recording);
    let bytes = std::fs::read(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    match form {
        Form::Body => Answer {
            status: 200,
            headers: Vec::new(),
            body: bytes,
        },
        Form::Http => {
            let split = bytes
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .unwrap_or_else(|| panic!("{recording}: no blank line after the headers"));
            let head = std::str::from_utf8(&bytes[..split])
                .unwrap_or_else(|e| panic!("{recording}: the head is not text: {e}"));
            let mut lines = head.split("\r\n");
            let status = lines
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| panic!("{recording}: no status line"));
            let headers = lines
                .map(|l| {
                    let (name, value) = l
                        .split_once(':')
                        .unwrap_or_else(|| panic!("{recording}: {l:?} is not a header"));
                    (name.trim().to_ascii_lowercase(), value.trim().to_string())
                })
                .collect();
            Answer {
                status,
                headers,
                body: bytes[split + 4..].to_vec(),
            }
        }
    }
}

/// `value` percent-encoded as one segment, as the host's `segment_of`
/// speaks it (console/adapter-api/src/http/rules.rs): every byte but
/// the unreserved ones of RFC 3986 in its percent form. A value the host
/// refuses to fill, empty, `.` or `..`, or holding a `/`, a `%` or a
/// control character, fails the test.
fn segment(value: &str, what: &str) -> String {
    assert!(
        !value.is_empty()
            && value != "."
            && value != ".."
            && !value.contains(['/', '%'])
            && !value.chars().any(char::is_control),
        "{what} = {value:?}: a value the host never fills"
    );
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// `value` as the host fills it into the path, by the variable's source
/// and type and its place in the template (the host's `fill`): a mark's
/// slash speaks its percent form inside the one segment, the last
/// segment of an adapter's text and of a ref the call intends stands in
/// its folders, each part one segment, and every other value is one
/// segment.
fn path_value(value: &str, source: &str, ty: &str, last: bool, what: &str) -> String {
    let folders = last
        && ((source == "adapter" && ty.starts_with("text("))
            || (source == "intent" && ty == "ref"));
    if folders {
        value
            .split('/')
            .map(|part| segment(part, what))
            .collect::<Vec<_>>()
            .join("/")
    } else if source == "adapter" && ty == "label" {
        value
            .split('/')
            .map(|part| segment(part, what))
            .collect::<Vec<_>>()
            .join("%2F")
    } else {
        segment(value, what)
    }
}

/// `value` in the form encoding the host joins a query with (the `url`
/// crate's `form_urlencoded`): letters, digits and `*-._` as they are,
/// a space a `+`, every other byte in its percent form. An empty value,
/// or one with a control character, fails the test: the recordings
/// never sent one.
fn query_value(value: &str, what: &str) -> String {
    assert!(
        !value.is_empty() && !value.chars().any(char::is_control),
        "{what} = {value:?}: a value the recordings never sent"
    );
    value
        .bytes()
        .map(|b| match b {
            b' ' => "+".to_string(),
            b if b.is_ascii_alphanumeric() || b"*-._".contains(&b) => (b as char).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// A value the fake fills in as it is: the recordings' requests hold no
/// byte that needs encoding, and a value that would is not one of them.
fn plain(value: &str, what: &str) -> String {
    assert!(
        !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)),
        "{what} = {value:?}: a value the recordings never sent"
    );
    value.to_string()
}

/// What identifies a request to the recordings: the origin id, the
/// method, the filled path, the joined query and the body.
type Asked = (String, String, String, String, Option<Vec<u8>>);

/// The fake host of one instance: its owner and repo, each known request
/// and the recording that answers it, the words of the port call in
/// flight, and the recordings and graphql keys asked so far.
pub struct Recorded {
    owner: String,
    repo: String,
    mapping: routes::Mapping,
    known: BTreeMap<Asked, (String, Form)>,
    flight: Value,
    form: HostForm,
    asked: Vec<String>,
    keys: Vec<(String, String, Value)>,
    not_served: Vec<(String, String, Value)>,
    unanswered: Vec<(String, String, Value)>,
}

impl Recorded {
    /// The host of `owner`/`repo`, knowing the exchanges of that instance
    /// among `exchanges` and nothing else.
    pub fn new(owner: &str, repo: &str, exchanges: &[Exchange]) -> Recorded {
        Recorded::with_mapping(owner, repo, exchanges, mapping())
    }

    /// The host of `owner`/`repo` as [`Recorded::new`], filling a graphql
    /// route's variables from the routes of `mapping` rather than the
    /// committed ones.
    pub fn with_mapping(
        owner: &str,
        repo: &str,
        exchanges: &[Exchange],
        mapping: routes::Mapping,
    ) -> Recorded {
        let mut known = BTreeMap::new();
        for x in exchanges
            .iter()
            .filter(|x| x.owner == owner && x.repo == repo)
        {
            let ask = (
                x.outbound.origin.clone(),
                x.outbound.method.clone(),
                x.sent_path.clone(),
                x.sent_query.clone(),
                x.graphql
                    .as_ref()
                    .map(|g| keyed(&g.body))
                    .or_else(|| x.payload.as_ref().map(keyed)),
            );
            if let Some((other, _)) = known.insert(ask, (x.recording.clone(), x.form)) {
                panic!("{} and {other} answer the same request", x.recording);
            }
        }
        Recorded {
            owner: owner.to_string(),
            repo: repo.to_string(),
            mapping,
            known,
            flight: Value::Object(Map::new()),
            form: HostForm::Null,
            asked: Vec::new(),
            keys: Vec::new(),
            not_served: not_served_requests()
                .into_iter()
                .filter(|(o, r, _)| o == owner && r == repo)
                .collect(),
            unanswered: Vec::new(),
        }
    }

    /// The words of the port call in flight, which the host fills a
    /// graphql route's argument variables from: an object of each
    /// variable's value, a variable left out filled null.
    pub fn in_flight(&mut self, filled: Value) {
        self.flight = filled;
    }

    /// The graphql requests answered so far, each as its instance and its
    /// filled body.
    pub fn graphql_asked(&self) -> &[(String, String, Value)] {
        &self.keys
    }

    /// The graphql requests asked so far that no exchange holds and a row
    /// of `tests/replay/NOT_SERVED.md` names, each as its instance and
    /// its filled body: each was answered as the site not reached.
    pub fn graphql_not_served(&self) -> &[(String, String, Value)] {
        &self.unanswered
    }

    /// The owner this host fills in.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The repo this host fills in.
    pub fn repo(&self) -> &str {
        &self.repo
    }

    /// The request the host sends for `request`: the template with each
    /// variable filled, `owner` and `repo` (or the store rows' `name`)
    /// from the instance where the route's variable is the instance's,
    /// and the rest from the call's values, each encoded as the host
    /// fills it ([`path_value`]); and the query pairs joined in order,
    /// each in the form encoding ([`query_value`]). A template no route
    /// of the mapping names, a variable no one fills, or a value the
    /// template does not hold, fails the test.
    pub fn sent(&self, request: &Outbound) -> (String, String) {
        let route = self
            .mapping
            .routes
            .iter()
            .find(|r| {
                r.origin == request.origin
                    && r.method.as_deref().unwrap_or("GET") == request.method
                    && r.path.as_deref() == Some(request.path.as_str())
            })
            .unwrap_or_else(|| {
                panic!(
                    "no route names {} {} {}",
                    request.method, request.origin, request.path
                )
            });
        let parts: Vec<&str> = request.path.split('/').collect();
        let mut used = 0;
        let path = parts
            .iter()
            .enumerate()
            .map(|(at, part)| {
                let Some(name) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) else {
                    return part.to_string();
                };
                let var = route
                    .variables
                    .iter()
                    .find(|v| v.name == name)
                    .unwrap_or_else(|| panic!("{{{name}}} of {} names no variable", request.path));
                match (var.source.as_str(), name) {
                    ("instance", "owner") => self.owner.clone(),
                    // The folder word the store rows carry for the
                    // project: the wit record keeps host words out of
                    // the args, so the fake fills it as `repo`.
                    ("instance", "repo" | "name") => self.repo.clone(),
                    ("instance", other) => panic!("{other} is no instance word"),
                    (source, _) => {
                        let (_, value) = request
                            .args
                            .iter()
                            .find(|(k, _)| k == name)
                            .unwrap_or_else(|| {
                                panic!("{{{name}}} of {} is not filled", request.path)
                            });
                        used += 1;
                        path_value(value, source, &var.ty, at + 1 == parts.len(), name)
                    }
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        assert_eq!(
            used,
            request.args.len(),
            "{}: a value fills no variable of the template",
            request.path
        );
        let query = request
            .query
            .iter()
            .map(|(k, v)| format!("{}={}", query_value(k, "a query key"), query_value(v, k)))
            .collect::<Vec<_>>()
            .join("&");
        (path, query)
    }

    /// This host as the host of `form` fills a graphql route's
    /// variables ([`host_body_words_in`]); a new host is of
    /// [`HostForm::Null`].
    pub fn in_form(mut self, form: HostForm) -> Recorded {
        self.form = form;
        self
    }

    /// The form this host fills a graphql route's variables in.
    pub fn form(&self) -> HostForm {
        self.form
    }

    /// The recordings requests have asked for so far, in order.
    pub fn asked(&self) -> &[String] {
        &self.asked
    }

    /// The recordings no request has asked for yet, in order.
    pub fn unasked(&self) -> Vec<String> {
        self.known
            .values()
            .map(|(r, _)| r.clone())
            .filter(|r| !self.asked.contains(r))
            .collect()
    }
}

impl Transport for Recorded {
    /// The recorded answer of `request`, whatever its status; a request
    /// no recording holds fails the test. A graphql request is keyed by
    /// the body the host sends for it ([`host_body`]), a write by its
    /// payload as JSON, and a read sends no body.
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        let (path, query) = self.sent(request);
        let filled = match (&request.body, request.path.as_str()) {
            (Some(body), "/graphql") => {
                let (operation, words) = adapter_request(body);
                let route = self
                    .mapping
                    .route(&operation)
                    .unwrap_or_else(|| panic!("{operation}: no route"));
                for name in words.keys() {
                    assert!(
                        route
                            .variables
                            .iter()
                            .any(|v| &v.name == name && v.source == "adapter"),
                        "{operation}: {name} is no word of the adapter: the component gave it"
                    );
                }
                Some(host_body_words_in(
                    self.form,
                    &self.mapping,
                    &self.owner,
                    &self.repo,
                    &operation,
                    &self.flight,
                    &words,
                ))
            }
            (body, _) => {
                assert!(
                    body.is_none() || request.method != "GET",
                    "{}: a read sends no body",
                    request.path
                );
                None
            }
        };
        let payload: Option<Value> =
            match (&filled, &request.body) {
                (None, Some(body)) => Some(serde_json::from_slice(body).unwrap_or_else(|e| {
                    panic!("{}: a write's body is not JSON: {e}", request.path)
                })),
                _ => None,
            };
        let ask = (
            request.origin.clone(),
            request.method.clone(),
            path,
            query,
            filled.as_ref().or(payload.as_ref()).map(keyed),
        );
        let Some((recording, form)) = self.known.get(&ask).cloned() else {
            if let Some(body) = &filled {
                let named = (self.owner.clone(), self.repo.clone(), body.clone());
                if self.not_served.contains(&named) {
                    self.unanswered.push(named);
                    return Err(Error::Unavailable(Sent::No));
                }
            }
            let (origin, method, path, query, _) = ask;
            let query = if query.is_empty() {
                String::new()
            } else {
                format!("?{query}")
            };
            let body = filled
                .or(payload)
                .map_or(String::new(), |b| format!(" {b}"));
            panic!(
                "no recording of {method} {origin} {path}{query}{body}, \
                 and no row of tests/replay/NOT_SERVED.md names it"
            );
        };
        if let Some(body) = filled {
            self.keys
                .push((self.owner.clone(), self.repo.clone(), body));
        }
        self.asked.push(recording.clone());
        Ok(answer_of(&recording, form))
    }
}

// ------------------------------------------- following a recorded redirect
//
// The mirror of the host's `redirect` at tehas-app/tehas-factory#5526
// (console/adapter-api/src/http.rs, with rules.rs), the head of
// tehas-app/tehas-factory#5526: a hop onto an origin that carries no
// credential may hold a query its route does not list, alone on a sink
// route of credential none that fits by path, never on the first
// request, the query at most 8 KiB with each key once and no value
// holding a control character. Every other hop keeps the old rule, the
// query whole on the route's listed keys.

/// The most one redirect's carried query may be, in bytes, as the host
/// bounds a store's signed download address.
const SIGNED_QUERY: usize = 8 << 10;

/// The variable a template segment names, as the host reads it.
fn variable(segment: &str) -> Option<&str> {
    let name = segment.strip_prefix('{')?.strip_suffix('}')?;
    let ok = !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    ok.then_some(name)
}

/// Whether `a` and `b`, a template and a filled path, can name one
/// path: as many segments and each pair equal in any case, or one of the
/// two a variable and the other not empty. The host's `overlap`.
fn overlaps(a: &str, b: &str) -> bool {
    let (a, b) = (segments(a), segments(b));
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(x, y)| match (variable(x), variable(y)) {
                (None, None) => x.eq_ignore_ascii_case(y),
                _ => !x.is_empty() && !y.is_empty(),
            })
}

/// The segments of `path` split on `/`, a trailing empty one dropped
/// but the root's, as the host counts them.
fn segments(path: &str) -> Vec<&str> {
    let mut s: Vec<&str> = path.split('/').collect();
    if s.len() > 2 && s.last() == Some(&"") {
        s.pop();
    }
    s
}

/// Whether `path` keeps the 10.3 rules the host keeps a hop to: whole
/// printable, no `?`, `#` or `\`, no `//` and no `.` or `..` segment.
/// The recordings hold no percent at all; one is a refusal here.
fn path_keeps_the_rules(path: &str) -> bool {
    !path.is_empty()
        && path.starts_with('/')
        && !path.contains('%')
        && path.bytes().all(|b| (b'!'..=b'~').contains(&b))
        && !path.contains(['?', '#', '\\'])
        && !path.contains("//")
        && !path.split('/').any(|s| s == "." || s == "..")
}

/// Whether a row of the entry, carrying a credential of `origin` and
/// `method` other than none, could name `path`: the host refuses the
/// carried query outright where one does, as a signed address never
/// rides where a person, an App or a taken credential has a row.
fn credential_row_names(origin: &str, method: &str, path: &str) -> bool {
    let manifest: Value =
        serde_json::from_str(include_str!("../../tehas-plugin.json")).expect("the manifest reads");
    let rows = manifest["adapter"]["reach"]["exact"]
        .as_array()
        .expect("the reach rows");
    let given = path
        .split('/')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    rows.iter().any(|r| {
        r["origin"].as_str() == Some(origin)
            && r["method"].as_str() == Some(method)
            && r["credential"].as_str() != Some("none")
            && {
                let template = r["path"].as_str().unwrap_or_default();
                let t = template
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>();
                t.len() == given.len()
                    && t.iter()
                        .zip(&given)
                        .all(|(t, g)| variable(t).is_some() || t == g)
            }
    })
}

/// The host's answer to a redirect of a download, `answer`, followed by
/// the rule of tehas-app/tehas-factory#5526: the location must be
/// `https` on a granted origin of no credential, its path keep the
/// rules and be named by a `GET` route the calling method lists, and
/// one of those routes must fit the path with the fill's rules (literal
/// segments equal, instance segments the words of the instance, adapter
/// segments of their type) and hold the query: whole on its listed keys
/// as ever, or, on this one case of a sink of credential none, carried
/// as a store's signed address, bounded and plain. The request that
/// goes out is rebuilt from the location: the route's template, the
/// adapter's words in template order, the query pairs in order, no
/// header and no body. A refusal says why.
pub fn follow(
    m: &routes::Mapping,
    entries: &BTreeMap<String, BTreeSet<String>>,
    method: &str,
    owner: &str,
    repo: &str,
    answer: &Answer,
) -> Result<Outbound, String> {
    let location = &answer
        .headers
        .iter()
        .find(|(name, _)| name == "location")
        .ok_or("the answer carries no location")?
        .1;
    let rest = location
        .strip_prefix("https://")
        .ok_or_else(|| format!("{location}: a hop leaves https"))?;
    if rest.contains('#') {
        return Err(format!("{location}: a location holds a fragment"));
    }
    let (authority, rest) = rest
        .split_once('/')
        .ok_or_else(|| format!("{location}: a location holds no path"))?;
    if authority.is_empty() || authority.contains('@') || authority.contains(':') {
        return Err(format!(
            "{location}: a hop carries a user, a port or no host"
        ));
    }
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (format!("/{path}"), Some(query)),
        None => (format!("/{rest}"), None),
    };
    let origin = m
        .origins
        .iter()
        .find(|o| o.host == *authority)
        .ok_or_else(|| format!("{authority}: the grant holds no origin there"))?;
    if !path_keeps_the_rules(&path) {
        return Err(format!("{path}: a hop breaks the path rules"));
    }
    let query: Vec<(String, String)> = match query {
        None | Some("") => Vec::new(),
        Some(q) => {
            if q.contains('%') {
                return Err("a hop carries an encoded query byte".to_string());
            }
            q.split('&')
                .map(|pair| {
                    let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
                    (plain(k, "a query key"), plain(v, k))
                })
                .collect()
        }
    };
    let joined = query
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    // Each key once, the host's hold of every carried query.
    for (n, (k, _)) in query.iter().enumerate() {
        if query[..n].iter().any(|(j, _)| j == k) {
            return Err(format!("{k}: a hop carries a key twice"));
        }
    }
    // The one case a hop may carry keys its route does not list (tehas-
    // app/tehas-factory#5526): a sink of credential none, read only,
    // onto an origin that carries none, never the first request, with
    // no row of the entry carrying a credential of this origin and
    // method naming the path.
    let carried_origin = origin.credential == "none";
    let carried = carried_origin
        && joined.len() <= SIGNED_QUERY
        && !credential_row_names(&origin.id, "GET", &path);
    let ops = entries
        .get(method)
        .ok_or_else(|| format!("{method}: the table lists no such method"))?;
    let mut candidates: Vec<&routes::Route> = Vec::new();
    for r in &m.routes {
        if !ops.contains(&r.operation)
            || r.origin != origin.id
            || r.method.as_deref() != Some("GET")
        {
            continue;
        }
        let Some(template) = r.path.as_deref() else {
            continue;
        };
        if overlaps(template, &path) {
            candidates.push(r);
        }
    }
    if candidates.is_empty() {
        return Err(format!(
            "no {method} route the method lists names {path} on {}",
            origin.id
        ));
    }
    let class = candidates[0].kind;
    if !candidates.iter().all(|r| r.kind == class) {
        return Err("two routes of the path differ in kind".to_string());
    }
    let filled = candidates
        .iter()
        .find(|r| {
            let template = r.path.as_deref().unwrap_or_default();
            if !fits(template, r, &path, owner, repo) {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            let unlisted = query
                .iter()
                .any(|(k, _)| !r.keys.iter().any(|(q, _)| q == k));
            if unlisted {
                // The carried case alone: a sink of credential none, the
                // listed keys kept of their types, every key once and
                // the whole query bounded.
                carried
                    && class == routes::Kind::Sink
                    && r.credential == "none"
                    && r.keys.iter().all(|(k, ty)| {
                        query
                            .iter()
                            .filter(|(q, _)| q == k)
                            .all(|(_, v)| routes::check_value(ty, v).is_ok())
                    })
            } else {
                // The old rule: every key the route's, typed once each.
                query.iter().all(|(k, v)| {
                    r.keys
                        .iter()
                        .find(|(q, _)| q == k)
                        .is_some_and(|(_, ty)| routes::check_value(ty, v).is_ok())
                })
            }
        })
        .ok_or_else(|| format!("no {method} route names {path} and holds its query"))?;
    let template = filled
        .path
        .as_deref()
        .expect("a listed route holds its path");
    let mut args: Vec<(String, String)> = Vec::new();
    for (segment, value) in template.split('/').zip(path.split('/')) {
        if let Some(name) = variable(segment) {
            if filled
                .variables
                .iter()
                .any(|v| v.name == name && v.source == "adapter")
            {
                args.push((name.to_string(), value.to_string()));
            }
        }
    }
    Ok(Outbound {
        origin: origin.id.clone(),
        method: "GET".to_string(),
        path: template.to_string(),
        args,
        query,
        headers: Vec::new(),
        body: None,
    })
}

/// The headers the host sends a download with, `request` being the
/// request the component built for a sink: the mirror of the host's
/// `request_sink` at tehas-app/tehas-factory#5557
/// (console/adapter/src/host.rs). The host finds the sink row of the
/// table that names the request's origin, method and template, drops
/// any `accept` the request wore and sends the row's own `accept`; the
/// gate keeps those headers on every redirect hop of the download
/// (console/adapter-api/src/http.rs), so the store hop leaves with the
/// same `accept`. None where no sink row names the request: the host
/// refuses it before its first byte.
pub fn sink_headers(m: &routes::Mapping, request: &Outbound) -> Option<Vec<(String, String)>> {
    let row = m.routes.iter().find(|r| {
        r.kind == routes::Kind::Sink
            && r.origin == request.origin
            && r.method.as_deref() == Some(request.method.as_str())
            && r.path.as_deref() == Some(request.path.as_str())
    })?;
    let accept = row.accept.clone().filter(|a| !a.is_empty())?;
    let mut headers: Vec<(String, String)> = request
        .headers
        .iter()
        .filter(|(k, _)| !k.eq_ignore_ascii_case("accept"))
        .cloned()
        .collect();
    headers.push(("accept".to_string(), accept));
    Some(headers)
}

/// Whether the filled `path` is one the route could fill: as many
/// segments, each literal one equal in any case, each variable's
/// segment the host's word where the host fills it and of its type
/// where the adapter does. The host's `fits`.
fn fits(template: &str, route: &routes::Route, path: &str, owner: &str, repo: &str) -> bool {
    let t: Vec<&str> = template.split('/').collect();
    let p: Vec<&str> = path.split('/').collect();
    if t.len() != p.len() {
        return false;
    }
    t.iter().zip(&p).all(|(t, p)| {
        let Some(name) = variable(t) else {
            return t.eq_ignore_ascii_case(p);
        };
        match route
            .variables
            .iter()
            .find(|v| v.name == name)
            .map(|v| (v.source.as_str(), &v.ty))
        {
            Some(("instance", _)) => {
                if name == "owner" {
                    *p == owner
                } else {
                    *p == repo
                }
            }
            Some(("adapter", ty)) => routes::check_value(ty, p).is_ok(),
            _ => false,
        }
    })
}
