//! The laws of the persisted operations over the one request builder: a
//! graphql request names its operation and never the document text (the
//! factory's decision 196); the host fills every variable of a persisted
//! operation, so a mapping that lets a caller name a word on a graphql
//! route refuses every graphql read before any request, a call that names
//! a variable builds nothing, and no route lets the caller choose the
//! repository's owner or name. A graphql operation the corpus does not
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

/// Every variable of a persisted route is the host's word: the mapping
/// names no `argument` on a graphql route, so the factory's persisted
/// operation gate takes the whole set and the component sends no words
/// of its own.
#[test]
fn every_variable_of_a_persisted_route_is_the_hosts() {
    let m = committed();
    for route in m.routes.iter().filter(|r| r.kind == Kind::Graphql) {
        for variable in &route.variables {
            assert_eq!(
                variable.source, "instance",
                "{}: the variable {} names a caller's word",
                route.operation, variable.name
            );
        }
    }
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

/// Fail closed, as the corpus check does: a graphql route whose
/// variables are not all the host's words refuses every graphql read
/// before any request. One such route in the mapping is enough: the
/// whole set of persisted reads answers as unbuildable, the clean route
/// among them, so no request of any graphql operation leaves the core.
#[test]
fn a_route_naming_a_callers_word_refuses_every_graphql_read() {
    let host_variable = Variable {
        name: "owner".to_string(),
        ty: "text(255)".to_string(),
        source: "instance".to_string(),
    };
    let caller_variable = Variable {
        name: "name".to_string(),
        ty: "text(255)".to_string(),
        source: "argument".to_string(),
    };
    let route = |operation: &str, variables: Vec<Variable>| Route {
        operation: operation.to_string(),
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
        variables,
    };
    let m = Mapping {
        mapping: routes::MAPPING,
        origins: vec![Origin {
            id: "api".to_string(),
            host: String::new(),
            credential: "factory".to_string(),
        }],
        // One clean route beside one that hands the caller the repository.
        routes: vec![
            route("Viewer", Vec::new()),
            route("Branch", vec![host_variable, caller_variable]),
        ],
    };
    assert!(
        routes::request(&m, "Viewer", &no_words()).is_err(),
        "a clean graphql read built a request while another route named a caller's word"
    );
    assert!(
        routes::request(&m, "Branch", &no_words()).is_err(),
        "a route naming a caller's word built a request"
    );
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
