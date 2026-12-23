//! The laws of the one measure: the shell's guard refuses an answer
//! the table reads as JSON whose estimate passes the line, and gives
//! the host's own too-large word for it, so a plain reader, the queue
//! and a file read each hear TooLarge and never Malformed. A sink row
//! fetches raw bytes and is never estimated, a brace inside a text is
//! text, and the refusal says its bytes and its estimate once.

use super::tests::{any_filter, board_ask, through};
use super::*;
use wit_site::{GuestBoard, GuestCodeHost};

/// A 2xx answer of this body and no header.
fn ok(body: &[u8]) -> Result<transport::Answer, transport::Error> {
    Ok(transport::Answer {
        status: 200,
        headers: Vec::new(),
        body: body.to_vec(),
    })
}

/// The world's words of the ports' outcomes these laws hold to.
fn word(outcome: &wit_site::Outcome) -> String {
    format!("{outcome:?}")
}

fn as_unread(why: Unread) -> String {
    word(&crate::bindings::outcome_to_world(Outcome::Unread(why)))
}

/// One release as the true page writes it, with its files.
fn a_release(no: u64, files: usize) -> serde_json::Value {
    let assets: Vec<serde_json::Value> = (0..files)
        .map(
            |j| serde_json::json!({"browser_download_url": format!("https://objects.githubusercontent.com/a{no}-{j}"),
                "content_type": "application/octet-stream", "created_at": "2026-01-01T00:00:00Z",
                "digest": "sha256:0", "download_count": 1, "id": j, "label": "file",
                "name": format!("file-{j}.tar"), "node_id": format!("RA_{no}_{j}"), "size": 1024,
                "state": "uploaded", "updated_at": "2026-01-02T00:00:00Z",
                "uploader": {"login": "tehas-person"}, "url": format!("https://uploads/{j}")}),
        )
        .collect();
    serde_json::json!({"assets": assets, "assets_url": format!("https://api/releases/{no}/assets"),
        "author": {"login": "tehas-person"}, "body": "the notes of this release",
        "created_at": "2026-01-01T00:00:00Z", "draft": false,
        "html_url": format!("https://github.com/acme/widget/releases/tag/v{no}"), "id": no,
        "immutable": false, "mentions_count": 1, "name": format!("v{no}"),
        "node_id": format!("RE_{no}"), "prerelease": false,
        "published_at": "2026-01-02T00:00:00Z", "tag_name": format!("v{no}"),
        "tarball_url": format!("https://api/tarball/{no}"), "target_commitish": "main",
        "updated_at": "2026-01-02T00:00:00Z", "upload_url": "https://uploads/{no}",
        "url": format!("https://api/releases/{no}"), "zipball_url": format!("https://api/zip/{no}")})
}

/// The releases page: a hundred releases, each with its files.
fn releases_page(files: usize) -> Vec<u8> {
    let rows: Vec<serde_json::Value> = (1..=100u64).map(|no| a_release(no, files)).collect();
    serde_json::to_vec(&rows).expect("a page")
}

/// The ruled release shapes stand under the line: a hundred releases
/// of fourteen files, and of twenty-eight (the ruling measured the
/// twenty-eight at 28.2 million against the 33554432 line).
#[test]
fn a_hundred_releases_of_fourteen_and_twenty_eight_files_stand_under_the_line() {
    for files in [14usize, 28] {
        let body = releases_page(files);
        assert!(
            too_large(&body).is_none(),
            "{files} files a release is read, not refused: {} bytes",
            body.len()
        );
    }
}

/// The ruled comment page: a hundred comments each full to the last
/// character GitHub allows, of plain text, stands under the line and
/// is read; wide letters are the refused and host-capped road.
#[test]
fn a_hundred_full_comments_of_plain_text_stand_under_the_line() {
    let plain = "the note stands whole and its braces belong to the text ";
    let comments: Vec<serde_json::Value> = (0..100u64)
        .map(|j| {
            let mut body = String::new();
            while body.len() < 65_536 {
                body.push_str(plain);
            }
            body.truncate(65_536);
            serde_json::json!({"databaseId": j, "body": body,
                "createdAt": "2026-01-01T00:00:00Z", "lastEditedAt": null,
                "author": {"__typename": "User", "login": "tehas-person", "databaseId": 77},
                "editor": null})
        })
        .collect();
    let body = serde_json::to_vec(&serde_json::json!(
        {"data": {"repository": {"issue": {"comments": {"nodes": comments}}}}}
    ))
    .expect("the page");
    assert!(
        body.len() > 6_500_000 && body.len() < 7_000_000,
        "bytes: {}",
        body.len()
    );
    assert!(
        too_large(&body).is_none(),
        "the plain page is read, never refused"
    );
}

