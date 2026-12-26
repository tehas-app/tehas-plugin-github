//! The real-table laws of tehas-app/tehas-plugin-github#305: the reads
//! that send what their table does not allow, and the searches that
//! send what their table does not name. Every reader send of the unit's
//! operations stands under one law, judged against the generated table
//! in `src/routes.json` and the served entry that carries it: the
//! operation of the send stands in the entry's operations, every word
//! of the component is a word the table lets the adapter give and
//! stands of the type the table names, and no word of the argument or
//! of the instance is ever given by the component. The sends of the
//! walks, the count and the filed read are judged where their drives
//! stand, in `reads_lists_laws`, `reads_filed_by_laws` and
//! `reads_issue_laws`; this file holds the shape of the table itself,
//! the refusal of the argument-handed string, the two reach words, and
//! the entries the comment walk gained.

mod real_table;

use real_table::{entry_operations_of, judge, route_of, table, Send};
use serde_json::Value;

/// The project the searches ask of, as the words spell it.
const PROJECT: &str = "acme/widget";

/// A word the search may carry, of the shape the reads compose.
fn send_with(variables: &[(&str, &str)]) -> Vec<(String, String)> {
    variables
        .iter()
        .map(|(n, w)| (n.to_string(), w.to_string()))
        .collect()
}

fn manifest() -> Value {
    serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON")
}

/// The search string the reads compose for an open filter carrying
/// `name` as its one every-mark, of the law's project: the very `q`
/// the walks send, so a law holds the composed word and not a copy.
fn composed_label(name: &str) -> Option<String> {
    use github_adapter::bindings::exports::tehas::adapter::site as wit;
    github_adapter::reads_lists::search_words(
        Some(PROJECT),
        &wit::Filter {
            open: Some(true),
            carrying: vec![wit::Mark::Project(name.to_string())],
            carrying_any: Vec::new(),
            kind: None,
            target: None,
            blocker: None,
            part: None,
            mention: None,
        },
        false,
        None,
    )
}

/// The filed read keys its creator by the login: the table's own key
/// row names the login, not the number: the read reads the account
/// by its stable id first and asks the list under the login that
/// answer gave (tehas-app/tehas-plugin-github#104), and the route
/// holds the filter to what GitHub's `creator` takes.
#[test]
fn the_filed_by_route_keys_the_creator_by_the_login() {
    let table = table();
    let route = route_of(&table, "tickets.filed_by");
    let keys: Vec<(String, String)> = route["keys"]
        .as_array()
        .expect("the list route names its keys")
        .iter()
        .map(|k| {
            (
                k[0].as_str().expect("a key name").to_string(),
                k[1].as_str().expect("a key kind").to_string(),
            )
        })
        .collect();
    assert!(
        keys.iter().any(|(n, t)| n == "creator" && t == "login"),
        "the creator stands under the login: {keys:?}"
    );
    assert!(
        !keys.iter().any(|(n, t)| n == "creator" && t == "number"),
        "the creator is no number key: {keys:?}"
    );
}

/// The search route hands the string from the adapter and the size
/// from the call: `q` is the component's own word, of the text the
/// table names, and `first` stays the word the call fills: a search
/// that handed its string from the argument would let the caller
/// widen the read past the words the component composes.
#[test]
fn the_search_route_hands_the_string_from_the_adapter_and_the_size_from_the_call() {
    let table = table();
    let route = route_of(&table, "SearchIssues");
    let words: Vec<(String, String, String)> = route["variables"]
        .as_array()
        .expect("the search route names its words")
        .iter()
        .map(|v| {
            (
                v["name"].as_str().expect("a name").to_string(),
                v["ty"].as_str().expect("a kind").to_string(),
                v["source"].as_str().expect("a source").to_string(),
            )
        })
        .collect();
    assert_eq!(
        words,
        vec![
            (
                "q".to_string(),
                "text(255)".to_string(),
                "adapter".to_string()
            ),
            (
                "first".to_string(),
                "number".to_string(),
                "argument".to_string()
            ),
        ],
        "the string is the component's word and the size the call's"
    );
    // The three entries that search stand on the one route, and the
    // walked page and the count beside it.
    for entry in ["tickets.recent", "tickets.search", "blueprints.search"] {
        assert!(
            entry_operations_of(&table, entry).contains("SearchIssues"),
            "the entry {entry} sends the search"
        );
    }
}

