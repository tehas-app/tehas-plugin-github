use super::super::wit_site::GuestBoard;
use super::*;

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

// The composed queue pages, from the selection shape the four
// documents give (no recording holds a page of its own for every
// part, the queue reader's laws compose the same shape).

/// One open issue node of the composed shape: the plain queue item
/// with the events, the closing changes, the issue type and the
/// milestone the richer documents carry beside it.
fn queue_node(
    number: u64,
    labels: serde_json::Value,
    events: serde_json::Value,
    closers: serde_json::Value,
    issue_type: Option<&str>,
    milestone: Option<u64>,
) -> serde_json::Value {
    serde_json::json!({
        "number": number,
        "title": "t",
        "body": "b",
        "state": "OPEN",
        "stateReason": null,
        "url": format!("https://github.com/acme/widget/issues/{number}"),
        "createdAt": "2026-01-02T00:00:00Z",
        "updatedAt": "2026-01-03T00:00:00Z",
        "author": null,
        "issueType": issue_type.map(|name| serde_json::json!({"name": name})),
        "milestone": milestone.map(|number| serde_json::json!({"number": number, "title": "ship"})),
        "labels": labels,
        "parent": null,
        "lastEditedAt": null,
        "editor": null,
        "comments": {"totalCount": 0},
        "assignees": {"totalCount": 0, "nodes": []},
        "blockedBy": {"totalCount": 0, "nodes": []},
        "subIssues": {"totalCount": 0, "pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []},
        "mentions": {"totalCount": 0, "pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []},
        "events": events,
        "closedByPullRequestsReferences": closers,
    })
}

/// The plain parts of a composed node: no label, no event, no closer.
fn no_labels() -> serde_json::Value {
    serde_json::json!({"totalCount": 0, "nodes": []})
}

fn no_events() -> serde_json::Value {
    serde_json::json!({
        "totalCount": 0,
        "pageInfo": {"hasPreviousPage": false, "startCursor": null},
        "nodes": [],
    })
}

fn no_closers() -> serde_json::Value {
    serde_json::json!({"totalCount": 0, "nodes": []})
}

/// The labels connection of a composed node.
fn labels_of(items: &[(&str, &str)]) -> serde_json::Value {
    serde_json::json!({
        "totalCount": items.len(),
        "nodes": items
            .iter()
            .map(|(name, id)| serde_json::json!({"id": id, "name": name}))
            .collect::<Vec<_>>(),
    })
}

/// The events connection of a composed node: the newest window the
/// page holds, with the page info's word on earlier events.
fn events_of(nodes: Vec<serde_json::Value>) -> serde_json::Value {
    serde_json::json!({
        "totalCount": nodes.len(),
        "pageInfo": {"hasPreviousPage": false, "startCursor": null},
        "nodes": nodes,
    })
}

/// The closing-changes connection of a composed node.
fn closers_of(nodes: Vec<serde_json::Value>) -> serde_json::Value {
    serde_json::json!({"totalCount": nodes.len(), "nodes": nodes})
}

/// One retitle event.
fn retitled(from: &str, to: &str, at: &str) -> serde_json::Value {
    serde_json::json!({
        "__typename": "RenamedTitleEvent",
        "createdAt": at,
        "actor": {"__typename": "User", "login": "dave", "databaseId": 104},
        "previousTitle": from,
        "currentTitle": to,
    })
}

/// One pull request node of the closing-changes connection, as the
/// document selects it: this project's, in the state named, closing
/// the issue named.
fn closer(number: u64, state: &str, closes: u64) -> serde_json::Value {
    serde_json::json!({
        "number": number,
        "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": state,
        "isDraft": false,
        "isCrossRepository": false,
        "headRefName": format!("feature/{number}"),
        "headRefOid": "0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "createdAt": "2026-01-02T03:04:05Z",
        "updatedAt": "2026-01-02T03:05:05Z",
        "lastEditedAt": null,
        "mergedAt": null,
        "closedAt": null,
        "additions": 5,
        "deletions": 1,
        "changedFiles": 2,
        "author": null,
        "editor": null,
        "mergedBy": null,
        "mergeCommit": null,
        "renames": {"nodes": []},
        "labels": {"totalCount": 1, "nodes": [{"name": "tehas:ready"}]},
        "closingIssuesReferences": {
            "totalCount": 1,
            "nodes": [{
                "number": closes,
                "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"},
            }],
        },
        "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"},
    })
}

/// One page answer of the composed nodes, with the page info's word
/// on further pages.
fn queue_body(nodes: &[serde_json::Value], total: u64, has_next: bool) -> Vec<u8> {
    serde_json::json!({
        "data": {
            "repository": {
                "databaseId": 7001,
                "issues": {
                    "totalCount": total,
                    "pageInfo": {"hasNextPage": has_next, "endCursor": "NA"},
                    "nodes": nodes,
                },
            },
        },
    })
    .to_string()
    .into_bytes()
}

/// The numbers the page answered, in its order.
fn keys_of<T>(items: &[(wit_site::TicketKey, T)]) -> Vec<&str> {
    items
        .iter()
        .map(|(key, _)| match key {
            wit_site::TicketKey::Number(n) => n.as_str(),
            wit_site::TicketKey::Key(k) => k.as_str(),
        })
        .collect()
}

/// A page of one composed item, answered whole.
fn one_page(node: &serde_json::Value) -> Vec<u8> {
    queue_body(std::slice::from_ref(node), 1, false)
}

/// `board.open_work` keeps its filter: the queue page carries the
/// labels, the issue type and the milestone of every item it reads,
/// so a mark, a kind or a target narrows the whole page itself and
/// asks once. A mark of no word is the caller's bad input,
/// `Refused(Invalid)`, and so is a target that is no number, refused
/// before any request. Its `open` narrows nothing here (open tickets
/// alone, whatever it says), so a filter of `open` alone asks once.
#[test]
fn an_open_work_filter_of_no_word_is_refused_before_any_request() {
    let none = || answered(200, &[], b"{}");
    let invalid_filters = [
        filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None),
        filter_of(None, Vec::new(), vec![wit_site::Mark::Unknown], None, None),
        filter_of(
            None,
            Vec::new(),
            Vec::new(),
            None,
            Some("no-number".to_string()),
        ),
    ];
    for filter in invalid_filters {
        let handle = Board::default();
        let (got, asked) = through(vec![none()], || {
            handle.open_work(board_ask(filter.clone()), 50)
        });
        assert!(invalid(&got.expect_err("the caller's bad input")));
        assert!(asked.is_empty(), "open work asked for {filter:?}");
    }
    for open in [None, Some(true), Some(false)] {
        let filter = filter_of(open, Vec::new(), Vec::new(), None, None);
        let (_, asked) = through(vec![none()], || {
            Board::default().open_work(board_ask(filter), 50)
        });
        assert_eq!(asked.len(), 1, "open work of open {open:?}");
    }
}

/// `board.work_item` keeps its narrowing too: the target list it may
/// read beside the ticket carries no mark, no kind and no target of
/// its own, so a mark, a kind or a target asks what that page cannot
/// carry: the ports' `Refused(Unsupported)`, recorded, before any
/// request. A mark of no word is the caller's bad input,
/// `Refused(Invalid)`, as ever. The `open` of the filter narrows
/// nothing the ticket read takes, so a filter of `open` alone asks
/// once.
#[test]
fn a_work_item_filter_the_page_cannot_carry_is_refused_before_any_request() {
    let key = || wit_site::TicketKey::Number("7".to_string());
    for filter in [
        filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None),
        filter_of(None, Vec::new(), vec![wit_site::Mark::Unknown], None, None),
    ] {
        let (got, asked) = through(Vec::new(), || {
            Board::default().work_item(key(), board_ask(filter.clone()))
        });
        assert!(invalid(&got.expect_err("the caller's bad input")));
        assert!(asked.is_empty(), "work item refused for {filter:?}");
    }
    for filter in [
        filter_of(None, vec![wit_site::Mark::Epic], Vec::new(), None, None),
        filter_of(None, Vec::new(), vec![wit_site::Mark::Epic], None, None),
        filter_of(
            None,
            Vec::new(),
            Vec::new(),
            Some(wit_site::Kind::Bug),
            None,
        ),
        filter_of(None, Vec::new(), Vec::new(), None, Some("7".to_string())),
    ] {
        let (got, asked) = through(Vec::new(), || {
            Board::default().work_item(key(), board_ask(filter.clone()))
        });
        refused(&got.expect_err("a word the page carries not"));
        assert!(asked.is_empty(), "work item refused for {filter:?}");
    }
    for open in [None, Some(true), Some(false)] {
        let filter = filter_of(open, Vec::new(), Vec::new(), None, None);
        let (_, asked) = through(vec![answered(200, &[], b"{}")], || {
            Board::default().work_item(key(), board_ask(filter))
        });
        assert_eq!(asked.len(), 1, "work item of open {open:?}");
    }
}

