    use super::*;
    use super::super::wit_site::GuestBlueprintWrites;
    use super::Answer;

    /// The served comment edit through the export, the switch on: a
    /// handle of any actor but ours is `Forbidden` with no request, and
    /// the call is one count of the handle's one row on its tally; the
    /// switch off, it is `Refused(Unsupported)` with no request.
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
        let got = got.expect_err("refused");
        match writes_blueprints::EDIT_COMMENT_SERVED {
            true => assert!(matches!(got, wit_site::Outcome::Forbidden), "{got:?}"),
            false => refused(&got),
        }
        assert!(asked.is_empty(), "{asked:?}");
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].calls, 1);
    }

    /// The comment edit is not served in this release
    /// (tehas-app/tehas-plugin-github#57): through a handle of `ours`,
    /// the one handle the built path would edit through, the export
    /// answers `Refused(Unsupported)` with no request, though the fake
    /// host would answer the comment's read, and the call is one count
    /// of the handle's one row on its tally.
    #[test]
    fn the_comment_edit_through_ours_is_refused_unsupported_unasked() {
        let handle = BlueprintWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Ours(
                crate::bindings::tehas::adapter::outcome::Scope::Full,
            )),
            caller: None,
        };
        let comment = Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: br#"{"id": 9, "body": "body", "user": {"id": 1, "type": "Bot"}}"#.to_vec(),
        });
        let (got, asked) = through(vec![comment], || {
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
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "{asked:?}");
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].calls, 1);
    }