/// A route that hands `q` from the argument falls the law: the same
/// send the component makes, judged against a table that moved the
/// string's source to the argument, breaches it: the component gave
/// a word the call was to fill.
#[test]
fn a_route_handing_q_from_the_argument_falls_the_law() {
    let mut shifted = table();
    let routes = shifted["routes"]
        .as_array_mut()
        .expect("the routes")
        .iter_mut()
        .find(|r| r["operation"] == "SearchIssues")
        .expect("the search route stands in the table");
    routes["variables"][0]["source"] = serde_json::Value::from("argument");
    let given = send_with(&[("q", "repo:acme/widget is:issue")]);
    let send = Send {
        arguments: &[],
        query: &[],
        variables: &given,
    };
    let breach = judge(&shifted, "tickets.recent", "SearchIssues", &send)
        .expect_err("a route handing q from the argument falls the law");
    assert!(
        breach.contains("q"),
        "the breach names the word that fell: {breach}"
    );
    // The committed table passes the very same send: the hold stands
    // on the source, not on the word.
    judge(&table(), "tickets.recent", "SearchIssues", &send).expect("the committed table holds");
}

/// Every search send of the component stands in the table: the string
/// alone, under the recent entry, the ticket search and the blueprint
/// search alike, and the walked page beside its cursor.
#[test]
fn every_search_send_stands_in_the_table() {
    let table = table();
    let q = format!("repo:{PROJECT} is:issue is:open docker pull");
    let given = send_with(&[("q", q.as_str())]);
    let send = Send {
        arguments: &[],
        query: &[],
        variables: &given,
    };
    for entry in ["tickets.recent", "tickets.search", "blueprints.search"] {
        judge(&table, entry, "SearchIssues", &send)
            .unwrap_or_else(|why| panic!("the {entry} entry falls the law: {why}"));
    }
    let walked = send_with(&[("q", q.as_str()), ("cursor", "abc123")]);
    let walked = Send {
        arguments: &[],
        query: &[],
        variables: &walked,
    };
    judge(&table, "tickets.recent", "SearchIssuesPage", &walked)
        .expect("the walked page stands in the table");
    // No first of the component's survives the law: the size belongs
    // to the call.
    let with_first = send_with(&[("q", q.as_str()), ("first", "5")]);
    let with_first = Send {
        arguments: &[],
        query: &[],
        variables: &with_first,
    };
    assert!(
        judge(&table, "tickets.recent", "SearchIssues", &with_first).is_err(),
        "a first of the component's falls the law"
    );
}

/// The two reach words stand in the manifest: the manifest's search
/// entry names `type` and `milestone` beside the plain words, and the
/// ports' own reader of one repository accepts the composed strings
/// that carry them, and refuses them the moment the manifest stops
/// naming them, which is why the entry had to gain the words. The
/// colon label stands only where it stands quoted, as the reads
/// compose it.
#[test]
fn the_two_reach_words_stand_in_the_manifest_and_pass_the_ports_reader() {
    let book = manifest();
    let plain: Vec<String> = book["adapter"]["reach"]["search"]["plain"]
        .as_array()
        .expect("the search entry names its plain words")
        .iter()
        .map(|w| w.as_str().expect("a word").to_string())
        .collect();
    assert!(
        plain.iter().any(|w| w == "type"),
        "type stands in the reach"
    );
    assert!(
        plain.iter().any(|w| w == "milestone"),
        "milestone stands in the reach"
    );
    let reach: tehas_ports::Reach =
        serde_json::from_value(book["adapter"]["reach"].clone()).expect("the reach reads");
    let search = reach.search.expect("the reach names its search");
    // The search takes a milestone by its title, never by its number, so
    // the word the reads send is the title quoted (tehas-app/tehas-plugin-github#314).
    let whole = format!(
        "repo:{PROJECT} is:issue type:Bug milestone:\"Release 1.0\" label:\"acme:triage\" sort:updated"
    );
    assert!(
        search.one_repository(&whole, PROJECT),
        "the ports' reader takes the words the manifest names"
    );
    let unquoted = format!("repo:{PROJECT} is:issue label:acme:triage");
    assert!(
        !search.one_repository(&unquoted, PROJECT),
        "a colon label unquoted is no string the reader vouches"
    );
    // The very string the reads compose: `search_words` carries the
    // colon label inside double quotes, and the reader takes that
    // string whole (the label word's own laws stand beside this one).
    let composed = composed_label("acme:triage").expect("the colon label is a word");
    assert_eq!(
        composed,
        format!("repo:{PROJECT} is:issue is:open label:\"acme:triage\""),
        "the reads compose the colon label quoted"
    );
    assert!(
        search.one_repository(&composed, PROJECT),
        "the composed colon string passes the reader: {composed}"
    );
    let mut no_words = book["adapter"]["reach"].clone();
    let words = no_words["search"]["plain"]
        .as_array_mut()
        .expect("the search entry names its plain words");
    words.retain(|w| w != "type" && w != "milestone");
    let narrowed: tehas_ports::Reach =
        serde_json::from_value(no_words).expect("the narrowed reach reads");
    let narrowed = narrowed
        .search
        .expect("the narrowed reach names its search");
    assert!(
        !narrowed.one_repository(&whole, PROJECT),
        "without the two words the very same string is refused: the entry had to gain them"
    );
}