/// `board.closed_work` keeps its narrowing: the closed queue lists
/// closed tickets alone and carries no mark, no kind and no target,
/// so a mark, a kind or a target asks what the queue cannot carry:
/// the ports' `Refused(Unsupported)`, recorded, before any request.
/// An open ticket asked of the closed queue, and a mark of no word,
/// are the caller's bad input, `Refused(Invalid)`. A filter that
/// narrows nothing asks once.
#[test]
fn a_closed_work_filter_the_queue_cannot_carry_is_refused_before_any_request() {
    let since = 1_796_083_200; // 2026-12-01T00:00:00Z
    for filter in [
        filter_of(Some(true), Vec::new(), Vec::new(), None, None),
        filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None),
        filter_of(None, Vec::new(), vec![wit_site::Mark::Unknown], None, None),
    ] {
        let handle = Board::default();
        let (got, asked) = through(Vec::new(), || {
            handle.closed_work(board_ask(filter.clone()), since, 50)
        });
        assert!(invalid(&got.expect_err("the caller's bad input")));
        assert!(asked.is_empty(), "closed work refused for {filter:?}");
    }
    for filter in [
        filter_of(None, vec![wit_site::Mark::Epic], Vec::new(), None, None),
        filter_of(None, Vec::new(), vec![wit_site::Mark::Epic], None, None),
        filter_of(
            None,
            Vec::new(),
            Vec::new(),
            Some(wit_site::Kind::Bug),
            None,
        ),
        filter_of(None, Vec::new(), Vec::new(), None, Some("7".to_string())),
    ] {
        let handle = Board::default();
        let (got, asked) = through(Vec::new(), || {
            handle.closed_work(board_ask(filter.clone()), since, 50)
        });
        refused(&got.expect_err("a word the queue carries not"));
        assert!(asked.is_empty(), "closed work refused for {filter:?}");
    }
    for open in [None, Some(false)] {
        let filter = filter_of(open, Vec::new(), Vec::new(), None, None);
        let (_, asked) = through(vec![answered(200, &[], b"{}")], || {
            Board::default().closed_work(board_ask(filter), since, 50)
        });
        assert_eq!(asked.len(), 1, "closed work of open {open:?}");
    }
}

/// `board.open_work` keeps the rest of its ask: the page reads each
/// ticket cut with no note and vouches no control ticket, keeps no
/// window of a state but the open, and no item type of the site gives
/// the priority or the unknown. A depth past a cut of no note, a
/// control ticket, a history by kind of a kind no item type gives and
/// closing changes of a state but the open each answer the ports'
/// `Refused(Unsupported)`, recorded on the handle's tally, before any
/// request. The marks not read narrow nothing the page reads, so they
/// ask once, as the cut of no note does.
#[test]
fn an_open_work_ask_no_reader_vouches_is_refused_before_any_request() {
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
            "a control ticket",
            wit_site::BoardAsk {
                control: Some(wit_site::TicketKey::Number("1".to_string())),
                ..ask()
            },
        ),
        (
            "a history by kind of the priority",
            wit_site::BoardAsk {
                history_by_kind: vec![(
                    wit_site::HappenedKind::Priority,
                    wit_site::Window::Whole(50),
                )],
                ..ask()
            },
        ),
        (
            "a history by kind of the unknown",
            wit_site::BoardAsk {
                history_by_kind: vec![(
                    wit_site::HappenedKind::Unknown,
                    wit_site::Window::Whole(50),
                )],
                ..ask()
            },
        ),
        (
            "closing changes of every state",
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::All, wit_site::Window::Whole(10))),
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

/// `board.open_changes` keeps its ask. What the read answers itself is
/// asked; what no leg answers is the ports' `Refused(Unsupported)`,
/// recorded on the handle's tally, before any request: bodies (no
/// document of this read selects them), more marks than one (the
/// site's labels word takes any of several, not every one), the
/// filter's closing blueprints, a merge or an update time, the asking
/// account as author (no board document asks the viewer), every state
/// with no numbers named (a walk of every state would read the closed
/// history), and siblings beside numbers (siblings are read from the
/// walked list). A mark of no word is the caller's bad input,
/// `Refused(Invalid)`. What stands asks: the states and the head once,
/// files once, siblings once and beside an author, a last history
/// window beside the list, the closers beside the list, an author
/// account, one mark, and a numbered ask of every state.
#[test]
fn an_open_changes_ask_the_document_cannot_answer_is_refused_before_any_request() {
    let none = || answered(200, &[], b"{}");
    let open = || change_filter(world::ChangeStates::Open);
    let account = || wit_site::ChangeFilter {
        author: Some(world::Author::Account("1234".to_string())),
        ..open()
    };
    let refusing: Vec<(&str, wit_site::ChangeAsk)> = vec![
        (
            "bodies",
            change_ask(wit_site::ChangeFilter {
                bodies: true,
                ..open()
            }),
        ),
        (
            "two marks",
            change_ask(wit_site::ChangeFilter {
                carrying: vec![
                    wit_site::Mark::Epic,
                    wit_site::Mark::Project("ready".to_string()),
                ],
                ..open()
            }),
        ),
        (
            "closing filter",
            change_ask(wit_site::ChangeFilter {
                closing: vec!["3".to_string()],
                ..open()
            }),
        ),
        (
            "merged since",
            change_ask(wit_site::ChangeFilter {
                merged_since: Some(1_770_000_000),
                ..open()
            }),
        ),
        (
            "updated since",
            change_ask(wit_site::ChangeFilter {
                updated_since: Some(1_770_000_000),
                ..open()
            }),
        ),
        (
            "author me",
            change_ask(wit_site::ChangeFilter {
                author: Some(world::Author::Me),
                ..open()
            }),
        ),
        (
            "all states, no numbers",
            change_ask(change_filter(world::ChangeStates::All)),
        ),
        (
            "siblings beside numbers",
            wit_site::ChangeAsk {
                siblings: Some(5),
                ..change_ask(wit_site::ChangeFilter {
                    numbers: vec!["9".to_string()],
                    ..open()
                })
            },
        ),
    ];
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
    let handle = Board::default();
    let (got, asked) = through(vec![none()], || {
        handle.open_changes(
            change_ask(wit_site::ChangeFilter {
                carrying: vec![wit_site::Mark::Unknown],
                ..open()
            }),
            50,
        )
    });
    assert!(
        invalid(&got.expect_err("a mark of no word")),
        "a mark of no word is the caller's bad input"
    );
    assert!(asked.is_empty());
    for (name, ask) in [
        (
            "the states and the head",
            change_ask(wit_site::ChangeFilter {
                head: Some("feature".to_string()),
                ..open()
            }),
        ),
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
        (
            "a last history window",
            wit_site::ChangeAsk {
                activity: Some(wit_site::Window::Last(50)),
                ..change_ask(open())
            },
        ),
        (
            "the closers",
            wit_site::ChangeAsk {
                closing: true,
                ..change_ask(open())
            },
        ),
        ("an author account", change_ask(account())),
        (
            "siblings beside an author",
            wit_site::ChangeAsk {
                siblings: Some(5),
                ..change_ask(account())
            },
        ),
        (
            "one mark",
            change_ask(wit_site::ChangeFilter {
                carrying: vec![wit_site::Mark::Epic],
                ..open()
            }),
        ),
        (
            "every state, numbers named",
            change_ask(wit_site::ChangeFilter {
                numbers: vec!["9".to_string()],
                ..change_filter(world::ChangeStates::All)
            }),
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
            control: Some(wit_site::TicketKey::Number("1".to_string())),
            ..board_ask(any_filter())
        },
        wit_site::BoardAsk {
            history_by_kind: vec![(
                wit_site::HappenedKind::Priority,
                wit_site::Window::Whole(50),
            )],
            ..board_ask(any_filter())
        },
        wit_site::BoardAsk {
            changes: Some((world::ChangeStates::All, wit_site::Window::Whole(10))),
            ..board_ask(any_filter())
        },
        wit_site::BoardAsk {
            history: Some(wit_site::Window::Whole(100)),
            ..board_ask(filter_of(
                None,
                vec![wit_site::Mark::Epic],
                Vec::new(),
                None,
                None,
            ))
        },
    ] {
        assert!(
            refused_unasked(|| Board::default().work_item(key(), widen)),
            "no reader vouches these through the ticket read"
        );
    }
}

