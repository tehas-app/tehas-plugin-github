use super::tests::{RefusedCall, by, change, commit, created, edit, held, law, sum, text};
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
                "edit-change",
                held(move |h: &CodeHostWrites| {
                    h.edit_change("4".to_string(), Some("title".to_string()), None, edit())
                }),
            ),
            (
                "close-change",
                held(|h: &CodeHostWrites| h.close_change("4".to_string())),
            ),
            (
                "merge",
                held(move |h: &CodeHostWrites| {
                    h.merge("4".to_string(), commit(), wit_site::MergeHow::Squash)
                }),
            ),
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
                "tag",
                held(move |h: &CodeHostWrites| h.tag("v1".to_string(), commit())),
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