/// The label word of the search string stands quoted where the host's
/// reader reads a phrase, and plain where it accepts plain: the rule
/// of `label_word`, held against the ports' own reader and the table.
/// A name with a slash goes out quoted and the reader takes the string
/// written bare it is refused; a name with a space goes out quoted
/// where it once answered no word at all; a name of letters and a dot
/// goes out plain; a name holding a double quote answers no word. Each
/// composed string stands judged under the search entries of the table
/// too (tehas-app/tehas-plugin-github#305).
#[test]
fn the_label_word_stands_quoted_where_the_host_reads_a_phrase() {
    let reach: tehas_ports::Reach =
        serde_json::from_value(manifest()["adapter"]["reach"].clone()).expect("the reach reads");
    let search = reach.search.expect("the reach names its search");
    let table = table();
    let judged = |q: &str| {
        let given = send_with(&[("q", q)]);
        let send = Send {
            arguments: &[],
            query: &[],
            variables: &given,
        };
        for entry in ["tickets.recent", "tickets.search", "blueprints.search"] {
            judge(&table, entry, "SearchIssues", &send).unwrap_or_else(|why| {
                panic!("the string {q:?} falls the law under {entry}: {why}")
            });
        }
    };

    // The slash: quoted, and the reader takes it; bare, the whole
    // string is refused, which is why the read quotes it.
    let quoted = composed_label("p9/x").expect("a slash label is a word");
    assert_eq!(
        quoted,
        format!("repo:{PROJECT} is:issue is:open label:\"p9/x\""),
        "the slash goes out inside double quotes"
    );
    assert!(
        search.one_repository(&quoted, PROJECT),
        "the reader takes the quoted slash: {quoted}"
    );
    let bare = format!("repo:{PROJECT} is:issue is:open label:p9/x");
    assert!(
        !search.one_repository(&bare, PROJECT),
        "written bare the slash is no string the reader vouches"
    );
    judged(&quoted);

    // The space: quoted now, where the word once fell away altogether.
    let quoted = composed_label("two words").expect("a space label is a word");
    assert_eq!(
        quoted,
        format!("repo:{PROJECT} is:issue is:open label:\"two words\""),
        "the space goes out inside double quotes"
    );
    assert!(
        search.one_repository(&quoted, PROJECT),
        "the reader takes the phrase: {quoted}"
    );
    judged(&quoted);

    // The dot: plain, as the reader's plain rule already accepts it.
    let plain = composed_label("release.1").expect("a dot label is a word");
    assert_eq!(
        plain,
        format!("repo:{PROJECT} is:issue is:open label:release.1"),
        "letters and a dot ride plain, unquoted"
    );
    assert!(
        search.one_repository(&plain, PROJECT),
        "the reader takes the plain word: {plain}"
    );
    judged(&plain);

    // The colon, too, stands judged here: the reader's hold on it is
    // the law beside this one, the table's is this one's.
    judged(&composed_label("acme:triage").expect("the colon label is a word"));

    // The double quote: no word at all, never a string whose quote the
    // site could close early.
    assert_eq!(
        composed_label("a\"b"),
        None,
        "a name holding a double quote answers no word"
    );
}

/// Both entries the comment walk walks carry the editors' question:
/// the notes entry and the blueprint entry name `IssueCommentEdits`
/// beside the page they read, and the code host's change entry holds
/// it too, as it did.
#[test]
fn both_walk_entries_carry_the_editors_question() {
    let table = table();
    for entry in ["tickets.notes", "blueprints.several"] {
        let operations = entry_operations_of(&table, entry);
        assert!(
            operations.contains("IssueCommentEdits"),
            "the entry {entry} sends the editors' question: {operations:?}"
        );
        assert!(
            operations.contains("tickets.notes"),
            "{entry} reads the page"
        );
        assert!(operations.contains("issues.get"), "{entry} reads the issue");
    }
    let change = entry_operations_of(&table, "code-host.change");
    assert!(
        change.contains("IssueCommentEdits") && change.contains("BoardMoreFiles"),
        "the change entry stands as it stood: {change:?}"
    );
}