/// `board.open_work` answers from the page that carries what the ask
/// reads: the events page where the ask asks a history, the changes
/// page where it asks the closing changes, the page with both where it
/// asks both, and the plain page otherwise. The window is kept: the
/// whole window alone, a longer list the item's own `Unread(Cut)`; the
/// newest of a last window, `more` for the older ones dropped. A page
/// that says a further page follows fails the call, recorded, never a
/// part of the queue handed over as the whole. An answer records
/// nothing on the tally.
#[test]
fn an_open_work_ask_the_page_carries_is_answered_from_the_page() {
    let ask = || board_ask(any_filter());
    let history = queue_node(
        7,
        no_labels(),
        events_of(vec![
            retitled("a", "b", "2026-01-04T00:00:00Z"),
            retitled("b", "c", "2026-01-05T00:00:00Z"),
        ]),
        no_closers(),
        None,
        None,
    );
    let plain = queue_node(7, no_labels(), no_events(), no_closers(), None, None);
    let closers = queue_node(
        7,
        no_labels(),
        no_events(),
        closers_of(vec![closer(21, "OPEN", 7), closer(22, "OPEN", 7)]),
        None,
        None,
    );
    let (got, asked) = through(vec![answered(200, &[], &one_page(&plain))], || {
        Board::default().open_work(ask(), 50)
    });
    let got = got.expect("the plain queue page");
    assert_eq!(asked.len(), 1);
    assert_eq!(operation_of(&asked[0]), "OpenWork");
    assert_eq!(got.items.len(), 1, "one open ticket");
    let handle = Board::default();
    let (got, asked) = through(vec![answered(200, &[], &one_page(&history))], || {
        handle.open_work(
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(3)),
                ..ask()
            },
            50,
        )
    });
    let got = got.expect("the history of the events page");
    assert_eq!(asked.len(), 1, "the page carries the history");
    assert_eq!(operation_of(&asked[0]), "OpenWorkEvents");
    let work = got.items[0].1.as_ref().expect("the item answered");
    assert_eq!(
        work.ticket.history.items.len(),
        2,
        "both events, oldest first"
    );
    assert!(
        !work.ticket.history.more,
        "the page holds the whole history"
    );
    assert!(
        Board::take_reports(&handle).is_empty(),
        "an answer records nothing"
    );
    let handle = Board::default();
    let (got, asked) = through(vec![answered(200, &[], &one_page(&history))], || {
        handle.open_work(
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Last(1)),
                ..ask()
            },
            50,
        )
    });
    let got = got.expect("the last event");
    assert_eq!(asked.len(), 1);
    assert_eq!(operation_of(&asked[0]), "OpenWorkEvents");
    let work = got.items[0].1.as_ref().expect("the item answered");
    assert_eq!(work.ticket.history.items.len(), 1, "the newest event alone");
    assert!(work.ticket.history.more, "the older one was dropped");
    assert!(Board::take_reports(&handle).is_empty());
    let (got, asked) = through(vec![answered(200, &[], &one_page(&history))], || {
        Board::default().open_work(
            wit_site::BoardAsk {
                history_by_kind: vec![(
                    wit_site::HappenedKind::Retitled,
                    wit_site::Window::Whole(1),
                )],
                ..ask()
            },
            50,
        )
    });
    let got = got.expect("the page answered, the window did not fit");
    assert_eq!(asked.len(), 1);
    let entry = got.items[0]
        .1
        .as_ref()
        .expect_err("more of the kind than the window");
    assert!(unread_as(entry, Unread::Cut), "{entry:?}");
    let handle = Board::default();
    let (got, asked) = through(vec![answered(200, &[], &one_page(&closers))], || {
        handle.open_work(
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
                ..ask()
            },
            50,
        )
    });
    let got = got.expect("the closing changes of the changes page");
    assert_eq!(asked.len(), 1, "the page carries the closers");
    assert_eq!(operation_of(&asked[0]), "OpenWorkChanges");
    let work = got.items[0].1.as_ref().expect("the item answered");
    assert_eq!(
        numbers_of(&work.changes.items),
        vec!["21", "22"],
        "in number order"
    );
    assert!(!work.changes.more);
    assert!(Board::take_reports(&handle).is_empty());
    let both = queue_node(
        7,
        no_labels(),
        events_of(vec![retitled("a", "b", "2026-01-04T00:00:00Z")]),
        closers_of(vec![closer(21, "OPEN", 7)]),
        None,
        None,
    );
    let (got, asked) = through(vec![answered(200, &[], &one_page(&both))], || {
        Board::default().open_work(
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(3)),
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
                ..ask()
            },
            50,
        )
    });
    let got = got.expect("history and closers from one page");
    assert_eq!(asked.len(), 1, "the page with both carries both");
    assert_eq!(operation_of(&asked[0]), "OpenWorkEventsChanges");
    let work = got.items[0].1.as_ref().expect("the item answered");
    assert_eq!(work.ticket.history.items.len(), 1);
    assert_eq!(numbers_of(&work.changes.items), vec!["21"]);
    let handle = Board::default();
    let more = queue_body(std::slice::from_ref(&plain), 1, true);
    let (got, asked) = through(vec![answered(200, &[], &more)], || {
        handle.open_work(
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(3)),
                ..ask()
            },
            50,
        )
    });
    let got = got.expect_err("a page that says a further page follows");
    assert_eq!(asked.len(), 1);
    assert!(unread_as(&got, Unread::Cut), "{got:?}");
    let rows = Board::take_reports(&handle);
    assert_eq!(rows.len(), 1, "the failed read is recorded once");
    assert!(unread_as(&rows[0].outcome, Unread::Cut));
}

