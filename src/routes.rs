//! `routes.json`, the port mapping and the route table (#3326, part P2):
//! the one owner (R1) of how the ports map onto the supplier, per the
//! spec's route format (10.1), versioned by its `"mapping"` number. The
//! first mapping covers what the built-in supports today: the rest
//! routes read out of the adapter's own call sites, the graphql routes
//! naming every document of the corpus by its operation name (10.10: a
//! call site without a route, or a route naming a document the corpus
//! lacks, is the check's to refuse), and the sink routes for the release
//! file's download on the two download hosts. It maps nothing for the
//! writes 2.1 does not ship: an unlisted call is `Refused(Unsupported)`.
//!
//! The file is never hand-written: it carries the factory's bytes
//! unchanged, and the manifest test pins their sha256. No command writes
//! or checks it yet, on either side. Each entry names
//! the words the spec uses: operation, kind, method, path template,
//! origin and pools, the typed value of every key, and the `when` of a
//! conditional write's second step. The host fills `{owner}` and
//! `{repo}` from the instance; the adapter never names them, and the
//! composites (`head`, the search string) are the host's to build.

use serde::{Deserialize, Serialize};

/// The mapping number of this file. A mapping is never edited in place:
/// a new one is a new number, and a component built for one runs only
/// under it (10.1).
pub const MAPPING: u32 = 1;

/// The four hosts the adapter reaches today, in the manifest's words:
/// the API behind the factory's credential, the web host behind a
/// person's, and the two download hosts behind none.
pub const ORIGINS: [(&str, &str, &str); 4] = [
    ("api", "api.github.com", "factory"),
    ("web", "github.com", "person"),
    ("objects", "objects.githubusercontent.com", "none"),
    ("assets", "release-assets.githubusercontent.com", "none"),
];

/// The pool words of the ports.
pub const POOLS: [&str; 4] = ["calls", "priced", "search", "writes"];

/// One origin of the mapping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub id: String,
    pub host: String,
    pub credential: String,
}

/// What a route carries: the supplier's API family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Rest,
    Graphql,
    Sink,
}

/// The follow-up a conditional write answers: the operation it follows
/// and the status that refusal came with (10.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct When {
    pub after: String,
    pub status: u16,
}

/// One variable of a document, or one key of a rest call: its name, its
/// typed value, and who fills it — `instance` for the words the host
/// fills from the instance, `argument` for the caller's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    pub ty: String,
    pub source: String,
}

/// One route of the mapping: the operation it answers, its kind, method
/// and path template, the origin it rides, the query keys it lists with
/// their types, the pools its budget draws on, and whose credential it
/// carries. A sink names what it accepts, the size it expects and the
/// caller's limit; a conditional write names its `when`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Route {
    pub operation: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub origin: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<(String, String)>,
    pub pools: Vec<String>,
    pub credential: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<Variable>,
}

/// The whole mapping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapping {
    pub mapping: u32,
    pub origins: Vec<Origin>,
    pub routes: Vec<Route>,
}

impl Mapping {
    /// The route of one operation.
    pub fn route(&self, operation: &str) -> Option<&Route> {
        self.routes.iter().find(|r| r.operation == operation)
    }

    /// A query key of `operation` is listed, or refused before it reaches
    /// the supplier (10.1: an unlisted key is refused).
    pub fn check_query_key(&self, operation: &str, key: &str) -> Result<(), String> {
        let route = self
            .route(operation)
            .ok_or_else(|| format!("{operation} names no route of the mapping"))?;
        if route.keys.iter().any(|(k, _)| k == key) {
            Ok(())
        } else {
            Err(format!("the query key {key} is not listed for {operation}"))
        }
    }
}

// ------------------------------------------------------------------ rest

/// One rest route of the first mapping: its operation, method, template,
/// origin, pools and the query keys it lists, each with its typed value.
fn rest(
    operation: &str,
    method: &str,
    path: &str,
    origin: &str,
    pools: &[&str],
    keys: &[(&str, &str)],
    when: Option<When>,
) -> Route {
    Route {
        operation: operation.into(),
        kind: Kind::Rest,
        method: Some(method.into()),
        path: Some(path.into()),
        origin: origin.into(),
        keys: keys
            .iter()
            .map(|(k, ty)| (k.to_string(), ty.to_string()))
            .collect(),
        pools: pools.iter().map(|p| p.to_string()).collect(),
        credential: credential_of(origin),
        accept: None,
        expect_size: None,
        limit: None,
        when,
        variables: vec![
            Variable {
                name: "owner".into(),
                ty: "text(100)".into(),
                source: "instance".into(),
            },
            Variable {
                name: "repo".into(),
                ty: "text(100)".into(),
                source: "instance".into(),
            },
        ],
    }
}

