//! The laws of the served rest readers: each recorded answer of GitHub
//! decodes into its value whole, a malformed answer answers None, and
//! `more` reads exactly from the Link header. The recordings under
//! `tests/recorded` are the words the site answered; the assertions name
//! the fields out of the JSON text of each recording, so a reader that
//! invents or drops one fails here. The world's records answer `Debug`
//! and not `PartialEq`, so the values that need a whole comparison are
//! held by their debug text.

use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::reads_rest;

/// The recorded answer at `rel`, as bytes.
fn recorded(rel: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded")
        .join(rel);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The headers and the body of a recorded HTTP answer: the header lines
/// before the blank line, each split at its first colon, and the bytes
/// past it.
fn response(rel: &str) -> (Vec<(String, String)>, Vec<u8>) {
    let raw = recorded(rel);
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("{rel}: no header end"));
    let mut headers = Vec::new();
    for line in raw[..split].split(|b| *b == b'\r') {
        let line = String::from_utf8_lossy(line)
            .trim_end_matches('\n')
            .to_owned();
        let Some((name, value)) = line.split_once(':') else {
            continue; // The status line carries no header.
        };
        headers.push((name.trim().to_owned(), value.trim().to_owned()));
    }
    (headers, raw[split + 4..].to_vec())
}

/// The comments answer of the edits recording decodes whole: two
/// comments, the first the factory's question marker read out of its
/// body, the second a person's plain word. Each comment's id is its REST
/// number, the `bigid` comments.get and comments.update take, as in-tree
/// gave it; its node id is not read.
#[test]
fn reads_rest_comments_recording_decodes() {
    let body = recorded("edits/site/comments-7.json");
    let took = reads_rest::comments(&[], &body).expect("the comments answer decodes");
    assert!(!took.more, "the answer carries no Link header");
    assert_eq!(took.items.len(), 2);
    let first = &took.items[0];
    assert_eq!(first.id, "2501240001");
    let author = first.author.as_ref().expect("the bot is named");
    assert_eq!(author.realm, wit::Realm::Tickets);
    assert_eq!(author.login, "tehas-bot", "an App by its bare name");
    assert_eq!(author.id.as_deref(), Some("100001"), "the user's number");
    assert_eq!(author.kind, wit_out::AccountKind::Bot);
    assert_eq!(first.created, 1795168800, "2026-11-20T10:00:00Z");
    assert_eq!(first.edited, Some(1795174200), "2026-11-20T11:30:00Z");
    assert_eq!(first.revision, "2026-11-20T11:30:00Z");
    assert_eq!(
        first.link,
        "https://github.com/acme/widget/issues/7#issuecomment-2501240001"
    );
    assert_eq!(
        first.raw.as_deref(),
        Some("<!-- tehas:question kind=plan issue=7 turn=1 -->\r\nWhich page, the settings or the help?")
    );
    assert_eq!(first.body, "Which page, the settings or the help?");
    let want = vec![wit::Marker::Question(wit_out::MarkerQuestion {
        kind: wit_out::QuestionKind::Plan,
        blueprint: "7".to_owned(),
        turn: 1,
    })];
    assert_eq!(
        format!("{:?}", first.markers),
        format!("{want:?}"),
        "the question marker reads out of the body"
    );
    let second = &took.items[1];
    assert_eq!(second.id, "2501240002");
    let author = second.author.as_ref().expect("the person is named");
    assert_eq!(author.login, "octo-dev");
    assert_eq!(author.id.as_deref(), Some("5001"));
    assert_eq!(author.kind, wit_out::AccountKind::Person);
    assert_eq!(second.created, 1795169400, "2026-11-20T10:10:00Z");
    assert_eq!(second.edited, Some(1795169400));
    assert_eq!(second.revision, "2026-11-20T10:10:00Z");
    assert_eq!(second.body, "Looks right.");
    assert_eq!(second.raw.as_deref(), Some("Looks right."));
    assert!(second.markers.is_empty());
    assert_eq!(
        second.link,
        "https://github.com/acme/widget/issues/7#issuecomment-2501240002"
    );
}

/// `more` reads exactly from the Link header: a `rel="next"` gives true,
/// no header gives false.
#[test]
fn reads_rest_comments_more_reads_from_the_link_header() {
    let body = recorded("edits/site/comments-7.json");
    let headers = vec![(
        "link".to_owned(),
        "<https://api.github.com/repositories/1473249969/issues/7/comments?per_page=100&page=2>; rel=\"next\", <https://api.github.com/repositories/1473249969/issues/7/comments?per_page=100&page=5>; rel=\"last\"".to_owned(),
    )];
    let took = reads_rest::comments(&headers, &body).expect("the comments answer decodes");
    assert!(took.more, "the header names a next page");
    let took = reads_rest::comments(&[], &body).expect("the comments answer decodes");
    assert!(!took.more, "no header names no next page");
}

