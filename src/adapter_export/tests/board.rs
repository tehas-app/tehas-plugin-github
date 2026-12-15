    use super::*;
    use super::super::wit_site::GuestBoard;

    /// A change ask of the given filter, asking nothing beside it.
    fn change_ask(filter: wit_site::ChangeFilter) -> wit_site::ChangeAsk {
        wit_site::ChangeAsk {
            filter,
            files: None,
            closing: false,
            siblings: None,
            activity: None,
        }
    }

    /// `board.open_work` keeps its filter: the open work document asks
    /// every open ticket and carries no mark, kind or target, so a filter
    /// that names one answers the ports' `Refused(Unsupported)`, recorded
    /// on the handle's tally, before any request; a mark of no word is
    /// `Refused(Invalid)`. Its `open` narrows nothing here (open tickets
    /// alone, whatever it says), so a filter of `open` alone asks once.
    #[test]
    fn an_open_work_filter_the_document_cannot_express_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let refusing = [
            filter_of(None, vec![wit_site::Mark::Epic], Vec::new(), None, None),
            filter_of(None, Vec::new(), vec![wit_site::Mark::Epic], None, None),
            filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Bug),
                None,
            ),
            filter_of(None, Vec::new(), Vec::new(), None, Some("4".to_string())),
        ];
        for filter in refusing {
            let handle = Board::default();
            let (got, asked) = through(vec![none()], || {
                handle.open_work(board_ask(filter.clone()), 50)
            });
            refused(&got.expect_err("open work refused"));
            assert!(asked.is_empty(), "open work asked for {filter:?}");
            assert!(
                tallied_unsupported(&Board::take_reports(&handle)),
                "{filter:?} is not on the tally"
            );
        }
        let unknown = filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None);
        let (got, asked) = through(vec![none()], || {
            Board::default().open_work(board_ask(unknown), 50)
        });
        assert!(invalid(&got.expect_err("a mark of no word")));
        assert!(asked.is_empty());
        for open in [None, Some(true), Some(false)] {
            let filter = filter_of(open, Vec::new(), Vec::new(), None, None);
            let (_, asked) = through(vec![none()], || {
                Board::default().open_work(board_ask(filter), 50)
            });
            assert_eq!(asked.len(), 1, "open work of open {open:?}");
        }
    }

    /// `board.open_work` keeps the rest of its ask: the open work
    /// document reads each ticket cut, with no note, no history and no
    /// closing change. A depth past a cut of no note, a history window,
    /// a window kept per kind of happening, the closing changes and a
    /// control ticket each answer the ports' `Refused(Unsupported)`,
    /// recorded on the handle's tally, before any request. The marks not
    /// read narrow nothing the document reads, so they ask once, as the
    /// cut of no note does.
    #[test]
    fn an_open_work_ask_the_document_cannot_fill_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let ask = || board_ask(any_filter());
        let refusing: Vec<(&str, wit_site::BoardAsk)> = vec![
            (
                "a cut of notes",
                wit_site::BoardAsk {
                    depth: world::Depth::Cut(world::DepthCut { notes: 5 }),
                    ..ask()
                },
            ),
            (
                "the last notes",
                wit_site::BoardAsk {
                    depth: world::Depth::Last(world::DepthLast { notes: 0 }),
                    ..ask()
                },
            ),
            (
                "every note",
                wit_site::BoardAsk {
                    depth: world::Depth::All,
                    ..ask()
                },
            ),
            (
                "a history",
                wit_site::BoardAsk {
                    history: Some(wit_site::Window::Whole(100)),
                    ..ask()
                },
            ),
            (
                "a history by kind",
                wit_site::BoardAsk {
                    history_by_kind: vec![(
                        wit_site::HappenedKind::Marked,
                        wit_site::Window::Whole(50),
                    )],
                    ..ask()
                },
            ),
            (
                "the closing changes",
                wit_site::BoardAsk {
                    changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(10))),
                    ..ask()
                },
            ),
            (
                "a control ticket",
                wit_site::BoardAsk {
                    control: Some(wit_site::TicketKey::Number("1".to_string())),
                    ..ask()
                },
            ),
        ];
        for (name, refused_ask) in refusing {
            let handle = Board::default();
            let (got, asked) = through(vec![none()], || handle.open_work(refused_ask, 50));
            refused(&got.expect_err(name));
            assert!(asked.is_empty(), "open work asked for {name}");
            assert!(
                tallied_unsupported(&Board::take_reports(&handle)),
                "{name} is not on the tally"
            );
        }
        let not_read = wit_site::BoardAsk {
            marks_not_read: vec![wit_site::Mark::Epic],
            ..ask()
        };
        for kept in [ask(), not_read] {
            let (_, asked) = through(vec![none()], || Board::default().open_work(kept, 50));
            assert_eq!(asked.len(), 1, "open work of a cut of no note");
        }
    }

    /// `board.open_changes` keeps its ask: the board's pulls documents
    /// carry the states and the head alone, and read no closing
    /// blueprints or activity. A filter past the states and the head, a
    /// mark among it, and an ask of either answer the ports'
    /// `Refused(Unsupported)`, recorded on the handle's tally, before any
    /// request. The states and the head ask once, and so do files and
    /// siblings beside every open change.
    #[test]
    fn an_open_changes_ask_the_document_cannot_answer_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let open = || change_filter(world::ChangeStates::Open);
        let mut refusing: Vec<(&str, wit_site::ChangeAsk)> = change_filters_no_list_carries()
            .into_iter()
            .map(|(name, filter)| (name, change_ask(filter)))
            .collect();
        refusing.push((
            "one mark",
            change_ask(wit_site::ChangeFilter {
                carrying: vec![wit_site::Mark::Epic],
                ..open()
            }),
        ));
        refusing.push((
            "closing",
            wit_site::ChangeAsk {
                closing: true,
                ..change_ask(open())
            },
        ));
        refusing.push((
            "activity",
            wit_site::ChangeAsk {
                activity: Some(wit_site::Window::Last(50)),
                ..change_ask(open())
            },
        ));
        for (name, ask) in refusing {
            let handle = Board::default();
            let (got, asked) = through(vec![none()], || handle.open_changes(ask.clone(), 50));
            refused(&got.expect_err(name));
            assert!(asked.is_empty(), "open changes asked for {name}");
            assert!(
                tallied_unsupported(&Board::take_reports(&handle)),
                "{name} is not on the tally"
            );
        }
        let ask = change_ask(wit_site::ChangeFilter {
            head: Some("feature".to_string()),
            ..open()
        });
        let (_, asked) = through(vec![none()], || Board::default().open_changes(ask, 50));
        assert_eq!(asked.len(), 1, "open changes of the states and the head");
        for (name, ask) in [
            (
                "files",
                wit_site::ChangeAsk {
                    files: Some(100),
                    ..change_ask(open())
                },
            ),
            (
                "siblings",
                wit_site::ChangeAsk {
                    siblings: Some(10),
                    ..change_ask(open())
                },
            ),
        ] {
            let (_, asked) = through(vec![none()], || Board::default().open_changes(ask, 50));
            assert_eq!(asked.len(), 1, "open changes with {name}");
        }
    }

    /// The board's work item of one ticket: the queue page's own guard
    /// stands (an ask past the cut of no note, no history and no closing
    /// change, and a key that is no number, are refused before any
    /// request); the read is the ticket read's own and answers the queue
    /// page's shape beside it: the ticket cut with its history empty
    /// with more, its notes empty with more, one blueprint of the
    /// ticket's own number with the issue's comments count for its
    /// `more`, and no closing change. A touched issue asks the body's
    /// last edit beside it.
    #[test]
    fn a_work_item_is_the_ticket_with_the_queue_pages_shape_beside_it() {
        let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
        let touched =
            include_bytes!("../../../tests/recorded/reads_issue/issues-get-7-touched.json").to_vec();
        let edit = include_bytes!("../../../tests/recorded/reads_issue/body-edit-7.json").to_vec();
        let beside = || {
            br#"{"data":{"repository":{"databaseId":7001,"issue":{"number":7,"parent":null,"closes":{"nodes":[]},"blockedBy":{"totalCount":0,"nodes":[]},"subIssues":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]},"mentions":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec()
        };
        let ask = || board_ask(any_filter());
        let key = || wit_site::TicketKey::Number("7".to_string());
        let (got, asked) = through(
            vec![answered(200, &[], &issue), answered(200, &[], &beside())],
            || Board::default().work_item(key(), ask()),
        );
        let got = got.expect("the work item");
        assert_eq!(got.ticket.digest.title, "A plan");
        assert!(
            matches!(
                &got.ticket.digest.key,
                wit_site::TicketKey::Number(n) if n == "7"
            ),
            "{:?}",
            got.ticket.digest.key
        );
        assert!(got.ticket.history.items.is_empty() && got.ticket.history.more);
        assert!(got.notes.items.is_empty() && got.notes.more);
        assert!(got.changes.items.is_empty() && got.changes.more);
        assert_eq!(
            got.blueprints.len(),
            1,
            "the item carries its own blueprint"
        );
        assert_eq!(got.blueprints[0].no, "7");
        assert!(got.blueprints[0].open);
        assert!(
            got.blueprints[0].comments.items.is_empty() && got.blueprints[0].comments.more,
            "the issue counts two comments, none read at the cut"
        );
        assert_eq!(
            got.blueprints[0].edited, None,
            "the issue was never touched"
        );
        assert_eq!(asked.len(), 2);
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/issues/{number}");
        assert_eq!(asked[0].args, vec![("number".to_string(), "7".to_string())]);
        assert_eq!(asked[1].path, "/graphql", "the question beside the ticket");
        let (got, asked) = through(
            vec![
                answered(200, &[], &touched),
                answered(200, &[], &beside()),
                answered(200, &[], &edit),
            ],
            || Board::default().work_item(key(), ask()),
        );
        let got = got.expect("the touched work item");
        assert!(got.blueprints[0].edited.is_some(), "the body was edited");
        assert_eq!(
            got.blueprints[0].editor.as_ref().expect("the editor").login,
            "octo-dev"
        );
        assert_eq!(asked.len(), 3, "the edit is asked beside a touched issue");
        assert_eq!(asked[2].path, "/graphql");
        assert!(
            refused_unasked(
                || Board::default().work_item(wit_site::TicketKey::Key("ABC-1".to_string()), ask())
            ),
            "a key that is no number cannot be asked by number"
        );
        for widen in [
            wit_site::BoardAsk {
                depth: world::Depth::All,
                ..board_ask(any_filter())
            },
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(100)),
                ..board_ask(any_filter())
            },
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(10))),
                ..board_ask(any_filter())
            },
            wit_site::BoardAsk {
                control: Some(wit_site::TicketKey::Number("1".to_string())),
                ..board_ask(any_filter())
            },
        ] {
            assert!(
                refused_unasked(|| Board::default().work_item(key(), widen)),
                "the queue page reads none of these"
            );
        }
    }

    #[test]
    fn the_boards_files_and_siblings_replay_their_recorded_exchanges() {
        assert_eq!(replay_board_files().len(), 1);
        assert_eq!(replay_board_siblings().len(), 1);
    }

    /// The siblings' bound counts every open change that closes a
    /// blueprint the change closes, the change itself among them, as the
    /// factory's board reads siblings: at acme/three-open changes 21 and
    /// 22 close one blueprint, so a bound of one is `Unread(Cut)` and a
    /// bound of two answers each the other. Asked through the recorded
    /// exchange.
    #[test]
    fn the_siblings_bound_counts_the_change_itself() {
        let siblings = |each| {
            replayed(
                "acme",
                "three-open",
                serde_json::json!({ "states": ["OPEN"] }),
                || Board::default().open_changes(changes_ask(None, Some(each)), 50),
            )
        };
        let (got, asked) = siblings(1);
        assert_eq!(asked.len(), 1);
        let got = got.expect_err("more siblings than the bound");
        assert!(unread_as(&got, Unread::Cut), "{got:?}");
        let (got, asked) = siblings(2);
        assert_eq!(asked.len(), 1);
        let items = got.expect("two within a bound of two");
        let paired: Vec<(&str, Vec<&str>)> = items
            .iter()
            .map(|item| (item.change.no.as_str(), numbers_of(&item.siblings)))
            .collect();
        assert_eq!(
            paired,
            [("21", vec!["22"]), ("22", vec!["21"]), ("24", vec![])]
        );
    }

    #[test]
    fn the_boards_siblings_and_files_refuse_a_page_they_cannot_read_on() {
        assert_eq!(replay_board_more_pages().len(), 3);
    }

    /// Siblings are answered beside every open change alone: any other
    /// filter is refused before any request.
    #[test]
    fn siblings_of_a_narrowed_list_are_refused_before_any_request() {
        let ask = wit_site::ChangeAsk {
            filter: change_filter(world::ChangeStates::All),
            ..changes_ask(None, Some(5))
        };
        let (got, asked) = through(vec![answered(200, &[], b"{}")], || {
            Board::default().open_changes(ask, 50)
        });
        assert!(unsupported(&got), "{got:?}");
        assert!(asked.is_empty());
    }