/// The credential one origin carries, from the origin table alone.
fn credential_of(origin: &str) -> String {
    ORIGINS
        .iter()
        .find(|(id, _, _)| *id == origin)
        .map_or_else(|| "none".into(), |(_, _, c)| (*c).into())
}

/// The rest routes of the first mapping, read out of the adapter's own
/// call sites: the ticket's notes and the code host's releases read, and
/// the two label writes — the update conditional on the create's 422, a
/// second write of the same call and a write the cap counts (10.1, 10.3).
fn rest_routes() -> Vec<Route> {
    let mut all = vec![
        rest(
            "tickets.notes",
            "GET",
            "/repos/{owner}/{repo}/issues/{number}/comments",
            "api",
            &["calls"],
            &[("per_page", "number"), ("page", "number")],
            None,
        ),
        rest(
            "code_host.releases",
            "GET",
            "/repos/{owner}/{repo}/releases",
            "api",
            &["calls"],
            &[("per_page", "number"), ("page", "number")],
            None,
        ),
        rest(
            "labels.create",
            "POST",
            "/repos/{owner}/{repo}/labels",
            "api",
            &["writes"],
            &[],
            None,
        ),
        rest(
            "labels.update",
            "PATCH",
            "/repos/{owner}/{repo}/labels/{name}",
            "api",
            &["writes"],
            &[],
            Some(When {
                after: "labels.create".into(),
                status: 422,
            }),
        ),
    ];
    // The number and the label segment of those two fill from arguments
    // the caller gives, so they name their own variables too.
    for r in &mut all {
        if r.path.as_deref().is_some_and(|p| p.contains("{number}")) {
            r.variables.push(Variable {
                name: "number".into(),
                ty: "number".into(),
                source: "argument".into(),
            });
        }
        if r.path.as_deref().is_some_and(|p| p.contains("{name}")) {
            r.variables.push(Variable {
                name: "name".into(),
                ty: "label".into(),
                source: "argument".into(),
            });
        }
    }
    all
}

/// The sink routes: one release file's bytes, on the two hosts GitHub
// sends a download to. No credential rides them; the answer is the file.
fn sink_routes() -> Vec<Route> {
    let mut all = Vec::new();
    for (operation, origin, path) in [
        ("code_host.download", "objects", "/objects/{name}"),
        ("code_host.release_download", "assets", "/assets/{name}"),
    ] {
        all.push(Route {
            operation: operation.into(),
            kind: Kind::Sink,
            method: Some("GET".into()),
            path: Some(path.into()),
            origin: origin.into(),
            keys: Vec::new(),
            pools: vec!["calls".into()],
            credential: credential_of(origin),
            accept: Some("application/octet-stream".into()),
            expect_size: Some("1073741824".into()),
            limit: Some("1073741824".into()),
            when: None,
            variables: vec![Variable {
                name: "name".into(),
                ty: "text(255)".into(),
                source: "argument".into(),
            }],
        });
    }
    all
}

// --------------------------------------------------------------- graphql

/// The typed word a GraphQL declaration names, in the spec's words:
/// number, bigid, datetime, text(max), and text(32) for the enum names
/// the corpus orders by. `head` and `search` are absent on purpose: the
/// host builds those composites, never the adapter.
fn typed(decl: &str) -> &'static str {
    let base = decl.trim().trim_end_matches('!').trim();
    let base = base.strip_prefix('[').unwrap_or(base);
    let base = base.trim_end_matches('!').trim_end_matches(']').trim();
    let base = base.trim_end_matches('!');
    match base {
        "Int" => "number",
        "ID" => "bigid",
        "DateTime" => "datetime",
        "String" => "text(255)",
        "Boolean" => "text(5)",
        _ => "text(32)",
    }
}

