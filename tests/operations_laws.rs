//! The laws of the persisted operations over the one request builder: a
//! graphql request names its operation and never the document text (the
//! factory's decision 196); the host fills every variable of a persisted
//! operation, owner and name from the instance and the rest from the
//! port call in flight, so a mapping whose graphql routes do not keep
//! those words does not load, a call that names a variable builds
//! nothing, and no route lets the caller choose the repository's owner
//! or name. A graphql operation the corpus does not
//! hold builds nothing, so the funnel reaches no host. The bytes of the
//! corpus copy, its recorded source and its tie to the routes are the
//! law of `tests/test_operations.py`; the runtime refusal of the funnel
//! is held in the unit tests of `src/adapter_export.rs`.

use std::collections::BTreeMap;

use github_adapter::corpus;
use github_adapter::routes::{self, Call, Kind, Mapping, Origin, Route, Variable};
use serde_json::Value;

/// The committed mapping, as the component compiles it in.
fn committed() -> Mapping {
    routes::parse(include_str!("../src/routes.json")).expect("the committed mapping reads")
}

/// The call of no words of its own: what a method of a persisted read
/// gives, since the host fills every variable of a persisted operation.
fn no_words() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// Every graphql route of the mapping builds a request whose body is
/// exactly the object the host's gate takes: one JSON object of the two
/// fields `operation`, naming the persisted operation, and `variables`,
/// empty because the host fills every variable of it. Nothing else
/// stands in the object, and no text of the corpus does.
#[test]
fn a_graphql_request_is_exactly_the_object_the_host_gate_takes() {
    let m = committed();
    let mut served = 0;
    for route in m.routes.iter().filter(|r| r.kind == Kind::Graphql) {
        let request = routes::request(&m, &route.operation, &no_words())
            .unwrap_or_else(|why| panic!("{}: {why}", route.operation));
        assert_eq!(request.method, "POST", "{}", route.operation);
        assert_eq!(request.path, "/graphql", "{}", route.operation);
        assert!(request.headers.is_empty(), "{}", route.operation);
        let body = request.body.expect("a graphql call carries a body");
        let text = String::from_utf8(body.clone()).expect("a utf8 body");
        let given: Value = serde_json::from_slice(&body)
            .unwrap_or_else(|e| panic!("{}: the body does not read: {e}", route.operation));
        // The gate reads `operation` and `variables` and refuses any
        // other object: a name under another key, a variable given, a
        // field beside the two, a document.
        assert_eq!(
            given,
            serde_json::json!({ "operation": route.operation, "variables": {} }),
            "{}: the body is not exactly the object the host's gate takes: {text}",
            route.operation
        );
        assert!(
            !text.contains("query "),
            "{}: a document stands in the body",
            route.operation
        );
        served += 1;
    }
    assert!(served > 50, "the mapping holds {served} graphql routes");
}

/// The one ruled departure from the factory's bytes: on every persisted
/// graphql route `owner` and `name` are instance words, and every other
/// variable is an argument word the host fills from the port call in
/// flight. Nothing else is an instance word.
#[test]
fn owner_and_name_are_the_only_instance_words_of_a_persisted_route() {
    let m = committed();
    for route in m.routes.iter().filter(|r| r.kind == Kind::Graphql) {
        for variable in &route.variables {
            let want = match variable.name.as_str() {
                "owner" | "name" => "instance",
                _ => "argument",
            };
            assert_eq!(
                variable.source, want,
                "{}: the variable {} is not an {want} word",
                route.operation, variable.name
            );
        }
    }
    assert!(m.graphql_words_are_the_hosts());
}

/// No route lets the caller choose the repository: the owner and the
/// repo words of every route, and the repository `name` of a graphql
/// route, are the host's. The `name` of a rest or sink route names a
/// label or an object, never a repository, and stays the caller's.
#[test]
fn no_route_lets_the_caller_choose_the_repository() {
    let m = committed();
    for route in &m.routes {
        for variable in &route.variables {
            let host_word = match route.kind {
                Kind::Graphql => matches!(variable.name.as_str(), "owner" | "repo" | "name"),
                _ => matches!(variable.name.as_str(), "owner" | "repo"),
            };
            if host_word {
                assert_eq!(
                    variable.source, "instance",
                    "{}: the caller may choose the repository word {}",
                    route.operation, variable.name
                );
            }
        }
        // A filled template leaves the repository words to the host.
        if let Some(path) = &route.path {
            for part in path.split('/') {
                if part == "{owner}" || part == "{repo}" {
                    let word = part.trim_matches(|c| c == '{' || c == '}');
                    let variable = route
                        .variables
                        .iter()
                        .find(|v| v.name == word)
                        .unwrap_or_else(|| panic!("{}: no {word} variable", route.operation));
                    assert_eq!(
                        variable.source, "instance",
                        "{}: the caller may fill the repository word {word}",
                        route.operation
                    );
                }
            }
        }
    }
}

