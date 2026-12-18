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