/// The releases answer of the fixture recording decodes whole: a draft
/// with no published time, a prerelease, and the published one with its
/// notes and its two files.
#[test]
fn reads_rest_releases_fixture_recording_decodes() {
    let body = recorded("releases/fixture/releases-1.json");
    let all = reads_rest::recent_releases(&[], &body)
        .expect("the releases answer decodes")
        .items;
    assert_eq!(all.len(), 3);
    let draft = &all[0];
    assert_eq!(draft.id, "459501261");
    assert_eq!(draft.tag, "v1.3.0");
    assert_eq!(draft.title, "v1.3.0");
    assert!(draft.draft);
    assert!(!draft.prerelease);
    assert_eq!(draft.published, None, "a draft is never published");
    assert_eq!(draft.notes, "");
    assert!(draft.files.is_empty());
    assert_eq!(
        draft.link,
        "https://github.com/tehas-app/tehas-rec-releases/releases/tag/untagged-e4abea77874722eec187"
    );
    let pre = &all[1];
    assert_eq!(pre.id, "459501205");
    assert_eq!(pre.tag, "v1.2.0");
    assert!(!pre.draft);
    assert!(pre.prerelease);
    assert_eq!(pre.published, Some(1795702198), "2026-11-26T14:09:58Z");
    let shipped = &all[2];
    assert_eq!(shipped.id, "459501096");
    assert_eq!(shipped.tag, "v1.1.0");
    assert!(!shipped.draft);
    assert!(!shipped.prerelease);
    assert_eq!(shipped.published, Some(1795702193), "2026-11-26T14:09:53Z");
    assert_eq!(shipped.notes, "What changed.");
    let want = vec![
        wit_out::ReleaseFile {
            name: "tehas-v1.1.0-linux-x86_64.tar.gz".to_owned(),
            size: "232".to_owned(),
        },
        wit_out::ReleaseFile {
            name: "tehas-v1.1.0-linux-x86_64.tar.gz.sha256".to_owned(),
            size: "99".to_owned(),
        },
    ];
    assert_eq!(
        format!("{:?}", shipped.files),
        format!("{want:?}"),
        "the two files stand with their sizes"
    );
    assert_eq!(
        shipped.link,
        "https://github.com/tehas-app/tehas-rec-releases/releases/tag/v1.1.0"
    );
}

/// The hundred releases of the many recording decode whole, the first
/// and the last held to the JSON text.
#[test]
fn reads_rest_releases_many_recording_decodes() {
    let body = recorded("releases/many/releases-1.json");
    let all = reads_rest::recent_releases(&[], &body)
        .expect("the releases answer decodes")
        .items;
    assert_eq!(all.len(), 100);
    assert_eq!(all[0].id, "459506112");
    assert_eq!(all[0].tag, "v0.101.0");
    assert_eq!(all[0].title, "v0.101.0");
    assert!(!all[0].draft);
    assert!(!all[0].prerelease);
    assert_eq!(all[0].published, Some(1795702445), "2026-11-26T14:14:05Z");
    assert_eq!(all[0].notes, "");
    assert!(all[0].files.is_empty());
    assert_eq!(
        all[0].link,
        "https://github.com/tehas-app/tehas-rec-releases-many/releases/tag/v0.101.0"
    );
    assert_eq!(all[99].id, "459502183");
    assert_eq!(all[99].tag, "v0.002.0");
    assert_eq!(all[99].published, Some(1795702249), "2026-11-26T14:10:49Z");
}

/// The anonymous recording of the many page decodes from its raw HTTP
/// answer, headers and all, and its Link header names the next page of
/// the same read: one page of a longer list says that more follows, and
/// the same body with no next page says that none does. The three releases
/// of the fixture's anonymous page decode as well, the published, the
/// prerelease and the one with files.
#[test]
fn reads_rest_releases_anonymous_recording_decodes() {
    let (headers, body) =
        response("anonymous/repos_tehas_app_tehas_rec_releases_many_releases_per_page_100");
    assert!(
        headers.iter().any(
            |(name, value)| name.eq_ignore_ascii_case("link") && value.contains("rel=\"next\"")
        ),
        "the recording carries a next page"
    );
    let took = reads_rest::recent_releases(&headers, &body).expect("the releases answer decodes");
    assert!(took.more, "a page with a next one is no whole list");
    assert_eq!(took.items.len(), 100);
    let took = reads_rest::recent_releases(&[], &body).expect("the releases answer decodes");
    assert!(!took.more, "no header names no next page");
    let all = took.items;
    assert_eq!(all.len(), 100);
    assert_eq!(all[0].id, "459506112");
    assert_eq!(all[0].tag, "v0.101.0");
    assert_eq!(all[0].published, Some(1795702445));
    // The seeded repository's page, under the key of the releases
    // repository the laws ask, tehas-app/tehas-rec-releases:
    // the prerelease v1.2.0, then v1.1.0 with its notes, then v1.0.0,
    // in the site's order; none carries a file. The files of a release
    // decode in reads_rest_releases_fixture_recording_decodes.
    let (_, body) = response("anonymous/repos_tehas_app_tehas_rec_releases_releases_per_page_100");
    let all = reads_rest::recent_releases(&[], &body)
        .expect("the releases answer decodes")
        .items;
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].tag, "v1.2.0");
    assert_eq!(all[0].published, Some(1797944416), "2026-12-22T13:00:16Z");
    assert!(all[0].prerelease);
    assert_eq!(all[1].tag, "v1.1.0");
    assert!(!all[1].prerelease);
    assert_eq!(all[1].notes, "What changed.");
    assert!(all[1].files.is_empty());
    assert_eq!(all[2].tag, "v1.0.0");
    assert_eq!(all[2].notes, "");
    assert!(all[2].files.is_empty());
}

/// The notes of a release go through the marker reading too: the world's
/// release record holds no marker list, so the notes stand without our
/// markers and the reading's markers are dropped.
#[test]
fn reads_rest_release_notes_lose_our_markers() {
    let raw = recorded("releases/marked/latest.json");
    let mut one: serde_json::Value = serde_json::from_slice(&raw).expect("the recording is JSON");
    let body_text = "<!-- tehas:hold-cleared -->\nShipped, see the change.";
    one.as_object_mut()
        .expect("the recording is an object")
        .insert(
            "body".to_owned(),
            serde_json::Value::String(body_text.to_owned()),
        );
    let body = format!("[{one}]");
    let all = reads_rest::recent_releases(&[], body.as_bytes())
        .expect("the release decodes")
        .items;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].notes, "Shipped, see the change.");
}