/// `board.open_work` narrows the whole page itself for a mark, a kind
/// or a target: the page carries the labels, the issue type and the
/// milestone of every item, asked once; the items the filter does not
/// leave stand out of the answer, and an item the answer does not
/// vouch keeps its entry.
#[test]
fn an_open_work_filter_the_page_narrows_is_answered_from_the_page() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let ready = queue_node(
        7,
        labels_of(&[(label, "LA_work")]),
        no_events(),
        no_closers(),
        Some("Bug"),
        Some(4),
    );
    let plain = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let body = queue_body(&[ready, plain], 2, false);
    let (got, asked) = through(vec![answered(200, &[], &body)], || {
        Board::default().open_work(
            board_ask(filter_of(
                None,
                vec![wit_site::Mark::Epic],
                Vec::new(),
                None,
                None,
            )),
            50,
        )
    });
    let got = got.expect("the carrying page");
    assert_eq!(asked.len(), 1, "the page carries the marks");
    assert_eq!(operation_of(&asked[0]), "OpenWork");
    assert_eq!(
        keys_of(&got.items),
        vec!["7"],
        "only the ticket carrying the mark"
    );
    let (got, asked) = through(vec![answered(200, &[], &body)], || {
        Board::default().open_work(
            board_ask(filter_of(
                None,
                Vec::new(),
                vec![wit_site::Mark::Epic, mark()],
                None,
                None,
            )),
            50,
        )
    });
    let got = got.expect("the carrying-any page");
    assert_eq!(asked.len(), 1);
    assert_eq!(keys_of(&got.items), vec!["7"], "one of the marks asked");
    let (got, asked) = through(vec![answered(200, &[], &body)], || {
        Board::default().open_work(
            board_ask(filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Bug),
                None,
            )),
            50,
        )
    });
    let got = got.expect("the page narrowed to the kind");
    assert_eq!(asked.len(), 1);
    assert_eq!(
        keys_of(&got.items),
        vec!["7"],
        "the ticket of the asked kind"
    );
    let (got, _) = through(vec![answered(200, &[], &body)], || {
        Board::default().open_work(
            board_ask(filter_of(
                None,
                Vec::new(),
                Vec::new(),
                None,
                Some("4".to_string()),
            )),
            50,
        )
    });
    let got = got.expect("the page narrowed to the target");
    assert_eq!(
        keys_of(&got.items),
        vec!["7"],
        "the ticket under the target"
    );
    let (got, _) = through(vec![answered(200, &[], &body)], || {
        Board::default().open_work(
            board_ask(filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Task),
                None,
            )),
            50,
        )
    });
    let got = got.expect("no ticket of the asked kind");
    assert!(got.items.is_empty(), "every item stands out of the narrow");
}

/// `board.work_item` keeps its ticket read under the repository and
/// carries the page beside it where the ask reads one: the events page
/// for a history, the changes page for the closing changes, the page
/// with both for both. The page answers the ticket's own history and
/// closers; a page that does not vouch whole, or holds no item of that
/// number, fails the call, recorded: it cannot say the ticket stands
/// open. A key that is no number is refused as the factory answers it,
/// recorded once, before the ticket or the page is ever asked.
#[test]
fn a_work_item_carries_the_pages_history_and_closers_when_asked() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let beside = || {
        br#"{"data":{"repository":{"databaseId":7001,"issue":{"number":7,"parent":null,"closes":{"nodes":[]},"blockedBy":{"totalCount":0,"nodes":[]},"subIssues":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]},"mentions":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec()
    };
    let number = || wit_site::TicketKey::Number("7".to_string());
    let replies = |body: &[u8]| {
        vec![
            answered(200, &[], &issue),
            answered(200, &[], &beside()),
            answered(200, &[], body),
        ]
    };
    let history = queue_node(
        7,
        no_labels(),
        events_of(vec![retitled("a", "b", "2026-01-04T00:00:00Z")]),
        no_closers(),
        None,
        None,
    );
    let closers = queue_node(
        7,
        no_labels(),
        no_events(),
        closers_of(vec![closer(21, "OPEN", 7)]),
        None,
        None,
    );
    let both = queue_node(
        7,
        no_labels(),
        events_of(vec![retitled("a", "b", "2026-01-04T00:00:00Z")]),
        closers_of(vec![closer(21, "OPEN", 7)]),
        None,
        None,
    );
    let absent = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(replies(&one_page(&history)), || {
        Board::default().work_item(
            number(),
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(10)),
                ..board_ask(any_filter())
            },
        )
    });
    let got = got.expect("the ticket with the page's history");
    assert_eq!(asked.len(), 3, "the page reads beside the ticket read");
    assert_eq!(operation_of(&asked[2]), "OpenWorkEvents");
    assert_eq!(got.ticket.history.items.len(), 1, "the page's event");
    assert!(
        !got.ticket.history.more,
        "the page vouched the history whole"
    );
    let (got, asked) = through(replies(&one_page(&closers)), || {
        Board::default().work_item(
            number(),
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
                ..board_ask(any_filter())
            },
        )
    });
    let got = got.expect("the ticket with the page's closers");
    assert_eq!(asked.len(), 3);
    assert_eq!(operation_of(&asked[2]), "OpenWorkChanges");
    assert_eq!(numbers_of(&got.changes.items), vec!["21"]);
    let (got, asked) = through(replies(&one_page(&both)), || {
        Board::default().work_item(
            number(),
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(10)),
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
                ..board_ask(any_filter())
            },
        )
    });
    let got = got.expect("the ticket with both from one page");
    assert_eq!(asked.len(), 3, "one page carries both");
    assert_eq!(operation_of(&asked[2]), "OpenWorkEventsChanges");
    assert_eq!(got.ticket.history.items.len(), 1);
    assert_eq!(numbers_of(&got.changes.items), vec!["21"]);
    let handle = Board::default();
    let (got, asked) = through(replies(&one_page(&absent)), || {
        handle.work_item(
            number(),
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(10)),
                ..board_ask(any_filter())
            },
        )
    });
    let got = got.expect_err("the page holds no item of the number");
    assert_eq!(asked.len(), 3, "the page was read before it failed");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    let rows = Board::take_reports(&handle);
    assert_eq!(rows.len(), 1, "the failure is recorded once");
    assert!(unread_as(&rows[0].outcome, Unread::Inconsistent));
    let handle = Board::default();
    let more = queue_body(std::slice::from_ref(&history), 1, true);
    let (got, _) = through(replies(&more), || {
        handle.work_item(
            number(),
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(10)),
                ..board_ask(any_filter())
            },
        )
    });
    let got = got.expect_err("a page that says a further page follows");
    assert!(unread_as(&got, Unread::Cut), "{got:?}");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
    let handle = Board::default();
    let (got, asked) = through(Vec::new(), || {
        handle.work_item(
            wit_site::TicketKey::Key("ABC-1".to_string()),
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(10)),
                ..board_ask(any_filter())
            },
        )
    });
    refused(&got.expect_err("a key that is no number cannot be asked by number"));
    assert!(
        asked.is_empty(),
        "a key that is no number is refused before the ticket and the page are ever asked"
    );
    assert!(
        tallied_unsupported(&Board::take_reports(&handle)),
        "the refusal of a key that is no number is recorded once on the tally"
    );
}