/// The variables a document declares: the words between the parentheses
/// after the operation name, each `$name: Type` a name and a typed value.
/// The host fills `owner` and `repo` from the instance; the caller gives
/// the rest.
fn declared(text: &str) -> Vec<Variable> {
    let Some(open) = text.find('(') else {
        return Vec::new();
    };
    let Some(close) = text[open..].find(')') else {
        return Vec::new();
    };
    text[open + 1..open + close]
        .split(',')
        .filter_map(|part| {
            let part = part.trim();
            let (name, decl) = part.split_once(':')?;
            let name = name.trim().strip_prefix('$')?;
            let good = name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            good.then(|| Variable {
                name: name.to_string(),
                ty: typed(decl).into(),
                source: if name == "owner" || name == "repo" {
                    "instance".into()
                } else {
                    "argument".into()
                },
            })
        })
        .collect()
}

/// The graphql routes: every document of the corpus, by its operation
/// name, POSTed to the API's `/graphql`. The three question operations
/// of the search pool draw on the search budget; the rest on calls.
fn graphql_routes() -> Result<Vec<Route>, String> {
    let mut all = Vec::new();
    for op in crate::corpus::operations()? {
        all.push(Route {
            operation: op.name.clone(),
            kind: Kind::Graphql,
            method: Some("POST".into()),
            path: Some("/graphql".into()),
            origin: "api".into(),
            keys: Vec::new(),
            pools: vec![if op.name.starts_with("Search") {
                "search".into()
            } else {
                "calls".into()
            }],
            credential: credential_of("api"),
            accept: None,
            expect_size: None,
            limit: None,
            when: None,
            variables: declared(&op.text),
        });
    }
    Ok(all)
}

// -------------------------------------------------------------- generate

/// The mapping as it is written: the four origins, the rest routes, one
/// route per document of the corpus, and the two sinks. Deterministic:
/// the same tree renders the same bytes.
fn mapping() -> Result<Mapping, String> {
    Ok(Mapping {
        mapping: MAPPING,
        origins: ORIGINS
            .iter()
            .map(|(id, host, credential)| Origin {
                id: (*id).into(),
                host: (*host).into(),
                credential: (*credential).into(),
            })
            .collect(),
        routes: {
            let mut all = rest_routes();
            all.extend(graphql_routes()?);
            all.extend(sink_routes());
            all
        },
    })
}

/// The mapping as its file reads: pretty, with its final newline. No
/// command calls this yet.
pub fn render() -> Result<String, String> {
    let made = serde_json::to_string_pretty(&mapping()?).map_err(|e| e.to_string())?;
    Ok(format!("{made}\n"))
}

/// The mapping of a text, as it reads: the JSON taken at its word. A
/// file that does not read as a mapping names why.
pub fn parse(text: &str) -> Result<Mapping, String> {
    serde_json::from_str(text).map_err(|e| format!("the mapping does not read: {e}"))
}

