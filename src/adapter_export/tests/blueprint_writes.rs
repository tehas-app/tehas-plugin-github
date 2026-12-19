use super::super::wit_site::GuestBlueprintWrites;
use super::Answer;
use super::*;

/// The served comment edit through the export: a handle of any actor
/// but ours is `Forbidden` with no request, and the call is one count
/// of the handle's one row on its tally, reported under the realm's
/// port (tehas-app/tehas-plugin-github#45).
#[test]
fn a_served_comment_edit_through_another_handle_is_forbidden_unasked() {
    let handle = BlueprintWrites {
        reports: RefCell::default(),
        by: Some(wit_site::Actor::Given("someone".to_string())),
        caller: None,
    };
    let created = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    });
    let (got, asked) = through(vec![created], || {
        handle.edit_comment(
            "9".to_string(),
            "body".to_string(),
            wit_site::MarkerEdit {
                set: Vec::new(),
                drop: Vec::new(),
            },
            "r1".to_string(),
        )
    });
    let got = got.expect_err("forbidden");
    assert!(matches!(got, wit_site::Outcome::Forbidden), "{got:?}");
    assert!(asked.is_empty(), "{asked:?}");
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].calls, 1);
    assert_eq!(rows[0].port, world::PortName::Blueprints);
}

/// The comment edit is served (tehas-app/tehas-plugin-github#57
/// served the read of a comment's editor): through a handle of `ours`,
/// with the fake host answering the comment's read as an App account's
/// comment, the edit goes, one GET of the comment and the one PATCH of
/// the body the render makes, answering the comment's link; the call
/// leaves no row on the handle's tally, which records outcomes only.
#[test]
fn the_comment_edit_through_ours_goes_with_one_get_and_the_one_patch() {
    let handle = BlueprintWrites {
        reports: RefCell::default(),
        by: Some(wit_site::Actor::Ours(
            crate::bindings::tehas::adapter::outcome::Scope::Full,
        )),
        caller: None,
    };
    let read = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id": 9,
                   "html_url": "https://github.com/acme/widget/issues/7#issuecomment-9",
                   "body": "Old words.",
                   "user": {"id": 1, "type": "Bot"}}"#
            .to_vec(),
    });
    let patched = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id": 9,
                   "html_url": "https://github.com/acme/widget/issues/7#issuecomment-9"}"#
            .to_vec(),
    });
    // The revision is the sum of the body as read, what both comment
    // reads give (src/reads_rest.rs, `text_sum`).
    let since = crate::reads_rest::text_sum("Old words.");
    let (got, asked) = through(vec![read, patched], || {
        handle.edit_comment(
            "9".to_string(),
            "New words.".to_string(),
            wit_site::MarkerEdit {
                set: Vec::new(),
                drop: Vec::new(),
            },
            since,
        )
    });
    assert_eq!(
        got.expect("the edit answers"),
        "https://github.com/acme/widget/issues/7#issuecomment-9"
    );
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[0].method, "GET", "{asked:?}");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/issues/comments/{id}");
    assert_eq!(asked[0].args, [("id".to_string(), "9".to_string())]);
    assert_eq!(asked[1].method, "PATCH", "{asked:?}");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/issues/comments/{id}");
    assert_eq!(asked[1].args, [("id".to_string(), "9".to_string())]);
    let sent: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_deref().expect("a body")).expect("json");
    assert_eq!(sent, serde_json::json!({"body": "New words."}));
    // A served edit answers, it records nothing: the tally holds.
    assert!(
        handle.take_reports().is_empty(),
        "{:?}",
        handle.take_reports()
    );
}
