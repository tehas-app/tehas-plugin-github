use super::tests::{answered, served_of, through, word};
use super::*;
use wit_site::GuestBlueprints;

/// The rest read of issue `no`, its title naming the number and its
/// body as given: the answer one blueprint read meets, its two times
/// one so the read holds at the issue's read alone.
fn issue_answer(no: u64, body: &str) -> Vec<u8> {
    format!(
            r#"{{"number":{no},"html_url":"https://github.com/acme/widget/issues/{no}","title":"plan {no}","body":"{body}","state":"open","labels":[],"assignees":[],"comments":2,"created_at":"2026-02-02T09:00:00Z","updated_at":"2026-02-02T09:00:00Z"}}"#
        )
        .into_bytes()
}

/// The batch of single reads: `several` answers every asked number
/// with the blueprint read of its own, at the depth asked, in the
/// order asked, each number with its own answer: one failed number
/// fails its answer alone, recorded, the others keeping theirs, and
/// an empty batch asks no host at all.
#[test]
fn several_answers_each_number_with_its_own_blueprint_read() {
    let depth = || wit_site::Depth::Cut(world::DepthCut { notes: 0 });
    let nos = || vec!["7".to_string(), "31".to_string()];
    let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
    let (got, asked) = through(
        vec![
            answered(200, &[], &issue_answer(7, "first")),
            answered(200, &[], &issue_answer(31, "second")),
        ],
        || Blueprints::default().several(nos(), depth()),
    );
    assert_eq!(asked.len(), 2, "one blueprint read each: {asked:?}");
    let keys: Vec<&str> = got.iter().map(|(no, _)| no.as_str()).collect();
    assert_eq!(keys, ["7", "31"], "the order kept");
    let titles: Vec<String> = got
        .iter()
        .map(|(_, answer)| answer.as_ref().expect("answered").title.clone())
        .collect();
    assert_eq!(titles, ["plan 7", "plan 31"]);
    // A failed number fails its answer alone, recorded once, the
    // others keeping theirs.
    let handle = Blueprints::default();
    let (got, asked) = through(
        vec![
            answered(404, &[], b""),
            answered(200, &[], &issue_answer(31, "second")),
        ],
        || handle.several(nos(), depth()),
    );
    assert_eq!(
        asked.len(),
        2,
        "the failed number is read as the others: {asked:?}"
    );
    assert_eq!(word(got[0].1.as_ref().expect_err("the failure")), not_found);
    assert_eq!(got[1].1.as_ref().expect("the survivor").title, "plan 31");
    let rows = Blueprints::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(word(&rows[0].outcome), not_found);
    assert_eq!(rows[0].calls, 1);
    // No number asks nothing of the site.
    let (got, asked) = through(vec![answered(200, &[], &issue_answer(7, "first"))], || {
        Blueprints::default().several(Vec::new(), depth())
    });
    assert!(asked.is_empty(), "the empty batch asks no host: {asked:?}");
    assert!(got.is_empty());
}

/// The blueprint's own files: `attachments` reads the blueprint of
/// the number as `blueprint` reads it at the depth of no notes and
/// answers the files its body links to on the site's own store, in
/// the site's form: the same words the pure `attachments-in` gives,
/// so the ids are the same for the same text. The files ask no
/// request of their own, a body of no store link answers nothing,
/// and a blueprint that failed fails the whole answer, recorded.
#[test]
fn attachments_answers_the_files_the_blueprints_body_links_to() {
    let links = "see https://github.com/user-attachments/files/3/log.txt and \
                     https://github.com/acme/widget/assets/7/deadbeef";
    let (got, asked) = through(vec![answered(200, &[], &issue_answer(7, links))], || {
        Blueprints::default().attachments("7".to_string())
    });
    assert_eq!(
        asked.len(),
        1,
        "the blueprint's read alone, none for the files: {asked:?}"
    );
    let files = got.expect("the files");
    assert_eq!(files.len(), 2, "{files:?}");
    assert_eq!(
        files[0].id,
        "https://github.com/user-attachments/files/3/log.txt"
    );
    assert_eq!(files[0].name.as_deref(), Some("log.txt"));
    assert_eq!(
        files[1].id,
        "https://github.com/acme/widget/assets/7/deadbeef"
    );
    assert_eq!(files[1].name, None);
    let want = crate::web_words::attachments_in(links);
    assert_eq!(
        format!("{files:?}"),
        format!("{want:?}"),
        "the same words attachments-in gives for the same text"
    );
    // A body of no store link answers nothing, the read still whole.
    let (got, asked) = through(
        vec![answered(200, &[], &issue_answer(7, "plain text, no links"))],
        || Blueprints::default().attachments("7".to_string()),
    );
    assert_eq!(asked.len(), 1);
    assert!(got.expect("no files").is_empty());
    // A blueprint that failed fails the whole answer, recorded.
    let handle = Blueprints::default();
    let (got, asked) = through(vec![answered(404, &[], b"")], || {
        handle.attachments("7".to_string())
    });
    assert_eq!(asked.len(), 1);
    assert_eq!(
        word(&got.expect_err("the failed blueprint")),
        word(&crate::bindings::outcome_to_world(Outcome::NotFound))
    );
    let rows = Blueprints::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].calls, 1);
}