/// An answer that does not decode answers None: no JSON, the wrong shape,
/// and an item missing a field the value needs.
#[test]
fn reads_rest_malformed_answers_read_none() {
    assert!(reads_rest::comments(&[], b"not json at all").is_err());
    assert!(reads_rest::comments(&[], b"[] but not a list").is_err());
    assert!(
        reads_rest::comments(&[], br#"{"items": []}"#).is_err(),
        "an object where the reader takes an array"
    );
    assert!(reads_rest::recent_releases(&[], b"{ not json").is_err());
    assert!(
        reads_rest::recent_releases(&[], br#"{"releases": []}"#).is_err(),
        "an object where the reader takes an array"
    );
    // A comment of a field that does not read fails the page.
    for missing in ["html_url", "created_at"] {
        assert!(
            comments_without(missing).is_none(),
            "a comment without its {missing} is no comment"
        );
    }
    assert!(
        reads_rest::comments(
            &[],
            br#"[{"html_url": "u", "created_at": "2026-11-20T10:00:00Z"}]"#
        )
        .is_err(),
        "a comment with neither id is no comment"
    );
    assert!(
        reads_rest::comments(
            &[],
            br#"[{"id": 1, "html_url": "u", "created_at": "2026-13-01T00:00:00Z"}]"#
        )
        .is_err(),
        "a month the calendar does not hold is no time"
    );
    assert!(
        reads_rest::comments(
            &[],
            br#"[{"id": 1, "html_url": "u", "created_at": "2026-11-20T10:00:00"}]"#
        )
        .is_err(),
        "a time without its Z is no time"
    );
    // A release of a field that does not read fails the list.
    for missing in ["tag_name", "html_url", "assets", "draft", "prerelease"] {
        assert!(
            releases_without(missing).is_none(),
            "a release without its {missing} is no release"
        );
    }
    assert!(
        reads_rest::recent_releases(
            &[],
            br#"[{"id": 1, "tag_name": "v1", "draft": true, "prerelease": false, "published_at": "2026-11-26T14:09:53Z", "assets": [], "html_url": "https://github.com/acme/widget/releases/tag/v1"}]"#
        ).is_err(),
        "a draft with a published time is no release"
    );
    assert!(
        reads_rest::recent_releases(
            &[],
            br#"[{"id": 1, "tag_name": "v1", "draft": false, "prerelease": false, "published_at": null, "assets": [], "html_url": "https://github.com/acme/widget/releases/tag/v1"}]"#
        ).is_err(),
        "a published release with no published time is no release"
    );
}

/// A comment whose user is null is no refusal: the site names nobody,
/// and the port's comment stands with no author.
#[test]
fn reads_rest_a_comment_with_no_user_keeps_no_author() {
    let body = br#"[{"id": 7, "html_url": "https://github.com/acme/widget/issues/7#issuecomment-7", "body": "x", "created_at": "2026-11-20T10:00:00Z", "updated_at": null, "user": null}]"#;
    let took = reads_rest::comments(&[], body).expect("the comment decodes");
    assert_eq!(took.items.len(), 1);
    assert!(took.items[0].author.is_none(), "the site names nobody");
    assert_eq!(took.items[0].edited, None);
    assert_eq!(
        took.items[0].id, "7",
        "the number as text stands for the missing node id"
    );
}

/// The comments page of `edits/site/comments-7.json` with the named
/// field taken out of the first comment.
fn comments_without(field: &str) -> Option<wit::TookComment> {
    let body = recorded("edits/site/comments-7.json");
    let mut items: Vec<serde_json::Value> =
        serde_json::from_slice(&body).expect("the recording is JSON");
    items[0]
        .as_object_mut()
        .expect("a comment object")
        .remove(field);
    reads_rest::comments(
        &[],
        serde_json::to_string(&items)
            .expect("the page writes")
            .as_bytes(),
    )
    .ok()
}

/// The fixture's first release with the named field taken out.
fn releases_without(field: &str) -> Option<wit::TookRelease> {
    let body = recorded("releases/fixture/releases-1.json");
    let mut items: Vec<serde_json::Value> =
        serde_json::from_slice(&body).expect("the recording is JSON");
    items[0]
        .as_object_mut()
        .expect("a release object")
        .remove(field);
    reads_rest::recent_releases(
        &[],
        serde_json::to_string(&items)
            .expect("the list writes")
            .as_bytes(),
    )
    .ok()
}

/// A link read from the site is held to the world's web link rule before
/// it is handed on: a comment's and a release's `html_url` that is no
/// `https` link, carries a user part, a space or a control character, or
/// runs past 8,192 characters is no value, and the page does not read.
#[test]
fn reads_rest_a_link_that_is_no_web_link_reads_none() {
    let long = format!("https://evil.test/{}", "a".repeat(8192));
    for link in [
        "javascript:alert(1)",
        "http://evil.test/x",
        "https://user:pw@evil.test/x",
        "https://a b",
        "https://a\u{7}b",
        long.as_str(),
    ] {
        let mut comments: Vec<serde_json::Value> =
            serde_json::from_slice(&recorded("edits/site/comments-7.json")).expect("JSON");
        comments[0]["html_url"] = serde_json::Value::String(link.to_string());
        let body = serde_json::to_vec(&comments).expect("the page writes");
        assert!(
            reads_rest::comments(&[], &body).is_err(),
            "a comment's {link:?}"
        );
        let mut releases: Vec<serde_json::Value> =
            serde_json::from_slice(&recorded("releases/fixture/releases-1.json")).expect("JSON");
        releases[0]["html_url"] = serde_json::Value::String(link.to_string());
        let body = serde_json::to_vec(&releases).expect("the list writes");
        assert!(
            reads_rest::recent_releases(&[], &body).is_err(),
            "a release's {link:?}"
        );
    }
}

/// A comment's id is its REST number: a comment with a node id and no
/// number, a number of 0 or one that is not a number does not read, so
/// the answer is `Unread(Malformed)`; a node id beside the number is
/// never the id.
#[test]
fn reads_rest_a_comments_id_is_its_rest_number() {
    let one = |id: serde_json::Value| {
        serde_json::json!([{
            "id": id,
            "node_id": "IC_kwDOAbCdEf6VEd0001",
            "html_url": "https://github.com/acme/widget/issues/7#issuecomment-2501240001",
            "body": "Plain.",
            "created_at": "2026-11-20T10:00:00Z",
            "updated_at": "2026-11-20T10:00:00Z",
            "user": {"login": "octo-dev", "type": "User"}
        }])
        .to_string()
        .into_bytes()
    };
    let took = reads_rest::comments(&[], &one(2501240001u64.into())).expect("reads");
    assert_eq!(took.items[0].id, "2501240001");
    for id in [
        serde_json::Value::Null,
        0.into(),
        "2501240001".into(),
        "IC_kwDOAbCdEf6VEd0001".into(),
    ] {
        assert!(reads_rest::comments(&[], &one(id.clone())).is_err(), "{id}");
    }
}

// The comments page of a blueprint (`issue_comments`), read as the
// factory's blueprint port reads it: the REST number, the marker reading
// of a text of the blueprint, the sum of the raw text, the link on the
// blueprint's own issue, and the touched word.

/// A page of issue 7's comments: one comment of this body, written and
/// last updated at these times.
fn page_of(body: &str, created: &str, updated: &str) -> Vec<u8> {
    serde_json::json!([{
        "id": 2501240021u64,
        "node_id": "IC_kwDOAbCdEf6VEd0021",
        "html_url": "https://github.com/acme/widget/issues/7#issuecomment-2501240021",
        "body": body,
        "created_at": created,
        "updated_at": updated,
        "user": {"login": "Octo-Dev", "id": 5001, "type": "User"}
    }])
    .to_string()
    .into_bytes()
}

const AT: &str = "2026-11-20T10:00:00Z";

#[test]
fn reads_rest_issue_comments_read_the_blueprints_page() {
    let body = page_of(
        "<!-- tehas:finish issue=7 result=refused -->\r\nNo.\r\n<!-- tehas:finish issue=9 result=opened -->",
        AT,
        AT,
    );
    let page = reads_rest::issue_comments(7, &[], &body).expect("the page reads");
    assert!(
        page.touched && !page.next,
        "a text with a marker is asked whatever its stamps"
    );
    let c = &page.comments[0];
    assert_eq!(c.id, "2501240021");
    assert_eq!(c.body, "No.\r\n<!-- tehas:finish issue=9 result=opened -->");
    assert_eq!(
        c.markers.len(),
        1,
        "issue 9's marker is no marker of issue 7"
    );
    let author = c.author.as_ref().expect("an author");
    assert_eq!(author.login, "octo-dev");
    assert_eq!(author.realm, wit::Realm::CodeHost);
    assert_eq!(author.id.as_deref(), Some("5001"));
    assert!(c.edited.is_none() && c.editor.is_none());
    let next = [(
        "link".to_string(),
        "<https://api.github.com/x?page=2>; rel=\"next\"".to_string(),
    )];
    assert!(
        reads_rest::issue_comments(7, &next, &body)
            .expect("reads")
            .next
    );
}

#[test]
fn reads_rest_issue_comments_say_when_a_comment_was_touched() {
    let edited = page_of("Fine.", AT, "2026-11-20T10:00:01Z");
    assert!(
        reads_rest::issue_comments(7, &[], &edited)
            .expect("reads")
            .touched
    );
    let approval = page_of("Start #7 on 0abc.", AT, AT);
    assert!(
        reads_rest::issue_comments(7, &[], &approval)
            .expect("reads")
            .touched,
        "a text that may name an approval is asked for its edit whatever its times"
    );
    let marked = page_of("<!-- tehas:finish issue=7 result=opened -->", AT, AT);
    assert!(
        reads_rest::issue_comments(7, &[], &marked)
            .expect("reads")
            .touched,
        "equal stamps prove no text of a marker unedited (tehas-app/tehas-plugin-github#320)"
    );
    let other = page_of("Start #8 on 0abc.", AT, AT);
    assert!(
        !reads_rest::issue_comments(7, &[], &other)
            .expect("reads")
            .touched
    );
}

#[test]
fn reads_rest_issue_comments_of_another_issue_or_out_of_order_are_inconsistent() {
    use tehas_ports::Unread;
    let page = page_of("Fine.", AT, AT);
    assert!(matches!(
        reads_rest::issue_comments(8, &[], &page),
        Err(Unread::Inconsistent)
    ));
    let mut twice: serde_json::Value = serde_json::from_slice(&page).expect("JSON");
    let first = twice[0].clone();
    twice.as_array_mut().expect("a list").push(first);
    assert!(matches!(
        reads_rest::issue_comments(7, &[], twice.to_string().as_bytes()),
        Err(Unread::Inconsistent)
    ));
    for field in ["id", "html_url", "created_at", "updated_at"] {
        let mut v: serde_json::Value = serde_json::from_slice(&page).expect("JSON");
        v[0].as_object_mut().expect("an object").remove(field);
        assert!(
            matches!(
                reads_rest::issue_comments(7, &[], v.to_string().as_bytes()),
                Err(Unread::Malformed)
            ),
            "{field}"
        );
    }
    assert!(matches!(
        reads_rest::issue_comments(7, &[], b"{}"),
        Err(Unread::Malformed)
    ));
}

// The targets read, and the page readers the change reads are made of.

/// A milestone of GitHub's list, as the site answers it.
fn milestone_json(over: &[(&str, serde_json::Value)]) -> serde_json::Value {
    let mut m = serde_json::json!({
        "number": 41,
        "title": "Winter",
        "due_on": "2026-12-24T00:00:00Z",
        "created_at": "2026-11-01T09:00:00Z",
        "state": "open",
        "open_issues": 3,
        "closed_issues": 7,
    });
    for (k, v) in over {
        m[k] = v.clone();
    }
    m
}

/// The targets page read: two milestones, the first open with a due
/// date, the second closed with none; ids are the numbers, counts the
/// site's, and a page whose Link names a next page is an answer of the
/// walk with its more word true, never the cut.
#[test]
fn reads_rest_milestones_decode_whole() {
    let body = serde_json::to_vec(&serde_json::json!([
        milestone_json(&[]),
        milestone_json(&[
            ("number", serde_json::json!(42)),
            ("due_on", serde_json::Value::Null),
            ("state", serde_json::json!("closed")),
            ("open_issues", serde_json::json!(0)),
            ("closed_issues", serde_json::json!(11)),
        ]),
    ]))
    .unwrap();
    let (read, more) = reads_rest::milestones(&[], &body).expect("the page decodes");
    assert!(!more, "no Link names a next page");
    assert_eq!(read.len(), 2);
    let first = &read[0];
    assert_eq!(first.id, "41");
    assert_eq!(first.title, "Winter");
    assert!(first.open);
    assert_eq!(first.due, Some(1_798_070_400));
    assert_eq!(first.created, 1_793_523_600);
    assert_eq!((first.open_count, first.closed_count), (3, 7));
    let second = &read[1];
    assert_eq!(second.id, "42");
    assert!(!second.open);
    assert_eq!(second.due, None);
    assert_eq!((second.open_count, second.closed_count), (0, 11));

    let link = vec![("link".to_string(), "<https://api.github.com/repositories/1/milestones?per_page=100&page=2>; rel=\"next\", <https://api.github.com/repositories/1/milestones?per_page=100&page=9>; rel=\"last\"".to_string())];
    let (read, more) = reads_rest::milestones(&link, &body)
        .expect("a page that says more follows is the walk's answer");
    assert!(more, "the Link header names a next page");
    assert_eq!(read.len(), 2, "the page reads whole beside its more word");
}

/// A milestone of a field it always has that does not read is no
/// target, and a body that is not a list is no list.
#[test]
fn reads_rest_milestones_fail_closed() {
    let body = serde_json::to_vec(&serde_json::json!([milestone_json(&[(
        "state",
        serde_json::json!("shut")
    )])]))
    .unwrap();
    assert_eq!(
        reads_rest::milestones(&[], &body).err(),
        Some(tehas_ports::Unread::Malformed)
    );
    let body = serde_json::to_vec(&serde_json::json!([milestone_json(&[(
        "created_at",
        serde_json::Value::Null
    )])]))
    .unwrap();
    assert_eq!(
        reads_rest::milestones(&[], &body).err(),
        Some(tehas_ports::Unread::Malformed)
    );
    let body = serde_json::to_vec(&serde_json::json!({"number": 1})).unwrap();
    assert_eq!(
        reads_rest::milestones(&[], &body).err(),
        Some(tehas_ports::Unread::Malformed)
    );
}

/// A pull request of the rest read, as the answer gives it.
fn pull_json(over: &[(&str, serde_json::Value)]) -> serde_json::Value {
    let mut v = serde_json::json!({
        "number": 7,
        "url": "https://api.github.com/repos/acme/widget/pulls/7",
        "html_url": "https://github.com/acme/widget/pull/7",
        "title": "Add the settings page",
        "body": "Closes #5.\n<!-- tehas:finish issue=7 result=refused -->",
        "state": "open",
        "draft": false,
        "merged": false,
        "created_at": "2026-11-02T10:00:00Z",
        "updated_at": "2026-11-03T11:00:00Z",
        "merge_commit_sha": null,
        "user": { "login": "Robin", "id": 5, "type": "User" },
        "author_association": "MEMBER",
        "head": { "ref": "feature/settings", "sha": "0123456789abcdef0123456789abcdef01234567" },
        "base": { "ref": "main", "sha": "89abcdef0123456789abcdef0123456789abcdef" },
        "labels": [{ "name": "tehas:running" }, { "name": "docs" }],
        "comments": 2,
        "review_comments": 1,
        "additions": 30,
        "deletions": 4,
        "changed_files": 2,
    });
    for (k, value) in over {
        v[k] = value.clone();
    }
    v
}

/// The pull request of its rest read: the digest the answer gives, its
/// stamp the counts and the moment, and its labels the names. A merged
/// pull answers its merge, its merger and its merge commit.
#[test]
fn reads_rest_pull_read_decodes_the_pull_and_its_stamp() {
    let (pull, stamp) = reads_rest::pull_read(7, &serde_json::to_vec(&pull_json(&[])).unwrap())
        .expect("the pull decodes");
    assert_eq!(pull.labels, ["tehas:running", "docs"]);
    let d = pull.digest(true);
    assert!(d.from_fork, "the word given is the digest's");
    assert_eq!(d.no, "7");
    assert_eq!(d.title, "Add the settings page");
    assert!(
        matches!(d.state, wit_out::ChangeState::Open),
        "the pull is open"
    );
    assert_eq!(d.head, "feature/settings");
    assert_eq!(d.head_commit, "0123456789abcdef0123456789abcdef01234567");
    assert_eq!(d.base, "main");
    assert_eq!(d.base_commit, "89abcdef0123456789abcdef0123456789abcdef");
    assert!(!d.draft);
    assert_eq!(d.author.as_ref().expect("the author").login, "robin");
    assert_eq!(d.author_relation, Some(wit_out::Relation::Member));
    let size = d.size.expect("the answer gives the size");
    assert_eq!((size.files, size.added, size.deleted), (2, 30, 4));
    assert_eq!(d.created, 1_793_613_600);
    assert_eq!(d.updated, 1_793_703_600);
    assert_eq!(d.link, "https://github.com/acme/widget/pull/7");
    assert_eq!(stamp.comments, 2);
    assert_eq!(stamp.notes, 1);
    assert_eq!(stamp.files, 2);
    assert_eq!(stamp.updated, 1_793_703_600);
    assert_eq!(stamp.head, "0123456789abcdef0123456789abcdef01234567");

    let merged = pull_json(&[
        ("state", serde_json::json!("closed")),
        ("merged", serde_json::json!(true)),
        ("merged_at", serde_json::json!("2026-11-04T12:00:00Z")),
        (
            "merged_by",
            serde_json::json!({ "login": "Lee", "id": 9, "type": "Bot" }),
        ),
        (
            "merge_commit_sha",
            serde_json::json!("ffffffffffffffffffffffffffffffffffffffff"),
        ),
    ]);
    let (pull, _) = reads_rest::pull_read(7, &serde_json::to_vec(&merged).unwrap())
        .expect("the merged pull decodes");
    match pull.digest(false).state {
        wit_out::ChangeState::Merged(m) => {
            assert_eq!(m.at, 1_793_793_600);
            assert_eq!(m.by.as_ref().expect("the merger").login, "lee");
            assert_eq!(
                m.commit.as_deref(),
                Some("ffffffffffffffffffffffffffffffffffffffff")
            );
        }
        _ => panic!("a merged pull is no other state"),
    }
}

/// A pull whose fork is gone names no head repository, and at times neither
/// the owner of one nor a label of its head: it reads as any other.
#[test]
fn reads_rest_pull_read_takes_a_pull_whose_fork_is_gone() {
    for (user, label) in [
        (
            serde_json::json!({"login": "robin"}),
            serde_json::json!("robin:patch"),
        ),
        (serde_json::Value::Null, serde_json::Value::Null),
    ] {
        let gone = pull_json(&[(
            "head",
            serde_json::json!({"ref": "patch", "repo": null, "user": user, "label": label,
                "sha": "0123456789abcdef0123456789abcdef01234567"}),
        )]);
        let (pull, _) = reads_rest::pull_read(7, &serde_json::to_vec(&gone).unwrap())
            .expect("the pull decodes");
        assert_eq!(pull.digest(true).head, "patch");
    }
}

/// An answer of another number, or whose page is not the pull's own
/// beside its api link, is no pull; a field every pull has that does
/// not read is malformed.
#[test]
fn reads_rest_pull_read_fails_closed() {
    let body = serde_json::to_vec(&pull_json(&[("number", serde_json::json!(8))])).unwrap();
    assert_eq!(
        reads_rest::pull_read(7, &body).err(),
        Some(tehas_ports::Outcome::Unread(
            tehas_ports::Unread::Inconsistent
        ))
    );
    let body = serde_json::to_vec(&pull_json(&[(
        "html_url",
        serde_json::json!("https://github.com/other/widget/pull/7"),
    )]))
    .unwrap();
    assert_eq!(
        reads_rest::pull_read(7, &body).err(),
        Some(tehas_ports::Outcome::Unread(
            tehas_ports::Unread::Inconsistent
        ))
    );
    for missing in [
        "title",
        "draft",
        "labels",
        "comments",
        "updated_at",
        "created_at",
    ] {
        let mut v = pull_json(&[]);
        v[missing] = serde_json::Value::Null;
        let body = serde_json::to_vec(&v).unwrap();
        assert!(
            reads_rest::pull_read(7, &body).is_err(),
            "a pull without its {missing} is no pull"
        );
    }
    let mut v = pull_json(&[]);
    v["head"]["sha"] = serde_json::json!("not-a-sha");
    let body = serde_json::to_vec(&v).unwrap();
    assert!(
        reads_rest::pull_read(7, &body).is_err(),
        "a head that is no commit is no pull"
    );
}

/// The conversation page of a change: each comment on the pull page of
/// its number, its text with our markers out and the markers beside it,
/// and a page with a comment whose time moved says it was touched.
#[test]
fn reads_rest_change_comments_page_reads_the_change_talk() {
    let page = serde_json::json!([
        {
            "id": 901,
            "html_url": "https://github.com/acme/widget/pull/7#issuecomment-901",
            "body": "Closes #5.\n<!-- tehas:finish issue=7 result=refused -->",
            "created_at": "2026-11-20T10:00:00Z",
            "updated_at": "2026-11-20T10:00:00Z",
            "user": { "login": "Robin", "id": 5, "type": "User" },
        },
        {
            "id": 902,
            "html_url": "https://github.com/acme/widget/pull/7#issuecomment-902",
            "body": "Shipped.",
            "created_at": "2026-11-21T10:00:00Z",
            "updated_at": "2026-11-21T11:00:00Z",
            "user": null,
        },
    ]);
    let read =
        reads_rest::change_comments_page(7, &serde_json::to_vec(&page).unwrap()).expect("page");
    assert_eq!(read.comments.len(), 2);
    assert_eq!(read.comments[0].id, "901");
    assert_eq!(read.comments[0].body, "Closes #5.");
    assert_eq!(read.comments[0].markers.len(), 1);
    assert_eq!(read.comments[0].edited, None);
    assert!(
        read.comments[1].author.is_none(),
        "a deleted account names nobody"
    );
    assert!(read.touched, "the second comment's time moved");

    let page = serde_json::json!([{
        "id": 901,
        "html_url": "https://github.com/acme/widget/issues/7#issuecomment-901",
        "body": "x",
        "created_at": "2026-11-20T10:00:00Z",
        "updated_at": "2026-11-20T10:00:00Z",
    }]);
    assert_eq!(
        reads_rest::change_comments_page(7, &serde_json::to_vec(&page).unwrap()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "a change comment stands on the pull page, not the issue's"
    );
}

/// A page of reviews: the pending review is left out, the verdicts read
/// by the site's words, the link is its own on the pull page, and the
/// page says whether it was as full as asked.
#[test]
fn reads_rest_reviews_page_reads_the_given_reviews() {
    let page = serde_json::json!([
        {
            "id": 3001,
            "state": "PENDING",
            "body": null,
            "submitted_at": null,
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3001",
            "user": { "login": "Robin", "id": 5, "type": "User" },
        },
        {
            "id": 3002,
            "state": "APPROVED",
            "body": "Good.\n<!-- tehas:hold-cleared -->",
            "submitted_at": "2026-11-20T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3002",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
        {
            "id": 3003,
            "state": "CHANGES_REQUESTED",
            "body": "No.",
            "submitted_at": "2026-11-21T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#pullrequestreview-3003",
            "user": { "login": "Robin", "id": 5, "type": "User" },
        },
    ]);
    let body = serde_json::to_vec(&page).unwrap();
    let (rows, full) = reads_rest::reviews_page(7, true, 100, &body).expect("the page reads");
    assert!(!full, "two of a hundred is a short page");
    assert_eq!(rows.len(), 2, "the pending review was given nothing");
    assert_eq!(rows[0].id, 3002);
    assert_eq!(rows[0].verdict, wit_out::Verdict::Approved);
    assert_eq!(rows[0].by.as_ref().expect("the reviewer").login, "lee");
    assert_eq!(rows[0].at, 1_795_168_800);
    let (raw, _) = reads_rest::reviews_page(7, false, 100, &body).expect("the page reads");
    assert_eq!(
        raw[0].body, "Good.\n<!-- tehas:hold-cleared -->",
        "as the site wrote it"
    );
    assert_eq!(
        rows[0].body, "Good.",
        "the markers are read out for the change"
    );

    let other = serde_json::json!([{
        "id": 3004,
        "state": "COMMENTED",
        "body": "x",
        "submitted_at": "2026-11-22T10:00:00Z",
        "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/8",
        "html_url": "https://github.com/acme/widget/pull/8#pullrequestreview-3004",
    }]);
    assert_eq!(
        reads_rest::reviews_page(7, false, 100, &serde_json::to_vec(&other).unwrap()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "a review of another pull is no review of this one"
    );
}

/// A page of review comments: the file and the line the note names, its
/// line the one it stood on where the file moved, its edited time where
/// it was edited, and the review it is a note of.
#[test]
fn reads_rest_notes_page_reads_the_notes() {
    let page = serde_json::json!([
        {
            "id": 5001,
            "pull_request_review_id": 3002,
            "path": "src/settings.rs",
            "line": null,
            "original_line": 42,
            "body": "Rename this.",
            "created_at": "2026-11-20T10:00:00Z",
            "updated_at": "2026-11-21T10:00:00Z",
            "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
            "html_url": "https://github.com/acme/widget/pull/7#discussion_r5001",
            "user": { "login": "Lee", "id": 9, "type": "User" },
        },
    ]);
    let (rows, full) =
        reads_rest::notes_page(7, false, 100, &serde_json::to_vec(&page).unwrap()).expect("page");
    assert!(!full);
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.id, 5001);
    assert_eq!(row.review, Some(3002));
    assert_eq!(row.path.as_deref(), Some("src/settings.rs"));
    assert_eq!(row.line, Some(42), "the line it stood on when written");
    assert_eq!(row.at, 1_795_168_800);
    assert_eq!(row.edited, Some(1_795_255_200));
    assert_eq!(row.by.as_ref().expect("the writer").login, "lee");

    let bad = serde_json::json!([{
        "id": 5002,
        "path": "a.rs",
        "body": "x",
        "created_at": "2026-11-20T10:00:00Z",
        "updated_at": "2026-11-20T10:00:00Z",
        "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
        "html_url": "https://github.com/acme/widget/pull/7#discussion_r9",
    }]);
    assert_eq!(
        reads_rest::notes_page(7, false, 100, &serde_json::to_vec(&bad).unwrap()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "a note whose link is not its own discussion"
    );
}

/// The conversation page holds both shapes the site gives a comment of
/// a pull request: its own on the issue page and its own on the pull
/// page, and a comment edited reads with its edited time and no editor,
/// for no reader of these judges an edit.
#[test]
fn reads_rest_conversation_page_keeps_both_pages_and_the_edits() {
    let page = serde_json::json!([
        {
            "id": 901,
            "html_url": "https://github.com/acme/widget/issues/7#issuecomment-901",
            "body": "First.",
            "created_at": "2026-11-20T10:00:00Z",
            "updated_at": "2026-11-20T10:00:00Z",
            "user": { "login": "Robin", "id": 5, "type": "User" },
        },
        {
            "id": 902,
            "html_url": "https://github.com/acme/widget/pull/7#issuecomment-902",
            "body": "Edited later.",
            "created_at": "2026-11-21T10:00:00Z",
            "updated_at": "2026-11-22T10:00:00Z",
        },
    ]);
    let (comments, full) =
        reads_rest::conversation_page(7, 100, &serde_json::to_vec(&page).unwrap()).expect("page");
    assert!(!full);
    assert_eq!(comments.len(), 2);
    assert_eq!(comments[0].id, "901");
    assert_eq!(comments[0].edited, None);
    assert_eq!(comments[1].edited, Some(1_795_341_600));
    assert!(
        comments[1].editor.is_none(),
        "the conversation names no editor"
    );
    assert_eq!(comments[1].raw.as_deref(), Some("Edited later."));

    let wrong = serde_json::json!([{
        "id": 901,
        "html_url": "https://github.com/acme/widget/issues/9#issuecomment-901",
        "body": "x",
        "created_at": "2026-11-20T10:00:00Z",
        "updated_at": "2026-11-20T10:00:00Z",
    }]);
    assert_eq!(
        reads_rest::conversation_page(7, 100, &serde_json::to_vec(&wrong).unwrap()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "a comment of another number is no comment of this conversation"
    );
}

// The releases singles and the file of a release.

/// The single release of the fixture answers whole: its id the rest
/// number, its tag, title and times, its two files by name and size as
/// the rest words them, its link the tag's page on github.com.
#[test]
fn reads_rest_release_one_recording_decodes() {
    let body = recorded("releases/fixture/release-v1.1.0.json");
    let got = reads_rest::release_one(&[], &body).expect("the release answers");
    assert_eq!(got.id, "459501096");
    assert_eq!(got.tag, "v1.1.0");
    assert_eq!(got.title, "v1.1.0");
    assert!(!got.draft && !got.prerelease);
    assert_eq!(
        got.published,
        Some(1_795_702_193),
        "the published time of the answer"
    );
    assert_eq!(got.files.len(), 2);
    assert_eq!(got.files[0].name, "tehas-v1.1.0-linux-x86_64.tar.gz");
    assert_eq!(got.files[0].size, "232");
    assert_eq!(got.files[1].name, "tehas-v1.1.0-linux-x86_64.tar.gz.sha256");
    assert_eq!(got.files[1].size, "99");
    assert_eq!(
        got.link,
        "https://github.com/tehas-app/tehas-rec-releases/releases/tag/v1.1.0"
    );
}

/// A single release that is no release object, or misses a field the
/// world's record needs, does not read: an array, a missing tag, and a
/// draft with a published time are all `Unread(Malformed)`, never a
/// value made up around the gap.
#[test]
fn reads_rest_release_one_refuses_answers_that_are_no_release() {
    let body = recorded("releases/fixture/release-v1.1.0.json");
    assert_eq!(
        reads_rest::release_one(&[], b"[]").err(),
        Some(tehas_ports::Unread::Malformed)
    );
    let mut v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    v.as_object_mut().unwrap().remove("tag_name");
    assert_eq!(
        reads_rest::release_one(&[], &v.to_string().into_bytes()).err(),
        Some(tehas_ports::Unread::Malformed)
    );
    let mut v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    v["draft"] = serde_json::json!(true);
    assert_eq!(
        reads_rest::release_one(&[], &v.to_string().into_bytes()).err(),
        Some(tehas_ports::Unread::Malformed),
        "a published answer is no draft"
    );
}

/// A first page of the releases list reads as the port's took: `more`
/// reads exactly from the Link header, and a page that says more
/// follow is an answer, not a cut — unlike the whole releases read,
/// which cuts on the same header.
#[test]
fn reads_rest_recent_releases_answers_more_from_the_link() {
    let body = recorded("releases/fixture/releases-1.json");
    let got = reads_rest::recent_releases(&[], &body).expect("the page answers");
    assert_eq!(got.items.len(), 3);
    assert!(!got.more);
    let next = vec![(
        "link".to_string(),
        "<https://api.github.com/x?page=2>; rel=\"next\"".to_string(),
    )];
    let got = reads_rest::recent_releases(&next, &body).expect("a page that says more");
    assert!(got.more, "the Link header names a next page");
    assert_eq!(
        reads_rest::recent_releases(&[], b"{}").err(),
        Some(tehas_ports::Unread::Malformed),
        "the list answer is a list"
    );
}

/// The files of a release, as far as the download read holds them: the
/// tag beside each file's number and name, every asset's API link the
/// asset's own on the answering repository with its own number. A link
/// of another asset is `Unread(Inconsistent)`, an asset that misses a
/// field or a release that is no object `Unread(Malformed)`, and a name
/// the release gives twice is `Unread(Inconsistent)` — it answers no
/// fetch of that name.
#[test]
fn reads_rest_release_assets_hold_each_file_to_its_own_words() {
    let body = recorded("releases/fixture/release-v1.1.0.json");
    let (tag, assets) = reads_rest::release_assets(&[], &body).expect("the files answer");
    assert_eq!(tag, "v1.1.0");
    assert_eq!(assets.len(), 2);
    assert_eq!(assets[0].id, "796197977");
    assert_eq!(assets[0].name, "tehas-v1.1.0-linux-x86_64.tar.gz");
    assert_eq!(assets[1].id, "796197974");

    let mut v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    v["assets"][0]["url"] = serde_json::json!(
        "https://api.github.com/repos/tehas-app/tehas-rec-releases/releases/assets/796197974"
    );
    assert_eq!(
        reads_rest::release_assets(&[], &v.to_string().into_bytes()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "an asset cannot answer under another asset's number"
    );

    let mut v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    v["assets"][1]["url"] =
        serde_json::json!("https://api.github.com/repos/elsewhere/other/releases/assets/796197974");
    assert_eq!(
        reads_rest::release_assets(&[], &v.to_string().into_bytes()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "the link of another repository is no own link"
    );

    let mut v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    v["assets"][1].as_object_mut().unwrap().remove("url");
    assert_eq!(
        reads_rest::release_assets(&[], &v.to_string().into_bytes()).err(),
        Some(tehas_ports::Unread::Malformed)
    );

    let mut v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    v["assets"][1]["name"] = v["assets"][0]["name"].clone();
    assert_eq!(
        reads_rest::release_assets(&[], &v.to_string().into_bytes()).err(),
        Some(tehas_ports::Unread::Inconsistent),
        "a file named twice answers no fetch of that name"
    );

    assert_eq!(
        reads_rest::release_assets(&[], b"[]").err(),
        Some(tehas_ports::Unread::Malformed)
    );
}