/// The laws the mapping owes, for a check to run: the mapping
/// reads, and every law the mapping owes holds — one version, declared
/// origins, pool and credential words, a method and template on every
/// route that speaks one, the sink's three words, and the documents and
/// the routes answering to each other (10.10: a call site without a
/// route, or a route without a document, fails the build).
pub fn check(text: &str) -> Result<(), String> {
    let m = parse(text)?;
    if m.mapping != MAPPING {
        return Err(format!(
            "the mapping is version {}, not {MAPPING}",
            m.mapping
        ));
    }
    let mut ids: Vec<&str> = Vec::new();
    for o in &m.origins {
        if ids.contains(&o.id.as_str()) {
            return Err(format!("the origin {} is declared twice", o.id));
        }
        ids.push(&o.id);
    }
    let mut operations: Vec<&str> = Vec::new();
    let docs: Vec<String> = crate::corpus::operations()?
        .into_iter()
        .map(|o| o.name)
        .collect();
    let mut named: Vec<&str> = Vec::new();
    for r in &m.routes {
        if operations.contains(&r.operation.as_str()) {
            return Err(format!("the operation {} is listed twice", r.operation));
        }
        operations.push(&r.operation);
        if !ids.contains(&r.origin.as_str()) {
            return Err(format!("{} names an undeclared origin", r.operation));
        }
        if r.pools.is_empty() {
            return Err(format!("{} names no pool", r.operation));
        }
        for p in &r.pools {
            if !POOLS.contains(&p.as_str()) {
                return Err(format!("{} names the unknown pool {p}", r.operation));
            }
        }
        if !matches!(r.credential.as_str(), "factory" | "person" | "none") {
            return Err(format!(
                "{} names the unknown credential {}",
                r.operation, r.credential
            ));
        }
        match r.kind {
            Kind::Rest | Kind::Graphql => {
                let method = r
                    .method
                    .as_deref()
                    .ok_or_else(|| format!("{} names no method", r.operation))?;
                if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase() || b == b'-')
                {
                    return Err(format!("{} names a method that is not a word", r.operation));
                }
                let path = r
                    .path
                    .as_deref()
                    .ok_or_else(|| format!("{} names no path template", r.operation))?;
                if !path.starts_with('/') || path.contains('*') {
                    return Err(format!("{}'s path is not a template", r.operation));
                }
            }
            Kind::Sink => {
                for (what, held) in [
                    ("accept", &r.accept),
                    ("expect_size", &r.expect_size),
                    ("limit", &r.limit),
                ] {
                    if held.is_none() {
                        return Err(format!("{} names no {what}", r.operation));
                    }
                }
            }
        }
        for (_, ty) in &r.keys {
            typed_word(ty)?;
        }
        for v in &r.variables {
            typed_word(&v.ty)?;
        }
        if r.kind == Kind::Graphql {
            named.push(&r.operation);
        } else if docs.iter().any(|d| d == &r.operation) {
            return Err(format!(
                "{} is a document, not a route of its kind",
                r.operation
            ));
        }
    }
    for d in &docs {
        if !named.contains(&d.as_str()) {
            return Err(format!("the call site {d} has no route in the mapping"));
        }
    }
    for n in &named {
        if !docs.iter().any(|d| d == n) {
            return Err(format!("the route {n} names a document the corpus lacks"));
        }
    }
    Ok(())
}

// ----------------------------------------------------------- typed values

/// The typed value words, checked by their own rules (10.1's value
/// table): what a filled template may hold, and nothing looser.
pub fn check_value(ty: &str, value: &str) -> Result<(), String> {
    let bad = |what: &str| Err(format!("{value:?} is not a {ty}: {what}"));
    match ty {
        "number" => {
            if value.is_empty() || value.len() > 10 || !value.bytes().all(|b| b.is_ascii_digit()) {
                return bad("a number is a decimal of at most ten digits");
            }
            Ok(())
        }
        "bigid" => {
            if value.is_empty() || value.len() > 20 || !value.bytes().all(|b| b.is_ascii_digit()) {
                return bad("a bigid is a decimal of at most twenty digits");
            }
            Ok(())
        }
        "sha" => {
            if value.len() != 40
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return bad("a sha is forty lowercase hex bytes");
            }
            Ok(())
        }
        "ref" => {
            if value.is_empty()
                || value.len() > 255
                || value.contains("..")
                || value.starts_with('/')
                || value.ends_with('/')
                || value.contains("//")
                || value.ends_with(".lock")
                || value.contains(['~', '^', ':', '?', '*', '[', '\\'])
                || !value
                    .bytes()
                    .all(|b| !b.is_ascii_control() && b != b' ' && b != 0x7f)
            {
                return bad("a ref holds to git's rules and 255 bytes");
            }
            Ok(())
        }
        "tag" => {
            if value.is_empty()
                || value.len() > 255
                || value.contains('/')
                || value == "."
                || value == ".."
                || value.contains("..")
                || !value
                    .bytes()
                    .all(|b| !b.is_ascii_control() && b != b' ' && b != 0x7f)
            {
                return bad("a tag holds one path segment of git's rules and 255 bytes");
            }
            Ok(())
        }
        "label" => {
            if value.is_empty()
                || value.len() > 50
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'-' | b'_'))
            {
                return bad("a label is fifty bytes of the table's characters");
            }
            Ok(())
        }
        "login" => {
            let base = value.strip_suffix("[bot]").unwrap_or(value);
            if base.is_empty()
                || base.len() > 39
                || base.starts_with('-')
                || base.ends_with('-')
                || base.contains("--")
                || !base.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return bad("a login is a supplier account name of at most thirty-nine");
            }
            Ok(())
        }
        "datetime" => {
            let b = value.as_bytes();
            let digit = |i: usize| b.get(i).is_some_and(|c| c.is_ascii_digit());
            let at = |i: usize, c: u8| b.get(i) == Some(&c);
            if b.len() != 20
                || !(digit(0) && digit(1) && digit(2) && digit(3))
                || !at(4, b'-')
                || !(digit(5) && digit(6))
                || !at(7, b'-')
                || !(digit(8) && digit(9))
                || !at(10, b'T')
                || !(digit(11) && digit(12))
                || !at(13, b':')
                || !(digit(14) && digit(15))
                || !at(16, b':')
                || !(digit(17) && digit(18))
                || !at(19, b'Z')
            {
                return bad("a datetime is RFC 3339 in UTC to the second");
            }
            Ok(())
        }
        "head" => bad("head is the host's to build"),
        "search" => bad("the search composite with its closed qualifiers is the host's"),
        other => {
            let Some(rest) = other.strip_prefix("text(") else {
                return Err(format!("{other} names no typed value of the mapping"));
            };
            let Some(max) = rest.strip_suffix(')') else {
                return Err(format!("{other} names no typed value of the mapping"));
            };
            let Ok(max) = max.parse::<usize>() else {
                return Err(format!("{other} names no typed value of the mapping"));
            };
            if value.len() > max
                || value
                    .bytes()
                    .any(|b| b.is_ascii_control() || b == b'\0' || b == 0x7f)
            {
                return bad("text is at most its max bytes with no control byte");
            }
            Ok(())
        }
    }
}