/// The committed text of the mapping with one variable's source word
/// changed on one graphql route: `operation`'s variable `name` takes
/// `source`.
fn with_source(operation: &str, name: &str, source: &str) -> String {
    let mut text: Value =
        serde_json::from_str(include_str!("../src/routes.json")).expect("the mapping is json");
    let route = text["routes"]
        .as_array_mut()
        .expect("the routes")
        .iter_mut()
        .find(|r| r["operation"] == operation)
        .expect("the route");
    let variable = route["variables"]
        .as_array_mut()
        .expect("the variables")
        .iter_mut()
        .find(|v| v["name"] == name)
        .expect("the variable");
    variable["source"] = Value::String(source.to_string());
    text.to_string()
}

/// Fail closed, at load: a mapping whose graphql routes do not keep the
/// ruled words (owner and name instance, every other variable an
/// argument) does not load, and the component then answers every
/// operation as not named. The committed mapping loads. One such route
/// is enough: a caller word made an instance word (`q`, `cursor`), and
/// a repository word handed to the caller (`name`, `owner`), each
/// refuse the whole mapping.
#[test]
fn a_mapping_that_breaks_the_instance_words_does_not_load() {
    assert!(routes::load(include_str!("../src/routes.json")).is_ok());
    for (operation, name, source) in [
        ("SearchIssues", "q", "instance"),
        ("Tags", "after", "instance"),
        ("Branch", "name", "argument"),
        ("Branch", "owner", "argument"),
    ] {
        assert!(
            routes::load(&with_source(operation, name, source)).is_err(),
            "{operation}.{name} as {source} loaded"
        );
    }
}

/// A persisted operation gives the host every variable: a graphql call
/// that names one, whether or not the route declares it, is the
/// plugin's own bad input and builds nothing.
#[test]
fn a_graphql_call_that_names_a_variable_builds_nothing() {
    let m = committed();
    let declared = Call {
        variables: vec![("ref".to_string(), "main".to_string())],
        ..no_words()
    };
    assert!(
        routes::request(&m, "Branch", &declared).is_err(),
        "a declared variable built a request: the host fills it"
    );
    let undeclared = Call {
        variables: vec![("nothere".to_string(), "x".to_string())],
        ..no_words()
    };
    assert!(
        routes::request(&m, "Branch", &undeclared).is_err(),
        "an undeclared variable built a request"
    );
}

/// An operation the corpus does not hold builds nothing: a graphql route
/// whose document is missing is refused before any request, fail closed.
#[test]
fn an_operation_with_no_document_builds_nothing() {
    let m = Mapping {
        mapping: routes::MAPPING,
        origins: vec![Origin {
            id: "api".to_string(),
            host: String::new(),
            credential: "factory".to_string(),
        }],
        routes: vec![Route {
            operation: "Ghost".to_string(),
            kind: Kind::Graphql,
            method: Some("POST".to_string()),
            path: Some("/graphql".to_string()),
            origin: "api".to_string(),
            keys: Vec::new(),
            pools: vec!["calls".to_string()],
            credential: "factory".to_string(),
            accept: None,
            expect_size: None,
            limit: None,
            when: None,
            variables: vec![Variable {
                name: "owner".to_string(),
                ty: "text(255)".to_string(),
                source: "instance".to_string(),
                from: None,
                words: None,
            }],
        }],
        methods: Default::default(),
    };
    assert!(
        routes::request(&m, "Ghost", &no_words()).is_err(),
        "a ghost operation built a request"
    );
}

/// The four `ids` variables kept by ruling: the document declares
/// `[ID!]!` and the table answers with the committed word `bigid` and
/// no other, `list(bigid)` included, held until the host has an id type
/// of its own (tehas-app/tehas-factory#4604).
/// They are this law's one exception; no other variable may answer an
/// `ID` of a document, and any other `ID` fails the law whatever word
/// stands beside it.
const ID_EXCEPTIONS: [(&str, &str); 4] = [
    ("ChangeComments", "ids"),
    ("ChangeEditsComments", "ids"),
    ("CommentEdits", "ids"),
    ("CommentsHistory", "ids"),
];

/// Whether the word is `text(N)` with N a positive integer, the table's
/// own text.
fn text_word(word: &str) -> bool {
    word.strip_prefix("text(")
        .and_then(|digits| digits.strip_suffix(')'))
        .is_some_and(|digits| {
            let mut bytes = digits.bytes();
            bytes.next().is_some_and(|b| (b'1'..=b'9').contains(&b))
                && bytes.all(|b| b.is_ascii_digit())
        })
}

/// Whether the word is one of the narrower typed words the table keeps
/// of its own beside `text(N)`, each a shape of its own the host fills.
fn narrower(word: &str) -> bool {
    matches!(word, "sha" | "ref" | "tag" | "label" | "login" | "datetime")
}