/// The served reads, whole: the two rest reads, the viewer read,
/// the persisted code host reads, the ticket realm's reads, the
/// blueprint realm's edits and the board's files, each named beside the
/// port and method it answers and the operation of the mapping it
/// calls. A read joins [`SERVED_READS`] only when the component
/// answers it whole: its method gives the call (a persisted read
/// gives no word, the host fills every variable of a persisted
/// operation), the mapping names its route, its document stands in
/// the corpus, and a typed reader reads its answer into the ports'
/// value. This law is the list the registration must match.
#[test]
fn the_served_reads_are_the_reads_the_component_answers() {
    let want: Vec<(&str, &str, &str)> = vec![
        // The blueprint realm: its edits, beside the tickets' notes,
        // its batch of single reads, and the blueprint's own files.
        // The delta read, on the issues document beside the comments
        // list the two carrying deltas share.
        ("blueprints", "delta", "DeltaIssuesCounted"),
        ("blueprints", "search", "SearchIssues"),
        ("blueprints", "body-edits", "BodiesHistory"),
        ("blueprints", "body-edits-of", "BodiesHistory"),
        ("blueprints", "body-edits-alone", "BodyHistory"),
        ("blueprints", "body-edits-together", "BodiesHistory"),
        ("blueprints", "blueprint", "issues.get"),
        ("blueprints", "blueprint-edit", "IssueText"),
        ("blueprints", "blueprint-notes", "tickets.notes"),
        // The comment edits walk, asked beside the notes, the page
        // and the ids, each on a row of its own.
        ("blueprints", "blueprint-comment-edits", "IssueCommentEdits"),
        ("blueprints", "comments", "issues.get"),
        ("blueprints", "comments-edits", "IssueCommentEdits"),
        ("blueprints", "comments-edits-page", "IssueCommentEditsPage"),
        ("blueprints", "delta-comments", "deltas.comments"),
        ("blueprints", "delta-page", "DeltaIssuesPageCounted"),
        ("blueprints", "comments-by-id", "comments.get"),
        ("blueprints", "comments-by-id-edits", "IssueCommentEdits"),
        ("blueprints", "several", "issues.get"),
        ("blueprints", "attachments", "issues.get"),
        // The attachment fetch: five sink reads, one per shape of the
        // site's own stores, their rows written by the tool.
        ("blueprints", "fetch-assets", "blueprints.user_asset"),
        ("blueprints", "fetch-files", "blueprints.user_file"),
        ("blueprints", "fetch-repo-assets", "blueprints.repo_asset"),
        ("blueprints", "fetch-repo-files", "blueprints.repo_file"),
        ("blueprints", "fetch-images", "blueprints.image"),
    ];
    let got = served_of("blueprints");
    assert_eq!(got, want);
}

// ------------------------------------------------------------- the delta

/// The seconds the composed answers stand at.
const DELTA_S0: &str = "2026-01-01T00:00:00Z";
const DELTA_S1: &str = "2026-01-01T01:00:00Z";

/// The naming every delta law stands on: the read answers for the
/// project the host has named and no other.
fn name_the_project() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
}

/// One page of the deltas' issues question, its next cursor beside it.
/// The document selects the project's id, so the page carries it.
fn delta_issues_page(nodes: Vec<serde_json::Value>, next: Option<&str>) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "issues": {
        "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next},
        "nodes": nodes,
    }}}})
    .to_string()
    .into_bytes()
}

/// One issue node of the deltas' issues question, open or closed.
fn delta_issue_node(
    number: u64,
    updated: &str,
    text: &str,
    closed: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({"number": number, "title": format!("Issue {number}"), "body": text,
        "state": if closed.is_some() { "CLOSED" } else { "OPEN" },
        "stateReason": null, "url": format!("https://github.com/acme/widget/issues/{number}"),
        "createdAt": DELTA_S0, "updatedAt": updated,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "issueType": null, "milestone": null,
        "labels": {"totalCount": 0, "nodes": []}, "parent": null, "closedAt": closed,
        "subIssuesSummary": {"total": 0, "completed": 0}, "subIssues": {"totalCount": 0, "nodes": [],
            "pageInfo": {"hasNextPage": false, "endCursor": null}}})
}

