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
//!
//! The corpus is the plugin's own: its laws run here on the manifest's
//! words. The factory's vetting tool is the vetting and holds the same
//! laws; this copy exists to fail early. The corpus laws are the
//! factory's, ported (its `console/adapter/src/host/corpus_laws_tests.rs`,
//! the laws at lines 486 to 738 with their parser and helpers): every
//! document of `src/operations.json` holds one named operation, each of
//! its roots is a key of the manifest's answers roots, an own root
//! takes every argument as a variable the route fills from the
//! instance, a found root searches one held variable, a self root has
//! no argument, every object-valued key classifies, no alias hides or
//! forges a proof key, and every reference selects its identity. The
//! roots, the classification and the proof keys are read from the reach
//! answers of `tehas-plugin.json`, from no factory table.

mod mapping_text;

use std::collections::BTreeMap;

use github_adapter::corpus;
use github_adapter::routes::{self, Call, Kind, Mapping, Origin, Route, Variable};
use mapping_text::with_source;
use serde_json::Value;

/// The committed mapping, as the component compiles it in.
fn committed() -> Mapping {
    routes::parse(include_str!("../src/routes.json")).expect("the committed mapping reads")
}

/// The document a name stands for in the laws of its variables: one that
/// ends in `Counted` asks what the one without that end asks, with the same
/// variables, and the two summaries beside it
/// (`tests/test_operations.py`, `Counted`). One that ends in
/// `CountedMarked` has the variables of that one too, and its labels
/// ([`a_label_asked`]).
fn standing(operation: &str) -> &str {
    let counted = operation.strip_suffix("Marked");
    let counted = counted.filter(|name| name.ends_with("Counted"));
    let operation = counted.unwrap_or(operation);
    operation.strip_suffix("Counted").unwrap_or(operation)
}