/// Whether `ty` is a word of the table at all — including the host's own
/// composites, which no route may ask the adapter to supply (10.1).
fn typed_word(ty: &str) -> Result<(), String> {
    if ty == "head" || ty == "search" {
        return Err(format!("{ty} is the host's to build, never a route's ask"));
    }
    if matches!(
        ty,
        "number" | "bigid" | "sha" | "ref" | "tag" | "label" | "login" | "datetime"
    ) {
        return Ok(());
    }
    let max = ty
        .strip_prefix("text(")
        .and_then(|r| r.strip_suffix(')'))
        .and_then(|m| m.parse::<usize>().ok());
    if max.is_some() {
        return Ok(());
    }
    Err(format!("{ty} names no typed value of the mapping"))
}

// ---------------------------------------------------------------- writes

/// One write of a call, as the cap counts it: the operation and whether
/// it is conditional — the follow-up of another write's refusal, which
/// the cap counts like any other write (10.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    pub operation: String,
    pub conditional: bool,
}

/// The write operations of the first mapping, conditional ones marked.
/// An operation the mapping does not list is not a write the adapter may
/// make: 2.1 refuses merge, its own release words and the rest.
pub const WRITE_OPS: [(&str, bool); 2] = [("labels.create", false), ("labels.update", true)];

/// Whether `writes` goes over a cap of `most`: a conditional second
/// write is still a write the cap counts, and a request of an unlisted
/// operation is refused however roomy the cap. None when the call fits.
pub fn writes_over(most: u32, writes: &[Write]) -> Option<String> {
    for w in writes {
        if !WRITE_OPS.iter().any(|(op, _)| *op == w.operation) {
            return Some(format!(
                "{} is not a write operation of the mapping",
                w.operation
            ));
        }
    }
    if writes.len() as u32 > most {
        return Some(format!("{} writes go over the cap of {most}", writes.len()));
    }
    None
}

// ------------------------------------------- the shell's one request builder

use crate::transport::Outbound;

/// The words of one call of the shell's builder: the caller's value of
/// each template variable that is not the host's, the query keys it asked
/// for with their values, the declared variables of a graphql call, a
/// write's payload, and the answer a conditional write follows. The host
/// fills its own words (`owner` and `repo`), the credential and the ids
/// of the call: none of them is the caller's to give.
pub struct Call {
    pub arguments: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
    pub variables: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub trigger: Option<(String, u16)>,
}

/// The word `name` of a list of pairs.
fn word<'a>(list: &'a [(String, String)], name: &str) -> Option<&'a str> {
    list.iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// The one request the shell makes for `operation` (the move, #3326), in
