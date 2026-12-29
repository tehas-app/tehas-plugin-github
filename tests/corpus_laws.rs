//! The laws of this corpus move, pure over the persisted list: the five
//! reads that asked by node id are gone, the documents that joined stand
//! with the variables they declare, no document holds an id-typed
//! variable anywhere, and the gained fields stand where the move says.
//! The bytes and their digest are the law of `tests/test_operations.py`;
//! the roots, the classification and the references are the law of
//! `tests/operations_laws.rs`; these laws name only what the move
//! itself decided.

use std::collections::BTreeSet;

use github_adapter::corpus;

/// The documents that asked by a node id: they left with the corpus
/// move, and after them no document takes an id-typed variable at all.
const LEAVINGS: [&str; 5] = [
    "CommentsHistory",
    "CommentEdits",
    "ChangeEditsComments",
    "ChangeComments",
    "DeltaPulls",
];

/// Each joining document beside the variables it declares beyond the
/// instance's owner and name, as the move declared them.
const JOININGS: [(&str, &[&str]); 7] = [
    ("DeltaIssues", &["cursor", "since"]),
    ("BoardClosed", &["after", "since"]),
    ("BoardClosedClosers", &["after", "since"]),
    ("BoardTarget", &["after", "milestone"]),
    ("BoardTargetClosers", &["after", "milestone"]),
    ("IssueCommentEdits", &["number", "cursor"]),
    ("TagsByTime", &["after"]),
];

/// The part documents, whose nodes now carry the title and the link
/// beside the number, the state and the repository each names.
const PARTS: [&str; 17] = [
    "IssueFirst",
    "IssueFirstLast",
    "IssueFirstWhole",
    "IssueParts",
    "OpenWork",
    "OpenWorkChanges",
    "OpenWorkEvents",
    "OpenWorkEventsChanges",
    "IssueFirstCounted",
    "IssueFirstLastCounted",
    "IssueFirstWholeCounted",
    "IssuePartsCounted",
    "OpenWorkCounted",
    "OpenWorkChangesCounted",
    "OpenWorkEventsCounted",
    "OpenWorkEventsChangesCounted",
    "OpenWorkEventsChangesCountedMarked",
];

/// The parameters of a document: the words between the operation's own
/// parentheses, empty where the operation declares none.
fn parameters(text: &str) -> &str {
    let Some(open) = text.find('(') else {
        return "";
    };
    let rest = &text[open + 1..];
    let close = rest
        .find(')')
        .unwrap_or_else(|| panic!("the document text {text} holds no closing parenthesis"));
    &rest[..close]
}

/// The variables a document declares, each its name without the mark.
fn variables(text: &str) -> BTreeSet<String> {
    parameters(text)
        .split(',')
        .map(str::trim)
        .filter(|word| !word.is_empty())
        .map(|word| {
            word.split(':')
                .next()
                .and_then(|name| name.trim().strip_prefix('$'))
                .unwrap_or_else(|| panic!("{text}: {word} declares no variable name"))
                .to_string()
        })
        .collect()
}

#[test]
fn the_five_reads_that_asked_by_node_id_are_gone() {
    let list = corpus::persisted().expect("the persisted list validates");
    for leaving in LEAVINGS {
        assert!(
            list.iter().all(|operation| operation.name != leaving),
            "{leaving} stands: it asked by a node id and left with the move"
        );
    }
}

#[test]
fn the_joining_documents_stand_with_their_declared_variables() {
    corpus::persisted().expect("the persisted list validates");
    for (name, extra) in JOININGS {
        let document =
            corpus::document(name).unwrap_or_else(|| panic!("{name} joined and is gone"));
        let mut want: BTreeSet<String> = ["owner".to_string(), "name".to_string()]
            .into_iter()
            .collect();
        want.extend(extra.iter().map(|word| (*word).to_string()));
        assert_eq!(
            variables(&document.text),
            want,
            "{name} declares its own variables and the instance's alone"
        );
    }
}

#[test]
fn no_document_holds_an_id_typed_variable_anywhere() {
    let list = corpus::persisted().expect("the persisted list validates");
    for operation in list {
        let params = parameters(&operation.text);
        for word in params
            .split(',')
            .map(str::trim)
            .filter(|word| !word.is_empty())
        {
            let (_name, kind) = word
                .split_once(':')
                .unwrap_or_else(|| panic!("{}: {word} declares no type", operation.name));
            assert!(
                !kind.contains("ID"),
                "{}: {word} takes a variable of the id type",
                operation.name
            );
        }
    }
}

#[test]
fn the_gained_fields_stand_where_the_move_says() {
    let nodes = "nodes { number title url state repository { databaseId nameWithOwner } }";
    for name in PARTS {
        let document = corpus::document(name).expect("the part document stands");
        assert!(
            document.text.contains(nodes),
            "{name}: its nodes lost the title and the link"
        );
    }
    for (name, _) in JOININGS {
        let document = corpus::document(name).expect("the joining document stands");
        if name == "IssueCommentEdits" || name == "TagsByTime" {
            continue;
        }
        assert!(
            document.text.contains(nodes),
            "{name}: its nodes carry the title and the link too"
        );
    }
    let labels = corpus::document("LabelsWithIds").expect("the marks document stands");
    assert!(
        labels.text.contains("nodes { id createdAt name }"),
        "the marks lost the time the label was made"
    );
    for name in ["SearchIssues", "SearchIssuesPage", "ClosedMarked"] {
        let document = corpus::document(name).expect("the search document stands");
        assert!(
            document
                .text
                .contains(" repository { databaseId nameWithOwner } "),
            "{name}: its issues lost the repository each names"
        );
    }
}
