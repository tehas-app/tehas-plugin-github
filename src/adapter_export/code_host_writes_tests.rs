use super::tests::{RefusedCall, by, change, commit, created, held, law, sum, text, through};
use super::*;
use wit_site::GuestCodeHostWrites;

    /// Every write method on an opened handle answers the ports'
    /// `Refused(Unsupported)` while its realm has not landed, and every
    /// method the release does not serve answers it for good: the served
    /// ones through their realm module's function, the rest through the
    /// gates. None asks the host anything, though the fake host would
    /// answer every request with a 201, and each call is one count of the
    /// handle's one row on its tally. The law that the handles open is the
    /// interface test `tests/writes_open.rs`, which drives them through
    /// the world's own resource imports.
    #[test]
    fn every_write_on_an_opened_handle_is_refused_unasked_and_recorded() {
        let code_host = CodeHostWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let code_host_calls: Vec<RefusedCall<CodeHostWrites>> = vec![
            (
                "propose",
                Box::new(move |h: &CodeHostWrites| {
                    let stopped = h
                        .propose(wit_site::Proposal {
                            base: commit(),
                            branch: "topic".to_string(),
                            files: vec![("a.txt".to_string(), sum())],
                            message: "message".to_string(),
                            change: change(),
                            takeover: world::Takeover::Never,
                        })
                        .err()?;
                    assert!(stopped.done.is_empty());
                    stopped.stopped.map(|(_, outcome)| outcome)
                }),
            ),
            (
                "set-status",
                held(move |h: &CodeHostWrites| {
                    h.set_status(
                        commit(),
                        wit_site::Status {
                            name: "check".to_string(),
                            state: world::StatusState::Passed,
                            about: "about".to_string(),
                            link: None,
                        },
                    )
                }),
            ),
            (
                "new-release",
                held(move |h: &CodeHostWrites| {
                    h.new_release(wit_site::NewRelease {
                        tag: "v1".to_string(),
                        title: "title".to_string(),
                        notes: text(),
                        draft: false,
                        prerelease: false,
                    })
                }),
            ),
            (
                "upload",
                held(move |h: &CodeHostWrites| {
                    h.upload("1".to_string(), "a.txt".to_string(), sum())
                }),
            ),
            (
                "publish-release",
                held(|h: &CodeHostWrites| h.publish_release("1".to_string())),
            ),
        ];
        law(
            &code_host,
            code_host_calls,
            CodeHostWrites::take_reports,
            created,
        );
    }

    /// The four change writes the release now serves: each goes through
    /// the handle and its realm function, asks the host the routes its
    /// method entry names (the read before, then the one write), and
    /// answers with the realm's outcome; a failure of the write answers
    /// its named outcome and writes one row on the handle's tally.
    #[test]
    fn the_four_served_change_writes_ask_and_answer_through_the_handle() {
        let handle = CodeHostWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let json = |status: u16, body: &str| {
            Ok(crate::transport::Answer {
                status,
                headers: Vec::new(),
                body: body.as_bytes().to_vec(),
            })
        };
        let pull = include_str!("../../tests/recorded/writes_change/pull-8-open.json");
        let edited = include_str!("../../tests/recorded/writes_change/pull-8-edited.json");
        let closed = include_str!("../../tests/recorded/writes_change/pull-8-closed.json");
        let merged = include_str!("../../tests/recorded/writes_change/merge-8-done.json");
        let made = include_str!("../../tests/recorded/writes_change/refs-created-v1.json");
        let at = "e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1";
        let body_of = |request: &crate::transport::Outbound| {
            let bytes = request.body.as_deref().expect("a body");
            serde_json::from_slice::<serde_json::Value>(bytes).expect("json")
        };

        let new_title = {
            let v: serde_json::Value = serde_json::from_str(edited).expect("json");
            v["title"].as_str().expect("a title").to_string()
        };
        let (got, asked) = through(vec![json(200, pull), json(200, edited)], || {
            handle.edit_change("8".to_string(), Some(new_title.clone()), None, edit_none())
        });
        assert_eq!(got.ok().as_deref(), Some("https://github.com/acme/widget/pull/8"));
        assert_eq!(asked.len(), 2, "{asked:?}");
        assert_eq!(asked[1].method, "PATCH");
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}/pulls/{no}");
        assert_eq!(body_of(&asked[1]), serde_json::json!({ "title": new_title }));

        let (got, asked) = through(vec![json(200, pull), json(200, closed)], || {
            handle.close_change("8".to_string())
        });
        assert!(got.is_ok(), "{got:?}");
        assert_eq!(asked.len(), 2, "{asked:?}");
        assert_eq!(asked[1].method, "PATCH");
        assert_eq!(body_of(&asked[1]), serde_json::json!({ "state": "closed" }));

        let (got, asked) = through(vec![json(200, pull), json(200, merged)], || {
            handle.merge("8".to_string(), at.to_string(), wit_site::MergeHow::Rebase)
        });
        assert!(got.is_ok(), "{got:?}");
        assert_eq!(asked.len(), 2, "{asked:?}");
        assert_eq!(asked[1].method, "PUT");
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}/pulls/{no}/merge");
        assert_eq!(
            body_of(&asked[1]),
            serde_json::json!({ "sha": at, "merge_method": "rebase" })
        );

        let (got, asked) = through(vec![json(404, "{}"), json(201, made)], || {
            handle.tag("v1".to_string(), at.to_string())
        });
        assert!(got.is_ok(), "{got:?}");
        assert_eq!(asked.len(), 2, "{asked:?}");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/git/ref/tags/{name}");
        assert_eq!(asked[1].method, "POST");
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}/git/refs");
        assert_eq!(
            body_of(&asked[1]),
            serde_json::json!({ "ref": "refs/tags/v1", "sha": at })
        );

        // A failure of the write answers its named outcome and fills the
        // handle's tally: GitHub's 403 to the close is `Forbidden`, one
        // row of the write's port, the one call counted.
        let forbidden = {
            let h = CodeHostWrites {
                reports: RefCell::default(),
                by: by(),
                caller: None,
            };
            let (got, asked) = through(vec![json(200, pull), json(403, "{}")], || {
                h.close_change("8".to_string())
            });
            assert!(matches!(got, Err(wit_site::Outcome::Forbidden)), "{got:?}");
            assert_eq!(asked.len(), 2, "{asked:?}");
            CodeHostWrites::take_reports(&h)
        };
        assert_eq!(forbidden.len(), 1, "{forbidden:?}");
        assert_eq!(
            forbidden[0].port,
            world::PortName::CodeHost,
            "a write names the port of the realm it writes"
        );
        assert!(matches!(
            forbidden[0].outcome,
            wit_site::Outcome::Forbidden
        ));
        assert_eq!(forbidden[0].calls, 1, "{forbidden:?}");
    }

    /// The marker edit of a call that sets and drops nothing.
    fn edit_none() -> wit_site::MarkerEdit {
        wit_site::MarkerEdit {
            set: Vec::new(),
            drop: Vec::new(),
        }
    }