/// the world's [`Outbound`] (10.3): the route's origin id and method, its
/// path TEMPLATE as the mapping names it, the caller's value of each of
/// the template's variables that are not the host's, unencoded and in
/// template order, the listed query keys and nothing else, unencoded, the
/// corpus document of a graphql call with the caller's declared
/// variables, and the payload of a write. The host checks and encodes
/// each value, fills its own words and builds the address: no filled
/// path, no host name, no pool and no request id leave the core. An
/// operation the mapping does not name builds nothing; the ports'
/// `Refused(Unsupported)` stands.
pub fn request(m: &Mapping, operation: &str, call: &Call) -> Result<Outbound, String> {
    let route = m
        .route(operation)
        .ok_or_else(|| format!("{operation} names no route of the mapping"))?;
    if !m.origins.iter().any(|o| o.id == route.origin) {
        return Err(format!(
            "{operation} names an origin the mapping does not declare"
        ));
    }
    // A conditional write is its own operation only with the answer it
    // follows named (10.1); a plain one may claim no trigger.
    match (&route.when, &call.trigger) {
        (None, None) => {}
        (None, Some(_)) => {
            return Err(format!(
                "{operation} has no when: the trigger names an answer it does not follow"
            ))
        }
        (Some(w), None) => {
            return Err(format!(
                "{operation} follows the answer of {} with {}: name it",
                w.after, w.status
            ))
        }
        (Some(w), Some((after, status))) => {
            if *after != w.after || *status != w.status {
                return Err(format!(
                    "{operation} follows {}/{}, not {after}/{status}",
                    w.after, w.status
                ));
            }
        }
    }
    // The template goes as it is. Each of its variables is the host's or
    // the caller's: the host's are left to the host, and the caller gives
    // a value for each of the rest, in template order.
    let path = route
        .path
        .clone()
        .ok_or_else(|| format!("{operation} names no path template"))?;
    let mut args = Vec::new();
    for part in path.split('/') {
        let Some(name) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) else {
            continue;
        };
        let var = route
            .variables
            .iter()
            .find(|v| v.name == name)
            .ok_or_else(|| format!("{{{name}}} in {operation}'s template names no variable"))?;
        if var.source == "instance" {
            continue;
        }
        let value = word(&call.arguments, name).ok_or_else(|| {
            format!("{name} is the caller's word and none was given for {operation}")
        })?;
        args.push((name.to_string(), value.to_string()));
    }
    // Every argument fills one of those variables: a word of the host's,
    // or one the template does not hold, never leaves the core.
    for (name, _) in &call.arguments {
        if !args.iter().any(|(k, _)| k == name) {
            return Err(format!(
                "{name} is no caller's variable of {operation}'s template"
            ));
        }
    }
    // The query: a key the route does not list never leaves the core.
    for (key, _) in &call.query {
        m.check_query_key(operation, key)?;
    }
    // The body: only a write carries its own; a graphql call sends the
    // corpus's document and the caller's declared variables, never a
    // payload of its own, and never a document it invented (10.10).
    let body = match route.kind {
        Kind::Graphql => {
            if call.body.is_some() {
                return Err(format!(
                    "{operation} is a graphql call: it carries no payload of its own"
                ));
            }
            for (key, _) in &call.variables {
                if !route.variables.iter().any(|v| &v.name == key) {
                    return Err(format!("{key} is no variable of {operation}"));
                }
            }
            let doc = crate::corpus::operations()?
                .into_iter()
                .find(|op| op.name == operation)
                .ok_or_else(|| format!("{operation} names no document of the corpus"))?
                .text;
            let vars: Vec<String> = call
                .variables
                .iter()
                .map(|(k, v)| format!("\"{k}\":\"{v}\""))
                .collect();
            Some(format!("{{\"query\":{doc:?},\"variables\":{{{}}}}}", vars.join(",")).into_bytes())
        }
        // A read sends no body; a write carries its payload when it has
        // one. What a write's payload means is the caller's and the
        // gate's, never this module's.
        _ => match (route.method.as_deref().unwrap_or("GET"), &call.body) {
            ("GET", Some(_)) => return Err(format!("{operation} is a read: it sends no body")),
            (_, body) => body.clone(),
        },
    };
    Ok(Outbound {
        origin: route.origin.clone(),
        method: route.method.clone().unwrap_or_else(|| "GET".into()),
        path,
        args,
        query: call.query.clone(),
        headers: Vec::new(),
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed mapping, as the component reads it.
    fn committed() -> Mapping {
        parse(include_str!("routes.json")).expect("the committed mapping reads")
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// A call of the caller's words alone.
    fn call(arguments: &[(&str, &str)], query: &[(&str, &str)]) -> Call {
        Call {
            arguments: pairs(arguments),
            query: pairs(query),
            variables: Vec::new(),
            body: None,
            trigger: None,
        }
    }

    /// The request names the route by its template and gives the
    /// caller's value of each template variable beside it; the host
    /// fills its own words and builds the address, so no filled path
    /// ever leaves the core.
    #[test]
    fn a_request_names_the_template_and_its_args_never_a_filled_path() {
        let request = request(
            &committed(),
            "tickets.notes",
            &call(&[("number", "12")], &[("per_page", "100"), ("page", "2")]),
        )
        .expect("a request");
        assert_eq!(request.origin, "api");
        assert_eq!(request.method, "GET");
        assert_eq!(
            request.path,
            "/repos/{owner}/{repo}/issues/{number}/comments"
        );
        assert_eq!(request.args, pairs(&[("number", "12")]));
        assert_eq!(request.query, pairs(&[("per_page", "100"), ("page", "2")]));
        assert!(request.headers.is_empty());
        assert!(request.body.is_none());
    }

    /// A value crosses as the caller gave it: the host checks its type
    /// and encodes it as one segment, so the core neither encodes nor
    /// refuses a separator or a percent.
    #[test]
    fn a_value_crosses_unencoded() {
        let request = request(
            &committed(),
            "labels.update",
            &Call {
                arguments: pairs(&[("name", "area/ui 100%")]),
                query: Vec::new(),
                variables: Vec::new(),
                body: Some(b"{}".to_vec()),
                trigger: Some(("labels.create".to_string(), 422)),
            },
        )
        .expect("a request");
        assert_eq!(request.path, "/repos/{owner}/{repo}/labels/{name}");
        assert_eq!(request.args, pairs(&[("name", "area/ui 100%")]));
        assert_eq!(request.body.as_deref(), Some(&b"{}"[..]));
    }

    /// The words the host fills are never the caller's: an argument that
    /// names one builds nothing, and so does one that names no variable
    /// of the template.
    #[test]
    fn the_hosts_words_are_never_the_callers() {
        let m = committed();
        assert!(request(
            &m,
            "tickets.notes",
            &call(&[("number", "1"), ("owner", "o")], &[])
        )
        .is_err());
        assert!(request(
            &m,
            "tickets.notes",
            &call(&[("number", "1"), ("repo", "r")], &[])
        )
        .is_err());
        assert!(request(
            &m,
            "tickets.notes",
            &call(&[("number", "1"), ("other", "x")], &[])
        )
        .is_err());
    }

    /// A template variable of the caller's with no value builds nothing.
    #[test]
    fn a_missing_argument_builds_nothing() {
        assert!(request(&committed(), "tickets.notes", &call(&[], &[])).is_err());
    }

    /// A query key the route does not list never leaves the core.
    #[test]
    fn an_unlisted_query_key_never_leaves() {
        assert!(request(
            &committed(),
            "tickets.notes",
            &call(&[("number", "1")], &[("state", "open")])
        )
        .is_err());
    }
}

/// Kani proofs of the value checks, the write cap and the query keys
/// (#6). Each harness names its bound; within it the property
/// holds for every input, where a test shows it for some.
#[cfg(kani)]
mod proofs {
    use super::*;

    /// A text of at most `N` ASCII bytes, chosen freely.
    fn any_ascii<const N: usize>() -> String {
        let bytes: [u8; N] = kani::any();
        kani::assume(bytes.iter().all(|b| *b < 0x80));
        let len: usize = kani::any_where(|l| *l <= N);
        core::str::from_utf8(&bytes[..len])
            .unwrap_or_default()
            .to_string()
    }

    /// One of `words`, chosen freely.
    fn one_of(words: &[&str]) -> String {
        let at: usize = kani::any_where(|i| *i < words.len());
        words[at].to_string()
    }

    /// What the proofs put in place of `std::fmt::format`: an empty
    /// message. Each refusal of the core carries a message the callers
    /// read only as text; no property proven here reads it, and a
    /// message is made by the formatter, which ends or aborts. Without
    /// this stand-in the solver works through the formatter's own code
    /// for every refusal, which no bound here can afford.
    fn no_message(_args: std::fmt::Arguments<'_>) -> String {
        String::new()
    }

    /// What the proofs put in place of the standard library's `memchr`,
    /// which finds a byte for `str::split` and the other searches by a
    /// character: the same answer, the first place of `x` in `text`,
    /// found one byte at a time. The library's own reads a word at a
    /// time from an aligned address, which the solver cannot follow at
    /// any bound worth stating.
    fn first_byte(x: u8, text: &[u8]) -> Option<usize> {
        text.iter().position(|b| *b == x)
    }

    // ------------------------------------------------------ value checks

    fn digits_of_at_most(value: &str, most: usize) -> bool {
        !value.is_empty() && value.len() <= most && value.bytes().all(|b| b.is_ascii_digit())
    }

    /// A number is a decimal of at most ten digits, and nothing else:
    /// every ASCII text of up to eleven bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(13)]
    fn a_number_is_ten_digits_and_nothing_else() {
        let value = any_ascii::<11>();
        assert!(check_value("number", &value).is_ok() == digits_of_at_most(&value, 10));
    }

    /// A bigid is a decimal of digits, and nothing else: every ASCII
    /// text of up to four bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn a_bigid_is_digits_and_nothing_else() {
        let value = any_ascii::<4>();
        assert!(check_value("bigid", &value).is_ok() == digits_of_at_most(&value, 20));
    }

    fn label_byte(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b':' | b'-' | b'_')
    }

    /// A label is the table's characters, and nothing else: every ASCII
    /// text of up to eight bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn a_label_is_the_tables_characters() {
        let value = any_ascii::<8>();
        let want = !value.is_empty() && value.bytes().all(label_byte);
        assert!(check_value("label", &value).is_ok() == want);
    }

    /// The host's composites are never the adapter's to fill, whatever
    /// the value (every ASCII text of up to four bytes), and no route may
    /// ask for them.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn the_hosts_composites_are_refused() {
        let value = any_ascii::<4>();
        assert!(check_value("head", &value).is_err());
        assert!(check_value("search", &value).is_err());
        assert!(typed_word("head").is_err());
        assert!(typed_word("search").is_err());
    }

    // ------------------------------------------------------------ writes

    /// The write cap: a call goes over exactly when it names a write the
    /// mapping does not list, or makes more writes than the cap, a
    /// conditional second write counted like any. Every cap, every call
    /// of up to three writes among the two listed and one unlisted.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(16)]
    fn the_write_cap_counts_every_write_and_refuses_the_unlisted() {
        let most: u32 = kani::any();
        let n: usize = kani::any_where(|n| *n <= 3);
        let mut writes = Vec::new();
        for _ in 0..n {
            writes.push(Write {
                operation: one_of(&["labels.create", "labels.update", "labels.delete"]),
                conditional: kani::any(),
            });
        }
        let unlisted = writes.iter().any(|w| w.operation == "labels.delete");
        let over = n as u64 > u64::from(most);
        assert!(writes_over(most, &writes).is_some() == (unlisted || over));
    }

    // ---------------------------------------------------- the query keys
    //
    // A small route of the mapping's shape: one route `op` on the origin
    // `api`, with the template `/{o}/{n}` and the one query key `k`. The
    // check reads the words only by equality.

    /// The small route.
    fn small_route() -> Route {
        Route {
            operation: "op".into(),
            kind: Kind::Rest,
            method: Some("GET".into()),
            path: Some("/{o}/{n}".into()),
            origin: "api".into(),
            keys: vec![("k".into(), String::new())],
            pools: Vec::new(),
            credential: String::new(),
            accept: None,
            expect_size: None,
            limit: None,
            when: None,
            variables: vec![
                Variable {
                    name: "o".into(),
                    ty: String::new(),
                    source: "instance".into(),
                },
                Variable {
                    name: "n".into(),
                    ty: String::new(),
                    source: "argument".into(),
                },
            ],
        }
    }

    /// A mapping of the origin `api` and the one `route`.
    fn mapping_of(route: Route) -> Mapping {
        Mapping {
            mapping: MAPPING,
            origins: vec![Origin {
                id: "api".into(),
                host: String::new(),
                credential: String::new(),
            }],
            routes: vec![route],
        }
    }

    /// A key is listed for its operation or refused, and an operation
    /// the mapping does not name lists none: `k` and `q`, asked for `op`
    /// and for `zz`.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn a_query_key_is_listed_or_refused() {
        let m = mapping_of(small_route());
        let operation = one_of(&["op", "zz"]);
        let key = one_of(&["k", "q"]);
        let listed = operation == "op" && key == "k";
        assert!(m.check_query_key(&operation, &key).is_ok() == listed);
    }
}
