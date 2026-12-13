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
    assert_eq!(author.login, "tehas-bot[bot]");
    assert_eq!(author.id, None, "the answer gives the user no node id");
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
    let all = reads_rest::releases(&[], &body).expect("the releases answer decodes");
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
    let all = reads_rest::releases(&[], &body).expect("the releases answer decodes");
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
/// the same read: one page of a longer list is never the whole list, so
/// it reads `Unread(Cut)`, and the same body with no next page decodes
/// whole. The three releases of the fixture's anonymous page decode as
/// well, the published, the prerelease and the one with files.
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
    assert_eq!(
        reads_rest::releases(&headers, &body).map(|all| all.len()),
        Err(tehas_ports::Unread::Cut),
        "a page with a next one is no whole list"
    );
    let all = reads_rest::releases(&[], &body).expect("the releases answer decodes");
    assert_eq!(all.len(), 100);
    assert_eq!(all[0].id, "459506112");
    assert_eq!(all[0].tag, "v0.101.0");
    assert_eq!(all[0].published, Some(1795702445));
    let (_, body) = response("anonymous/repos_tehas_app_tehas_rec_releases_releases_per_page_100");
    let all = reads_rest::releases(&[], &body).expect("the releases answer decodes");
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].tag, "v1.4.0");
    assert_eq!(all[0].published, Some(1795702221), "2026-11-26T14:10:21Z");
    assert_eq!(all[1].tag, "v1.2.0");
    assert!(all[1].prerelease);
    assert_eq!(all[2].tag, "v1.1.0");
    assert_eq!(all[2].notes, "What changed.");
    assert_eq!(all[2].files.len(), 2);
    assert_eq!(all[2].files[0].name, "tehas-v1.1.0-linux-x86_64.tar.gz");
    assert_eq!(all[2].files[0].size, "232");
    assert_eq!(
        all[2].files[1].name,
        "tehas-v1.1.0-linux-x86_64.tar.gz.sha256"
    );
    assert_eq!(all[2].files[1].size, "99");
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
    let all = reads_rest::releases(&[], body.as_bytes()).expect("the release decodes");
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
    assert!(reads_rest::releases(&[], b"{ not json").is_err());
    assert!(
        reads_rest::releases(&[], br#"{"releases": []}"#).is_err(),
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
        reads_rest::releases(
            &[],
            br#"[{"id": 1, "tag_name": "v1", "draft": true, "prerelease": false, "published_at": "2026-11-26T14:09:53Z", "assets": [], "html_url": "u"}]"#
        ).is_err(),
        "a draft with a published time is no release"
    );
    assert!(
        reads_rest::releases(
            &[],
            br#"[{"id": 1, "tag_name": "v1", "draft": false, "prerelease": false, "published_at": null, "assets": [], "html_url": "u"}]"#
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
fn releases_without(field: &str) -> Option<wit::WholeRelease> {
    let body = recorded("releases/fixture/releases-1.json");
    let mut items: Vec<serde_json::Value> =
        serde_json::from_slice(&body).expect("the recording is JSON");
    items[0]
        .as_object_mut()
        .expect("a release object")
        .remove(field);
    reads_rest::releases(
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
            reads_rest::releases(&[], &body).is_err(),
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
    assert!(!page.touched && !page.next);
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
