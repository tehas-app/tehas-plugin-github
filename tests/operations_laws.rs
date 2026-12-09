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

/// Every graphql route of the mapping builds a request whose body names
/// the operation and gives an empty set of variables, and never carries
/// a document: no text of the corpus stands in the body. The host fills
/// every variable of the persisted operation it sends.
#[test]
fn a_graphql_request_names_its_operation_and_never_a_document() {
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
        assert_eq!(
            given["operationName"],
            Value::String(route.operation.clone()),
            "{}: the body must name the operation",
            route.operation
        );
        assert_eq!(
            given["variables"],
            Value::Object(serde_json::Map::new()),
            "{}: the host fills every variable of a persisted operation",
            route.operation
        );
        assert!(
            given["query"].is_null(),
            "{}: the body must never carry a document: {text}",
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
            }],
        }],
    };
    assert!(
        routes::request(&m, "Ghost", &no_words()).is_err(),
        "a ghost operation built a request"
    );
}