/// One comment row of the repository's comments list, in the site's
/// real shape: the list carries the issue link and no pull request
/// link, whatever item the comment stands on (tehas-factory#5006).
fn delta_comment_row(id: u64, number: u64, text: &str, updated: &str) -> serde_json::Value {
    serde_json::json!({"id": id,
        "html_url": format!("https://github.com/acme/widget/issues/{number}#issuecomment-{id}"),
        "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{number}"),
        "body": text,
        "user": {"login": "octo-person", "id": 101, "type": "User"},
        "created_at": DELTA_S0, "updated_at": updated})
}

/// The blueprints delta takes the issues and the comments on them: a
/// comment is a blueprint's when the issue link its list row carries
/// names an item this pass read, and a comment standing on no issue the
/// site holds is passed over by the one probe the standing issue read
/// answers. A cursor this module did not write is refused before any ask.
#[test]
fn the_blueprint_delta_takes_issues_and_their_comments() {
    name_the_project();
    let page = delta_issues_page(
        vec![
            delta_issue_node(7, DELTA_S0, "Plan seven.", None),
            delta_issue_node(9, DELTA_S0, "Plan nine.", None),
        ],
        None,
    );
    let comments = serde_json::Value::Array(vec![
        delta_comment_row(501, 7, "On seven.", DELTA_S1),
        delta_comment_row(502, 9, "On nine.", DELTA_S1),
        delta_comment_row(503, 11, "On an absent issue.", DELTA_S1),
    ])
    .to_string()
    .into_bytes();
    // The probe of number 11: the site holds no such issue, so the
    // comment is passed over and the mark moves past it.
    let gone = Ok(transport::Answer {
        status: 404,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    });
    let (got, asked) = through(
        vec![
            answered(200, &[], &page),
            answered(200, &[], &comments),
            gone,
        ],
        || Blueprints::default().delta(None, 10),
    );
    let delta = got.expect("the blueprints delta");
    assert_eq!(delta.blueprints.len(), 2, "the two issues this pass read");
    assert_eq!(delta.blueprints[0].no, "7");
    assert!(
        delta.blueprints[0].open,
        "the state crosses as the open word"
    );
    assert_eq!(delta.blueprints[0].body, "Plan seven.");
    let nos: Vec<&str> = delta.comments.iter().map(|(no, _)| no.as_str()).collect();
    assert_eq!(
        nos,
        ["7", "9"],
        "each comment stands on the item its issue link names, the absent one passed over"
    );
    assert_eq!(delta.comments[0].1.id, "501");
    assert_eq!(delta.comments[0].1.body, "On seven.");
    assert_eq!(delta.comments[1].1.id, "502");
    assert!(!delta.more, "both lists ended within the bound");
    assert!(delta.next.starts_with("v1 blueprints i="), "{}", delta.next);
    assert!(delta.next.contains("c="), "the comments mark stands too");
    assert_eq!(asked.len(), 3, "the page, the list, and one probe");
    assert_eq!(asked[0].path, "/graphql");
    assert_eq!(
        asked[1].path, "/repos/{owner}/{repo}/issues/comments",
        "the comments ride their own rest route"
    );
    assert_eq!(asked[1].method, "GET");
    assert!(
        asked[1]
            .query
            .iter()
            .any(|(k, v)| k == "sort" && v == "updated")
            && asked[1]
                .query
                .iter()
                .any(|(k, v)| k == "direction" && v == "asc")
            && asked[1]
                .query
                .iter()
                .any(|(k, v)| k == "per_page" && v == "100"),
        "the list is asked oldest updated first, {:?}",
        asked[1].query
    );
    assert_eq!(
        asked[2].path, "/repos/{owner}/{repo}/issues/{number}",
        "the probe rides the standing issue read's row"
    );

    // A cursor of another delta, or of words this module did not
    // write, is refused with nothing asked.
    for bad in [
        "v1 tickets i=- c=- p=-",
        "v2 blueprints i=- c=- p=-",
        "v1 blueprints i=- c=- p=abc",
    ] {
        let (got, asked) = through(Vec::new(), || {
            Blueprints::default().delta(Some(bad.to_string()), 5)
        });
        assert!(
            matches!(
                got,
                Err(wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                ))
            ),
            "{bad} is no text this module wrote"
        );
        assert!(asked.is_empty(), "a refused cursor asks nothing: {bad}");
    }
}