/// A refusal carries its record: the bytes and the estimate of the
/// body that passes the line, held apart from the parse that never
/// saw it. The body is a plain string past the line: bytes counted,
/// one opening brace and one comma outside it, so the estimate is
/// 3.3 times the bytes plus 48 plus 100, in tenths.
#[test]
fn a_refusal_names_its_bytes_and_its_estimate() {
    let pad = "a".repeat(11_000_000);
    let body = format!(r#"{{"a":"{pad}","b":0}}"#).into_bytes();
    let (bytes, estimate) = too_large(&body).expect("the plain body passes the line");
    assert_eq!(bytes, body.len() as u64, "the refusal names the bytes");
    let tenths = 33 * bytes + 4_800 + 1_000;
    assert_eq!(
        estimate,
        tenths.div_ceil(10),
        "the refusal names the estimate"
    );
    assert!(
        estimate > LINE,
        "the record is past the line it was refused for"
    );
}

/// Braces are text inside a text: a body whose strings hold a forest
/// of braces and commas counts them as bytes only, where a naive
/// count of the same body would pass the line.
#[test]
fn a_string_full_of_braces_is_text_and_stands_under_the_line() {
    let forest = "{\"a\":1,\"b\":2},".repeat(700_000);
    let body = format!(r#"{{"t":"{forest}"}}"#).into_bytes();
    let naive =
        33 * body.len() as u64 + 4_800 * (body.len() as u64 / 7) + 1_000 * (body.len() as u64 / 4);
    assert!(naive > 10 * LINE, "the naive count would refuse it");
    assert!(
        too_large(&body).is_none(),
        "the guard knows the braces live in a string"
    );
}

/// The plain reader hears the size word: a releases page whose
/// estimate passes the line is refused before the parse and reads as
/// TooLarge, never Malformed, and the refusal told its record once.
#[test]
fn the_plain_reader_of_the_releases_refuses_by_the_size_word() {
    let _ = crate::wit_shell::told_lines();
    let (got, _) = through(vec![ok(&releases_pad())], || {
        CodeHost::default().releases(200)
    });
    assert_eq!(
        word(got.as_ref().expect_err("the guarded page is refused")),
        as_unread(Unread::TooLarge),
        "a plain reader reads TooLarge, never Malformed"
    );
    let told = crate::wit_shell::told_lines();
    assert_eq!(told.len(), 1, "the refusal speaks once");
    assert!(
        told[0].contains("bytes") && told[0].contains("estimate"),
        "the line names the bytes and the estimate: {}",
        told[0]
    );
}

/// A hundred releases of one huge body each: past the line, under
/// the host's own cap.
fn releases_pad() -> Vec<u8> {
    let rows: Vec<serde_json::Value> = (1..=100u64)
        .map(|no| {
            serde_json::json!({"id": no, "tag_name": format!("v{no}"),
                "name": "r", "body": "a".repeat(112_000)})
        })
        .collect();
    serde_json::to_vec(&rows).expect("a page")
}

/// The queue halves on the word the guard gives, not on the host's:
/// the walked page answers too large from its bytes alone at the
/// first three rungs and answers whole at the floor of five, never
/// twice at one size.
#[test]
fn the_queue_walk_halves_on_the_word_the_guard_gives() {
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let huge = ok("a".repeat(11_000_000).as_bytes());
    let page =
        super::tests::board::queue_marked(&super::tests::board::quiet_pages(1, 5), 5, false, None);
    let (got, asked) = through(vec![huge.clone(), huge.clone(), huge, ok(&page)], || {
        Board::default().open_work(ask(), 3_000)
    });
    let got = got.expect("the floor of five answers whole");
    assert_eq!(got.items.len(), 5, "the queue answers");
    let sizes: Vec<String> = asked
        .iter()
        .map(|r| {
            super::tests::board::question_of(r).1["first"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(
        sizes,
        ["25", "12", "6", "5"].map(String::from),
        "the walk halved on the guard's own word, no size asked twice"
    );
}

/// The file read hears the size word too: a contents answer past the
/// line is TooLarge and never Malformed.
#[test]
fn the_file_read_refuses_by_the_size_word() {
    let (got, _) = through(vec![ok("a".repeat(11_000_000).as_bytes())], || {
        CodeHost::default().file(
            "docs/a.md".to_string(),
            wit_site::Rev::Branch("main".to_string()),
            "1048576".to_string(),
        )
    });
    assert_eq!(
        word(got.as_ref().expect_err("the guarded contents are refused")),
        as_unread(Unread::TooLarge),
        "a file read reads TooLarge, never Malformed"
    );
}

/// A sink is never estimated: the raw download of twelve megabytes of
/// braces stands, while the very same bytes on a rest route, which a
/// reader would open as a tree, are refused before the parse.
#[test]
fn a_sink_full_of_braces_stands_and_the_rest_route_refuses_them() {
    let braces = vec![b'{'; 12_000_000];
    let mapping = mapping().expect("the table stands");
    let sink_call = Call {
        arguments: vec![("asset".to_string(), "9".to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let sink =
        routes::request(mapping, "code_host.release_file", &sink_call).expect("the sink row");
    let (got, _) = through(vec![ok(&braces)], || shell(None).request(&sink));
    assert!(
        got.is_ok(),
        "the raw bytes of a sink are never read as a tree"
    );
    let rest_call = Call {
        arguments: vec![("tag".to_string(), "v1".to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let rest = routes::request(mapping, "code_host.release", &rest_call).expect("the rest row");
    let (got, _) = through(vec![ok(&braces)], || shell(None).request(&rest));
    assert!(
        matches!(got, Err(transport::Error::TooLarge)),
        "the same bytes on a route the readers open are refused"
    );
}

/// The change's read and the change's diff share one path, the diff's
/// row a sink: the read is still measured, so an answer past the line is
/// TooLarge before the parse and never opened as a tree.
#[test]
fn the_change_read_is_guarded_though_the_diff_shares_its_path() {
    let braces = vec![b'{'; 12_000_000];
    let (got, asked) = through(vec![ok(&braces)], || {
        CodeHost::default().change("7".to_string(), 5)
    });
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/pulls/{number}");
    assert_eq!(
        word(got.as_ref().expect_err("the guarded change is refused")),
        as_unread(Unread::TooLarge),
    );
}