/// `board.closed_work` and `board.target_work` keep the closers twin's
/// word: the twin asks the changes that closed each ticket of every
/// state, so an ask whose closers name a state but the open is beyond
/// what the twin expresses — the ports' `Refused(Unsupported)`,
/// recorded once on the handle's tally, before any request.
#[test]
fn the_lists_refuse_closers_that_name_a_state_but_the_open() {
    for (name, states) in [
        ("the closed", world::ChangeStates::Closed),
        ("the merged", world::ChangeStates::Merged),
    ] {
        let asked_changes = || wit_site::BoardAsk {
            changes: Some((states, wit_site::Window::Whole(10))),
            ..board_ask(any_filter())
        };
        let handle = Board::default();
        let (got, asked) = through(Vec::new(), || handle.closed_work(asked_changes(), 0, 5));
        refused(&got.expect_err("closers of a state but the open"));
        assert!(asked.is_empty(), "the closed list asked for {name} closers");
        assert!(
            tallied_unsupported(&Board::take_reports(&handle)),
            "{name} closers are not on the closed list's tally"
        );
        let handle = Board::default();
        let (got, asked) = through(Vec::new(), || {
            handle.target_work(asked_changes(), "3".to_string(), 5)
        });
        refused(&got.expect_err("closers of a state but the open"));
        assert!(asked.is_empty(), "the target list asked for {name} closers");
        assert!(
            tallied_unsupported(&Board::take_reports(&handle)),
            "{name} closers are not on the target list's tally"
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
fn the_boards_walks_turn_their_recorded_pages() {
    assert_eq!(replay_board_more_pages().len(), 5);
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

// ------------------------------------------- the composed open changes
//
// The queue, files, one-change and events documents answered in code,
// the read composed page by page: the walk, the cuts, the holds and
// the one shared count, each law naming the requests it asks.

/// One open change of the composed queue shape, of the given author,
/// closing one blueprint of the board's own repository (none for
/// `None`: a change that closes nothing).
fn node_shape(number: u64, author: u64, closes: Option<u64>) -> serde_json::Value {
    serde_json::json!({
        "number": number,
        "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": "OPEN",
        "isDraft": false,
        "isCrossRepository": false,
        "headRefName": "main",
        "headRefOid": "0028a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8",
        "baseRefName": "main",
        "baseRefOid": "0028a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f9",
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "createdAt": "2026-01-04T00:00:00Z",
        "updatedAt": "2026-01-05T00:00:00Z",
        "lastEditedAt": null,
        "mergedAt": null,
        "closedAt": null,
        "additions": 2,
        "deletions": 1,
        "changedFiles": 1,
        "author": {"__typename": "User", "login": format!("dev-{author}"), "databaseId": author},
        "editor": null,
        "mergedBy": null,
        "mergeCommit": null,
        "renames": {"nodes": []},
        "labels": {"totalCount": 0, "nodes": []},
        "closingIssuesReferences": {
            "totalCount": u64::from(closes.is_some()),
            "nodes": closes
                .map(|no| serde_json::json!({"number": no, "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"}}))
                .into_iter()
                .collect::<Vec<_>>()
        }
    })
}

/// The queue's own author, closing its own blueprint.
fn node_of(number: u64) -> serde_json::Value {
    node_shape(number, 900, Some(1_000 + number))
}

/// A change of the given author.
fn node_by(number: u64, author: u64) -> serde_json::Value {
    node_shape(number, author, Some(1_000 + number))
}

/// A change closing the given blueprint.
fn node_closing(number: u64, closes: u64) -> serde_json::Value {
    node_shape(number, 900, Some(closes))
}

/// A page of files of a change, as its node carries it: `count` files
/// of a total of `total`, the page's own word on more and its mark.
fn files_page(total: u64, more: bool, end: Option<&str>, count: usize) -> serde_json::Value {
    let nodes = (0..count)
        .map(
            |i| serde_json::json!({"path": format!("src/f{i}.rs"), "additions": 1, "deletions": 0}),
        )
        .collect::<Vec<_>>();
    serde_json::json!({
        "totalCount": total,
        "pageInfo": {"hasNextPage": more, "endCursor": end},
        "nodes": nodes
    })
}

/// A page of the composed queue document, its nodes as given.
fn pulls_body(nodes: Vec<serde_json::Value>, total: u64, more: bool, end: Option<&str>) -> Vec<u8> {
    serde_json::json!({
        "data": {"repository": {"databaseId": 7001, "pullRequests": {
            "totalCount": total,
            "pageInfo": {"hasNextPage": more, "endCursor": end},
            "nodes": nodes
        }}}
    })
    .to_string()
    .into_bytes()
}

/// The one-change document: the change, or the site's word that it
/// holds none of that number.
fn one_change_body(node: serde_json::Value) -> Vec<u8> {
    serde_json::json!({
        "data": {"repository": {"databaseId": 7001, "pullRequest": node}}
    })
    .to_string()
    .into_bytes()
}

/// The document of a change the events question holds none for: the
/// null pull request, its `NOT_FOUND` error scoped to that very path
/// vouching for it ([`super::super::ASKED_PULL`]).
fn events_gone_body() -> Vec<u8> {
    serde_json::json!({
        "data": {"repository": {"pullRequest": null}},
        "errors": [{"type": "NOT_FOUND", "path": ["repository", "pullRequest"]}]
    })
    .to_string()
    .into_bytes()
}

/// A page of files on its own document: the change's files connection
/// and nothing else — the document selects no number of its change,
/// the request being the only hold that answers for it.
fn files_body(total: u64, more: bool, end: Option<&str>, count: usize) -> Vec<u8> {
    serde_json::json!({
        "data": {"repository": {"pullRequest": {"files": files_page(total, more, end, count)}}}
    })
    .to_string()
    .into_bytes()
}

/// One event of a change's activity, of the given time.
fn event_of(at: &str) -> serde_json::Value {
    serde_json::json!({"__typename": "IssueComment", "createdAt": at})
}

/// The forward events document: the change's number, named by the
/// answer, and its window's page.
fn events_forward(number: u64, count: usize, more: bool, end: Option<&str>) -> Vec<u8> {
    let nodes = (0..count)
        .map(|i| event_of(&format!("2026-01-0{}T00:00:00Z", i + 1)))
        .collect::<Vec<_>>();
    serde_json::json!({
        "data": {"repository": {"pullRequest": {"number": number, "events": {
            "pageInfo": {"hasNextPage": more, "endCursor": end},
            "nodes": nodes
        }}}}
    })
    .to_string()
    .into_bytes()
}

/// The back document: the newest page of a change's activity, walked
/// from the newest under the component's own marks.
fn events_back(number: u64, count: usize, more: bool, start: Option<&str>) -> Vec<u8> {
    let nodes = (0..count)
        .map(|i| event_of(&format!("2026-01-0{}T00:00:00Z", i + 1)))
        .collect::<Vec<_>>();
    serde_json::json!({
        "data": {"repository": {"pullRequest": {"number": number, "events": {
            "pageInfo": {"hasPreviousPage": more, "startCursor": start},
            "nodes": nodes
        }}}}
    })
    .to_string()
    .into_bytes()
}

/// The one rest read of a blueprint, marker-free: its own number,
/// closed or open as given, no tehas marker for the read to follow.
fn issue_body(number: u64, open: bool) -> Vec<u8> {
    serde_json::json!({
        "url": format!("https://api.github.com/repos/acme/widget/issues/{number}"),
        "html_url": format!("https://github.com/acme/widget/issues/{number}"),
        "id": 3100000000u64 + number,
        "node_id": format!("I_kwDOFixt{number:04}"),
        "number": number,
        "title": format!("Blueprint {number}"),
        "user": {"login": "octo-dev", "id": 5001, "node_id": "U_kgDOAAABOIk", "type": "User", "site_admin": false},
        "labels": [],
        "state": if open { "open" } else { "closed" },
        "locked": false,
        "assignee": null,
        "assignees": [],
        "milestone": null,
        "comments": 0,
        "created_at": "2026-11-20T09:00:00Z",
        "updated_at": "2026-11-21T09:00:00Z",
        "closed_at": if open { serde_json::Value::Null } else { serde_json::Value::from("2026-11-21T09:00:00Z") },
        "author_association": "COLLABORATOR",
        "type": null,
        "body": "Plain text, no marker of ours.",
        "state_reason": if open { serde_json::Value::Null } else { serde_json::Value::from("completed") }
    })
    .to_string()
    .into_bytes()
}

/// The read of the repository that tells an issue's absence from a
/// refused read.
fn repo_seen() -> Vec<u8> {
    br#"{"id":7001,"name":"widget","full_name":"acme/widget"}"#.to_vec()
}

/// The operation a composed question names and the words of its body:
/// the bytes the adapter hands the `http` import, exactly
/// `{"operation": <name>, "variables": {<words>}}`.
fn question_of(request: &Outbound) -> (String, serde_json::Map<String, serde_json::Value>) {
    assert_eq!(
        request.path, "/graphql",
        "a board question is a graphql post"
    );
    let given: serde_json::Value = serde_json::from_slice(
        request
            .body
            .as_deref()
            .expect("a composed question has a body"),
    )
    .expect("the adapter's body is JSON");
    assert_eq!(
        given
            .as_object()
            .map(|words| words.keys().map(String::as_str).collect::<Vec<_>>()),
        Some(vec!["operation", "variables"]),
        "the adapter's body is not the one the gate takes"
    );
    (
        given["operation"]
            .as_str()
            .expect("an operation")
            .to_string(),
        given["variables"].as_object().expect("variables").clone(),
    )
}

/// The words of the `number` of one composed question, as a map of the
/// words the component spoke.
fn words(pairs: &[(&str, &str)]) -> serde_json::Map<String, serde_json::Value> {
    pairs
        .iter()
        .map(|(name, word)| (name.to_string(), serde_json::Value::from(*word)))
        .collect()
}

/// The walk carries no word of its own: the states, the head and the
/// marks stay the host's and the component's, and every page of the
/// list asks by the mark the page before answered alone — the first
/// page by none.
#[test]
fn the_open_changes_walk_carries_no_word_but_the_pages_mark() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 1, true, Some("C1"))),
            answered(200, &[], &pulls_body(Vec::new(), 1, false, None)),
        ],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    let items = got.expect("the walked list");
    assert_eq!(items.len(), 1);
    assert_eq!(asked.len(), 2, "one list read per page");
    assert_eq!(
        question_of(&asked[0]),
        ("BoardPulls".to_string(), words(&[]))
    );
    assert_eq!(
        question_of(&asked[1]),
        ("BoardPulls".to_string(), words(&[("cursor", "C1")]))
    );
}