/// Whether `name` is one of the twenty labels that a document whose name ends
/// in `CountedMarked` narrows the open work by.
fn a_label_asked(operation: &str, name: &str) -> bool {
    let number = name.strip_prefix("label").and_then(|n| n.parse().ok());
    operation.ends_with("CountedMarked") && number.is_some_and(|n: usize| n < 20)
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
/// flight, or an adapter word the component names when it is a plain
/// value. Nothing else is an instance word. The ruled departure the
/// board's closed and target reads add: on those four documents alone,
/// the paging cursor and the closed stamp are words the component gives
/// itself, each a plain value of its kind (`cursor`, `datetime`), which
/// [`Mapping::graphql_words_are_the_hosts`] holds to the table; the
/// milestone of the target stays the port call's own word.
#[test]
fn owner_and_name_are_the_only_instance_words_of_a_persisted_route() {
    let m = committed();
    for route in m.routes.iter().filter(|r| r.kind == Kind::Graphql) {
        for variable in &route.variables {
            if variable.source == "adapter" {
                // The component's own plain values, by ruling: the
                // issue number and the page mark the by-number comment
                // edits walk carries, the issue number the document of a
                // text and its last edit is asked by
                // (tehas-app/tehas-plugin-github#196), the page
                // marks the walks of the last window carry on the two
                // last-page documents, the board's own page cursor and
                // closed stamp on its four documents, the page cursor
                // the changes walk carries on the four pulls-list
                // documents, and the seven words the open changes walk
                // speaks itself: the cursor of the two queue pages, the
                // number and the files mark of the later files pages,
                // the number of the one-change and the two events
                // questions (tehas-app/tehas-plugin-github#145), and
                // the number of the ticket the board's apart history
                // reads ask by, which no open-work port call names, the
                // page mark the walked parts of a ticket carry, and the page
                // mark the tags walk carries on the tags document and its
                // time-ordered twin. Beside these the labels the open work
                // is narrowed by.
                let label = a_label_asked(&route.operation, &variable.name);
                assert!(
                    (label && variable.ty == "label")
                        || matches!(
                            (
                                standing(&route.operation),
                                variable.name.as_str(),
                                variable.ty.as_str()
                            ),
                            ("BodyEdit" | "IssueText", "number", "number")
                            | ("IssueCommentEdits", "number", "number")
                            | ("IssueCommentEdits", "cursor", "cursor")
                            // The smaller pages of a list that carries
                            // texts: the size, and the versions of a
                            // history, are the walk's own words.
                            | ("IssueCommentEditsPage", "number", "number")
                            | ("IssueCommentEditsPage", "cursor", "cursor")
                            | ("IssueCommentEditsPage", "first", "number")
                            | ("IssueCommentEditsPage", "versions", "number")
                            | ("BodyHistory", "number", "number")
                            | ("PullByNumber", "number", "number")
                            | ("IssueEvents", "cursor", "cursor")
                            | ("IssueEventsLast", "number", "number")
                            | ("IssueEventsLast", "cursor", "cursor")
                            | ("PullEventsLast", "cursor", "cursor")
                            | ("BoardClosed", "after", "cursor")
                            | ("BoardClosed", "since", "datetime")
                            | ("BoardClosedClosers", "after", "cursor")
                            | ("BoardClosedClosers", "since", "datetime")
                            | ("BoardTarget", "after", "cursor")
                            | ("BoardTarget", "since", "datetime")
                            | ("BoardTargetClosers", "after", "cursor")
                            | ("BoardTargetClosers", "since", "datetime")
                            | ("IssueList", "cursor", "cursor")
                            | ("IssueParts", "cursor", "cursor")
                            | ("IssueListMarked", "cursor", "cursor")
                            | ("IssueListMarked", "label", "label")
                            | ("SearchIssuesPage", "cursor", "cursor")
                            | ("SearchIssues", "q", "text(255)")
                            | ("SearchIssuesPage", "q", "text(255)")
                            | ("SearchCount", "q", "text(255)")
                            | ("ClosedSince", "cursor", "cursor")
                            | ("ClosedSince", "since", "datetime")
                            | ("ClosedSinceMarked", "cursor", "cursor")
                            | ("ClosedSinceMarked", "label", "label")
                            | ("ClosedSinceMarked", "since", "datetime")
                            | ("DeltaIssues", "cursor", "cursor")
                            | ("DeltaIssues", "since", "datetime")
                            | ("DeltaPullsOldest", "cursor", "cursor")
                            | ("DeltaIssuesPage", "cursor", "cursor")
                            | ("DeltaIssuesPage", "since", "datetime")
                            | ("DeltaIssuesPage", "first", "number")
                            | ("DeltaPullsOldestPage", "cursor", "cursor")
                            | ("DeltaPullsOldestPage", "first", "number")
                            // the page mark the marks walk carries on
                            // both labels documents.
                            | ("LabelsHeld", "cursor", "cursor")
                            | ("LabelsWithIds", "cursor", "cursor")
                            | ("PullsList", "after", "cursor")
                            | ("PullsListBodies", "after", "cursor")
                            | ("PullsListViewer", "after", "cursor")
                            | ("PullsListViewerBodies", "after", "cursor")
                            | ("PullsListPage", "after", "cursor")
                            | ("PullsListPage", "first", "number")
                            | ("PullsListViewerPage", "after", "cursor")
                            | ("PullsListViewerPage", "first", "number")
                            | ("PullsListBodiesPage", "after", "cursor")
                            | ("PullsListBodiesPage", "first", "number")
                            | ("PullsListViewerBodiesPage", "after", "cursor")
                            | ("PullsListViewerBodiesPage", "first", "number")
                            | ("BoardPulls", "cursor", "cursor")
                            | ("BoardPullsFiles", "cursor", "cursor")
                            | ("ChangeCloses", "number", "number")
                            | ("ChangeCloses", "after", "cursor")
                            | ("OpenPulls", "after", "cursor")
                            | ("TicketClosers", "number", "number")
                            | ("TicketClosers", "after", "cursor")
                            | ("TicketClosers", "every", "bool")
                            | ("BoardMoreFiles", "number", "number")
                            | ("BoardMoreFiles", "files", "cursor")
                            | ("OpenWork", "cursor", "cursor")
                            | ("OpenWorkEvents", "cursor", "cursor")
                            | ("OpenWorkChanges", "cursor", "cursor")
                            | ("OpenWorkEventsChanges", "cursor", "cursor")
                            // The notes twins: the page size and the
                            // note window the walk halves and names
                            // itself, beside the page mark, and the
                            // window and back mark of the one-ticket
                            // twin (tehas-app/tehas-plugin-github#300).
                            | ("OpenWorkNotes", "cursor", "cursor")
                            | ("OpenWorkNotes", "first", "number")
                            | ("OpenWorkNotes", "notes", "number")
                            | ("OpenWorkChangesNotes", "cursor", "cursor")
                            | ("OpenWorkChangesNotes", "first", "number")
                            | ("OpenWorkChangesNotes", "notes", "number")
                            | ("OpenWorkEventsNotes", "cursor", "cursor")
                            | ("OpenWorkEventsNotes", "first", "number")
                            | ("OpenWorkEventsNotes", "notes", "number")
                            | ("OpenWorkEventsChangesNotes", "cursor", "cursor")
                            | ("OpenWorkEventsChangesNotes", "first", "number")
                            | ("OpenWorkEventsChangesNotes", "notes", "number")
                            | ("OneTicketClosers", "number", "number")
                            | ("OneTicketNotes", "number", "number")
                            | ("OneTicketNotes", "notes", "number")
                            | ("OneTicketNotes", "before", "cursor")
                            | ("BoardOnePull", "number", "number")
                            | ("PullEvents", "number", "number")
                            | ("PullEvents", "cursor", "cursor")
                            | ("PullEventsLast", "number", "number")
                            | ("Tags", "after", "cursor")
                            | ("BranchChecksPage", "after", "cursor")
                            | ("TagsByTime", "after", "cursor")
                            // The twins that select a ticket's move
                            // beside the other events speak the words
                            // of the documents they are twins of.
                            | ("IssueEventsMoved", "cursor", "cursor")
                            | ("IssueEventsLastMoved", "number", "number")
                            | ("IssueEventsLastMoved", "cursor", "cursor")
                            | ("OpenWorkEventsMoved", "cursor", "cursor")
                            | ("OpenWorkEventsChangesMoved", "cursor", "cursor")
                            | ("OpenWorkEventsNotesMoved", "cursor", "cursor")
                            | ("OpenWorkEventsNotesMoved", "first", "number")
                            | ("OpenWorkEventsNotesMoved", "notes", "number")
                            | ("OpenWorkEventsChangesNotesMoved", "cursor", "cursor")
                            | ("OpenWorkEventsChangesNotesMoved", "first", "number")
                            | ("OpenWorkEventsChangesNotesMoved", "notes", "number")
                            // The tickets one question of several
                            // asks, for a call asks more than one;
                            // what it takes of each: its lists, and
                            // how many of its newest notes.
                            | ("WorkItems", "n0", "number")
                            | ("WorkItems", "use0", "bool")
                            | ("WorkItems", "n1", "number")
                            | ("WorkItems", "use1", "bool")
                            | ("WorkItems", "n2", "number")
                            | ("WorkItems", "use2", "bool")
                            | ("WorkItems", "events", "bool")
                            | ("WorkItems", "changes", "bool")
                            | ("WorkItems", "every", "bool")
                            | ("WorkItems", "noted", "bool")
                            | ("WorkItems", "notes", "number")
                        ),
                    "{}: the variable {} is no ruled adapter word",
                    route.operation,
                    variable.name
                );
                continue;
            }
            let want = match variable.name.as_str() {
                "owner" | "name" => "instance",
                "after" | "since"
                    if matches!(
                        route.operation.as_str(),
                        "BoardClosed" | "BoardClosedClosers" | "BoardTarget" | "BoardTargetClosers"
                    ) =>
                {
                    "adapter"
                }
                // The walks of the filtered tickets reads: the page mark
                // the walked pages carry, the stamp of the closed walk,
                // and the search string of the walked search and of the
                // count, all words the component names itself; each
                // marked twin rides its plain twin's words.
                "cursor"
                    if matches!(
                        route.operation.as_str(),
                        "IssueList"
                            | "IssueListMarked"
                            | "SearchIssuesPage"
                            | "ClosedSince"
                            | "ClosedSinceMarked"
                            | "DeltaIssues"
                            | "DeltaIssuesPage"
                            | "DeltaPullsOldest"
                            | "DeltaPullsOldestPage"
                            | "LabelsHeld"
                            | "LabelsWithIds"
                    ) =>
                {
                    "adapter"
                }
                "since"
                    if matches!(
                        route.operation.as_str(),
                        "ClosedSince" | "ClosedSinceMarked" | "DeltaIssues" | "DeltaIssuesPage"
                    ) =>
                {
                    "adapter"
                }
                // The one label the marked walks ask, named by the mark
                // table for the single mark the read walks under.
                "label"
                    if matches!(
                        route.operation.as_str(),
                        "IssueListMarked" | "ClosedSinceMarked"
                    ) =>
                {
                    "adapter"
                }
                "q" if matches!(
                    route.operation.as_str(),
                    "SearchIssues" | "SearchIssuesPage" | "SearchCount"
                ) =>
                {
                    "adapter"
                }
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

/// The longest value a variable of the word `ty` takes, as it stands in
/// JSON. Every byte of a text may take two there.
fn longest(ty: &str) -> String {
    let ty = ty.trim_end_matches('?');
    let quoted = |bytes: usize| format!("\"{}\"", "x".repeat(bytes));
    let text = ty.strip_prefix("text(").and_then(|n| n.strip_suffix(')'));
    match (ty, text) {
        ("number", _) => "9".repeat(10),
        ("bool", _) => "false".to_string(),
        ("cursor", _) => quoted(256),
        (_, Some(max)) => quoted(2 * max.parse::<usize>().expect("a length")),
        _ => panic!("{ty}: no longest value is told here"),
    }
}

/// The host sends a persisted document as one JSON object of its text, its
/// name and its variables, and takes 20480 bytes of it at most. The
/// questions for what a page did not give of a change or of a ticket are
/// inside that with the longest word in every variable.
#[test]
fn the_questions_past_a_page_fit_the_hosts_body_with_their_longest_words() {
    let m = committed();
    let list = corpus::persisted().expect("the persisted list validates");
    for (name, most) in [
        ("ChangeCloses", 2_000),
        ("OpenPulls", 2_050),
        ("TicketClosers", 2_900),
    ] {
        let document = list.iter().find(|o| o.name == name).expect(name);
        let route = m.routes.iter().find(|r| r.operation == name).expect(name);
        let given: Vec<String> = route
            .variables
            .iter()
            .map(|v| format!("\"{}\":{}", v.name, longest(&v.ty)))
            .collect();
        let text = Value::from(document.text.as_str()).to_string();
        let body = format!(
            "{{\"operationName\":\"{name}\",\"query\":{text},\"variables\":{{{}}}}}",
            given.join(",")
        );
        assert!(serde_json::from_str::<Value>(&body).is_ok(), "{body}");
        assert!(
            body.len() <= most && most <= 20_480,
            "{name}: {}",
            body.len()
        );
    }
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

/// The page-mark words kept by ruling, beside the `ids` above: the
/// document declares `String` and the table answers with the committed
/// word `cursor`, the page mark's own shape, the word the by-number
/// comment edits walk carries between pages, the walks of the last
/// window carry on the two last-page documents, and the walks of the
/// whole window on the two forward ones.
const MARK_EXCEPTIONS: [(&str, &str); 14] = [
    ("IssueCommentEdits", "cursor"),
    ("IssueCommentEditsPage", "cursor"),
    ("IssueEvents", "cursor"),
    ("IssueEventsLast", "cursor"),
    ("IssueEventsMoved", "cursor"),
    ("IssueEventsLastMoved", "cursor"),
    ("PullEvents", "cursor"),
    ("PullEventsLast", "cursor"),
    ("IssueList", "cursor"),
    ("IssueListMarked", "cursor"),
    ("IssueParts", "cursor"),
    ("SearchIssuesPage", "cursor"),
    ("ClosedSince", "cursor"),
    ("ClosedSinceMarked", "cursor"),
];

/// The ruled deviations of the board's closed and target reads, beside
/// [`ID_EXCEPTIONS`]: the paging cursor of the four documents, each a
/// plain `String` of its document, held to the table's word `cursor`
/// by the ruling, so the page cursor the component gives itself follows
/// the rules of the table for words of its kind; the closed stamp needs
/// no row, its `DateTime!` and the table's `datetime` agree, and the
/// milestone of the target stays the port call's word. Beside these the
/// four documents of the deltas, whose paging cursors are likewise plain
/// `String`s of their documents held to the table's word `cursor`, the
/// words the component gives itself as it pages the lists over (the
/// deltas' own passes, tehas-app/tehas-plugin-github#143), and the
/// paging cursor of the four pulls-list documents, the word the changes
/// walk carries page to page, and the two queue-page cursors and the
/// files mark of the open changes walk, the marks it carries under the
/// pages it turns (tehas-app/tehas-plugin-github#145), the page marks
/// of the four notes twins beside their standing documents and the
/// back mark of the one-ticket twin, the marks the notes walk carries
/// under the pages it turns back (tehas-app/tehas-plugin-github#300),
/// and the page mark the tags walk carries on the tags document and
/// its time-ordered twin, and the one the labels walk carries on its
/// two documents.
const CURSOR_EXCEPTIONS: [(&str, &str); 40] = [
    ("BoardClosed", "after"),
    ("BoardClosedClosers", "after"),
    ("BoardTarget", "after"),
    ("BoardTargetClosers", "after"),
    ("DeltaIssues", "cursor"),
    ("DeltaPullsOldest", "cursor"),
    ("DeltaIssuesPage", "cursor"),
    ("DeltaPullsOldestPage", "cursor"),
    ("PullsList", "after"),
    ("PullsListBodies", "after"),
    ("PullsListViewer", "after"),
    ("PullsListViewerBodies", "after"),
    ("PullsListPage", "after"),
    ("PullsListViewerPage", "after"),
    ("PullsListBodiesPage", "after"),
    ("PullsListViewerBodiesPage", "after"),
    ("BoardPulls", "cursor"),
    ("BoardPullsFiles", "cursor"),
    ("BoardMoreFiles", "files"),
    ("ChangeCloses", "after"),
    ("OpenPulls", "after"),
    ("TicketClosers", "after"),
    ("OpenWork", "cursor"),
    ("OpenWorkEvents", "cursor"),
    ("OpenWorkChanges", "cursor"),
    ("OpenWorkEventsChanges", "cursor"),
    ("OpenWorkNotes", "cursor"),
    ("OpenWorkChangesNotes", "cursor"),
    ("OpenWorkEventsNotes", "cursor"),
    ("OpenWorkEventsChangesNotes", "cursor"),
    ("OpenWorkEventsMoved", "cursor"),
    ("OpenWorkEventsChangesMoved", "cursor"),
    ("OpenWorkEventsNotesMoved", "cursor"),
    ("OpenWorkEventsChangesNotesMoved", "cursor"),
    ("OneTicketNotes", "before"),
    ("Tags", "after"),
    ("BranchChecksPage", "after"),
    ("TagsByTime", "after"),
    ("LabelsHeld", "cursor"),
    ("LabelsWithIds", "cursor"),
];

/// The ruled deviation of the deltas' issues document: the stamp of the
/// changed-since filter, a nullable `DateTime` of the document, held to
/// the committed plain word `datetime`, the shape the table's checks
/// take (the deltas' own passes, tehas-app/tehas-plugin-github#143);
/// any other stamp disagreement fails here.
const SINCE_EXCEPTIONS: [(&str, &str); 2] =
    [("DeltaIssues", "since"), ("DeltaIssuesPage", "since")];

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
/// variable the document does not declare. The exceptions stand by
/// ruling on [`ID_EXCEPTIONS`] and [`CURSOR_EXCEPTIONS`]: the four
/// `ids` variables, each an `[ID!]!` of its document, held to the
/// committed scalar word `bigid` until the host has an id type
/// (tehas-app/tehas-factory#4604), and the four paging cursors of the
/// board's closed and target reads, each a `String` of its document,
/// held to the table's `cursor`, beside the deltas' two cursors of the
/// same ruling and the deltas' changed-since stamp of [`SINCE_EXCEPTIONS`];
/// any other disagreement fails here.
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
            if ID_EXCEPTIONS.contains(&(standing(&route.operation), name.as_str())) {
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
            if MARK_EXCEPTIONS.contains(&(standing(&route.operation), name.as_str()))
                || CURSOR_EXCEPTIONS.contains(&(standing(&route.operation), name.as_str()))
            {
                if document_ty != "String" || held != Some("cursor") {
                    failures.push(format!(
                        "{}\t{}\t{}\t{document_ty} is no String of the ruling",
                        route.operation,
                        name,
                        held.unwrap_or("<none>"),
                    ));
                }
                continue;
            }
            if SINCE_EXCEPTIONS.contains(&(standing(&route.operation), name.as_str())) {
                if document_ty != "DateTime" || held != Some("datetime") {
                    failures.push(format!(
                        "{}\t{}\t{}\t{document_ty} is no DateTime of the ruling",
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

/// The plain kinds the host's gate fills for an `adapter` word of a
/// persisted route: the shapes it reads on its own, the law of
/// [`routes::check_value`] over each.
const ADAPTER_KINDS: [&str; 6] = ["number", "bigid", "bool", "datetime", "label", "cursor"];

/// The new law of the host's side, a standing rule for every head that
/// moves the table: over the generated `src/routes.json`, no variable of
/// source `adapter` is a list, on any route, the host's gate refusing
/// one; and on a persisted route every such variable carries a ty that
/// is one of [`ADAPTER_KINDS`], or the text of the search word `q`. Each
/// breach names its route and its variable (the ruler's reading of the
/// gate, tehas-app/tehas-plugin-github#305).
#[test]
fn an_adapter_word_of_a_persisted_route_is_a_plain_value_alone() {
    let m = committed();
    let mut lists: Vec<String> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    for route in &m.routes {
        for var in &route.variables {
            if var.source != "adapter" {
                continue;
            }
            if var.ty.starts_with("list(") {
                lists.push(format!("{}\t{}\t{}", route.operation, var.name, var.ty));
            } else if route.kind == Kind::Graphql
                && !ADAPTER_KINDS.contains(&var.ty.as_str())
                && !(var.name == "q" && text_word(&var.ty))
            {
                others.push(format!("{}\t{}\t{}", route.operation, var.name, var.ty));
            }
        }
    }
    lists.sort();
    others.sort();
    assert!(
        lists.is_empty(),
        "{} adapter variables of the table are lists, which the host's gate refuses:\n{}",
        lists.len(),
        lists.join("\n")
    );
    assert!(
        others.is_empty(),
        "{} adapter words of the persisted routes carry no plain kind of the gate:\n{}",
        others.len(),
        others.join("\n")
    );
    // The law speaks of the table that stands, not of an empty one.
    let marked = m
        .routes
        .iter()
        .filter(|r| r.kind == Kind::Graphql)
        .flat_map(|r| &r.variables)
        .filter(|v| v.source == "adapter" && v.ty == "label")
        .count();
    assert_eq!(
        marked,
        2 + 2 * 20,
        "the two marked roads carry the label word, the two of the open work twenty each"
    );
}

/// The eight history reads, each of which names the site's item types
/// for what happened on a work item by its `types` variable: the six
/// standing reads and the two events twins of the notes family, whose
/// events arms their documents carry unchanged.
const HISTORY_READS: [&str; 8] = [
    "IssueEvents",
    "IssueEventsLast",
    "IssueFirstLast",
    "IssueFirstWhole",
    "OpenWorkEvents",
    "OpenWorkEventsChanges",
    "OpenWorkEventsNotes",
    "OpenWorkEventsChangesNotes",
];

/// The reads that select a ticket's move into the project beside the
/// fourteen kinds: the twins of the history reads an ask for the unknown
/// kind takes, and the question of several tickets.
const MOVE_READS: [&str; 7] = [
    "IssueEventsMoved",
    "IssueEventsLastMoved",
    "OpenWorkEventsMoved",
    "OpenWorkEventsChangesMoved",
    "OpenWorkEventsNotesMoved",
    "OpenWorkEventsChangesNotesMoved",
    "WorkItems",
];

/// The row of a ticket's move, the last of the reads of [`MOVE_READS`].
const MOVE_ROW: (&str, &str) = ("unknown", "TRANSFERRED_EVENT");

/// The fourteen kinds of the history with the site's word for each, in
/// the table's order: the kinds the caller's own kebab words, the
/// words the site's upper form. The rows are closed.
const HISTORY_ROWS: [(&str, &str); 14] = [
    ("marked", "LABELED_EVENT"),
    ("unmarked", "UNLABELED_EVENT"),
    ("assigned", "ASSIGNED_EVENT"),
    ("unassigned", "UNASSIGNED_EVENT"),
    ("targeted", "MILESTONED_EVENT"),
    ("targeted", "DEMILESTONED_EVENT"),
    ("retitled", "RENAMED_TITLE_EVENT"),
    ("closed", "CLOSED_EVENT"),
    ("reopened", "REOPENED_EVENT"),
    ("kind", "ISSUE_TYPE_ADDED_EVENT"),
    ("kind", "ISSUE_TYPE_CHANGED_EVENT"),
    ("kind", "ISSUE_TYPE_REMOVED_EVENT"),
    ("blocker-added", "BLOCKED_BY_ADDED_EVENT"),
    ("blocker-removed", "BLOCKED_BY_REMOVED_EVENT"),
];

/// The law of the history's item type rows: each of the eight history
/// reads carries the fourteen kinds as `words` rows of its `types`
/// variable, the same rows in the same order, each of the reads that
/// select a move the row of it after them, and no other variable of the
/// table carries rows. Each of a read's rows is an item type its document
/// selects by name. The host turns the caller's words by them
/// once both halves stand: a named kind the rows do not carry leaves
/// that route out of the call (tehas-app/tehas-plugin-github#230).
#[test]
fn the_history_reads_carry_the_fourteen_rows() {
    let m = committed();
    let mut carried = 0;
    let moved: Vec<(&str, &str)> = HISTORY_ROWS.into_iter().chain([MOVE_ROW]).collect();
    let reads = HISTORY_READS
        .into_iter()
        .map(|name| (name, HISTORY_ROWS.to_vec()))
        .chain(MOVE_READS.into_iter().map(|name| (name, moved.clone())));
    let reads: Vec<(&str, Vec<(&str, &str)>)> = reads.collect();
    for (name, _) in &reads {
        assert!(
            m.routes.iter().any(|r| r.operation == *name),
            "{name} stands in no route of the table"
        );
    }
    for route in &m.routes {
        let name = route.operation.as_str();
        let Some((_, want)) = reads.iter().find(|(read, _)| *read == standing(name)) else {
            continue;
        };
        let types: Vec<&Variable> = route
            .variables
            .iter()
            .filter(|v| v.name == "types")
            .collect();
        let [types] = types.as_slice() else {
            panic!("{name}: its types variable is not exactly one");
        };
        let rows: Vec<(&str, &str)> = types
            .words
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: its types variable carries no rows"))
            .iter()
            .map(|row| (row.kind.as_str(), row.word.as_str()))
            .collect();
        assert_eq!(&rows, want, "{name}: its types rows differ");
        let text = &corpus::document(name).expect("its document").text;
        for (_, item) in rows {
            let typename = github_adapter::reads_graphql::typename_of(item);
            assert!(
                text.contains(&format!("... on {typename} {{ createdAt")),
                "{name}: {item} is not selected with its time"
            );
        }
        carried += 1;
    }
    let holding = m
        .routes
        .iter()
        .flat_map(|r| r.variables.iter())
        .filter(|v| v.words.is_some())
        .count();
    assert_eq!(
        holding, carried,
        "a variable beside the history reads carries rows"
    );
}

// ---------------------------------------------------------------- the
// corpus laws: the corpus as these laws read it. The tokenizer is the
// factory's, ported: fields, aliases, arguments, inline fragments and
// directives. The words the laws hold to stand in the manifest's reach
// answers, read below; the plain words of the laws themselves stand in
// their code.

/// One field of a selection: its name, its alias as the answer sees it,
/// its arguments as written, and its selection where it holds an object.
struct Field {
    name: String,
    alias: Option<String>,
    args: Vec<(String, String)>,
    sel: Option<Selection>,
}

/// One inline fragment of a selection.
struct Fragment {
    ty: String,
    sel: Selection,
}

/// One branch of a selection: a field or an inline fragment.
enum Item {
    Field(Field),
    Fragment(Fragment),
}

type Selection = Vec<Item>;

/// One operation of the corpus as read.
struct Parsed {
    name: String,
    kind: String,
    /// The names of the declared variables, without their `$`.
    vars: Vec<String>,
    roots: Selection,
}

/// The key of a field as the answer names it.
fn key_of(f: &Field) -> &str {
    f.alias.as_deref().unwrap_or(&f.name)
}

struct Reader<'a> {
    t: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Reader<'a> {
        Reader {
            t: text.as_bytes(),
            i: 0,
        }
    }

    fn slice(&self, from: usize, to: usize) -> Result<&'a str, String> {
        std::str::from_utf8(&self.t[from..to]).map_err(|_| "the name is not text".to_string())
    }

    fn ws(&mut self) {
        while self.i < self.t.len() && matches!(self.t[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn peek(&mut self, c: u8) -> Result<bool, String> {
        self.ws();
        Ok(self.i < self.t.len() && self.t[self.i] == c)
    }

    fn expect(&mut self, c: u8) -> Result<(), String> {
        if !self.peek(c)? {
            return Err(format!("expected {}", c as char));
        }
        self.i += 1;
        Ok(())
    }

    /// A name: letters, digits and `_`.
    fn name(&mut self) -> Result<String, String> {
        self.ws();
        let from = self.i;
        while self.i < self.t.len()
            && (self.t[self.i].is_ascii_alphanumeric() || self.t[self.i] == b'_')
        {
            self.i += 1;
        }
        if from == self.i {
            return Err("no name where one is asked".to_string());
        }
        Ok(self.slice(from, self.i)?.to_string())
    }

    /// A name only if one comes next.
    fn try_name(&mut self) -> Result<Option<String>, String> {
        self.ws();
        if self.i < self.t.len() && (self.t[self.i].is_ascii_alphabetic() || self.t[self.i] == b'_')
        {
            self.name().map(Some)
        } else {
            Ok(None)
        }
    }

    /// The value of an argument: a variable kept whole, anything else
    /// kept as a word.
    fn value(&mut self) -> Result<String, String> {
        self.ws();
        if self.peek(b'$')? {
            self.i += 1;
            let n = self.name()?;
            return Ok(format!("${n}"));
        }
        if self.peek(b'[')? || self.peek(b'{')? {
            let open = self.t[self.i];
            let close = if open == b'[' { b']' } else { b'}' };
            let mut depth = 0usize;
            while self.i < self.t.len() {
                if self.t[self.i] == open {
                    depth += 1;
                } else if self.t[self.i] == close {
                    depth -= 1;
                }
                self.i += 1;
                if depth == 0 {
                    break;
                }
            }
            return Ok("...".to_string());
        }
        let from = self.i;
        while self.i < self.t.len() && !matches!(self.t[self.i], b',' | b')' | b' ' | b'\n' | b'\t')
        {
            self.i += 1;
        }
        Ok(self.slice(from, self.i)?.to_string())
    }

    /// The arguments of a field, `(` name `:` value pairs `)`, if any.
    fn args(&mut self) -> Result<Vec<(String, String)>, String> {
        if !self.peek(b'(')? {
            return Ok(Vec::new());
        }
        self.expect(b'(')?;
        let mut out = Vec::new();
        loop {
            if self.peek(b')')? {
                self.expect(b')')?;
                return Ok(out);
            }
            let n = self.name()?;
            self.expect(b':')?;
            let v = self.value()?;
            out.push((n, v));
            if self.peek(b',')? {
                self.expect(b',')?;
            }
        }
    }

    /// The directives of a field, `@name(args)`, as many as come, read
    /// and dropped.
    fn directives(&mut self) -> Result<(), String> {
        while self.peek(b'@')? {
            self.expect(b'@')?;
            let _ = self.name()?;
            let _ = self.args()?;
        }
        Ok(())
    }

    /// A selection set `{ ... }` of fields and inline fragments. A named
    /// fragment spread is a failure of the law, read as one here.
    fn selection(&mut self) -> Result<Selection, String> {
        self.expect(b'{')?;
        let mut out = Selection::new();
        loop {
            if self.peek(b'}')? {
                self.expect(b'}')?;
                return Ok(out);
            }
            if self.peek(b'.')? {
                self.expect(b'.')?;
                self.expect(b'.')?;
                self.expect(b'.')?;
                if self.try_name()?.as_deref() == Some("on") {
                    let ty = self.name()?;
                    let _ = self.args()?;
                    self.directives()?;
                    let sel = self.selection()?;
                    out.push(Item::Fragment(Fragment { ty, sel }));
                } else {
                    let n = self.name()?;
                    return Err(format!("{n}: a named fragment spread"));
                }
                continue;
            }
            let first = self.name()?;
            let (alias, field) = if self.peek(b':')? {
                self.expect(b':')?;
                (Some(first), self.name()?)
            } else {
                (None, first)
            };
            let args = self.args()?;
            self.directives()?;
            let sel = if self.peek(b'{')? {
                Some(self.selection()?)
            } else {
                None
            };
            out.push(Item::Field(Field {
                name: field,
                alias,
                args,
                sel,
            }));
        }
    }

    /// One operation: `query Name($v: T, ...) { ... }`.
    fn operation(&mut self) -> Result<Parsed, String> {
        let kind = self.name()?;
        let name = self.name()?;
        let mut vars = Vec::new();
        if self.peek(b'(')? {
            self.expect(b'(')?;
            loop {
                if self.peek(b')')? {
                    self.expect(b')')?;
                    break;
                }
                if self.peek(b'$')? {
                    self.i += 1;
                    vars.push(self.name()?);
                    self.expect(b':')?;
                    let _ = self.value()?;
                    if self.peek(b'!')? {
                        self.i += 1;
                    }
                } else {
                    return Err("a variable of no $".to_string());
                }
                if self.peek(b',')? {
                    self.expect(b',')?;
                }
            }
        }
        let roots = self.selection()?;
        Ok(Parsed {
            name,
            kind,
            vars,
            roots,
        })
    }
}

/// The corpus, read once per law: every document of the persisted list
/// parsed, and the one operation the text holds named as the list names
/// it. A document the parser refuses, or one that names itself other
/// than its entry, fails here, before any law reads it.
fn corpus() -> Vec<Parsed> {
    let list = corpus::persisted().expect("the persisted list validates");
    list.iter()
        .map(|o| {
            let mut r = Reader::new(&o.text);
            let p = r
                .operation()
                .unwrap_or_else(|why| panic!("{}: {why}", o.name));
            assert_eq!(p.name, o.name, "{}: names itself {}", o.name, p.name);
            p
        })
        .collect()
}

/// The fields of a selection, inline fragments aside.
fn fields(sel: &Selection) -> Vec<(&str, &Field)> {
    sel.iter()
        .filter_map(|i| match i {
            Item::Field(f) => Some((key_of(f), f)),
            Item::Fragment(_) => None,
        })
        .collect()
}

/// Whether a selection holds a field of that name.
fn has(sel: &Selection, name: &str) -> bool {
    sel.iter().any(|i| match i {
        Item::Field(f) => f.name == name,
        Item::Fragment(_) => false,
    })
}

/// The manifest's reach answers: the words these laws hold the corpus
/// to, from `tehas-plugin.json` and from no factory table.
struct Answers {
    /// Each named root of the answers with its kind: own, found, self,
    /// or ids.
    roots: BTreeMap<String, String>,
    identity_number: String,
    identity_name: String,
    references: Vec<String>,
    accounts: Vec<String>,
    account_keys: Vec<String>,
    self_keys: Vec<String>,
    connection: Vec<String>,
    items: String,
    linked: Vec<String>,
    search_field: String,
    search_argument: String,
    search_key: String,
}

/// One text array of the answers.
fn words(list: &Value, what: &str) -> Vec<String> {
    list.as_array()
        .unwrap_or_else(|| panic!("the manifest answers hold no {what} array"))
        .iter()
        .map(|w| {
            w.as_str()
                .unwrap_or_else(|| panic!("the manifest answers word of {what} is no text"))
                .to_string()
        })
        .collect()
}

/// One text of the answers.
fn word(value: &Value, what: &str) -> String {
    value
        .as_str()
        .unwrap_or_else(|| panic!("the manifest answers hold no {what}"))
        .to_string()
}

/// The reach answers of the committed manifest. The rules hold the
/// corpus to these words; one missing fails the law that reads it.
fn answers() -> Answers {
    let manifest: Value =
        serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is json");
    let reach = &manifest["adapter"]["reach"];
    let a = &reach["answers"];
    let roots = a["roots"]
        .as_object()
        .expect("the manifest answers hold no roots")
        .iter()
        .map(|(k, v)| (k.clone(), word(v, "the kind of a root")))
        .collect();
    Answers {
        roots,
        identity_number: word(&a["identity"]["number"], "the identity number"),
        identity_name: word(&a["identity"]["name"], "the identity name"),
        references: words(&a["references"], "references"),
        accounts: words(&a["accounts"], "accounts"),
        account_keys: words(&a["account_keys"], "account keys"),
        self_keys: words(&a["self_keys"], "self keys"),
        connection: words(&a["connection"], "connection"),
        items: word(&a["items"], "the items key"),
        linked: words(&a["linked"], "linked keys"),
        search_field: word(&reach["search"]["field"], "the search field"),
        search_argument: word(&reach["search"]["argument"], "the search argument"),
        search_key: word(&reach["search"]["key"], "the search key"),
    }
}

/// Whether a name is one the walk proves by: aliasing one of these to a
/// name outside the set, or a name outside it to one of these, hides a
/// proof or forges one. The references come from the answers; the plain
/// names are words of the laws and stand in their code.
fn proof_key(a: &Answers, name: &str) -> bool {
    const PLAIN: [&str; 10] = [
        "nameWithOwner",
        "repository",
        "baseRepository",
        "headRepository",
        "id",
        "login",
        "owner",
        "viewer",
        "nodes",
        "search",
    ];
    PLAIN.contains(&name) || a.references.iter().any(|k| k == name)
}

/// Whether a name classifies as a linked node, an account, a reference,
/// the shape of a connection or an identity, each read from the
/// answers. `headRepository` and `app` are words of the laws beside
/// them: the fork of a pull request, and the app of a bot actor. The
/// root's own keys are checked by their own law.
fn classified(a: &Answers, name: &str) -> bool {
    a.linked.iter().any(|k| k == name)
        || a.accounts.iter().any(|k| k == name)
        || a.references.iter().any(|k| k == name)
        || a.connection.iter().any(|k| k == name)
        || name == a.identity_number
        || name == a.identity_name
        || ["headRepository", "app"].contains(&name)
}

/// The identity a reference branch must select: `repository` or
/// `baseRepository` of the identity's number and name alone, as the
/// answers name them.
fn identity_branch(sel: &Selection, why: &str, a: &Answers) -> Result<(), String> {
    let id = fields(sel)
        .into_iter()
        .find(|(_, f)| f.name == "repository" || f.name == "baseRepository");
    let Some((_, f)) = id else {
        return Err(format!("{why}: no repository of its own"));
    };
    let Some(inner) = &f.sel else {
        return Err(format!("{why}: a repository of no selection"));
    };
    let keys: Vec<&str> = fields(inner).into_iter().map(|(k, _)| k).collect();
    let want = [a.identity_number.as_str(), a.identity_name.as_str()];
    if keys.len() != want.len() || !want.iter().all(|k| keys.contains(k)) {
        return Err(format!("{why}: its repository is {keys:?}"));
    }
    Ok(())
}

/// The reference law over one reference field: a connection of the
/// answers' keys alone, whose items, or the object itself where it is
/// no connection, selects its repository's identity in every branch
/// but the `Commit`.
fn reference_law(f: &Field, why: &str, a: &Answers) -> Result<(), String> {
    let sel = f
        .sel
        .as_ref()
        .ok_or_else(|| format!("{why}: a reference of no selection"))?;
    let connection = has(sel, &a.items);
    let inner = if connection {
        let conn = &a.connection;
        let keys: Vec<&str> = fields(sel).into_iter().map(|(k, _)| k).collect();
        if !keys.iter().all(|k| conn.iter().any(|c| *c == **k)) {
            return Err(format!("{why}: a connection of {keys:?}"));
        }
        let items = fields(sel)
            .into_iter()
            .find(|(_, x)| x.name == a.items)
            .ok_or_else(|| format!("{why}: no {}", a.items))?;
        items
            .1
            .sel
            .as_ref()
            .ok_or_else(|| format!("{why}: items of no selection"))?
    } else {
        sel
    };
    let fragments: Vec<&Fragment> = inner
        .iter()
        .filter_map(|i| match i {
            Item::Fragment(fr) if fr.ty != "Commit" => Some(fr),
            _ => None,
        })
        .collect();
    // A reference of scalars alone is a count and nothing else: no node
    // of another repository can sit in it. `ClosedMarked` counts its
    // sub-issues this way.
    if !connection
        && fragments.is_empty()
        && inner.iter().all(|i| match i {
            Item::Field(f) => f.sel.is_none(),
            Item::Fragment(_) => false,
        })
    {
        return Ok(());
    }
    if fragments.is_empty() {
        identity_branch(inner, why, a)?;
    } else {
        for fr in fragments {
            identity_branch(&fr.sel, &format!("{why} on {}", fr.ty), a)?;
        }
    }
    Ok(())
}

/// The classification rules of one selection, entered at `path`: every
/// object-valued key classifies, and an account carries the answers'
/// account keys and the shape of a connection alone. `root` says the
/// outermost selection of the operation, whose own keys the root law
/// has named.
fn classification_law(sel: &Selection, root: bool, path: &str, a: &Answers) -> Result<(), String> {
    for item in sel {
        match item {
            Item::Fragment(fr) => {
                classification_law(&fr.sel, false, &format!("{path}{}", fr.ty), a)?;
            }
            Item::Field(f) => {
                let key = key_of(f);
                let here = format!("{path}{key}");
                let Some(inner) = &f.sel else { continue };
                if !root && !classified(a, key) {
                    return Err(format!("{here}: an object-valued key of no class"));
                }
                if !root && a.references.iter().any(|r| r == key) {
                    // The reference law reads a reference: its nodes
                    // are the instance's by their identity, proved by
                    // that law and not classified here.
                    continue;
                }
                if !root && a.accounts.iter().any(|k| k == key) {
                    let mut keys: Vec<&str> = fields(inner).into_iter().map(|(k, _)| k).collect();
                    for item in inner {
                        if let Item::Fragment(fr) = item {
                            keys.extend(fields(&fr.sel).into_iter().map(|(k, _)| k));
                        }
                    }
                    if !keys.iter().all(|k| {
                        a.account_keys.iter().any(|x| x == k) || a.connection.iter().any(|c| c == k)
                    }) {
                        return Err(format!("{here}: an account of {keys:?}"));
                    }
                    continue;
                }
                classification_law(inner, false, &format!("{here}/"), a)?;
            }
        }
    }
    Ok(())
}

/// The alias rules of one selection: no alias that is or shadows a
/// proof key, at the root and in every branch.
fn alias_law(sel: &Selection, path: &str, a: &Answers) -> Result<(), String> {
    for item in sel {
        match item {
            Item::Fragment(fr) => {
                alias_law(&fr.sel, &format!("{path}{}", fr.ty), a)?;
            }
            Item::Field(f) => {
                let key = key_of(f);
                let here = format!("{path}{key}");
                if let Some(alias) = &f.alias {
                    if proof_key(a, alias) != proof_key(a, &f.name) {
                        return Err(format!("{here}: {alias} shadows a proof key"));
                    }
                }
                if let Some(inner) = &f.sel {
                    alias_law(inner, &format!("{here}/"), a)?;
                }
            }
        }
    }
    Ok(())
}

/// The identity rules of one selection: an identity of the number and
/// name alone, a reference of its identity in every branch, and no
/// inline fragment forged as a repository. `root` says the outermost
/// selection of the operation, whose own keys the root law has named.
fn identity_law(sel: &Selection, root: bool, path: &str, a: &Answers) -> Result<(), String> {
    for item in sel {
        match item {
            Item::Fragment(fr) => {
                if ["repository", "baseRepository"].contains(&fr.ty.as_str()) {
                    return Err(format!("{path}... on {}", fr.ty));
                }
                identity_law(&fr.sel, false, &format!("{path}{}", fr.ty), a)?;
            }
            Item::Field(f) => {
                let key = key_of(f);
                let here = format!("{path}{key}");
                let Some(inner) = &f.sel else { continue };
                if !root {
                    if ["repository", "baseRepository"].contains(&key) {
                        let keys: Vec<&str> = fields(inner).into_iter().map(|(k, _)| k).collect();
                        let want = [a.identity_number.as_str(), a.identity_name.as_str()];
                        if keys.len() != want.len() || !want.iter().all(|k| keys.contains(k)) {
                            return Err(format!("{here}: an identity of {keys:?}"));
                        }
                        continue;
                    }
                    if a.references.iter().any(|r| r == key) {
                        reference_law(f, &here, a)?;
                        continue;
                    }
                }
                identity_law(inner, false, &format!("{here}/"), a)?;
            }
        }
    }
    Ok(())
}

/// The roots of one operation, read against the manifest: each is a key
/// of the answers roots, and the roots of one document are one of the
/// shapes the request anchors: an own root alone, a found root alone, a
/// self root alone, an own root with the ids read, or an own root with
/// the credential's own account. The ids read asks its ids by the one
/// variable the caller fills.
fn root_law(p: &Parsed, a: &Answers) -> Result<(), String> {
    let why = |m: String| Err(format!("{}: {m}", p.name));
    let mut counts = [0usize; 4];
    for item in &p.roots {
        let Item::Field(f) = item else {
            return why("a fragment at the root".to_string());
        };
        let kind = match a.roots.get(f.name.as_str()) {
            Some(kind) => kind.as_str(),
            None => return why(format!("a root of {}", f.name)),
        };
        match kind {
            "own" => counts[0] += 1,
            "found" => counts[1] += 1,
            "self" => counts[2] += 1,
            "ids" => {
                counts[3] += 1;
                if f.args != [(kind.to_string(), format!("${kind}"))] {
                    return why(format!("a {} of other arguments", f.name));
                }
                if !p.vars.iter().any(|v| v == kind) {
                    return why(format!("a {} with undeclared ids", f.name));
                }
            }
            other => return why(format!("a root of {} is no kind of the answers", other)),
        }
    }
    if !(counts == [1, 0, 0, 0]
        || counts == [0, 1, 0, 0]
        || counts == [0, 0, 1, 0]
        || counts == [1, 0, 0, 1]
        || counts == [1, 0, 1, 0])
    {
        return why(format!("roots of {counts:?}"));
    }
    Ok(())
}

/// The own law over one own root: every argument is a variable the
/// route fills from the instance, the variable of that name as written,
/// declared by the document and held by the route as its instance word;
/// and every instance word of the route is asked by the root.
fn own_law(p: &Parsed, f: &Field, m: &Mapping) -> Result<(), String> {
    let why = |msg: String| Err(format!("{}: {msg}", p.name));
    let route = m
        .routes
        .iter()
        .find(|r| r.operation == p.name)
        .ok_or_else(|| format!("{}: no route names it", p.name))?;
    let held: Vec<&str> = route
        .variables
        .iter()
        .filter(|v| v.source == "instance")
        .map(|v| v.name.as_str())
        .collect();
    let mut asked: Vec<&str> = Vec::new();
    for (arg, value) in &f.args {
        let Some(var) = value.strip_prefix('$') else {
            return why(format!("an own root argument {arg} is no variable"));
        };
        if arg != var {
            return why(format!("the own root argument {arg} takes ${var}"));
        }
        if !p.vars.iter().any(|v| v == var) {
            return why(format!("an own root with undeclared locator {var}"));
        }
        if !held.contains(&var) {
            return why(format!("the route fills {var} from no instance word"));
        }
        asked.push(var);
    }
    for h in &held {
        if !asked.contains(h) {
            return why(format!(
                "the own root leaves the instance word {h} unfilled"
            ));
        }
    }
    Ok(())
}

/// The found law over one found root: it searches one held variable,
/// the manifest's own search key as the argument the manifest names,
/// declared by the document and held by the route as the port call's
/// word.
fn found_law(p: &Parsed, f: &Field, a: &Answers, m: &Mapping) -> Result<(), String> {
    let why = |msg: String| Err(format!("{}: {msg}", p.name));
    if f.name != a.search_field {
        return why("a found root of another field".to_string());
    }
    let q = f
        .args
        .iter()
        .find(|(n, _)| *n == a.search_argument)
        .ok_or_else(|| format!("{}: a search of no {}", p.name, a.search_argument))?;
    if q.1 != format!("${}", a.search_key) || !p.vars.iter().any(|v| v == &a.search_key) {
        return why(format!(
            "a search whose query is not the searched ${}",
            a.search_key
        ));
    }
    let route = m
        .routes
        .iter()
        .find(|r| r.operation == p.name)
        .ok_or_else(|| format!("{}: no route names it", p.name))?;
    if !route
        .variables
        .iter()
        .any(|v| v.name == a.search_key && v.source != "instance")
    {
        return why(format!(
            "the route holds no searched variable {}",
            a.search_key
        ));
    }
    Ok(())
}

/// The self law over one self root: no argument, the answers' own
/// account keys alone, and no object held: the credential's own
/// account, which no argument reaches.
fn self_law(p: &Parsed, f: &Field, a: &Answers) -> Result<(), String> {
    let why = |msg: String| Err(format!("{}: {msg}", p.name));
    if !f.args.is_empty() {
        return why("a self root of arguments".to_string());
    }
    let sel = f
        .sel
        .as_ref()
        .ok_or_else(|| format!("{}: a self root of no selection", p.name))?;
    let keys: Vec<&str> = fields(sel).into_iter().map(|(k, _)| k).collect();
    if !keys.iter().all(|k| a.self_keys.iter().any(|s| s == k)) {
        return why(format!("a self root of {keys:?}"));
    }
    if sel
        .iter()
        .any(|i| matches!(i, Item::Field(x) if x.sel.is_some()))
    {
        return why("a self root holding an object".to_string());
    }
    Ok(())
}

/// Each root field of every document whose answers kind it is.
fn roots_of<'p>(p: &'p Parsed, a: &Answers, kind: &str) -> Vec<&'p Field> {
    p.roots
        .iter()
        .filter_map(|i| match i {
            Item::Field(f) if a.roots.get(f.name.as_str()).map(String::as_str) == Some(kind) => {
                Some(f)
            }
            _ => None,
        })
        .collect()
}

/// The first corpus law, over every document: the text holds one named
/// operation, a query whose own name is the name the persisted list
/// carries for it. The parser of the laws reads every document whole
/// before any further law runs.
#[test]
fn every_document_holds_one_named_operation() {
    let ops = corpus();
    assert!(!ops.is_empty(), "the corpus holds no document");
    for p in &ops {
        assert_eq!(p.kind, "query", "{}: not a query", p.name);
    }
}

/// The roots law, over every document: each root is a key of the
/// manifest's answers roots, and the roots together hold one of the
/// shapes the request anchors, the ids read asked by its one declared
/// variable.
#[test]
fn every_root_of_a_document_is_a_key_of_the_answers_roots() {
    let a = answers();
    for p in &corpus() {
        root_law(p, &a).unwrap_or_else(|why| panic!("{why}"));
    }
}

/// The own law, over every document: every argument of an own root is
/// a variable the route fills from the instance, and every instance
/// word of the route is asked: a repository read is rooted at the
/// instance's own repository and at no other.
#[test]
fn the_own_root_takes_only_variables_the_route_fills_from_the_instance() {
    let a = answers();
    let m = committed();
    for p in &corpus() {
        for f in roots_of(p, &a, "own") {
            own_law(p, f, &m).unwrap_or_else(|why| panic!("{why}"));
        }
    }
}

/// The found law, over every document: a found root searches one held
/// variable, the search key of the manifest, given as the search
/// argument of the manifest and held by the route.
#[test]
fn the_found_root_searches_one_held_variable() {
    let a = answers();
    let m = committed();
    for p in &corpus() {
        for f in roots_of(p, &a, "found") {
            found_law(p, f, &a, &m).unwrap_or_else(|why| panic!("{why}"));
        }
    }
}

/// The self law, over every document: a self root has no argument,
/// carries the answers' own account keys alone, and holds no object.
#[test]
fn the_self_root_has_no_argument() {
    let a = answers();
    for p in &corpus() {
        for f in roots_of(p, &a, "self") {
            self_law(p, f, &a).unwrap_or_else(|why| panic!("{why}"));
        }
    }
}

/// The classification law, over every document: every object-valued key
/// classifies as a linked node, an account, a reference, the shape of a
/// connection or an identity, and an account carries its keys alone. A
/// new edge fails here, not on a host.
#[test]
fn every_object_valued_key_of_a_document_is_classified() {
    let a = answers();
    for p in &corpus() {
        classification_law(&p.roots, true, "", &a).unwrap_or_else(|why| panic!("{why}"));
    }
}

/// The alias law, over every document: no alias that hides or forges a
/// proof key, at the root and in every branch.
#[test]
fn no_alias_hides_or_forges_a_proof_key() {
    let a = answers();
    for p in &corpus() {
        alias_law(&p.roots, "", &a).unwrap_or_else(|why| panic!("{why}"));
    }
}

/// The reference law, over every document: every reference selects its
/// repository's identity in every branch, an identity carries its
/// number and name alone, and no inline fragment forges a repository.
#[test]
fn every_reference_selects_its_identity() {
    let a = answers();
    for p in &corpus() {
        identity_law(&p.roots, true, "", &a).unwrap_or_else(|why| panic!("{why}"));
    }
}

/// The search law, over every document: a search connection of GitHub's
/// counts its hits under `issueCount` and has no `totalCount`, unlike
/// the other connections, and GitHub refuses a document whole that names
/// a field the type has not. The words below are the ones of GitHub's
/// `SearchResultItemConnection` these documents use.
#[test]
fn a_search_asks_only_fields_the_search_connection_has() {
    const HAS: [&str; 3] = ["issueCount", "nodes", "pageInfo"];
    let a = answers();
    let mut seen = 0;
    for p in &corpus() {
        for f in roots_of(p, &a, "found") {
            let sel = f.sel.as_ref().expect("a search selects");
            for (_, inner) in fields(sel) {
                assert!(
                    HAS.contains(&inner.name.as_str()),
                    "{}: a search has no {}",
                    p.name,
                    inner.name
                );
            }
            seen += 1;
        }
    }
    assert!(seen > 2, "only {seen} documents search");
}

/// The merge law, over every document: the `state` of an issue and the
/// `state` of a pull request are two types, and GraphQL refuses a
/// document that gives both one name in the answer. Where one selection
/// spreads over several kinds, one kind at most answers under `state`;
/// another takes a name of its own.
#[test]
fn no_selection_answers_the_state_of_two_kinds_under_one_name() {
    fn held(sel: &Selection, path: &str) {
        let mut kinds: Vec<&str> = Vec::new();
        for item in sel {
            match item {
                Item::Fragment(fr) => {
                    let states = fields(&fr.sel)
                        .iter()
                        .any(|(key, f)| *key == "state" && f.name == "state");
                    if states && !kinds.contains(&fr.ty.as_str()) {
                        kinds.push(&fr.ty);
                    }
                    held(&fr.sel, &format!("{path}/{}", fr.ty));
                }
                Item::Field(f) => {
                    if let Some(inner) = &f.sel {
                        held(inner, &format!("{path}/{}", key_of(f)));
                    }
                }
            }
        }
        assert!(
            kinds.len() < 2,
            "{path}: `state` of {kinds:?} in one answer"
        );
    }
    for p in &corpus() {
        held(&p.roots, &p.name);
    }
}

/// The activity law, over both documents of a change's activity: each
/// asks the timeline for exactly the kinds it selects the words of. A
/// kind it does not ask for comes back as a bare node with no time, and
/// the reader refuses the page that holds one.
#[test]
fn the_activity_documents_ask_for_exactly_the_kinds_they_read() {
    let list = corpus::persisted().expect("the persisted list validates");
    for name in ["PullEvents", "PullEventsLast"] {
        let text = &list
            .iter()
            .find(|o| o.name == name)
            .unwrap_or_else(|| panic!("{name}: no document"))
            .text;
        let (_, rest) = text
            .split_once("timelineItems(itemTypes: [")
            .unwrap_or_else(|| panic!("{name}: the timeline is asked for every kind"));
        let (kinds, rest) = rest.split_once(']').expect("the list ends");
        let mut asked: Vec<String> = kinds
            .split(", ")
            .map(|kind| kind.replace('_', "").to_ascii_lowercase())
            .collect();
        let mut read: Vec<String> = rest
            .split("... on ")
            .skip(1)
            .filter_map(|part| part.split(' ').next())
            .map(str::to_ascii_lowercase)
            .collect();
        asked.sort();
        read.sort();
        assert_eq!(asked, read, "{name}: the kinds asked and the kinds read");
        assert_eq!(asked.len(), 9, "{name}: {asked:?}");
    }
}
