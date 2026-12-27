//! The laws of the author's relation word (tehas-app/tehas-plugin-github#345):
//! every read that carries how an author stands to the project reads the
//! site's word alike. The issue read, the pull read (REST), the GraphQL
//! change digests and the GraphQL ticket digests each read `OWNER`,
//! `MEMBER` and `COLLABORATOR` as themselves; `CONTRIBUTOR`,
//! `FIRST_TIME_CONTRIBUTOR`, `FIRST_TIMER`, `NONE` and `MANNEQUIN` as
//! outside; a word this copy does not know as unknown; and no word as no
//! relation, never outside.
//!
//! The REST answers are the recorded repository's own (`rec-widget`, its
//! issue 7 and its pull 21, both by an author the site calls a
//! contributor), the word put in place for each case; the GraphQL
//! answers are composed from the documents' selection shape and named so.

use std::fs;

use github_adapter::bindings::tehas::adapter::outcome::Relation;
use github_adapter::reads_graphql;
use github_adapter::reads_rest;
use github_adapter::reads_rest::issue as reads_issue;

/// Every word the site gives, and a word it does not, with the relation
/// each reads as: the one table every read must hold.
const WORDS: [(Option<&str>, &str); 10] = [
    (Some("OWNER"), "owner"),
    (Some("MEMBER"), "member"),
    (Some("COLLABORATOR"), "collaborator"),
    (Some("CONTRIBUTOR"), "outside"),
    (Some("FIRST_TIME_CONTRIBUTOR"), "outside"),
    (Some("FIRST_TIMER"), "outside"),
    (Some("NONE"), "outside"),
    (Some("MANNEQUIN"), "outside"),
    (Some("SURPRISED"), "unknown"),
    (None, "none"),
];

/// A relation as one plain word, `none` where the read gives none.
fn word(relation: Option<&Relation>) -> &'static str {
    match relation {
        None => "none",
        Some(Relation::Owner) => "owner",
        Some(Relation::Member) => "member",
        Some(Relation::Collaborator) => "collaborator",
        Some(Relation::Outside) => "outside",
        Some(Relation::Unknown) => "unknown",
    }
}

/// A recording of the recorded repository, read as json.
fn recorded(name: &str) -> serde_json::Value {
    let path = format!(
        "{}/tests/recorded/rec-widget/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A REST answer with its `author_association` set to `said`, or taken
/// out where the site says nothing.
fn saying(mut answer: serde_json::Value, said: Option<&str>) -> Vec<u8> {
    let object = answer.as_object_mut().expect("an object");
    match said {
        Some(said) => {
            object.insert("author_association".to_string(), said.into());
        }
        None => {
            object.remove("author_association");
        }
    }
    serde_json::to_vec(&answer).expect("json")
}

/// The `,"authorAssociation":"…"` of a composed GraphQL node, or nothing.
fn graphql_word(said: Option<&str>) -> String {
    said.map(|w| format!(r#","authorAssociation":"{w}""#))
        .unwrap_or_default()
}

/// One IssueList answer of one issue node whose author stands as `said`
/// (composed from the IssueList document's selection shape).
fn ticket_digests(said: Option<&str>) -> Vec<u8> {
    let word = graphql_word(said);
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{{"number":7,"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/7","createdAt":"2026-02-01T09:00:00Z","updatedAt":"2026-02-01T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null{word}}}]}}}}}}}}"#
    )
    .into_bytes()
}

/// One change page of one pull node whose author stands as `said`
/// (composed from the pull documents' selection shape).
fn change_digests(said: Option<&str>) -> Vec<u8> {
    let word = graphql_word(said);
    format!(
        r#"{{"data":{{"repository":{{"databaseId":7001,"pullRequests":{{"totalCount":1,"pageInfo":{{"hasNextPage":false,"endCursor":"NA"}},"nodes":[{{"number":21,"title":"Change 21","url":"https://github.com/acme/widget/pull/21","state":"OPEN","isDraft":false,"isCrossRepository":false,"headRefName":"feature/21","headRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8","baseRefName":"main","baseRefOid":"0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f9","mergeable":"MERGEABLE","mergeStateStatus":"CLEAN","createdAt":"2026-01-04T00:00:00Z","updatedAt":"2026-01-05T00:00:00Z","lastEditedAt":null,"mergedAt":null,"closedAt":null,"additions":2,"deletions":1,"changedFiles":1,"author":null{word},"editor":null,"mergedBy":null,"mergeCommit":null,"renames":{{"nodes":[]}},"labels":{{"totalCount":0,"nodes":[]}},"closingIssuesReferences":{{"totalCount":0,"nodes":[]}}}}]}}}}}}}}"#
    )
    .into_bytes()
}

/// The one table of the relation word, held by each read that carries
/// it: the issue read, the pull read, the change digests and the ticket
/// digests answer every word alike.
#[test]
fn every_read_reads_the_authors_relation_word_alike() {
    let issue = recorded("issues-7.json");
    let pull = recorded("pulls-21.json");
    for (said, want) in WORDS {
        let read = reads_issue::read_issue(7, &saying(issue.clone(), said))
            .unwrap_or_else(|e| panic!("{said:?}: the issue reads: {e:?}"));
        assert_eq!(word(read.relation.as_ref()), want, "issue read, {said:?}");

        let (read, _) = reads_rest::pull_read(21, &saying(pull.clone(), said))
            .unwrap_or_else(|e| panic!("{said:?}: the pull reads: {e:?}"));
        assert_eq!(
            word(read.digest(false).author_relation.as_ref()),
            want,
            "pull read, {said:?}"
        );

        let changes = reads_graphql::changes(&change_digests(said))
            .unwrap_or_else(|e| panic!("{said:?}: the changes read: {e:?}"));
        assert_eq!(changes.len(), 1);
        assert_eq!(
            word(changes[0].author_relation.as_ref()),
            want,
            "change digests, {said:?}"
        );

        let page = reads_graphql::issue_page(&ticket_digests(said))
            .unwrap_or_else(|e| panic!("{said:?}: the list reads: {e:?}"));
        assert_eq!(page.nodes.len(), 1);
        let ticket = page.nodes[0]
            .as_ref()
            .unwrap_or_else(|e| panic!("{said:?}: the ticket reads: {e:?}"));
        assert_eq!(
            word(ticket.author_relation.as_ref()),
            want,
            "ticket digests, {said:?}"
        );
    }
}

/// On the recorded repository, Bob wrote issue 7 and pull 21, and the
/// site calls him a contributor on both: blueprint 7 and change 21 read
/// one relation, outside (the factory's law
/// `blueprints::an_authors_relation_is_given` asks both as outside).
#[test]
fn one_author_of_the_recorded_repository_reads_one_relation() {
    let issue = serde_json::to_vec(&recorded("issues-7.json")).expect("json");
    let pull = serde_json::to_vec(&recorded("pulls-21.json")).expect("json");
    let blueprint = reads_issue::read_issue(7, &issue).expect("issue 7 reads");
    let (change, _) = reads_rest::pull_read(21, &pull).expect("pull 21 reads");
    assert_eq!(word(blueprint.relation.as_ref()), "outside", "blueprint 7");
    assert_eq!(
        word(change.digest(false).author_relation.as_ref()),
        "outside",
        "change 21"
    );
}