/// The count a page names is pinned for the walk: a later page of
/// another count, or a list that ends short of the count the pages
/// named, is no list the read can answer, `Unread(Inconsistent)`.
#[test]
fn the_walk_falls_when_a_page_disagrees_with_the_count_it_pinned() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 5, true, Some("C1"))),
            answered(200, &[], &pulls_body(vec![node_of(8)], 6, false, None)),
        ],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    assert!(unread_of(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(asked.len(), 2, "the drift is told on the second page");
    let (got, asked) = through(
        vec![answered(
            200,
            &[],
            &pulls_body(vec![node_of(7), node_of(8)], 3, false, None),
        )],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    assert!(unread_of(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(asked.len(), 1, "the short list is told before another page");
}

/// No change is answered twice and no page is read again: a number the
/// list repeats, or a mark it repeats, is no list, `Unread(Inconsistent)`.
#[test]
fn the_walk_falls_when_a_page_repeats_a_number_or_a_cursor() {
    let (got, asked) = through(
        vec![answered(
            200,
            &[],
            &pulls_body(vec![node_of(7), node_of(7)], 2, false, None),
        )],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    assert!(unread_of(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(
        asked.len(),
        1,
        "the repeat is told on the page that gives it"
    );
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 2, true, Some("C1"))),
            answered(200, &[], &pulls_body(vec![node_of(8)], 2, true, Some("C1"))),
        ],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    assert!(unread_of(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(
        asked.len(),
        2,
        "the repeated mark is told where it is given again"
    );
}

/// The walk turns no more than fifty pages: the fiftieth saying more
/// cuts, the hundred requests of the read notwithstanding.
#[test]
fn the_walk_cuts_at_the_fiftieth_page() {
    let replies = (0..50usize)
        .map(|page| {
            let mark = format!("C{page}");
            answered(
                200,
                &[],
                &pulls_body(vec![node_of(1_000 + page as u64)], 5_000, true, Some(&mark)),
            )
        })
        .collect();
    let (got, asked) = through(replies, || {
        Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 500)
    });
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(asked.len(), 50, "the walk stops at the cap of pages");
}

/// More kept changes than the bound is `Unread(Cut)` before another
/// page is asked, however many the page says the list holds.
#[test]
fn the_walk_cuts_before_a_second_page_when_the_kept_changes_exceed_the_bound() {
    let (got, asked) = through(
        vec![answered(
            200,
            &[],
            &pulls_body(vec![node_of(7), node_of(8)], 9, true, Some("C1")),
        )],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 1),
    );
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(asked.len(), 1, "the bound cuts before another page");
}

/// A page saying more with no mark to read under is no page: the walk
/// cannot stand anywhere, `Unread(Malformed)`, and asks no second.
#[test]
fn a_walk_page_that_says_more_with_no_mark_to_read_under_is_malformed() {
    let (got, asked) = through(
        vec![answered(
            200,
            &[],
            &pulls_body(vec![node_of(7)], 2, true, None),
        )],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    assert!(unread_of(&got, Unread::Malformed), "{got:?}");
    assert_eq!(asked.len(), 1, "no page is read on no mark");
}

/// A board that answers no open change is the empty list, asked once.
#[test]
fn the_walk_of_an_empty_board_answers_no_changes() {
    let (got, asked) = through(
        vec![answered(200, &[], &pulls_body(Vec::new(), 0, false, None))],
        || Board::default().open_changes(change_ask(change_filter(world::ChangeStates::Open)), 50),
    );
    assert!(got.expect("the empty list").is_empty());
    assert_eq!(asked.len(), 1, "one page tells the board empty");
}

/// The files of a change walk on their own document: the first page
/// rides the queue page, every page after asks by the number of the
/// change and the mark the page before answered, and nothing else.
#[test]
fn the_files_pages_carry_the_number_and_their_own_marks_alone() {
    let mut node = node_of(7);
    node["files"] = files_page(4, true, Some("F1"), 1);
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node], 1, false, None)),
            answered(200, &[], &files_body(4, true, Some("F2"), 1)),
            answered(200, &[], &files_body(4, false, None, 2)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(10),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    let items = got.expect("the walked files");
    assert_eq!(
        items[0].files.as_ref().expect("files").len(),
        4,
        "the pages sum to the count"
    );
    assert_eq!(asked.len(), 3, "one page per request");
    assert_eq!(
        question_of(&asked[1]),
        (
            "BoardMoreFiles".to_string(),
            words(&[("number", "7"), ("files", "F1")])
        )
    );
    assert_eq!(
        question_of(&asked[2]),
        (
            "BoardMoreFiles".to_string(),
            words(&[("number", "7"), ("files", "F2")])
        )
    );
}

/// The files walk pins the count the first page names: a page of
/// another count is no list, and a change the ask bounds below its
/// own first page cuts before any page after the first is asked.
#[test]
fn the_files_walk_falls_on_a_drifted_count_and_cuts_before_a_second_page() {
    let mut node = node_of(7);
    node["files"] = files_page(3, true, Some("F1"), 1);
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node], 1, false, None)),
            answered(200, &[], &files_body(4, false, None, 2)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(10),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    assert!(unread_of(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(
        asked.len(),
        2,
        "the drift is told on the page that gives it"
    );
    let mut node = node_of(7);
    node["files"] = files_page(2, true, Some("F1"), 1);
    let (got, asked) = through(
        vec![answered(200, &[], &pulls_body(vec![node], 1, false, None))],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(1),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(
        asked.len(),
        1,
        "the bound cuts before the walk of the files begins"
    );
}

/// Each blueprint of the read is asked once, however many changes
/// close it, and held apart across the read; a blueprint the site
/// names none for is left out alone, its absence told by the one read
/// of the repository, and the read goes on without it. The closer is
/// an issue the site says was changed since it opened (its update time
/// differs from its opening), yet no second question goes out for its
/// body's last edit: no caller of the read reads it, so both words of
/// that edit stand empty, edited or not, for one question per
/// blueprint. The law also holds the closer whole as the issues read
/// answers it: its body and its open arrive, which is what the one
/// caller of the pair reads the queue paths from.
#[test]
fn the_closings_ask_each_blueprint_once_and_skip_one_that_is_not_there() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &pulls_body(
                    vec![node_closing(7, 500), node_closing(8, 500)],
                    2,
                    false,
                    None,
                ),
            ),
            answered(200, &[], &issue_body(500, false)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    closing: true,
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    let items = got.expect("the closers");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].closing.len(), 1, "the closer of the first change");
    assert_eq!(items[1].closing.len(), 1, "the same closer, asked once");
    let (blueprint, _) = &items[0].closing[0];
    assert!(
        !blueprint.open,
        "the closed closer arrives with its open, as the site told it"
    );
    assert_eq!(
        blueprint.body, "Plain text, no marker of ours.",
        "the closer's body arrives whole from the issues read: the one caller of the pair takes its queue paths from it"
    );
    assert!(
        blueprint.edited.is_none() && blueprint.editor.is_none(),
        "both words of the last edit stand empty, edited or not"
    );
    assert_eq!(asked.len(), 2, "one question for the one blueprint");
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &pulls_body(vec![node_closing(7, 500)], 1, false, None),
            ),
            answered(404, &[], br#"{"message":"Not Found"}"#),
            answered(200, &[], &repo_seen()),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    closing: true,
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    let items = got.expect("the read goes on without the closer it cannot see");
    assert!(
        items[0].closing.is_empty(),
        "a blueprint none for is left out alone"
    );
    assert_eq!(
        asked.len(),
        3,
        "the issue, and the repository that tells its absence"
    );
}

/// The events of the read are asked of the kept changes alone: a
/// change the filter leaves out draws no events request, and the
/// question carries the number of its change and nothing else.
#[test]
fn the_events_are_asked_of_the_kept_changes_alone_and_carry_their_number() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &pulls_body(vec![node_by(7, 900), node_by(8, 901)], 2, false, None),
            ),
            answered(200, &[], &events_forward(7, 1, false, None)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Whole(2)),
                    ..change_ask(wit_site::ChangeFilter {
                        author: Some(world::Author::Account("900".to_string())),
                        ..change_filter(world::ChangeStates::Open)
                    })
                },
                50,
            )
        },
    );
    let items = got.expect("the kept change with its events");
    assert_eq!(items.len(), 1, "the change of another author is left out");
    assert!(
        items[0].activity.is_some(),
        "the kept change has its window"
    );
    assert_eq!(
        asked.len(),
        2,
        "no events are asked of a change the filter leaves out"
    );
    assert_eq!(
        question_of(&asked[1]),
        ("PullEvents".to_string(), words(&[("number", "7")]))
    );
}