/// Whether `table_ty` is the typed word the document type
/// `document_ty` declares: the two agree on nullability at every level,
/// a nullable type carrying the `?` the table's word ends with; each
/// `Int!` is `number`, each `Boolean!` is `bool`, each `DateTime!` is
/// `datetime`; a `String!` is `text(N)` or a narrower word, an enum is
/// `text(N)`, an `ID` is no word of the law at all; and a list `[T]` is
/// `list(word)` of its element's word.
fn agrees(document_ty: &str, table_ty: &str) -> bool {
    let (element, declared_nonnull) = match document_ty.strip_suffix('!') {
        Some(rest) => (rest, true),
        None => (document_ty, false),
    };
    let (word, table_nullable) = match table_ty.strip_suffix('?') {
        Some(rest) => (rest, true),
        None => (table_ty, false),
    };
    if declared_nonnull == table_nullable {
        return false;
    }
    if let Some(inner) = element.strip_prefix('[').and_then(|e| e.strip_suffix(']')) {
        return word
            .strip_prefix("list(")
            .and_then(|w| w.strip_suffix(')'))
            .is_some_and(|inner_word| agrees(inner, inner_word));
    }
    match element {
        "Int" => word == "number",
        "Boolean" => word == "bool",
        "DateTime" => word == "datetime",
        "ID" => false,
        "String" => text_word(word) || narrower(word),
        _ => text_word(word),
    }
}

/// Whether the document type names an `ID` at any depth.
fn names_id(document_ty: &str) -> bool {
    let element = document_ty.strip_suffix('!').unwrap_or(document_ty);
    match element.strip_prefix('[').and_then(|e| e.strip_suffix(']')) {
        Some(inner) => names_id(inner),
        None => element == "ID",
    }
}

/// The variables the document declares, each name with its type as the
/// text has it: the words between the parentheses of its parameter
/// list, each `$name: Type`. A document with no parameter list declares
/// none; parentheses that never close, or a word that is no
/// declaration, name why the document gives no list.
fn declared(text: &str) -> Result<Vec<(String, String)>, String> {
    let Some(open) = text.find('(') else {
        return Ok(Vec::new());
    };
    if text.find('{').is_some_and(|brace| brace < open) {
        return Ok(Vec::new());
    }
    let mut depth: i32 = 0;
    let mut close = None;
    for (index, byte) in text.as_bytes().iter().enumerate().skip(open) {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(index);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close.ok_or("the parameter list never closes")?;
    let mut declared = Vec::new();
    for part in text[open + 1..close].split(',') {
        let part = part.trim();
        let Some(rest) = part.strip_prefix('$') else {
            return Err(format!("{part} is no variable declaration"));
        };
        let Some((name, ty)) = rest.split_once(':') else {
            return Err(format!("{part} names no type"));
        };
        declared.push((name.trim().to_string(), ty.trim().to_string()));
    }
    Ok(declared)
}

/// The law of the route table's variable words: every variable of a
/// graphql route carries the typed word its document declares, so the
/// host fills each variable with the shape the document reads
/// (a `Boolean!` as a bool, never as the string true), and names no
/// variable the document does not declare. The one exception stands by
/// ruling on [`ID_EXCEPTIONS`]: the four `ids` variables, each an
/// `[ID!]!` of its document, held to the committed scalar word `bigid`
/// until the host has an id type (tehas-app/tehas-factory#4604); any
/// other `ID` of a document fails here.
#[test]
fn the_variable_words_of_the_routes_agree_with_their_documents() {
    let m = committed();
    let mut failures: Vec<String> = Vec::new();
    for route in m.routes.iter().filter(|r| r.kind == Kind::Graphql) {
        let Some(document) = corpus::document(&route.operation) else {
            failures.push(format!(
                "{}\tall\tthe corpus holds no document for the route",
                route.operation
            ));
            continue;
        };
        let declared_vars = match declared(&document.text) {
            Ok(vars) => vars,
            Err(why) => {
                failures.push(format!("{}\tall\t{why}", route.operation));
                continue;
            }
        };
        let mut table: BTreeMap<&str, &str> = route
            .variables
            .iter()
            .map(|v| (v.name.as_str(), v.ty.as_str()))
            .collect();
        for (name, document_ty) in &declared_vars {
            let held = table.remove(name.as_str());
            if ID_EXCEPTIONS.contains(&(route.operation.as_str(), name.as_str())) {
                if document_ty != "[ID!]!" || held != Some("bigid") {
                    failures.push(format!(
                        "{}\t{}\t{}\t{document_ty} is no [ID!]! of the ruling",
                        route.operation,
                        name,
                        held.unwrap_or("<none>"),
                    ));
                }
                continue;
            }
            let Some(table_ty) = held else {
                failures.push(format!(
                    "{}\t{}\t<none>\tthe route names no such variable",
                    route.operation, name
                ));
                continue;
            };
            if names_id(document_ty) || !agrees(document_ty, table_ty) {
                failures.push(format!(
                    "{}\t{}\t{table_ty}\t{document_ty}",
                    route.operation, name
                ));
            }
        }
        for name in table.keys() {
            failures.push(format!(
                "{}\t{}\tthe document declares no such variable",
                route.operation, name
            ));
        }
    }
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} route variables disagree with their documents:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
