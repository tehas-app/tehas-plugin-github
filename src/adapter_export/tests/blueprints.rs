use super::super::wit_site::GuestBlueprints;
use super::*;

/// The together read answers each number as `body-edits-of` does: a
/// history longer than the bound, and one that does not read whole,
/// are that number's own `Unread`, for the alias names the one number
/// they fail for, and the rest answer. Only what the site names no one
/// number for fails the read: a failed request (a status 404 or 410
/// among them, `NotFound`), a project the site holds not (`NotFound`),
/// an error that is no NOT_FOUND of an alias, an answer that leaves an
/// asked number out.
/// That failure is recorded once on the handle's tally; a number's own
/// word is the value's and records no row.
#[test]
fn the_together_read_fails_only_where_no_one_number_is_named() {
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("utf-8");
    let seven = text(include_bytes!(
        "../../../tests/recorded/edits/site/issue-7.json"
    ));
    let eight = text(include_bytes!(
        "../../../tests/recorded/edits/site/issue-8.json"
    ));
    let off = text(include_bytes!(
        "../../../tests/recorded/edits/count-off/issue-7.json"
    ));
    let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
    let cut = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Cut,
    )));
    // A history past the bound is that number's Cut alone.
    let handle = Blueprints::default();
    let (got, _) = through(
        reply(aliased_answer(
            &[("s0", eight.clone()), ("s1", seven.clone())],
            "null",
        )),
        || handle.body_edits_together(vec!["8".to_string(), "7".to_string()], 1),
    );
    let got = got.expect("the read answers");
    assert_eq!(
        batch_words(&got),
        ["\"8\" ok".to_string(), format!("\"7\" {cut}")]
    );
    assert!(Blueprints::take_reports(&handle).is_empty());
    // A history that does not read whole is that number's alone.
    let (got, _) = through(
        reply(aliased_answer(
            &[("s0", seven.clone()), ("s1", off)],
            "null",
        )),
        || Blueprints::default().body_edits_together(vec!["7".to_string(), "7".to_string()], 10),
    );
    let got = got.expect("the read answers");
    assert_eq!(got.len(), 2);
    assert!(got[0].1.is_ok());
    assert!(matches!(got[1].1, Err(wit_site::Outcome::Unread(_))));
    // What names no one number fails the read, recorded once.
    let failing = [
            answered(
                200,
                &[],
                &aliased_answer(
                    &[("s0", seven.clone()), ("s1", "null".to_string())],
                    r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
                ),
            ),
            answered(200, &[], &aliased_answer(&[("s0", seven.clone())], "null")),
            answered(503, &[], b""),
            answered(404, &[], b""),
            answered(410, &[], b""),
            answered(
                200,
                &[],
                br#"{"data":{"repository":null},"errors":[{"type":"NOT_FOUND","path":["repository"]}]}"#,
            ),
        ];
    for reply in failing {
        let handle = Blueprints::default();
        let (got, _) = through(vec![reply], || {
            handle.body_edits_together(vec!["7".to_string(), "8".to_string()], 10)
        });
        let failed = got.expect_err("the read fails");
        let rows = Blueprints::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), word(&failed));
    }
    let (got, _) = through(
        reply(aliased_answer(
            &[("s0", seven.clone()), ("s1", seven)],
            "null",
        )),
        || Blueprints::default().body_edits_together(vec!["7".to_string(), "7".to_string()], 10),
    );
    let got = got.expect("together");
    assert_eq!(got.len(), 2);
    assert!(got
        .iter()
        .all(|(_, e)| e.as_ref().is_ok_and(|e| e.len() == 3)));
}

/// The history of issue `number`: `count` versions of a long text, or
/// two short ones where `count` is nought.
fn body_node(number: u64, count: usize) -> String {
    let (text, count) = match count {
        0 => ("short".to_string(), 2),
        count => (full_text(), count),
    };
    let nodes: Vec<_> = (0..count)
        .map(|n| {
            serde_json::json!({
                "editedAt": format!("2026-11-20T{:02}:{:02}:00Z", 23 - n / 60, 59 - n % 60),
                "deletedAt": null, "diff": text,
                "editor": {"__typename": "User", "login": "octo-dev", "databaseId": 5001}})
        })
        .collect();
    serde_json::json!({"number": number, "createdAt": "2026-11-20T09:00:00Z",
        "lastEditedAt": nodes[0]["editedAt"],
        "userContentEdits": {"totalCount": count, "nodes": nodes}})
    .to_string()
}