/// The whole window is one page: a page saying more follows is no
/// window read whole, `Unread(Cut)`.
#[test]
fn the_whole_events_window_cuts_when_the_page_says_more() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 1, false, None)),
            answered(200, &[], &events_forward(7, 1, true, Some("E1"))),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Whole(2)),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(asked.len(), 2, "the whole window asks its one page");
}

/// The last window walks the back document from the newest: every page
/// carries the number of its change beside the mark the page before
/// answered, the pages keeping the site's order.
#[test]
fn the_last_events_window_walks_under_the_component_number() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 1, false, None)),
            answered(200, &[], &events_back(7, 2, false, None)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Last(50)),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    let items = got.expect("the last window");
    assert_eq!(
        items[0].activity.as_ref().expect("the window").items.len(),
        2
    );
    assert_eq!(asked.len(), 2);
    assert_eq!(
        question_of(&asked[1]),
        ("PullEventsLast".to_string(), words(&[("number", "7")]))
    );
}

/// The numbered ask asks each named number direct and no list: the
/// change question and its files question carry exactly the number of
/// the call, numbers deduped by value, the answer naming no number of
/// its own — the request being the only hold that the change read
/// belongs to this call.
#[test]
fn the_numbered_ask_carries_exactly_the_number_of_the_call() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &one_change_body(node_of(7))),
            answered(200, &[], &files_body(1, false, None, 1)),
            answered(200, &[], &one_change_body(node_of(8))),
            answered(200, &[], &files_body(1, false, None, 1)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(100),
                    ..change_ask(wit_site::ChangeFilter {
                        numbers: vec!["7".to_string(), "07".to_string(), "8".to_string()],
                        ..change_filter(world::ChangeStates::All)
                    })
                },
                2,
            )
        },
    );
    let items = got.expect("the named changes");
    assert_eq!(items.len(), 2, "the number repeated by value is asked once");
    assert_eq!(items[0].files.as_ref().expect("the files").len(), 1);
    assert_eq!(
        asked.iter().map(question_of).collect::<Vec<_>>(),
        vec![
            ("BoardOnePull".to_string(), words(&[("number", "7")])),
            ("BoardMoreFiles".to_string(), words(&[("number", "7")])),
            ("BoardOnePull".to_string(), words(&[("number", "8")])),
            ("BoardMoreFiles".to_string(), words(&[("number", "8")])),
        ]
    );
}

/// A numbered ask of no list: more numbers than the bound cut before
/// any request, and a number word that is no number is the caller's
/// bad input, `Refused(Invalid)`, likewise asked before any request.
#[test]
fn a_numbered_ask_cuts_before_any_request_and_falls_on_a_forged_word() {
    let numbered = |numbers: Vec<&str>| {
        change_ask(wit_site::ChangeFilter {
            numbers: numbers.iter().map(|word| word.to_string()).collect(),
            ..change_filter(world::ChangeStates::All)
        })
    };
    let handle = Board::default();
    let (got, asked) = through(Vec::new(), || {
        handle.open_changes(numbered(vec!["1", "2", "3"]), 2)
    });
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert!(asked.is_empty(), "the bound cuts before any request");
    let handle = Board::default();
    let (got, asked) = through(Vec::new(), || {
        handle.open_changes(numbered(vec!["seven"]), 50)
    });
    let why = got.expect_err("a word that is no number");
    assert!(invalid(&why), "{why:?}");
    assert!(asked.is_empty(), "a forged word asks nothing");
}

/// The numbers of a filter are a filter: a numbered ask whose number
/// the site answers none for is left out while the project itself
/// stands — what is not there is left out, as the reader of 2.1 did.
/// One missing of three named numbers gives two, the rest read whole,
/// and the project is asked once for the call, not once per miss.
#[test]
fn a_number_the_site_holds_no_change_for_is_left_out_while_the_project_stands() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &one_change_body(node_of(7))),
            answered(200, &[], &one_change_body(serde_json::Value::Null)),
            answered(200, &[], &repo_seen()),
            answered(200, &[], &one_change_body(node_of(9))),
        ],
        || {
            Board::default().open_changes(
                change_ask(wit_site::ChangeFilter {
                    numbers: vec!["7".to_string(), "8".to_string(), "9".to_string()],
                    ..change_filter(world::ChangeStates::All)
                }),
                50,
            )
        },
    );
    let items = got.expect("the two numbers the site holds");
    assert_eq!(
        items
            .iter()
            .map(|item| item.change.no.as_str())
            .collect::<Vec<_>>(),
        ["7", "9"],
        "one missing of three numbers gives two, the read goes on"
    );
    assert_eq!(asked.len(), 4, "three numbers and the one project read");
    assert_eq!(
        asked.iter().filter(|r| r.path != "/graphql").count(),
        1,
        "the project is asked once for the whole call"
    );
}

/// All the named numbers missing with the project there is the empty
/// whole list, not a failure of the read: a project of one bad number
/// loses nothing, and a filter naming only gone numbers answers none.
/// The one project read is the call's, never one per number.
#[test]
fn numbers_the_site_holds_none_for_answer_an_empty_list_while_the_project_stands() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &one_change_body(serde_json::Value::Null)),
            answered(200, &[], &repo_seen()),
            answered(200, &[], &one_change_body(serde_json::Value::Null)),
        ],
        || {
            Board::default().open_changes(
                change_ask(wit_site::ChangeFilter {
                    numbers: vec!["7".to_string(), "8".to_string()],
                    ..change_filter(world::ChangeStates::All)
                }),
                50,
            )
        },
    );
    let items = got.expect("the empty whole list");
    assert!(
        items.is_empty(),
        "all missing with the project there answers the empty list: {items:?}"
    );
    assert_eq!(
        asked.len(),
        3,
        "two numbers and the one project read, never a second"
    );
}