/// Where the send already stands right, the law holds it: the files of
/// a change are asked by the one number the table lets the component
/// give (the number now, the page mark of the walk later) and the
/// repository words the host fills, never the component's. The unit
/// law in `adapter_export::tests::code_host` holds the request itself
/// to the call's number; this is the same hold read off the table.
#[test]
fn the_files_of_a_change_are_asked_by_the_one_number_the_table_gives() {
    let table = table();
    let given = send_with(&[("number", "40")]);
    let send = Send {
        arguments: &[],
        query: &[],
        variables: &given,
    };
    judge(&table, "code-host.change", "BoardMoreFiles", &send)
        .expect("the files send stands in the table as it stands");
    judge(&table, "code-host.changed_files", "BoardMoreFiles", &send)
        .expect("and under its own entry alike");
    // The walk's page mark may ride beside the number; a word of the
    // host's may not.
    let walked = send_with(&[("number", "40"), ("files", "abc123")]);
    let walked = Send {
        arguments: &[],
        query: &[],
        variables: &walked,
    };
    judge(&table, "code-host.change", "BoardMoreFiles", &walked)
        .expect("the page mark is the adapter's word too");
    let host_word = send_with(&[("number", "40"), ("owner", "acme")]);
    let host_word = Send {
        arguments: &[],
        query: &[],
        variables: &host_word,
    };
    assert!(
        judge(&table, "code-host.change", "BoardMoreFiles", &host_word).is_err(),
        "the component gives no word of the instance"
    );
}

/// Every send of the notes family stands in the real table: the four
/// page twins ride the queue entry with the size, the window and the
/// page mark the walk speaks itself, and the one-ticket twin rides the
/// ticket entry with the number the read holds, its window and the
/// back mark it walks under — and no word of the host ever enters a
/// send, nor a word the route does not give (tehas-app/
/// tehas-plugin-github#300).
#[test]
fn every_notes_send_stands_in_the_table_under_the_entry_that_asks_it() {
    let table = table();
    let operations = entry_operations_of(&table, "board.open_work");
    for twin in [
        "OpenWorkNotesCounted",
        "OpenWorkChangesNotesCounted",
        "OpenWorkEventsNotesCounted",
        "OpenWorkEventsChangesNotesCounted",
    ] {
        assert!(
            operations.contains(twin),
            "the queue entry carries the twin {twin}: {operations:?}"
        );
        let given = send_with(&[("first", "25"), ("notes", "100"), ("cursor", "c1")]);
        let send = Send {
            arguments: &[],
            query: &[],
            variables: &given,
        };
        judge(&table, "board.open_work", twin, &send)
            .unwrap_or_else(|why| panic!("{twin}: the page send falls: {why}"));
        let host_word = send_with(&[("first", "25"), ("notes", "100"), ("owner", "acme")]);
        let host_word = Send {
            arguments: &[],
            query: &[],
            variables: &host_word,
        };
        assert!(
            judge(&table, "board.open_work", twin, &host_word).is_err(),
            "{twin}: the component gives no word of the instance"
        );
    }
    let operations = entry_operations_of(&table, "board.work_item");
    assert!(
        operations.contains("OneTicketNotes"),
        "the ticket entry carries the one-ticket twin: {operations:?}"
    );
    let number = send_with(&[("number", "7")]);
    let number = Send {
        arguments: &[],
        query: &[],
        variables: &number,
    };
    judge(&table, "board.work_item", "OneTicketClosers", &number)
        .expect("the closers of every state are asked by the number");
    let given = send_with(&[("number", "7"), ("notes", "100")]);
    let send = Send {
        arguments: &[],
        query: &[],
        variables: &given,
    };
    judge(&table, "board.work_item", "OneTicketNotes", &send)
        .expect("the first window stands: the number, the window");
    let back = send_with(&[("number", "7"), ("notes", "100"), ("before", "n251")]);
    let back = Send {
        arguments: &[],
        query: &[],
        variables: &back,
    };
    judge(&table, "board.work_item", "OneTicketNotes", &back)
        .expect("the walked window rides the mark the page answered");
    let forged = send_with(&[("number", "7"), ("notes", "100"), ("first", "25")]);
    let forged = Send {
        arguments: &[],
        query: &[],
        variables: &forged,
    };
    assert!(
        judge(&table, "board.work_item", "OneTicketNotes", &forged).is_err(),
        "no word the route does not give the adapter"
    );
}