/// A body whose history is too large for one answer is its own cut, and
/// the bodies asked beside it answer with every version, on both reads of
/// several; one body asked alone is cut too. None is told as never edited,
/// and what a later question answered is no failure of the handle.
#[test]
fn a_body_with_too_long_a_history_is_cut_and_the_others_answer() {
    let versions = |number: u64| match number {
        8 => 100,
        9 => 3,
        _ => 0,
    };
    let site = move |request: &Outbound| {
        let (operation, words) = question(request);
        let alone = words["number"].as_str().map(|n| n.parse::<u64>().unwrap());
        assert_eq!(alone.is_some(), operation == "BodyHistory");
        let asked = alone.map_or(vec![7, 8, 9, 10], |number| vec![number]);
        let names = ["s0", "s1", "s2", "s3"];
        let nodes: Vec<_> = names
            .into_iter()
            .zip(&asked)
            .map(|(alias, number)| (alias, body_node(*number, versions(*number))))
            .collect();
        sent(aliased_answer(&nodes, "null"))
    };
    let nos = || ["7", "8", "9", "10"].map(str::to_string).to_vec();
    let cut = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Cut,
    )));
    let want = [
        "\"7\" ok".to_string(),
        format!("\"8\" {cut}"),
        "\"9\" ok".to_string(),
        "\"10\" ok".to_string(),
    ];
    let handle = Blueprints::default();
    let (got, asked) = answering("blueprints.body_edits_of", site, || {
        handle.body_edits_of(nos(), 100)
    });
    assert_eq!(batch_words(&got), want);
    assert_eq!(asked.len(), 5, "one question for all, and one for each");
    let (got, asked) = answering("blueprints.body_edits_together", site, || {
        handle.body_edits_together(nos(), 100)
    });
    let got = got.expect("the read answers");
    assert_eq!(batch_words(&got), want);
    assert_eq!(asked.len(), 5);
    let nine = got[2].1.as_ref().expect("three versions fit");
    assert_eq!(nine.len(), 3);
    let text = full_text();
    assert!(nine.iter().all(|edit| edit.after == text));
    assert!(Blueprints::take_reports(&handle).is_empty());
    let one = |_: &Outbound| sent(aliased_answer(&[("s0", body_node(8, 100))], "null"));
    let (got, asked) = answering("blueprints.body_edits", one, || {
        handle.body_edits("8".to_string(), 100)
    });
    assert!(unread_of(&got, Unread::Cut), "{:?}", got.map(|e| e.len()));
    assert_eq!(asked.len(), 1);
}

/// The texts of an answer's histories, in bytes.
fn texts_of(got: &[(String, Result<wit_site::WholeEdit, wit_site::Outcome>)]) -> usize {
    got.iter()
        .filter_map(|(_, edits)| edits.as_ref().ok())
        .flatten()
        .map(|edit| edit.after.len())
        .sum()
}

/// Histories one answer has no room for together: the one with the most
/// text, of two alike the later, is the first to be its own cut, so the
/// short ones stay, whether
/// they came in one question or were asked one by one.
#[test]
fn histories_past_the_room_of_one_answer_are_each_cut_alone() {
    let site = |versions: &'static [usize]| {
        move |request: &Outbound| {
            let (_, words) = question(request);
            let all = (0..versions.len()).collect::<Vec<_>>();
            let asked = match words["number"].as_str() {
                Some(number) => vec![number.parse::<usize>().unwrap() - 1],
                None => all,
            };
            let names = ["s0", "s1", "s2", "s3", "s4"];
            let nodes: Vec<_> = names
                .into_iter()
                .zip(asked)
                .map(|(alias, at)| (alias, body_node(at as u64 + 1, versions[at])))
                .collect();
            sent(aliased_answer(&nodes, "null"))
        }
    };
    let rows: [(&'static [usize], &[usize], usize); 4] = [
        (&[1, 1, 1, 1, 0], &[4], 1),
        (&[2, 1, 1, 0], &[1], 1),
        (&[30, 30, 30, 0], &[1, 2, 3], 5),
        (&[1, 1, 1, 0], &[], 1),
    ];
    for (versions, cut, asks) in rows {
        let nos: Vec<_> = (1..=versions.len()).map(|n| n.to_string()).collect();
        let (got, asked) = answering("blueprints.body_edits_together", site(versions), || {
            Blueprints::default().body_edits_together(nos.clone(), 99)
        });
        let got = got.expect("the read answers");
        assert_eq!(asked.len(), asks, "{versions:?}");
        assert_eq!(
            got.iter().map(|(no, _)| no.clone()).collect::<Vec<_>>(),
            nos
        );
        for (at, (no, edits)) in got.iter().enumerate() {
            match cut.contains(&(at + 1)) {
                true => assert!(unread_of(edits, Unread::Cut), "{versions:?}: {no}"),
                false => assert!(edits.is_ok(), "{versions:?}: {no}"),
            }
        }
        assert!(texts_of(&got) < ONE_FRAME, "{versions:?}");
        let (of, _) = answering("blueprints.body_edits_of", site(versions), || {
            Blueprints::default().body_edits_of(nos, 99)
        });
        assert_eq!(
            batch_words(&of),
            batch_words(&got),
            "both reads tell the same"
        );
    }
}