/// Lost access never reads as an empty list: a number gone whose
/// project answers NotFound too fails the whole read, the one
/// repository read telling the two apart, as the blueprint read does.
#[test]
fn a_number_gone_with_the_project_itself_fails_the_whole_read() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &one_change_body(serde_json::Value::Null)),
            answered(404, &[], br#"{"message":"Not Found"}"#),
        ],
        || {
            Board::default().open_changes(
                change_ask(wit_site::ChangeFilter {
                    numbers: vec!["7".to_string()],
                    ..change_filter(world::ChangeStates::All)
                }),
                50,
            )
        },
    );
    assert!(
        matches!(got, Err(wit_site::Outcome::Forbidden)),
        "a missing number with the project gone fails the read: {got:?}"
    );
    assert_eq!(asked.len(), 2, "the change question and the project read");
}

/// A change gone between the list and the reading of its events is
/// left out with its window, the rest of the read going on whole:
/// the Whole window answers none for it, the project still stands,
/// the other kept change keeps its window and nothing more is asked.
#[test]
fn a_change_gone_before_its_events_window_is_left_out_while_the_project_stands() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &pulls_body(vec![node_of(7), node_of(8)], 2, false, None),
            ),
            answered(200, &[], &events_forward(7, 1, false, None)),
            answered(200, &[], &events_gone_body()),
            answered(200, &[], &repo_seen()),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Whole(2)),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    let items = got.expect("the kept change with its window");
    assert_eq!(items.len(), 1, "the change gone between is left out");
    assert_eq!(items[0].change.no, "7", "the change that stands is kept");
    assert!(
        items[0].activity.is_some(),
        "the kept change holds its window"
    );
    assert_eq!(
        asked.len(),
        4,
        "the list, two event questions and the one project read"
    );
}

/// The same gone change with the project gone too: the whole events
/// read fails on it, lost access never answering as a short list.
#[test]
fn a_change_gone_with_the_project_itself_fails_the_events_read() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 1, false, None)),
            answered(200, &[], &events_gone_body()),
            answered(404, &[], br#"{"message":"Not Found"}"#),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Whole(2)),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    assert!(
        matches!(got, Err(wit_site::Outcome::Forbidden)),
        "a gone change with the project gone fails the read: {got:?}"
    );
    assert_eq!(
        asked.len(),
        3,
        "the list, the event question, the project read"
    );
}

/// The Last branch holds the same law: a change gone before its
/// backward walk is asked no further page, left out while the
/// project stands, the list then answering nothing else.
#[test]
fn a_change_gone_before_its_last_window_is_left_out_while_the_project_stands() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_of(7)], 1, false, None)),
            answered(200, &[], &events_gone_body()),
            answered(200, &[], &repo_seen()),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Last(50)),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        },
    );
    let items = got.expect("the read that kept the gone change out");
    assert!(
        items.is_empty(),
        "the change gone before its walk is left out with its window: {items:?}"
    );
    assert_eq!(
        asked.len(),
        3,
        "the list, the back document, the one project read"
    );
}

/// The one count of the read: every shape of it draws on it, and it
/// cuts in place of the hundredth request — ninety-nine go out, the
/// read answers `Unread(Cut)`, and the hundredth request is never
/// built for the host.
#[test]
fn the_budget_cuts_before_the_hundredth_request_of_the_read() {
    let numbers: Vec<String> = (100..150u64).map(|no| no.to_string()).collect();
    let replies = (100..150u64)
        .flat_map(|no| vec![one_change_body(node_of(no)), files_body(1, false, None, 1)])
        .map(|body| answered(200, &[], &body))
        .collect();
    let (got, asked) = through(replies, || {
        Board::default().open_changes(
            wit_site::ChangeAsk {
                files: Some(100),
                ..change_ask(wit_site::ChangeFilter {
                    numbers: numbers.clone(),
                    ..change_filter(world::ChangeStates::All)
                })
            },
            500,
        )
    });
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(asked.len(), 99, "the count cuts the hundredth request");
    assert_eq!(
        question_of(&asked[98]).0,
        "BoardOnePull",
        "the last request out is the ninety-ninth, the files page after it never went"
    );
}

/// The five callers of the desk, each ask as it stands, each priced by
/// the requests it asks: the reviews walk with files and closers, the
/// pulls list narrows by an author and asks its closers, the stale
/// read narrows beside siblings and its last window, the overlap reads
/// its files wide, and the standing look names every number direct.
/// Asks 2, 3 and 4 have no second way: the documents carry no other
/// shape of these, and a refusal of the guard is the caller's answer.
#[test]
fn the_five_caller_asks_of_the_open_changes_read_stand_and_price_their_requests() {
    // 1. `reviews`: the open list, its files and its closers.
    let mut node = node_of(7);
    node["files"] = files_page(1, false, None, 1);
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node], 1, false, None)),
            answered(200, &[], &issue_body(1_007, false)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(100),
                    closing: true,
                    ..change_ask(wit_site::ChangeFilter {
                        head: Some("main".to_string()),
                        ..change_filter(world::ChangeStates::Open)
                    })
                },
                100,
            )
        },
    );
    let items = got.expect("the reviews list");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].files.as_ref().expect("the files").len(), 1);
    assert_eq!(items[0].closing.len(), 1, "the closer read apart");
    assert_eq!(
        asked.len(),
        2,
        "the walk and the one question per blueprint"
    );

    // 2. `pulls`: the author narrows at the component, the closers ride.
    let (got, asked) = through(
        vec![
            answered(200, &[], &pulls_body(vec![node_by(7, 900)], 1, false, None)),
            answered(200, &[], &issue_body(1_007, false)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    closing: true,
                    ..change_ask(wit_site::ChangeFilter {
                        author: Some(world::Author::Account("900".to_string())),
                        ..change_filter(world::ChangeStates::Open)
                    })
                },
                100,
            )
        },
    );
    let items = got.expect("the author's list");
    assert_eq!(items[0].closing.len(), 1);
    assert_eq!(
        asked.len(),
        2,
        "the walk and the closer, no request for the author"
    );

    // 3. `stale`: the author's list with its siblings and its last window.
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &pulls_body(
                    vec![node_closing(7, 500), node_closing(8, 500)],
                    2,
                    false,
                    None,
                ),
            ),
            answered(200, &[], &issue_body(500, false)),
            answered(200, &[], &events_back(7, 1, false, None)),
            answered(200, &[], &events_back(8, 1, false, None)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    closing: true,
                    siblings: Some(10),
                    activity: Some(wit_site::Window::Last(50)),
                    ..change_ask(wit_site::ChangeFilter {
                        author: Some(world::Author::Account("900".to_string())),
                        ..change_filter(world::ChangeStates::Open)
                    })
                },
                100,
            )
        },
    );
    let items = got.expect("the stale list");
    assert_eq!(items.len(), 2);
    assert_eq!(
        items[0].siblings.len(),
        1,
        "the sibling closing the same blueprint"
    );
    assert_eq!(items[0].closing.len(), 1);
    assert!(
        items[1].activity.is_some(),
        "the last window of each kept change"
    );
    assert_eq!(
        asked.len(),
        4,
        "the walk, the closer once, and one window per change"
    );

    // 4. `overlap`: the wide files ride the queue page.
    let mut node = node_of(7);
    node["files"] = files_page(3, false, None, 3);
    let (got, asked) = through(
        vec![answered(200, &[], &pulls_body(vec![node], 1, false, None))],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(3_000),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                200,
            )
        },
    );
    let items = got.expect("the wide files");
    assert_eq!(items[0].files.as_ref().expect("the files").len(), 3);
    assert_eq!(asked.len(), 1, "the files ride the queue page whole");

    // 5. `github`: every state by named numbers, no list walked.
    let (got, asked) = through(
        vec![
            answered(200, &[], &one_change_body(node_of(7))),
            answered(200, &[], &files_body(1, false, None, 1)),
        ],
        || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    files: Some(100),
                    ..change_ask(wit_site::ChangeFilter {
                        numbers: vec!["7".to_string()],
                        ..change_filter(world::ChangeStates::All)
                    })
                },
                1,
            )
        },
    );
    let items = got.expect("the named change of any state");
    assert_eq!(items.len(), 1);
    assert_eq!(asked.len(), 2, "the change and its files, no list walked");
}
