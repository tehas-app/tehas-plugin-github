    use super::*;
    use super::super::wit_site::GuestBlueprints;

    /// The batch comment edits answer each asked id once, in the order
    /// asked, keyed by the ids asked and never by an id the site names
    /// alone: an id answered that was not asked, an id answered twice and
    /// an asked id left out each fail the read, `Unread(Malformed)` for
    /// every asked id. The read stays unregistered; this is the rule its
    /// answer arm keeps for the day it is.
    #[test]
    fn the_comment_edits_are_keyed_by_the_ids_asked() {
        let ids = || vec!["IC_a".to_string(), "IC_b".to_string()];
        let edits = |id: &str| (id.to_string(), Ok(Vec::new()));
        let got = comment_edits_by_ids(&ids(), vec![edits("IC_b"), edits("IC_a")])
            .expect("both asked ids answered");
        let keys: Vec<&str> = got.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(keys, ["IC_a", "IC_b"]);
        for answered in [
            vec![edits("IC_x")],
            vec![edits("IC_a"), edits("IC_b"), edits("IC_x")],
            vec![edits("IC_a"), edits("IC_a"), edits("IC_b")],
            vec![edits("IC_a")],
        ] {
            let got = comment_edits_by_ids(&ids(), answered);
            assert!(
                matches!(got, Err(Outcome::Unread(Unread::Malformed))),
                "{got:?}"
            );
        }
    }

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
        let seven = text(include_bytes!("../../../tests/recorded/edits/site/issue-7.json"));
        let eight = text(include_bytes!("../../../tests/recorded/edits/site/issue-8.json"));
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
            || {
                Blueprints::default()
                    .body_edits_together(vec!["7".to_string(), "7".to_string()], 10)
            },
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
            || {
                Blueprints::default()
                    .body_edits_together(vec!["7".to_string(), "7".to_string()], 10)
            },
        );
        let got = got.expect("together");
        assert_eq!(got.len(), 2);
        assert!(got
            .iter()
            .all(|(_, e)| e.as_ref().is_ok_and(|e| e.len() == 3)));
    }
