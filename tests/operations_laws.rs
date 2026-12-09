//! The laws of the persisted operations over the one request builder: a
//! graphql request names its operation and gives its typed variables and
//! never the document text (the factory's decision 196); a graphql
//! operation the corpus does not hold builds nothing, and a read whose
//! words the builder cannot type builds nothing, so the funnel reaches no
//! host. The bytes of the corpus copy, its recorded source and its tie to
//! the routes are the law of `tests/test_operations.py`; the runtime
//! refusal of the funnel is held in the unit tests of
//! `src/adapter_export.rs`.

use github_adapter::routes::{self, Call, Kind, Mapping, Origin, Route, Variable};
use serde_json::Value;

/// The committed mapping, as the component compiles it in.
fn committed() -> Mapping {
    routes::parse(include_str!("../src/routes.json")).expect("the committed mapping reads")
}

/// The caller's word for one typed value: a decimal for a number, the
/// two words of a five-letter field for the slots' use, and any other
/// word of its own.
fn word_for(ty: &str) -> String {
    if ty == "number" {
        "7".to_string()
    } else if ty == "text(5)" {
        "true".to_string()
    } else {
        "a-word".to_string()
    }
}

/// The call that gives every caller's variable of `route` a word of its
/// type: the words the funnel's method gives, here the whole set.
fn full_call(route: &Route) -> Call {
    let variables = route
        .variables
        .iter()
        .filter(|v| v.source != "instance")
        .map(|v| (v.name.clone(), word_for(&v.ty)))
        .collect();
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    }
}

/// Every graphql route of the mapping builds a request whose body names
/// the operation and gives the caller's variables, and never carries a
/// document: no text of the corpus stands in the body.
#[test]
fn a_graphql_request_names_its_operation_and_never_a_document() {
    let m = committed();
    let mut served = 0;
    for route in m.routes.iter().filter(|r| r.kind == Kind::Graphql) {
        let request = routes::request(&m, &route.operation, &full_call(route))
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
        assert!(
            given["variables"].is_object(),
            "{}: the variables",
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

/// The variables cross typed as the document declares them: a number as
/// a number, a Boolean declared by the document as a Boolean, and every
/// other word as text.
#[test]
fn the_variables_cross_typed_as_the_document_declares_them() {
    let m = committed();
    let items = m.route("Items").expect("the Items route");
    let mut call = full_call(items);
    for (name, value) in &mut call.variables {
        if name == "n0" {
            *value = "12".to_string();
        }
        if name == "use0" {
            *value = "true".to_string();
        }
        if name == "use1" {
            *value = "false".to_string();
        }
    }
    let request = routes::request(&m, "Items", &call).expect("a request");
    let body = String::from_utf8(request.body.expect("a body")).expect("utf8");
    let given: Value = serde_json::from_str(&body).expect("the body reads");
    assert_eq!(
        given["variables"]["n0"],
        Value::from(12),
        "a number crosses as a number"
    );
    assert_eq!(
        given["variables"]["n9"],
        Value::from(7),
        "a number crosses as a number"
    );
    assert_eq!(
        given["variables"]["use0"],
        Value::Bool(true),
        "a Boolean crosses as a Boolean"
    );
    assert_eq!(
        given["variables"]["use1"],
        Value::Bool(false),
        "a Boolean crosses as a Boolean"
    );
    assert_eq!(
        given["variables"]["name"],
        Value::String("a-word".to_string()),
        "a word crosses as text"
    );
}

/// A number that is no decimal builds nothing: the funnel's caller's
/// words reach no host.
#[test]
fn a_number_that_is_no_decimal_builds_nothing() {
    let m = committed();
    let items = m.route("Items").expect("the Items route");
    let mut call = full_call(items);
    for (name, value) in &mut call.variables {
        if name == "n0" {
            *value = "12x".to_string();
        }
    }
    assert!(
        routes::request(&m, "Items", &call).is_err(),
        "a word of letters built a request"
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
    let call = Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    assert!(
        routes::request(&m, "Ghost", &call).is_err(),
        "a ghost operation built a request"
    );
}
