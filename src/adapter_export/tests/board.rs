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
    queue_marked(nodes, total, has_next, Some("NA"))
}

/// One walked page answer: the page info's word on a further page and
/// the mark to read on from, where the page names one.
pub(crate) fn queue_marked(
    nodes: &[serde_json::Value],
    total: u64,
    has_next: bool,
    end: Option<&str>,
) -> Vec<u8> {
    serde_json::json!({
        "data": {
            "repository": {
                "databaseId": 7001,
                "issues": {
                    "totalCount": total,
                    "pageInfo": {"hasNextPage": has_next, "endCursor": end},
                    "nodes": nodes,
                },
            },
        },
    })
    .to_string()
    .into_bytes()
}

/// The question beside the ticket read, of the ticket of that number.
fn beside_of(number: u64) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "issue": {
        "number": number,
        "parent": null,
        "closes": {"nodes": []},
        "blockedBy": {"totalCount": 0, "nodes": []},
        "subIssues": {"totalCount": 0, "pageInfo": {"hasNextPage": false}, "nodes": []},
        "mentions": {"totalCount": 0, "pageInfo": {"hasNextPage": false}, "nodes": []},
    }}}})
    .to_string()
    .into_bytes()
}

/// The ticket's own events document: the newest page of its history,
/// the page info's word on earlier events and its mark.
fn events_last(
    number: u64,
    nodes: Vec<serde_json::Value>,
    earlier: bool,
    start: Option<&str>,
) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "issue": {
        "number": number,
        "milestone": null,
        "events": {
            "pageInfo": {"hasPreviousPage": earlier, "startCursor": start},
            "nodes": nodes,
        },
    }}}})
    .to_string()
    .into_bytes()
}

/// The ticket's own closers document: the slot of its number, with the
/// changes the site links as closing it, each of this project.
fn closers_doc(number: u64, closes: Vec<serde_json::Value>) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "s0": {
        "number": number,
        "closedByPullRequestsReferences": {"totalCount": closes.len(), "nodes": closes},
    }}}})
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
/// ticket cut with no note, its twins answer the notes the depths ask,
/// and the read vouches no control ticket, keeps no window of a state
/// but the open, and no item type of the site gives the priority or the
/// unknown. A control ticket, a history by kind of a kind no item type
/// gives and closing changes of a state but the open each answer the
/// ports' `Refused(Unsupported)`, recorded on the handle's tally,
/// before any request. The marks not read narrow nothing the page
/// reads, so they ask once, as the cut of no note does.
#[test]
fn an_open_work_ask_no_reader_vouches_is_refused_before_any_request() {
    let none = || answered(200, &[], b"{}");
    let ask = || board_ask(any_filter());
    let refusing: Vec<(&str, wit_site::BoardAsk)> = vec![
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
    assert!(ticket_comments(&got).items.is_empty() && ticket_comments(&got).more);
    assert!(got.notes.items.is_empty() && !got.notes.more);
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
            changes: Some((world::ChangeStates::Closed, wit_site::Window::Whole(10))),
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
/// that says a further page follows is read on from under the mark it
/// answered: the walk and its laws stand beside this one. An answer
/// records nothing on the tally.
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
    // The queue is walked, never handed over in part: a page that says
    // a further page follows is read on from, under the mark that page
    // answered, and the first page asks by no mark of its own.
    let second = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            answered(200, &[], &queue_marked(&[plain], 2, true, Some("c1"))),
            answered(200, &[], &queue_marked(&[second], 2, false, None)),
        ],
        || Board::default().open_work(ask(), 50),
    );
    let got = got.expect("the queue walked to its end");
    assert_eq!(asked.len(), 2, "the second page under the first's mark");
    assert_eq!(operation_of(&asked[1]), "OpenWork");
    assert_eq!(
        question_of(&asked[0]).1.get("cursor"),
        None,
        "the first page asks by no mark"
    );
    assert_eq!(
        question_of(&asked[1]).1.get("cursor"),
        Some(&serde_json::Value::from("c1")),
        "the second page asks by the mark the page before answered"
    );
    assert_eq!(keys_of(&got.items), vec!["7", "8"], "both pages answer");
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

/// The workshop's ticket page asks one ticket with its newest hundred
/// notes, its approvals and closes each in a window of their own, and the
/// newest five changes that close it, in any state: the very ask of its
/// `page_ask`. It answers whole: the open changes first, then the ended
/// ones newest first, each with its true state, and `more` where an ended
/// one fell out of the window. An ask of the open ones alone keeps them
/// alone, and one of the merged or the closed alone is refused unasked.
#[test]
fn the_ticket_pages_ask_answers_the_closing_changes_of_every_state() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let key = || wit_site::TicketKey::Number("7".to_string());
    let page_ask = |states: world::ChangeStates| wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        history_by_kind: vec![
            (wit_site::HappenedKind::Marked, wit_site::Window::Last(100)),
            (wit_site::HappenedKind::Closed, wit_site::Window::Last(100)),
        ],
        changes: Some((states, wit_site::Window::Last(5))),
        ..board_ask(any_filter())
    };
    let change = |number: u64, state: &str, project: u64| {
        let mut node = closer(number, state, 7);
        node["baseRepository"] =
            serde_json::json!({"databaseId": project, "nameWithOwner": "acme/widget"});
        let at = serde_json::json!(format!("2026-01-{number}T00:00:00Z"));
        if state != "OPEN" {
            node["closedAt"] = at.clone();
        }
        if state == "MERGED" {
            node["mergedAt"] = at;
            node["mergeCommit"] =
                serde_json::json!({"oid": "b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0"});
        }
        node
    };
    let replies = |closes: Vec<serde_json::Value>| {
        vec![
            reply(issue.clone()),
            reply(beside_of(7)),
            reply(events_last(
                7,
                vec![marked("tehas:ready", "LA_7", "2026-01-03T00:00:00Z", false)],
                false,
                None,
            )),
            reply(closers_doc(7, closes)),
            twin_of(7),
        ]
    };
    let word = |state: &world::ChangeState| match state {
        world::ChangeState::Open => "open",
        world::ChangeState::Merged(_) => "merged",
        world::ChangeState::Closed(_) => "closed",
    };
    let mixed = || {
        vec![
            change(22, "MERGED", 7001),
            change(23, "CLOSED", 7001),
            change(24, "MERGED", 8002),
            change(25, "OPEN", 7001),
        ]
    };
    let handle = Board::default();
    let (got, asked) = through(replies(mixed()), || {
        handle.work_item(key(), page_ask(world::ChangeStates::All))
    });
    let work = got.expect("the ticket page opens");
    assert_eq!(asked.len(), 5, "the ticket and its own documents");
    assert_eq!(operation_of(&asked[3]), "OneTicketClosers");
    assert_eq!(
        question_of(&asked[3]).1,
        words(&[("number", "7")]),
        "asked by the ticket's number alone"
    );
    assert_eq!(
        work.changes
            .items
            .iter()
            .map(|c| (c.no.as_str(), word(&c.state)))
            .collect::<Vec<_>>(),
        [("25", "open"), ("23", "closed"), ("22", "merged")]
    );
    assert!(!work.changes.more, "the window held them all");
    assert_eq!(work.ticket.history.items.len(), 1);
    assert_eq!(ticket_comments(&work).items.len(), 1);
    assert!(Board::take_reports(&handle).is_empty());
    let mut many: Vec<_> = (11..=16).map(|n| change(n, "MERGED", 7001)).collect();
    many.push(change(10, "OPEN", 7001));
    let (got, _) = through(replies(many), || {
        Board::default().work_item(key(), page_ask(world::ChangeStates::All))
    });
    let work = got.expect("more ended changes than the window are no fault");
    assert_eq!(
        numbers_of(&work.changes.items),
        ["10", "16", "15", "14", "13"]
    );
    assert!(work.changes.more, "two ended ones fell out");
    let (got, asked) = through(replies(mixed()), || {
        Board::default().work_item(key(), page_ask(world::ChangeStates::Open))
    });
    let work = got.expect("the open ones alone");
    assert_eq!(operation_of(&asked[3]), "IssuesWithClosers");
    assert_eq!(numbers_of(&work.changes.items), ["25"]);
    for states in [world::ChangeStates::Merged, world::ChangeStates::Closed] {
        assert!(refused_unasked(
            || Board::default().work_item(key(), page_ask(states))
        ));
    }
}

/// GitHub's answer to the closers a document asks of one ticket: a change
/// closed without a merge is listed and counted only where the document
/// asks for those too, and the page holds twenty.
fn links_as_asked(operation: &str, links: &[serde_json::Value]) -> serde_json::Value {
    let list = crate::corpus::persisted().expect("the persisted list validates");
    let text = &list
        .iter()
        .find(|o| o.name == operation)
        .expect("the document")
        .text;
    assert!(text.contains("closedByPullRequestsReferences(first: 20"));
    let every = text.contains("includeClosedPrs: true");
    let listed: Vec<_> = links
        .iter()
        .filter(|link| every || link["state"] != "CLOSED")
        .collect();
    serde_json::json!({
        "totalCount": listed.len(),
        "nodes": listed.into_iter().take(20).collect::<Vec<_>>(),
    })
}

/// One link of ticket 7, of this project and in the state named.
fn closing_link(number: u64, state: &str) -> serde_json::Value {
    let mut node = closer(number, state, 7);
    node["baseRepository"] =
        serde_json::json!({"databaseId": 7001, "nameWithOwner": "acme/widget"});
    if state != "OPEN" {
        node["closedAt"] = serde_json::json!("2026-01-05T00:00:00Z");
    }
    if state == "MERGED" {
        node["mergedAt"] = serde_json::json!("2026-01-05T00:00:00Z");
        node["mergeCommit"] =
            serde_json::json!({"oid": "b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0"});
    }
    node
}

/// Twenty one links of ticket 7: twenty closed without a merge, and the
/// last, number 121, in the state named.
fn twenty_closed_and(last: &str) -> Vec<serde_json::Value> {
    (101..=120)
        .map(|n| closing_link(n, "CLOSED"))
        .chain([closing_link(121, last)])
        .collect()
}

/// Pull requests closed without a merge cost a read of the open ones
/// nothing: a ticket with twenty of them and one open change answers the
/// open one. Only the read of every state counts them all, and says so
/// with the ticket's own `Unread(Cut)` past the page.
#[test]
fn closed_links_past_the_page_hide_no_open_change_of_a_ticket() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let read = |operation: &str, states: world::ChangeStates| {
        let closers = serde_json::json!({"data": {"repository": {"databaseId": 7001, "s0": {
            "number": 7,
            "closedByPullRequestsReferences":
                links_as_asked(operation, &twenty_closed_and("OPEN")),
        }}}});
        let ask = wit_site::BoardAsk {
            changes: Some((states, wit_site::Window::Last(5))),
            ..board_ask(any_filter())
        };
        let (got, asked) = through(
            vec![
                reply(issue.clone()),
                reply(beside_of(7)),
                reply(closers.to_string().into_bytes()),
            ],
            || Board::default().work_item(wit_site::TicketKey::Number("7".to_string()), ask),
        );
        assert_eq!(operation_of(&asked[2]), operation);
        got
    };
    let work = read("IssuesWithClosers", world::ChangeStates::Open)
        .expect("the open change stands among the closed ones");
    assert_eq!(numbers_of(&work.changes.items), ["121"]);
    let every = read("OneTicketClosers", world::ChangeStates::All)
        .expect_err("twenty one changes of every state are past the page");
    assert!(unread_as(&every, Unread::Cut), "{every:?}");
}

/// Nor do they cost the batch that names the merged changes anything: a
/// ticket with twenty closed links and one merged change answers the
/// merged one.
#[test]
fn closed_links_past_the_page_hide_no_merged_change_of_a_batch() {
    let ticket = serde_json::json!({
        "number": 7, "title": "Plan", "body": "", "state": "OPEN", "stateReason": null,
        "url": "https://github.com/acme/widget/issues/7",
        "createdAt": "2026-01-01T00:00:00Z", "updatedAt": "2026-01-06T00:00:00Z",
        "author": null, "issueType": null, "milestone": null,
        "labels": {"totalCount": 0, "nodes": []}, "parent": null, "closes": {"nodes": []},
        "closedByPullRequestsReferences":
            links_as_asked("IssuesWithClosers", &twenty_closed_and("MERGED")),
    });
    let batch = serde_json::json!({"data": {"repository": {"databaseId": 7001, "s0": ticket}}});
    let (got, asked) = through(vec![reply(batch.to_string().into_bytes())], || {
        Tickets::default().several_with_closers(vec![wit_site::TicketKey::Number("7".to_string())])
    });
    assert_eq!(operation_of(&asked[0]), "IssuesWithClosers");
    let with = got[0].1.as_ref().expect("the ticket reads whole");
    assert_eq!(numbers_of(&with.merged), ["121"]);
}

/// `board.work_item` answers the ticket from its own documents: the
/// ticket read's own, and where the ask reads one, the ticket's events
/// document for the history and its own closers document for the
/// closing changes. No queue page is hunted, so a closed ticket answers
/// as an open one and a ticket past the first page answers whole. The
/// apart documents are asked under the port call's number alone: the
/// component speaks no word in their questions. A closers document that
/// holds no slot of the number fails the read `Unread(Inconsistent)`,
/// recorded once; a key that is no number is refused as the factory
/// answers it, before anything is asked.
#[test]
fn a_work_item_answers_history_and_closers_from_the_tickets_own_documents() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let number = || wit_site::TicketKey::Number("7".to_string());
    let nine_nine_nine = || wit_site::TicketKey::Number("999".to_string());
    let closers_ask = || wit_site::BoardAsk {
        changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
        ..board_ask(any_filter())
    };
    let mut closer21 = closer(21, "OPEN", 7);
    closer21["baseRepository"] =
        serde_json::json!({"databaseId": 7001, "nameWithOwner": "acme/widget"});
    let trio = |no: u64, body: Vec<u8>, extra: Vec<u8>| {
        vec![reply(body), reply(beside_of(no)), reply(extra)]
    };
    let (got, asked) = through(
        trio(
            7,
            issue.clone(),
            events_last(
                7,
                vec![
                    marked("tehas:ready", "LA_7", "2026-01-03T00:00:00Z", false),
                    retitled("a", "b", "2026-01-04T00:00:00Z"),
                ],
                false,
                None,
            ),
        ),
        || Board::default().work_item(number(), history_ask()),
    );
    let got = got.expect("the history from the ticket's own events document");
    assert_eq!(
        asked.len(),
        3,
        "the ticket read and its own document, no queue page"
    );
    assert_eq!(operation_of(&asked[2]), "IssueEventsLast");
    assert_eq!(
        question_of(&asked[2]).1,
        words(&[("number", "7")]),
        "the apart question carries the number the component holds"
    );
    assert_eq!(
        got.ticket.history.items.len(),
        2,
        "the events of the ticket's page"
    );
    assert!(
        !got.ticket.history.more,
        "the page vouched the history whole"
    );
    let (got, asked) = through(
        trio(7, issue.clone(), closers_doc(7, vec![closer21.clone()])),
        || Board::default().work_item(number(), closers_ask()),
    );
    let got = got.expect("the closers from the ticket's own document");
    assert_eq!(operation_of(&asked[2]), "IssuesWithClosers");
    assert_eq!(numbers_of(&got.changes.items), vec!["21"]);
    // A closed ticket answers as an open one: the digest, the closers,
    // never an unread word where the documents answer.
    // The ticket read asks no last edit of a body that was never
    // touched: the closed answer keeps its update at its creation.
    let untouched = |no: u64, open: bool| {
        let mut v: serde_json::Value =
            serde_json::from_slice(&issue_body(no, open)).expect("the body reads");
        v["updated_at"] = serde_json::json!("2026-11-20T09:00:00Z");
        v.to_string().into_bytes()
    };
    let (got, _) = through(
        trio(
            7,
            untouched(7, false),
            closers_doc(7, vec![closer21.clone()]),
        ),
        || Board::default().work_item(number(), closers_ask()),
    );
    let got = got.expect("the closed ticket answers whole");
    assert_eq!(numbers_of(&got.changes.items), vec!["21"]);
    // Past the first page of any queue, from its own documents alone.
    let (got, asked) = through(
        trio(
            999,
            untouched(999, true),
            events_last(999, vec![], false, None),
        ),
        || Board::default().work_item(nine_nine_nine(), history_ask()),
    );
    let got = got.expect("a ticket of no first page answers whole");
    assert_eq!(got.ticket.digest.title, "Blueprint 999");
    assert!(
        asked
            .iter()
            .filter(|request| request.path == "/graphql")
            .all(|request| {
                let (operation, _) = question_of(request);
                operation != "OpenWork" && operation != "OpenWorkEvents"
            }),
        "the queue is never hunted"
    );
    // The closers document holding no slot of the number fails the
    // read, recorded once.
    let handle = Board::default();
    let (got, _) = through(
        trio(7, issue.clone(), closers_doc(8, vec![closer21])),
        || handle.work_item(number(), closers_ask()),
    );
    let got = got.expect_err("no slot of the number stands in the document");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
    // A key that is no number is refused before the ticket is asked.
    let handle = Board::default();
    let (got, asked) = through(Vec::new(), || {
        handle.work_item(wit_site::TicketKey::Key("ABC-1".to_string()), history_ask())
    });
    refused(&got.expect_err("a key that is no number cannot be asked by number"));
    assert!(
        asked.is_empty(),
        "nothing is asked of a key that is no number"
    );
    assert!(
        tallied_unsupported(&Board::take_reports(&handle)),
        "the refusal of a key that is no number is recorded once on the tally"
    );
}

/// The plain queue nodes of a composed page, numbered from `from`.
fn queue_nodes(from: u64, count: u64) -> Vec<serde_json::Value> {
    (from..from + count)
        .map(|no| queue_node(no, no_labels(), no_events(), no_closers(), None, None))
        .collect()
}

/// A queue node of a ticket carrying the law's mark, with the events
/// page the law hands it.
fn carrying(label: &str, no: u64, events: Vec<serde_json::Value>) -> serde_json::Value {
    queue_node(
        no,
        labels_of(&[(label, "L1")]),
        events_of(events),
        no_closers(),
        None,
        None,
    )
}

/// One label event of the law's own mark, an addition or its removal.
fn at(label: &str, at: &str, removal: bool) -> serde_json::Value {
    marked(label, "L1", at, removal)
}

/// One label event of the named mark, an addition or its removal.
fn marked(name: &str, id: &str, at: &str, removal: bool) -> serde_json::Value {
    serde_json::json!({
        "__typename": if removal { "UnlabeledEvent" } else { "LabeledEvent" },
        "createdAt": at,
        "actor": {"__typename": "User", "login": "dave", "databaseId": 104},
        "label": {"id": id, "name": name},
    })
}

/// The queue ask that reads each ticket's whole history window.
fn history_ask() -> wit_site::BoardAsk {
    wit_site::BoardAsk {
        history: Some(wit_site::Window::Whole(10)),
        ..board_ask(any_filter())
    }
}

/// The site's answer carrying one composed page's body.
fn reply(body: Vec<u8>) -> Result<Answer, Error> {
    answered(200, &[], &body)
}

/// A count that moves between pages fails the walk, and the read asks
/// its pages once more; a count that moves a second time, in that
/// second walk, is `Unread(Inconsistent)`, recorded once.
#[test]
fn a_count_that_moves_between_pages_is_asked_once_more_and_a_second_move_fails() {
    let front = || reply(queue_marked(&queue_nodes(1, 25), 30, true, Some("c1")));
    let back = |total| reply(queue_marked(&queue_nodes(26, 5), total, false, None));
    let (got, asked) = through(vec![front(), back(31), front(), back(30)], || {
        Board::default().open_work(board_ask(any_filter()), 50)
    });
    let got = got.expect("the pages asked once more answer the same queue");
    assert_eq!(asked.len(), 4, "the whole list is asked once more");
    assert_eq!(got.items.len(), 30, "the second walk's items answer");
    let handle = Board::default();
    let (got, _) = through(vec![front(), back(31), front(), back(31)], || {
        handle.open_work(board_ask(any_filter()), 50)
    });
    let got = got.expect_err("a count that moves again is no answer");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    let rows = Board::take_reports(&handle);
    assert_eq!(rows.len(), 1, "the failed walk is recorded once");
    assert!(unread_as(&rows[0].outcome, Unread::Inconsistent));
}

/// The first page of an unfiltered ask that says more tickets than the
/// bound fails the whole read `Unread(Cut)`, no further page asked.
#[test]
fn a_queue_past_the_bound_of_an_unfiltered_ask_is_cut_before_any_item() {
    let handle = Board::default();
    let (got, asked) = through(
        vec![reply(queue_marked(
            &queue_nodes(1, 25),
            51,
            true,
            Some("c1"),
        ))],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("more tickets than the bound of the whole list");
    assert!(unread_as(&got, Unread::Cut), "{got:?}");
    assert_eq!(asked.len(), 1, "no further page is asked");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// A number the walk reads twice is `Unread(Inconsistent)`, pages
/// whole or not.
#[test]
fn a_number_named_twice_in_the_walk_is_inconsistent() {
    let node = queue_node(7, no_labels(), no_events(), no_closers(), None, None);
    let handle = Board::default();
    let (got, asked) = through(
        vec![reply(queue_marked(&[node.clone(), node], 2, false, None))],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("the same number twice on the walk");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(asked.len(), 1);
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// A mark the walk reads twice turns the same page again:
/// `Unread(Inconsistent)`.
#[test]
fn a_mark_named_twice_in_the_walk_is_inconsistent() {
    let handle = Board::default();
    let (got, asked) = through(
        vec![
            reply(queue_marked(&queue_nodes(1, 2), 2, true, Some("c1"))),
            reply(queue_marked(&[], 2, true, Some("c1"))),
        ],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("the same mark twice on the walk");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(asked.len(), 2);
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// A queue still saying more at the cap of eighty pages is
/// `Unread(Cut)`, never a part handed over as the whole.
#[test]
fn the_walk_stops_cut_at_the_eightieth_page() {
    let pages = (0..80u64)
        .map(|i| {
            reply(queue_marked(
                &queue_nodes(i * 25 + 1, 25),
                2_100,
                true,
                Some(format!("c{i}").as_str()),
            ))
        })
        .collect();
    let handle = Board::default();
    let (got, asked) = through(pages, || handle.open_work(board_ask(any_filter()), 3_000));
    let got = got.expect_err("a queue still running at the cap");
    assert!(unread_as(&got, Unread::Cut), "{got:?}");
    assert_eq!(
        asked.len(),
        80,
        "the cap stops the walk, the host never does"
    );
}

/// The events connection of a busy ticket under the site's own count:
/// the page's word on earlier events and the mark to read back from
/// beside a count no one page holds.
fn events_counted(
    nodes: Vec<serde_json::Value>,
    total: u64,
    earlier: bool,
    start: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "totalCount": total,
        "pageInfo": {"hasPreviousPage": earlier, "startCursor": start},
        "nodes": nodes,
    })
}

/// A queue node of a ticket carrying the law's mark, with the events
/// window the law hands it whole.
fn carrying_window(label: &str, no: u64, events: serde_json::Value) -> serde_json::Value {
    queue_node(
        no,
        labels_of(&[(label, "L1")]),
        events,
        no_closers(),
        None,
        None,
    )
}

/// The errors of a walked page answer, composed beside its data.
fn queue_errors(
    nodes: &[serde_json::Value],
    total: u64,
    errors: Vec<serde_json::Value>,
) -> Vec<u8> {
    serde_json::json!({
        "data": {
            "repository": {
                "databaseId": 7001,
                "issues": {
                    "totalCount": total,
                    "pageInfo": {"hasNextPage": false, "endCursor": null},
                    "nodes": nodes,
                },
            },
        },
        "errors": errors,
    })
    .to_string()
    .into_bytes()
}

/// One error of the site, with the path it names.
fn site_error(path: serde_json::Value, kind: &str) -> serde_json::Value {
    serde_json::json!({"message": "the site says no", "path": path, "type": kind})
}

/// The world's word for one outcome, for a comparison the ports'
/// answer types do not carry.
fn outcome_word(outcome: Outcome) -> String {
    word(&crate::bindings::outcome_to_world(outcome))
}

/// An error lying under one issue of the walked page fails that item
/// alone with the word the error gives, forbidden where it says
/// FORBIDDEN and inconsistent else: the other items read whole from
/// the same answer and the poll of the project lives.
#[test]
fn an_error_under_one_issue_of_the_page_fails_that_item_alone_and_the_poll_lives() {
    let one = queue_node(1, no_labels(), no_events(), no_closers(), None, None);
    let two = queue_node(2, no_labels(), no_events(), no_closers(), None, None);
    let three = queue_node(3, no_labels(), no_events(), no_closers(), None, None);
    let body = queue_errors(
        &[one, two, three],
        3,
        vec![
            site_error(
                serde_json::json!(["repository", "issues", "nodes", 0, "title"]),
                "FORBIDDEN",
            ),
            site_error(
                serde_json::json!(["repository", "issues", "nodes", 1]),
                "OOPS",
            ),
        ],
    );
    let (got, asked) = through(vec![reply(body)], || {
        Board::default().open_work(board_ask(any_filter()), 50)
    });
    let got = got.expect("one error under one issue fails that item alone");
    assert_eq!(asked.len(), 1, "the page answers from the one answer");
    assert_eq!(
        word(
            got.items[0]
                .1
                .as_ref()
                .expect_err("the refused issue alone")
        ),
        outcome_word(Outcome::Forbidden),
        "the error said FORBIDDEN: the item keeps that word"
    );
    let second = got.items[1]
        .1
        .as_ref()
        .expect_err("the unreadable issue alone");
    assert!(unread_as(second, Unread::Inconsistent), "{second:?}");
    assert!(got.items[2].1.is_ok(), "the rest of the page answers whole");
}

/// An error outside the issue nodes fails the read whole, as `data`
/// refuses it today; an error naming a place the answer does not give
/// fails it whole for the inconsistent word, the item it names having
/// no number to answer with.
#[test]
fn an_error_outside_the_issue_nodes_fails_the_walk_whole() {
    let one = queue_node(1, no_labels(), no_events(), no_closers(), None, None);
    let handle = Board::default();
    let (got, _) = through(
        vec![reply(queue_errors(
            std::slice::from_ref(&one),
            1,
            vec![site_error(
                serde_json::json!(["repository", "issues", "totalCount"]),
                "OOPS",
            )],
        ))],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("an error outside the issue nodes is no answer");
    assert!(unread_as(&got, Unread::Malformed), "{got:?}");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
    let handle = Board::default();
    let (got, _) = through(
        vec![reply(queue_errors(
            &[one],
            1,
            vec![site_error(
                serde_json::json!(["repository", "issues", "nodes", 7]),
                "OOPS",
            )],
        ))],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("a place the answer does not give adds up to nothing");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// An error whose place the read cannot name fails the read whole, as
/// `data` refuses it today, and null data beside its errors fails the
/// read whole whatever the errors say, as the site's refusal of the
/// question, of the type it does not know: the read fails, recorded
/// once.
#[test]
fn an_error_naming_no_place_the_read_can_name_fails_the_walk_whole() {
    let one = queue_node(1, no_labels(), no_events(), no_closers(), None, None);
    let handle = Board::default();
    let (got, _) = through(
        vec![reply(queue_errors(
            &[one],
            1,
            vec![serde_json::json!({"message": "the site says no"})],
        ))],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("an error whose place the read cannot name is no answer");
    assert!(unread_as(&got, Unread::Malformed), "{got:?}");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
    let handle = Board::default();
    let (got, asked) = through(
        vec![reply(
            br#"{"data": null, "errors": [{"message": "no", "path": ["repository","issues","nodes",0], "type": "OOPS"}]}"#
                .to_vec(),
        )],
        || handle.open_work(board_ask(any_filter()), 50),
    );
    let got = got.expect_err("null data is no answer whatever the errors say");
    assert_eq!(
        word(&got),
        outcome_word(Outcome::Refused(Refusal::Unknown)),
        "{got:?}"
    );
    assert_eq!(asked.len(), 1, "the answer is refused after the one ask");
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// The open work's queue page answered `body` once: the world's
/// outcome as one word, the lines the log was told, the asks, and the
/// rows the handle recorded.
fn open_work_answered(body: &[u8]) -> (String, Vec<String>, usize, usize) {
    let _ = crate::wit_shell::told_lines();
    let handle = Board::default();
    let (got, asked) = through(vec![reply(body.to_vec())], || {
        handle.open_work(board_ask(any_filter()), 50)
    });
    let got = word(&got.expect_err("no value"));
    let rows = Board::take_reports(&handle).len();
    (got, crate::wit_shell::told_lines(), asked.len(), rows)
}

/// A page past the site's `first` limit, GitHub's EXCESSIVE_PAGINATION
/// with no data, on the open work's queue page is the read refused as
/// invalid, never read as an answer that does not parse: asked once,
/// the type told once beside the operation, recorded once.
#[test]
fn an_excessive_pagination_queue_page_is_refused_invalid() {
    let (got, told, asked, rows) =
        open_work_answered(super::handle::refused_answers::EXCESSIVE_PAGINATION);
    assert_eq!(got, outcome_word(Outcome::Refused(Refusal::Invalid)));
    assert_eq!(told, ["OpenWork refused by GitHub: EXCESSIVE_PAGINATION"]);
    assert_eq!((asked, rows), (1, 1), "asked once, recorded once");
}

/// A type this copy does not know on the queue page is a refusal it
/// does not know, its plain word told.
#[test]
fn an_unknown_type_on_the_queue_page_is_an_unknown_refusal() {
    let (got, told, asked, rows) = open_work_answered(super::handle::refused_answers::UNKNOWN_KIND);
    assert_eq!(got, outcome_word(Outcome::Refused(Refusal::Unknown)));
    assert_eq!(told, ["OpenWork refused by GitHub: UNKNOWN_KIND"]);
    assert_eq!((asked, rows), (1, 1), "asked once, recorded once");
}

/// A type that is no plain word on the queue page is a refusal of no
/// named type, and nothing of the error reaches the log.
#[test]
fn a_type_that_is_no_plain_word_on_the_queue_page_is_unnamed() {
    let (got, told, _, _) = open_work_answered(super::handle::refused_answers::NO_PLAIN_TYPE);
    assert_eq!(got, outcome_word(Outcome::Refused(Refusal::Unknown)));
    assert_eq!(
        told,
        ["OpenWork refused by GitHub: an error of no named type"]
    );
}

/// The busy ticket reads its own events document back under the marks
/// it gives, page after page under the marks the pages answer, and
/// the vouched ticket answers whole while its page-mate answers too:
/// the queue page is asked once and never again by the walk.
#[test]
fn a_busy_ticket_whose_apart_walkback_vouches_the_marks_reads_whole() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-02T00:00:00Z", true)],
                true,
                Some("c_back"),
            )),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-03T00:00:00Z", false)],
                false,
                None,
            )),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("the walkback vouches the marks, the ticket reads whole");
    let work = got.items[0]
        .1
        .as_ref()
        .expect("the busy ticket answers whole at last");
    assert_eq!(work.ticket.history.items.len(), 2, "both pages of the walk");
    assert!(
        !work.ticket.history.more,
        "the walk reached the history's end"
    );
    assert!(got.items[1].1.is_ok(), "the page-mate always answers");
    assert_eq!(asked.len(), 3, "the document, walked back over two pages");
    assert_eq!(operation_of(&asked[1]), "IssueEventsLast");
    assert_eq!(
        question_of(&asked[2]).1["cursor"],
        "c_back",
        "the mark hands on"
    );
    assert_eq!(operation_of(&asked[0]), "OpenWorkEvents");
}

/// No room left for the walk answers the busy ticket `Unread(Cut)`
/// alone: its walk starts only where all its pages, by the page's own
/// count of the events, fit what the call has left, and no ask of the
/// ticket's document goes out. Its page-mates answer, and so does the
/// queue's next page.
#[test]
fn a_busy_ticket_with_no_room_left_for_its_walkback_is_cut_alone_while_its_page_mates_answer() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying_window(
        label,
        7,
        events_counted(
            vec![at(label, "2026-01-01T00:00:00Z", true)],
            9_801,
            true,
            Some("c_back"),
        ),
    );
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let next = queue_node(9, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_marked(&[busy, mate], 3, true, Some("c1"))),
            reply(queue_marked(&[next], 3, false, None)),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("the unplanned walk cuts the busy ticket alone");
    let busy = got.items[0].1.as_ref().expect_err("no room for the walk");
    assert!(unread_as(busy, Unread::Cut), "{busy:?}");
    assert!(got.items[1].1.is_ok(), "the page-mate answers");
    assert!(got.items[2].1.is_ok(), "the next page answers");
    assert_eq!(
        asked.len(),
        2,
        "no page of the document is asked without room"
    );
}

/// A busy ticket walked to the end of its own document without the
/// marks ever standing vouched is `Unread(Inconsistent)` alone: the
/// document said nothing stood further back and still did not add up.
/// Its page-mates answer.
#[test]
fn a_busy_ticket_walked_to_the_end_without_vouches_is_inconsistent_alone() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-04T00:00:00Z", true)]);
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-04T00:00:00Z", true)],
                true,
                Some("c_back"),
            )),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-01T00:00:00Z", true)],
                false,
                None,
            )),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("the walked-to-end ticket is unread alone");
    let busy = got.items[0]
        .1
        .as_ref()
        .expect_err("nothing further stood back and the marks never vouched");
    assert!(unread_as(busy, Unread::Inconsistent), "{busy:?}");
    assert!(got.items[1].1.is_ok(), "the page-mate answers whole");
    assert_eq!(asked.len(), 3, "the walk read to the end");
}

/// No busy history read ever asks the queue page again: whatever the
/// ticket's own document answers, the only queue ask of the call is
/// the walked page itself, and every further request names the
/// ticket's own events document.
#[test]
fn a_busy_history_read_never_asks_the_queue_page_again() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-04T00:00:00Z", true)]);
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            reply(events_last(7, vec![], true, Some("c_back"))),
            reply(events_last(7, vec![], false, None)),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let _ = got.expect("the page and the walk answer");
    let operations: Vec<String> = asked.iter().map(operation_of).collect();
    assert_eq!(
        operations,
        vec!["OpenWorkEvents", "IssueEventsLast", "IssueEventsLast"],
        "the queue page is asked once and never again by the apart read"
    );
}

/// The dispatcher's ask, the marked and unmarked windows whole and the
/// retitled window its newest alone, reads a busy ticket to the END
/// of its own document: the newest page already vouches the carried
/// marks and two hundred fifty events stand over three pages, and the
/// ticket comes back whole with every one of them, never Cut, the
/// queue page asked once and never again by the walk.
#[test]
fn the_whole_ask_of_the_queue_reads_the_busy_ticket_to_its_end() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let page = |first: u64, count: u64, earlier: bool, start: Option<&str>| {
        reply(events_last(
            7,
            (0..count)
                .map(|i| {
                    let at = first + i;
                    marked(
                        label,
                        "L1",
                        &format!("2026-01-01T{:02}:{:02}:00Z", at / 60, at % 60),
                        false,
                    )
                })
                .collect(),
            earlier,
            start,
        ))
    };
    let (got, asked) = through(
        vec![
            reply(queue_body(std::slice::from_ref(&busy), 1, false)),
            page(0, 100, true, Some("c2")),
            page(100, 75, true, Some("c1")),
            page(175, 75, false, None),
        ],
        || {
            Board::default().open_work(
                wit_site::BoardAsk {
                    history_by_kind: vec![
                        (wit_site::HappenedKind::Marked, wit_site::Window::Whole(300)),
                        (
                            wit_site::HappenedKind::Unmarked,
                            wit_site::Window::Whole(300),
                        ),
                        (wit_site::HappenedKind::Retitled, wit_site::Window::Last(1)),
                    ],
                    ..board_ask(any_filter())
                },
                50,
            )
        },
    );
    let got = got.expect("the whole ask reads the busy ticket, not a cut");
    let work = got.items[0]
        .1
        .as_ref()
        .expect("the busy ticket answers whole at the end of its document");
    assert_eq!(
        work.ticket.history.items.len(),
        250,
        "every event of the three pages"
    );
    assert!(
        !work.ticket.history.more,
        "the walk reached the history's end, nothing more stands"
    );
    let operations: Vec<String> = asked.iter().map(operation_of).collect();
    assert_eq!(
        operations,
        vec![
            "OpenWorkEvents",
            "IssueEventsLast",
            "IssueEventsLast",
            "IssueEventsLast"
        ],
        "the queue page once, the document walked to its end"
    );
}

/// The same fixture under windows that are all last ones, sized so the
/// first page already vouches the marks and holds each asked kind's
/// newest: the document is asked once and the walk stops there.
#[test]
fn last_windows_stop_the_walk_where_the_marks_vouch_and_their_counts_stand_gathered() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let page = |first: u64, count: u64, earlier: bool, start: Option<&str>| {
        reply(events_last(
            7,
            (0..count)
                .map(|i| {
                    let at = first + i;
                    marked(
                        label,
                        "L1",
                        &format!("2026-01-01T{:02}:{:02}:00Z", at / 60, at % 60),
                        false,
                    )
                })
                .collect(),
            earlier,
            start,
        ))
    };
    let (got, asked) = through(
        vec![
            reply(queue_body(std::slice::from_ref(&busy), 1, false)),
            page(0, 100, true, Some("c2")),
            page(100, 75, true, Some("c1")),
            page(175, 75, false, None),
        ],
        || {
            Board::default().open_work(
                wit_site::BoardAsk {
                    history_by_kind: vec![(
                        wit_site::HappenedKind::Marked,
                        wit_site::Window::Last(100),
                    )],
                    ..board_ask(any_filter())
                },
                50,
            )
        },
    );
    let got = got.expect("the last windows answer from the vouched first page");
    let work = got.items[0]
        .1
        .as_ref()
        .expect("the busy ticket answers whole from the first page");
    assert_eq!(
        work.ticket.history.items.len(),
        100,
        "the newest page, each kind holding its window"
    );
    let documents = asked
        .iter()
        .filter(|request| operation_of(request) == "IssueEventsLast")
        .count();
    assert_eq!(
        documents, 1,
        "the vouch stands and every window has its newest: no further page is asked"
    );
}

/// The apart history question leaves carrying the number the component
/// holds, on the work item's apart read and on every page of the busy
/// ticket's walkback alike, the cursor handed on from page to page;
/// and the committed route table hands that number to the component,
/// type number and source adapter, as the files pages have it. A read
/// whose request leaves without the number, or a route that hands it
/// from the argument, falls this law by name.
#[test]
fn the_apart_history_leaves_carrying_the_number_the_component_holds() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let (got, asked) = through(
        vec![
            reply(issue),
            reply(beside_of(7)),
            reply(events_last(
                7,
                vec![
                    marked("tehas:ready", "LA_7", "2026-01-03T00:00:00Z", false),
                    retitled("a", "b", "2026-01-04T00:00:00Z"),
                ],
                false,
                None,
            )),
        ],
        || Board::default().work_item(wit_site::TicketKey::Number("7".to_string()), history_ask()),
    );
    let _ = got.expect("the apart read answers from the ticket's own document");
    let (operation, variables) = question_of(&asked[2]);
    assert_eq!(operation, "IssueEventsLast");
    assert_eq!(
        variables,
        words(&[("number", "7")]),
        "the apart question carries the number the component holds"
    );
    let busy = carrying(label, 7, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let (got, asked) = through(
        vec![
            reply(queue_body(std::slice::from_ref(&busy), 1, false)),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-02T00:00:00Z", true)],
                true,
                Some("c_back"),
            )),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-03T00:00:00Z", false)],
                false,
                None,
            )),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let _ = got.expect("the walkback answers the busy ticket");
    let (_, first) = question_of(&asked[1]);
    assert_eq!(first["number"], "7", "the first page carries the number");
    let (_, second) = question_of(&asked[2]);
    assert_eq!(second["number"], "7", "every page of the walk carries it");
    assert_eq!(
        second["cursor"], "c_back",
        "and the cursor hands on from page to page"
    );
    let table = crate::routes::load(include_str!("../../routes.json"))
        .expect("the committed route table reads");
    let route = table.route("IssueEventsLast").expect("the route stands");
    let number = route
        .variables
        .iter()
        .find(|variable| variable.name == "number")
        .expect("the route names its number");
    assert_eq!(number.ty, "number", "the number keeps its type");
    assert_eq!(
        number.source, "adapter",
        "the route hands the number to the component, never from the argument"
    );
}

/// A filtered ask walks the whole list to its end however long, the
/// filter's keeps held to the bound as the answer stands.
#[test]
fn a_filtered_ask_walks_the_whole_list_and_answers_the_marks_it_narrows_to() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let pages: Vec<_> = (0..12u64)
        .map(|i| {
            let mut nodes = queue_nodes(i * 25 + 1, 25);
            if i % 4 == 3 {
                nodes[24] = carrying(label, i * 25 + 25, Vec::new());
            }
            reply(queue_marked(
                &nodes,
                300,
                i < 11,
                Some(format!("c{i}").as_str()),
            ))
        })
        .collect();
    let (got, asked) = through(pages, || {
        Board::default().open_work(
            board_ask(filter_of(
                None,
                vec![wit_site::Mark::Epic],
                Vec::new(),
                None,
                None,
            )),
            200,
        )
    });
    let got = got.expect("the marked three of three hundred, past their bound of the project");
    assert_eq!(asked.len(), 12, "the whole list is walked to its end");
    assert_eq!(
        keys_of(&got.items),
        vec!["100", "200", "300"],
        "the three that carry"
    );
}

/// A second walk starts only where all its pages fit what the read has
/// left: sixty pages and a moving count leave no fit, `Unread(
/// Inconsistent)` at once, asking nothing further.
#[test]
fn sixty_pages_and_a_moving_count_leave_no_room_for_the_second_walk() {
    let pages: Vec<_> = (0..60u64)
        .map(|i| {
            reply(queue_marked(
                &queue_nodes(i * 25 + 1, 25),
                1_526,
                true,
                Some(format!("c{i}").as_str()),
            ))
        })
        .collect();
    let handle = Board::default();
    let (got, asked) = through(
        pages
            .into_iter()
            .chain(std::iter::once(reply(queue_marked(
                &[],
                1_527,
                false,
                None,
            ))))
            .collect(),
        || handle.open_work(board_ask(any_filter()), 3_000),
    );
    let got = got.expect_err("the second walk would run past the call's hundred");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(
        asked.len(),
        61,
        "the second walk does not start: nothing further is asked"
    );
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// `board.closed_work` and `board.target_work` keep the closers twin's
/// word: an ask of the third state word, a window of a kept state that
/// is no last one, and a window past the ten the twin asks are beyond
/// what it expresses, refused before any request.
#[test]
fn the_lists_refuse_closers_no_answer_of_the_twin_can_keep() {
    for (name, states, whole, n) in [
        ("closed whole", world::ChangeStates::Closed, true, 10u32),
        ("closed last", world::ChangeStates::Closed, false, 2),
        ("open last eleven", world::ChangeStates::Open, false, 11),
        ("merged last eleven", world::ChangeStates::Merged, false, 11),
        ("open whole", world::ChangeStates::Open, true, 10),
        ("merged whole", world::ChangeStates::Merged, true, 10),
    ] {
        let handle = Board::default();
        let (got, asked) = through(Vec::new(), || {
            handle.closed_work(closers_board_ask(states, whole, n), 0, 5)
        });
        refused_before_request(&handle, got, &asked, name);
        let handle = Board::default();
        let (got, asked) = through(Vec::new(), || {
            handle.target_work(closers_board_ask(states, whole, n), "3".to_string(), 5)
        });
        refused_before_request(&handle, got, &asked, name);
    }
}

/// The refusal the guard owes an ask beyond the twin: refused, tallied once, nothing asked.
fn refused_before_request<T: std::fmt::Debug>(
    handle: &Board,
    got: Result<T, wit_site::Outcome>,
    asked: &[Outbound],
    name: &str,
) {
    refused(&got.expect_err(name));
    assert!(asked.is_empty(), "{name} closers asked a request");
    assert!(tallied_unsupported(&Board::take_reports(handle)), "{name}");
}

// ------------------------------------------- the closers twin's states
// The twin answers the closers of every state; the ask's state word
// says which the board keeps, and the rows are composed in the twin's
// own shape, as no recording holds a filtered ask.

/// The one twin question the read asked: `name`, with these words.
fn twin_question(asked: &[Outbound], name: &str, pairs: &[(&str, &str)]) {
    assert_eq!(question_of(&asked[0]), (name.to_string(), words(pairs)));
}

/// The closed list's twin asks the twin at the component's own stamp.
const CLOSED_STAMP: [(&str, &str); 1] = [("since", "2026-12-01T00:00:00Z")];

/// A list ask of the cut of no note keeping `n` closers of the changes
/// that closed each ticket, the window whole or last as `whole` says.
fn closers_board_ask(states: world::ChangeStates, whole: bool, n: u32) -> wit_site::BoardAsk {
    let window = if whole {
        wit_site::Window::Whole(n)
    } else {
        wit_site::Window::Last(n)
    };
    wit_site::BoardAsk {
        changes: Some((states, window)),
        ..board_ask(any_filter())
    }
}

/// One closer node of the twin documents, on this project's board,
/// ended at `at` when the state names an end, none for the read's time.
fn twin_closer(number: u64, state: &str, at: Option<&str>) -> serde_json::Value {
    let mut node = closer(number, state, 12);
    node["baseRepository"] = node["repository"].clone();
    if state == "MERGED" {
        node["mergedAt"] = serde_json::json!(at.unwrap_or("2026-11-20T10:30:00Z"));
    }
    if state == "CLOSED" {
        node["closedAt"] = serde_json::json!(at.unwrap_or("2026-11-20T10:00:00Z"));
    }
    node
}

/// One row of the twin documents: a ticket in the site's state word,
/// closed at a time the closed list keeps, with closers
/// `(number, site word, end time or none)`.
fn twin_row(number: u64, state: &str, closers: &[(u64, &str, Option<&str>)]) -> serde_json::Value {
    let mut row = queue_node(number, no_labels(), no_events(), no_closers(), None, None);
    row["state"] = serde_json::json!(state);
    if state != "OPEN" {
        row["stateReason"] = serde_json::json!("COMPLETED");
        row["closedAt"] = serde_json::json!("2026-12-02T00:00:00Z");
    }
    let nodes: Vec<_> = closers
        .iter()
        .map(|(no, word, at)| twin_closer(*no, word, *at))
        .collect();
    row["closers"] = serde_json::json!({"totalCount": nodes.len(), "nodes": nodes});
    row
}

/// The numbers of an item's closers, in the answer's order.
fn closer_no(work: &wit_site::WorkItem) -> Vec<&str> {
    work.changes.items.iter().map(|c| c.no.as_str()).collect()
}

/// The achievements read's own ask of the closed list: the cut of no
/// note, keeping the last two merged changes of each ticket. More merged
/// closers than the window takes is no fault: the two NEWEST by their
/// merge times answer, `more` told for the one that fell out, and here
/// the numbers stand the other way round than their times, so the newest
/// are not the last the site gave; of one second, the higher number
/// stands first. A page past its ten cuts its ticket alone.
#[test]
fn the_closed_list_answers_the_newest_merged_closers_and_cuts_only_the_page_past_its_ten() {
    let four: Vec<_> = (30..34)
        .zip(["MERGED", "MERGED", "OPEN", "CLOSED"])
        .map(|(no, w)| (no, w, None))
        .collect();
    let kept = twin_row(11, "CLOSED", &four);
    let three = [
        (40, "MERGED", Some("2026-11-20T12:00:00Z")),
        (41, "MERGED", Some("2026-11-20T11:00:00Z")),
        (42, "MERGED", Some("2026-11-20T10:00:00Z")),
    ];
    let past = twin_row(12, "CLOSED", &three);
    let many: Vec<_> = (50..60).map(|no| (no, "OPEN", None)).collect();
    let mut cut = twin_row(13, "CLOSED", &many);
    cut["closers"]["totalCount"] = serde_json::json!(11);
    let ask = closers_board_ask(world::ChangeStates::Merged, false, 2);
    let (got, asked) = through(
        vec![reply(queue_body(&[kept, past, cut], 3, false))],
        || Board::default().closed_work(ask, 1_796_083_200, 5),
    );
    assert_eq!(asked.len(), 1, "the twin, once");
    twin_question(&asked, "BoardClosedClosers", &CLOSED_STAMP);
    let got = got.expect("the page answers around its words");
    assert_eq!(keys_of(&got), ["11", "12", "13"]);
    let work = got[0].1.as_ref().expect("the ticket within its window");
    assert_eq!(closer_no(work), ["31", "30"], "higher first");
    assert!(!work.changes.more, "the dropped states tell nothing");
    let one = match &work.changes.items[0].state {
        world::ChangeState::Merged(one) => Some(one),
        _ => None,
    }
    .expect("the kept closer is a merged one");
    assert_eq!(one.at, 1_795_170_600, "the merge time, read");
    let work = got[1].1.as_ref().expect("more merged than the window");
    assert_eq!(closer_no(work), ["40", "41"], "the two newest");
    assert!(work.changes.more, "the ended one that fell out is told");
    let cut = outcome_word(Outcome::Unread(Unread::Cut));
    assert_eq!(word(got[2].1.as_ref().expect_err("page past ten")), cut);
}

/// The members read's own ask of the target list: the cut of no note,
/// keeping the last five open changes of each ticket, the milestone the
/// host fills. The read keeps the open closer alone, on the one request
/// that names no word but the operation.
#[test]
fn the_target_list_answers_the_open_closers_of_a_members_ask() {
    let kinds: Vec<_> = (20..23)
        .zip(["CLOSED", "OPEN", "MERGED"])
        .map(|(no, w)| (no, w, None))
        .collect();
    let row = twin_row(3, "OPEN", &kinds);
    let ask = closers_board_ask(world::ChangeStates::Open, false, 5);
    let (got, asked) = through(vec![reply(queue_body(&[row], 1, false))], || {
        Board::default().target_work(ask, "3".to_string(), 5)
    });
    assert_eq!(asked.len(), 1, "the twin, once");
    twin_question(&asked, "BoardTargetClosers", &[]);
    let got = got.expect("the open closers of the twin");
    let work = got[0].1.as_ref().expect("the item whole");
    assert_eq!(closer_no(work), ["21"], "the open closer alone");
    assert!(!work.changes.more);
}

/// More open closers of a ticket than the last window takes is that
/// ticket's own `Unread(Cut)`, alone: the open ones are never dropped
/// from the window's front, so six open closers under a window of five
/// fail that ticket, its neighbour answering whole.
#[test]
fn six_open_closers_cut_their_own_ticket_alone_while_the_neighbour_answers() {
    let over: Vec<_> = (50..56).map(|no| (no, "OPEN", None)).collect();
    let many = twin_row(3, "OPEN", &over);
    let few = twin_row(4, "OPEN", &[(60, "OPEN", None), (61, "OPEN", None)]);
    let ask = closers_board_ask(world::ChangeStates::Open, false, 5);
    let (got, asked) = through(vec![reply(queue_body(&[many, few], 2, false))], || {
        Board::default().target_work(ask, "3".to_string(), 5)
    });
    assert_eq!(asked.len(), 1, "the twin, once");
    twin_question(&asked, "BoardTargetClosers", &[]);
    let got = got.expect("the page answers around its cut ticket");
    assert_eq!(keys_of(&got), ["3", "4"]);
    let cut = outcome_word(Outcome::Unread(Unread::Cut));
    let over = got[0].1.as_ref().expect_err("six open over five");
    assert_eq!(word(over), cut);
    let work = got[1].1.as_ref().expect("the neighbour answers");
    assert_eq!(closer_no(work), ["60", "61"], "the site's order");
    assert!(!work.changes.more, "the window held all the page told");
}

/// The whole ask answers its closers in the ports' order too: the open
/// ones first, in the order the read gave them, then the ended ones
/// newest first by the time each ended and, of one second, the higher
/// number. A kept list past the bound is that ticket's Cut, alone.
#[test]
fn the_whole_ask_orders_the_closers_open_first_and_the_ended_newest() {
    let ordered_items = [
        (30, "OPEN", None),
        (31, "OPEN", None),
        (99, "MERGED", Some("2026-11-20T12:00:00Z")),
        (100, "MERGED", Some("2026-11-20T12:00:00Z")),
        (23, "CLOSED", Some("2026-11-20T10:00:00Z")),
    ];
    let ordered = twin_row(12, "CLOSED", &ordered_items);
    let ask = closers_board_ask(world::ChangeStates::All, true, 5);
    let (got, asked) = through(vec![reply(queue_body(&[ordered], 1, false))], || {
        Board::default().closed_work(ask, 1_796_083_200, 5)
    });
    assert_eq!(asked.len(), 1, "the twin, once");
    let got = got.expect("the whole ask answers its closers in order");
    let work = got[0].1.as_ref().expect("the item whole");
    assert_eq!(closer_no(work), ["30", "31", "100", "99", "23"]);
    assert!(!work.changes.more, "the twin vouched its page whole");
    let within = twin_row(11, "CLOSED", &[(50, "OPEN", None)]);
    let over: Vec<_> = (40..44).map(|no| (no, "OPEN", None)).collect();
    let past = twin_row(13, "CLOSED", &over);
    let ask = closers_board_ask(world::ChangeStates::All, true, 3);
    let (got, _) = through(vec![reply(queue_body(&[within, past], 2, false))], || {
        Board::default().closed_work(ask, 1_796_083_200, 5)
    });
    let got = got.expect("the list answers around its cut ticket");
    let work = got[0].1.as_ref().expect("the ticket within its bound");
    assert_eq!(closer_no(work), ["50"], "the open closer answers");
    let cut = outcome_word(Outcome::Unread(Unread::Cut));
    assert_eq!(word(got[1].1.as_ref().expect_err("past the bound")), cut);
}

/// The unfiltered road stands unchanged: the whole window reads the
/// twin as today's laws hold it, every closer of every state kept by
/// number, whole, on the one request the filtered asks speak.
#[test]
fn the_whole_window_still_reads_every_state_of_the_twin() {
    let three: Vec<_> = (21..24)
        .zip(["OPEN", "MERGED", "CLOSED"])
        .map(|(no, w)| (no, w, None))
        .collect();
    let row = twin_row(12, "CLOSED", &three);
    let ask = closers_board_ask(world::ChangeStates::All, true, 10);
    let (got, asked) = through(vec![reply(queue_body(&[row], 1, false))], || {
        Board::default().closed_work(ask, 1_796_083_200, 5)
    });
    assert_eq!(asked.len(), 1, "the twin, once");
    twin_question(&asked, "BoardClosedClosers", &CLOSED_STAMP);
    let got = got.expect("every state of the twin");
    let work = got[0].1.as_ref().expect("the item whole");
    assert_eq!(closer_no(work), ["21", "22", "23"], "all, whole");
    assert!(!work.changes.more);
}

/// The window rule of the one ticket's closers, on the digest values the
/// twin reader gives: an old open change and three ended ones answer the
/// FIRST two of the closers' order, the open one at the front the site
/// gave it and the newest ended one beside it, `more` told for the two
/// that fell out; the positional drop answered the last two as the list
/// stood, dropping the open closer from the front.
#[test]
fn the_closers_window_keeps_the_open_front_and_the_newest_ended() {
    let digest = |no: u64, state: &str, at: Option<&str>| {
        crate::reads_graphql::pull_of(&twin_closer(no, state, at), Some(7001))
            .expect("the composed closer parses")
            .expect("the composed closer reads whole")
    };
    let took = world::TookChangeDigest {
        items: vec![
            digest(40, "MERGED", Some("2026-11-20T12:00:00Z")),
            digest(20, "OPEN", None),
            digest(42, "CLOSED", Some("2026-11-20T10:00:00Z")),
            digest(41, "MERGED", Some("2026-11-20T11:00:00Z")),
        ],
        more: false,
    };
    let got = super::super::board::take_closers(&took, &wit_site::Window::Last(2))
        .expect("the open one and the newest ended fit a window of two");
    assert_eq!(
        numbers_of(&got.items),
        ["20", "40"],
        "the open front the site gave, then the newest ended"
    );
    assert!(got.more, "the two ended ones that fell out are told");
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
pub(crate) fn question_of(
    request: &Outbound,
) -> (String, serde_json::Map<String, serde_json::Value>) {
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

/// The whole window is read page after page to the activity's end, each
/// page asked by the change's number and the cursor of the one before.
/// One long change may turn ten pages and no more: past them the read is
/// `Unread(Cut)`, and the call's requests are not spent on it.
#[test]
fn the_whole_events_window_reads_on_for_ten_pages_and_no_more() {
    let read = |pages: usize| {
        let mut replies = vec![answered(
            200,
            &[],
            &pulls_body(vec![node_of(7)], 1, false, None),
        )];
        for page in 1..=pages {
            let cursor = format!("E{page}");
            let next = (page < pages).then_some(cursor.as_str());
            replies.push(answered(
                200,
                &[],
                &events_forward(7, 1, next.is_some(), next),
            ));
        }
        through(replies, || {
            Board::default().open_changes(
                wit_site::ChangeAsk {
                    activity: Some(wit_site::Window::Whole(1000)),
                    ..change_ask(change_filter(world::ChangeStates::Open))
                },
                50,
            )
        })
    };
    let (got, asked) = read(10);
    let items = got.expect("the change with its whole window");
    let took = items[0].activity.as_ref().expect("its window");
    assert_eq!((took.items.len(), took.more), (10, false));
    assert_eq!(
        question_of(&asked[2]),
        (
            "PullEvents".to_string(),
            words(&[("number", "7"), ("cursor", "E1")])
        )
    );
    let (got, asked) = read(40);
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(asked.len(), 11, "the list, and ten pages of the one change");
}

/// The pages past the first of every change have one limit together, so
/// many long changes cannot spend the call either.
#[test]
fn the_further_event_pages_of_all_changes_have_one_limit() {
    let mut replies = vec![answered(
        200,
        &[],
        &pulls_body((1..=5).map(node_of).collect(), 5, false, None),
    )];
    for number in 1..=5 {
        for page in 1..=9 {
            let cursor = format!("E{page}");
            let next = (page < 9).then_some(cursor.as_str());
            replies.push(answered(
                200,
                &[],
                &events_forward(number, 1, next.is_some(), next),
            ));
        }
    }
    let (got, asked) = through(replies, || {
        Board::default().open_changes(
            wit_site::ChangeAsk {
                activity: Some(wit_site::Window::Whole(1000)),
                ..change_ask(change_filter(world::ChangeStates::Open))
            },
            50,
        )
    });
    assert!(unread_of(&got, Unread::Cut), "{got:?}");
    assert_eq!(
        asked.len(),
        1 + 3 * 9 + 1 + 6,
        "the list, three changes whole, and the fourth to the limit of thirty"
    );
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

/// A label taken off on the older page and put on on the newer one in
/// one second does not vouch: of two events of one second the removal
/// is the newer, whatever the pages hold them on (the order of the
/// closing contract, held by the factory's own law of its reader). The
/// ticket is `Unread(Inconsistent)` alone and its page-mate answers.
#[test]
fn a_mark_taken_off_and_put_on_in_one_second_across_the_page_edge_never_vouches() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-02T00:00:00Z", false)],
                true,
                Some("c_back"),
            )),
            reply(events_last(
                7,
                vec![marked(label, "L1", "2026-01-02T00:00:00Z", true)],
                false,
                None,
            )),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("the one second settles by its kinds, not its pages");
    let busy = got.items[0]
        .1
        .as_ref()
        .expect_err("the removal of the one second is the newer, never a vouch");
    assert!(unread_as(busy, Unread::Inconsistent), "{busy:?}");
    assert!(got.items[1].1.is_ok(), "the page-mate always answers");
    assert_eq!(asked.len(), 3, "the walk read to the document's end");
}

/// On a ticket that vouches, a removal and an addition of one second
/// lying on two pages, the removal on the older one: the history
/// leaves as the addition first and the removal after, as the
/// contract hands them out, not as the pages gathered them.
#[test]
fn the_one_second_across_the_page_edge_leaves_addition_before_removal() {
    use crate::bindings::tehas::adapter::outcome::{Happened, State};
    let epic = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let running = crate::table::label(&wit_site::Mark::State(State::Running))
        .expect("the running state has a label");
    let busy = carrying(epic, 7, vec![at(epic, "2026-01-02T00:00:00Z", true)]);
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            reply(events_last(
                7,
                vec![marked(epic, "L1", "2026-01-02T00:00:00Z", false)],
                true,
                Some("c_back"),
            )),
            reply(events_last(
                7,
                vec![marked(running, "L2", "2026-01-02T00:00:00Z", true)],
                false,
                None,
            )),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("the carried mark stands added in the one second");
    let work = got.items[0]
        .1
        .as_ref()
        .expect("the vouched ticket reads whole, both events of the second");
    assert_eq!(
        work.ticket.history.items.len(),
        2,
        "both events of the one second"
    );
    assert!(
        !work.ticket.history.more,
        "the walk reached the history's end"
    );
    assert!(
        matches!(&work.ticket.history.items[0].what, Happened::Marked(mark)
            if crate::table::label(mark) == Some(epic)),
        "the addition stands first, though the older page holds the removal"
    );
    assert!(
        matches!(&work.ticket.history.items[1].what, Happened::Unmarked(mark)
            if crate::table::label(mark) == Some(running)),
        "the removal of the one second leaves after the addition"
    );
    assert!(got.items[1].1.is_ok(), "the page-mate always answers");
    assert_eq!(asked.len(), 3, "the page and the document over two pages");
}

/// Two events of one kind in one second lying on two pages keep the
/// site's order: the walk gathers the older page before the newer, so
/// the pair leaves as the document wrote it, the page edge turning
/// nothing. Only the gathering oldest first holds this; the kinds are
/// alike and say nothing.
#[test]
fn two_events_of_one_kind_in_one_second_across_the_page_edge_keep_the_sites_order() {
    use crate::bindings::tehas::adapter::outcome::{Happened, State};
    let epic = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let running = crate::table::label(&wit_site::Mark::State(State::Running))
        .expect("the running state has a label");
    let busy = queue_node(
        7,
        labels_of(&[(epic, "L1"), (running, "L2")]),
        events_of(vec![at(running, "2026-01-02T00:00:00Z", true)]),
        no_closers(),
        None,
        None,
    );
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let (got, asked) = through(
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            reply(events_last(
                7,
                vec![marked(running, "L2", "2026-01-02T00:00:00Z", false)],
                true,
                Some("c_back"),
            )),
            reply(events_last(
                7,
                vec![marked(epic, "L1", "2026-01-02T00:00:00Z", false)],
                false,
                None,
            )),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("both carried marks stand added in the one second");
    let work = got.items[0]
        .1
        .as_ref()
        .expect("the vouched ticket reads whole, both additions of the second");
    assert_eq!(
        work.ticket.history.items.len(),
        2,
        "both events of the one second"
    );
    assert!(
        !work.ticket.history.more,
        "the walk reached the history's end"
    );
    assert!(
        matches!(&work.ticket.history.items[0].what, Happened::Marked(mark)
            if crate::table::label(mark) == Some(epic)),
        "the older page's event stands first, as the document wrote it"
    );
    assert!(
        matches!(&work.ticket.history.items[1].what, Happened::Marked(mark)
            if crate::table::label(mark) == Some(running)),
        "the newer page's event follows"
    );
    assert!(got.items[1].1.is_ok(), "the page-mate always answers");
    assert_eq!(asked.len(), 3, "the page and the document over two pages");
}

// The laws of the notes family (tehas-app/tehas-plugin-github#300):
// the page twins that carry the newest bodies beside the page, the
// halving of a page too large for its own size, and the one-ticket
// twin the whole depth walks back under the marks it answers.

/// One note of a comments window, as the twin's document selects it.
fn a_note(id: u64, body: &str) -> serde_json::Value {
    serde_json::json!({
        "__typename": "IssueComment",
        "databaseId": id,
        "body": body,
        "author": null,
        "createdAt": "2026-01-02T00:00:00Z",
        "lastEditedAt": null,
        "editor": null,
    })
}

/// The comments window of a node: the newest held, the word for an
/// older side and the mark to read back under it.
fn notes_conn(
    nodes: Vec<serde_json::Value>,
    total: u64,
    earlier: bool,
    start: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "totalCount": total,
        "pageInfo": {"hasPreviousPage": earlier, "startCursor": start},
        "nodes": nodes,
    })
}

/// The same queue node with its comments window: what a twin's answer
/// holds where the standing document held only the count.
fn noted(node: serde_json::Value, window: serde_json::Value) -> serde_json::Value {
    let mut node = node;
    node["comments"] = window;
    node
}

/// The one-ticket twin's answer of the ticket: its notes window whole.
fn twin_answer(number: u64, window: serde_json::Value) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "issue": {
        "number": number,
        "comments": window,
    }}}})
    .to_string()
    .into_bytes()
}

/// The plain queue nodes of a twin page, each with an empty window:
/// the twin's document asks every ticket's notes, so even a quiet
/// ticket answers with its window.
pub(crate) fn quiet_pages(from: u64, count: u64) -> Vec<serde_json::Value> {
    (from..from + count)
        .map(|no| {
            noted(
                queue_node(no, no_labels(), no_events(), no_closers(), None, None),
                notes_conn(Vec::new(), 0, false, None),
            )
        })
        .collect()
}

/// The notes the page twin holds: the page asks `first: 25` beside
/// `notes: 100` and every ticket's newest window rides the one answer,
/// the older side told by `more` alone.
#[test]
fn the_notes_page_of_the_busy_queue_reads_the_newest_hundred_bodies_in_one_request_beside_the_page()
{
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let loud = noted(
        queue_node(7, no_labels(), no_events(), no_closers(), None, None),
        notes_conn(
            vec![a_note(9, "first word"), a_note(10, "second word")],
            350,
            true,
            Some("n9"),
        ),
    );
    let quiet = noted(
        queue_node(8, no_labels(), no_events(), no_closers(), None, None),
        notes_conn(Vec::new(), 0, false, None),
    );
    let (got, asked) = through(vec![reply(queue_body(&[loud, quiet], 2, false))], || {
        Board::default().open_work(ask(), 50)
    });
    let got = got.expect("the twin page answers the queue with its notes");
    assert_eq!(
        asked.len(),
        1,
        "the page and every newest window ride one request"
    );
    assert_eq!(operation_of(&asked[0]), "OpenWorkNotes");
    let (_, words) = question_of(&asked[0]);
    assert_eq!(words["first"], "25", "the page size the component speaks");
    assert_eq!(words["notes"], "100", "the newest hundred of every ticket");
    assert!(
        words.get("cursor").is_none(),
        "the first page asks by no mark of its own"
    );
    let work = got.items[0].1.as_ref().expect("the loud ticket");
    assert_eq!(
        ticket_comments(work)
            .items
            .iter()
            .map(|n| n.body.as_str())
            .collect::<Vec<_>>(),
        ["first word", "second word"],
        "the newest bodies answer beside the page"
    );
    assert!(
        ticket_comments(work).more,
        "the older side of the window is told, never cut"
    );
    let mate = got.items[1].1.as_ref().expect("the quiet page-mate");
    assert!(
        ticket_comments(mate).items.is_empty() && !ticket_comments(mate).more,
        "no notes, no word"
    );
}

/// The comments a ticket marker is read from, as the ports' contract
/// reads them (`WorkItem::ticket_comments`): where the ticket and its
/// blueprint are one item, that blueprint's comments; else the notes.
fn ticket_comments(work: &wit_site::WorkItem) -> &wit_site::TookComment {
    let wit_site::TicketKey::Number(no) = &work.ticket.digest.key else {
        return &work.notes;
    };
    work.blueprints
        .iter()
        .find(|b| &b.no == no)
        .map_or(&work.notes, |b| &b.comments)
}

/// An issue is one item with its blueprint, so its notes window is that
/// blueprint's comments and the item's notes stand empty, as the ports
/// contract says. A person's blocked marker on the issue reads where
/// every reader of the ticket's comments looks for it, with its author.
#[test]
fn an_open_issues_notes_are_its_blueprints_comments_and_carry_a_persons_blocked_marker() {
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let text = "Waits on the other one. <!-- tehas:blocked by=12 -->";
    let (wanted_body, wanted_markers) = crate::reads_rest::read_markers(text);
    let blocked = serde_json::json!({
        "__typename": "IssueComment",
        "databaseId": 31,
        "body": text,
        "author": {"__typename": "User", "login": "dave", "databaseId": 104},
        "createdAt": "2026-01-02T00:00:00Z",
        "lastEditedAt": null,
        "editor": null,
    });
    let node = noted(
        queue_node(7, no_labels(), no_events(), no_closers(), None, None),
        notes_conn(vec![blocked], 1, false, None),
    );
    let (got, _) = through(vec![reply(queue_body(&[node], 1, false))], || {
        Board::default().open_work(ask(), 50)
    });
    let got = got.expect("the page answers the issue with its notes");
    let work = got.items[0].1.as_ref().expect("the issue");
    assert!(
        work.notes.items.is_empty() && !work.notes.more,
        "the ticket and its blueprint are one: the notes stand empty"
    );
    let comments = ticket_comments(work);
    assert!(
        !std::ptr::eq(comments, &work.notes),
        "the issue's own blueprint answers its comments"
    );
    assert_eq!(comments.items.len(), 1, "the person's comment");
    assert!(!comments.more, "the window holds every comment");
    let note = &comments.items[0];
    assert_eq!(note.id, "31");
    let author = note.author.as_ref().expect("the author answers");
    assert_eq!(author.login, "dave");
    assert_eq!(author.id.as_deref(), Some("104"));
    assert!(matches!(
        author.kind,
        crate::bindings::tehas::adapter::outcome::AccountKind::Person
    ));
    assert_eq!(note.body, wanted_body);
    assert_eq!(note.markers.len(), wanted_markers.len());
    assert!(
        matches!(note.markers.as_slice(), [wit_site::Marker::Blocked(b)] if b.by.len() == 1),
        "the blocked marker names its blocker: {:?}",
        note.markers
    );
}

/// No page is asked twice at the same size: the page the port answers
/// too large is re-asked from the same cursor at 12, then 6, then the
/// floor 5, and the mark hands on whole. Refused at the floor too, the
/// standing page answers for the rest and every ticket's notes go
/// apart to the one-ticket twin: the ticket the answer is still too
/// large for is `Unread(Cut)` alone while the page stands.
#[test]
fn no_page_is_asked_twice_at_the_same_size_and_a_smaller_page_is_re_asked_from_the_same_cursor() {
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let too_large = || Err(Error::TooLarge);
    let page1 = reply(queue_marked(&quiet_pages(1, 5), 10, true, Some("c1")));
    let page2 = reply(queue_marked(&quiet_pages(6, 5), 10, false, None));
    let (got, asked) = through(
        vec![page1, too_large(), too_large(), too_large(), page2],
        || Board::default().open_work(ask(), 50),
    );
    let got = got.expect("the halving reaches an answer on both turns");
    assert_eq!(asked.len(), 5, "one answer, then a halving to the floor");
    let sizes: Vec<String> = asked
        .iter()
        .map(|r| {
            question_of(r).1["first"]
                .as_str()
                .expect("a size")
                .to_string()
        })
        .collect();
    assert_eq!(
        sizes,
        ["25", "25", "12", "6", "5"].map(String::from),
        "the held size opens the next turn, and no size stands twice on one turn"
    );
    let cursors: Vec<Option<String>> = asked
        .iter()
        .map(|r| {
            question_of(r)
                .1
                .get("cursor")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .collect();
    assert_eq!(
        cursors,
        [
            None,
            Some("c1".to_string()),
            Some("c1".to_string()),
            Some("c1".to_string()),
            Some("c1".to_string()),
        ],
        "the smaller page is re-asked from the same cursor"
    );
    assert!(
        asked.iter().all(|r| question_of(r).1["notes"] == "100"),
        "the window stands at the hundred through the whole halving"
    );
    assert_eq!(
        keys_of(&got.items),
        (1..=10u64).map(|n| n.to_string()).collect::<Vec<_>>(),
        "the walk answers the queue"
    );
    // Refused at the floor: the standing page answers for the rest,
    // every ticket's notes go apart, and the ticket too large even
    // alone is Cut alone while its page-mates answer.
    let five = quiet_pages(1, 5);
    let mut twins: Vec<Result<Answer, Error>> = (1..=5u64)
        .map(|no| {
            reply(twin_answer(
                no,
                notes_conn(
                    vec![a_note(100 + no, &format!("note {no}"))],
                    1,
                    false,
                    None,
                ),
            ))
        })
        .collect();
    twins[2] = Err(Error::TooLarge);
    let mut replies = vec![
        too_large(),
        too_large(),
        too_large(),
        too_large(),
        reply(queue_body(&five, 5, false)),
    ];
    replies.extend(twins);
    let (got, asked) = through(replies, || Board::default().open_work(ask(), 50));
    let got = got.expect("the page stands for the rest");
    assert_eq!(
        keys_of(&got.items),
        ["1", "2", "3", "4", "5"],
        "the page stands"
    );
    let fat = got.items[2]
        .1
        .as_ref()
        .expect_err("the ticket too large even alone is Cut, alone");
    assert!(unread_as(fat, Unread::Cut), "{fat:?}");
    for no in [0usize, 1, 3, 4] {
        let mate = got.items[no]
            .1
            .as_ref()
            .expect("the page-mates answer with their notes");
        assert_eq!(
            ticket_comments(mate).items.len(),
            1,
            "its newest window came apart"
        );
        assert_eq!(
            ticket_comments(mate).items[0].body,
            format!("note {}", no + 1)
        );
    }
    let ops: Vec<String> = asked.iter().map(operation_of).collect();
    assert_eq!(
        ops,
        vec![
            "OpenWorkNotes",
            "OpenWorkNotes",
            "OpenWorkNotes",
            "OpenWorkNotes",
            "OpenWork",
            "OneTicketNotes",
            "OneTicketNotes",
            "OneTicketNotes",
            "OneTicketNotes",
            "OneTicketNotes",
        ],
        "the four sizes, the standing page, the notes apart"
    );
    assert_eq!(
        question_of(&asked[5]).1,
        words(&[("number", "1"), ("notes", "100")]),
        "the apart twin asks by the number and the window alone"
    );
}

/// The staged measure of a busy project: a page of 25 with notes 100
/// came to 635,455 bytes, the fattest ticket alone at 167 KB. The
/// halving from the 25 and the floor 5 keep the answer under the
/// host's bounds: the first turn pays 25, is refused for size, goes
/// to 12, then 6, and answers at the floor 5, and the walk keeps that
/// size: every later turn of the same walk asks the kept 5 directly,
/// with no refusals, and the whole queue answers, the fat note handed
/// whole.
#[test]
fn the_staged_busy_page_halves_from_the_twenty_fifth_and_stands_at_the_floor_five() {
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let fat_body = "f".repeat(167_000);
    let thick = "x".repeat(19_000);
    let nodes: Vec<serde_json::Value> = (1..=25u64)
        .map(|no| {
            let text = if no == 7 { &fat_body } else { &thick };
            noted(
                queue_node(no, no_labels(), no_events(), no_closers(), None, None),
                notes_conn(vec![a_note(1_000 + no, text)], 1, false, None),
            )
        })
        .collect();
    let staged = queue_marked(&nodes, 25, true, Some("c1"));
    assert!(
        staged.len() >= 600_000,
        "the staged busy page measured 635,455 bytes with the fattest ticket at 167 KB"
    );
    let too_large = || Err(Error::TooLarge);
    let mut replies: Vec<Result<Answer, Error>> = vec![too_large(), too_large(), too_large()];
    for page in 0..5u64 {
        let last = page == 4;
        let mark = if last {
            None
        } else {
            Some(format!("c{}", page + 1))
        };
        replies.push(reply(queue_marked(
            &nodes[(page * 5) as usize..((page + 1) * 5) as usize],
            25,
            !last,
            mark.as_deref(),
        )));
    }
    let (got, asked) = through(replies, || Board::default().open_work(ask(), 3_000));
    let got = got.expect("the kept floor answers every turn of the busy queue");
    assert_eq!(got.items.len(), 25, "the whole queue stands");
    let sizes: Vec<String> = asked
        .iter()
        .map(|r| {
            question_of(r).1["first"]
                .as_str()
                .expect("a size")
                .to_string()
        })
        .collect();
    assert_eq!(
        sizes,
        ["25", "12", "6", "5", "5", "5", "5", "5"].map(String::from),
        "the first turn halves from the 25 and stands at the floor 5, every later turn asks the kept 5 directly"
    );
    let fat = got.items[6]
        .1
        .as_ref()
        .expect("the fattest ticket answers whole at the floor");
    assert_eq!(
        ticket_comments(fat).items[0].body.chars().count(),
        167_000,
        "the 167 KB note is handed whole, not cut"
    );
    assert_eq!(
        asked.len(),
        8,
        "the refusals of the first turn, then one ask per turn"
    );
}

/// What the walk holds: a page that answered at some size is followed
/// by the next page asked at that size, the refusal free shape of a
/// busy walk. The first page of a walk still starts at the 25 and
/// halves to its answer, and the page after it is asked at that size
/// at once, no refusal spent.
#[test]
fn the_next_page_is_asked_at_the_size_that_answered_the_last() {
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let too_large = || Err(Error::TooLarge);
    let (got, asked) = through(
        vec![
            too_large(),
            too_large(),
            reply(queue_marked(&quiet_pages(1, 5), 10, true, Some("c1"))),
            reply(queue_marked(&quiet_pages(6, 5), 10, false, None)),
        ],
        || Board::default().open_work(ask(), 50),
    );
    let got = got.expect("the walk carries its size to the next page");
    let sizes: Vec<String> = asked
        .iter()
        .map(|r| {
            question_of(r).1["first"]
                .as_str()
                .expect("a size")
                .to_string()
        })
        .collect();
    assert_eq!(
        sizes,
        ["25", "12", "6", "6"].map(String::from),
        "the first page halves to the 6, the next is asked at the 6"
    );
    assert_eq!(asked.len(), 4, "the later page stands refusal free");
    assert_eq!(
        keys_of(&got.items),
        (1..=10u64).map(|n| n.to_string()).collect::<Vec<_>>(),
        "the walk answers the queue"
    );
}

/// The newest window tells more, it never cuts: the ticket of 350
/// notes asked its newest hundred answers in one request, `more`
/// naming the older side, no Cut word for the number of notes.
#[test]
fn the_newest_window_tells_more_and_is_never_cut_for_the_number_of_notes() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let ask = wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 100 }),
        ..board_ask(any_filter())
    };
    let newest = (251..=350u64)
        .map(|i| a_note(900 + i, &format!("c{i}")))
        .collect();
    let (got, asked) = through(
        vec![
            reply(issue),
            reply(beside_of(7)),
            reply(twin_answer(7, notes_conn(newest, 350, true, Some("n251")))),
        ],
        || Board::default().work_item(wit_site::TicketKey::Number("7".to_string()), ask),
    );
    let got = got.expect("three hundred notes are no reason for a cut");
    let twins: Vec<_> = asked
        .iter()
        .filter(|r| r.path == "/graphql" && operation_of(r) == "OneTicketNotes")
        .collect();
    assert_eq!(
        twins.len(),
        1,
        "the newest window of three hundred notes is one request"
    );
    assert_eq!(
        question_of(twins[0]).1,
        words(&[("number", "7"), ("notes", "100")]),
        "the twin asks by the number it holds and the window the read takes"
    );
    assert_eq!(
        ticket_comments(&got).items.len(),
        100,
        "the ask's window, kept"
    );
    assert!(
        ticket_comments(&got).more,
        "the older side stands outside the window and is told"
    );
}

/// The whole depth walks every note apart under the marks the twin
/// answers: three hundred and fifty notes in four requests, each older
/// page under the start mark the window before gave, oldest first. Cut
/// stands only at the bound of the call: the window whose own count of
/// pages no longer fits cuts the ticket, its own word, asking no page
/// without room.
#[test]
fn every_note_walked_back_under_the_marks_is_cut_only_at_the_bound_of_the_call() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let ask = || wit_site::BoardAsk {
        depth: world::Depth::All,
        ..board_ask(any_filter())
    };
    let window = |from: u64, to: u64, earlier: bool, start: Option<&str>| {
        reply(twin_answer(
            7,
            notes_conn(
                (from..=to)
                    .map(|i| a_note(900 + i, &format!("c{i}")))
                    .collect(),
                350,
                earlier,
                start,
            ),
        ))
    };
    let (got, asked) = through(
        vec![
            reply(issue.clone()),
            reply(beside_of(7)),
            window(251, 350, true, Some("n251")),
            window(151, 250, true, Some("n151")),
            window(51, 150, true, Some("n51")),
            window(1, 50, false, None),
        ],
        || Board::default().work_item(wit_site::TicketKey::Number("7".to_string()), ask()),
    );
    let got = got.expect("every note of the ticket answers");
    let twins: Vec<_> = asked
        .iter()
        .filter(|r| r.path == "/graphql" && operation_of(r) == "OneTicketNotes")
        .collect();
    assert_eq!(
        twins.len(),
        4,
        "the whole of three hundred notes, a hundred to a page"
    );
    assert_eq!(
        question_of(twins[0]).1.get("before"),
        None,
        "the first window asks by no mark"
    );
    assert_eq!(
        question_of(twins[1]).1["before"],
        "n251",
        "each older page rides under the mark the window answered"
    );
    assert_eq!(question_of(twins[2]).1["before"], "n151");
    assert_eq!(question_of(twins[3]).1["before"], "n51");
    assert_eq!(ticket_comments(&got).items.len(), 350, "all of them");
    assert!(
        !ticket_comments(&got).more,
        "the walk reached the notes' end"
    );
    assert_eq!(
        ticket_comments(&got).items[0].body,
        "c1",
        "oldest first, the contract's order"
    );
    // Cut only at the bound of the call: the window counting a walk
    // the call cannot hold any more cuts the ticket, its own word,
    // asking no further page.
    let handle = Board::default();
    let (got, asked) = through(
        vec![
            reply(issue),
            reply(beside_of(7)),
            reply(twin_answer(
                7,
                notes_conn(
                    (251..=350u64).map(|i| a_note(900 + i, "c")).collect(),
                    9_900,
                    true,
                    Some("n251"),
                ),
            )),
        ],
        || handle.work_item(wit_site::TicketKey::Number("7".to_string()), ask()),
    );
    let got = got.expect_err("no room left for the walk the window counts");
    assert!(unread_as(&got, Unread::Cut), "{got:?}");
    assert_eq!(
        asked
            .iter()
            .filter(|r| r.path == "/graphql" && operation_of(r) == "OneTicketNotes")
            .count(),
        1,
        "the walk stops where no room stands, asking no page"
    );
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// The one-ticket twin answers every note as the notes read answers
/// it: the author and the last editor by the ids the site makes them
/// by, the times, the marker reading of the text, the link opening the
/// ticket at the note. An edited note the answer leaves without an
/// editor of an id is refused as a marker: its markers stand empty
/// while the text stands whole.
#[test]
fn the_one_ticket_twin_answers_the_editor_of_every_note_as_the_notes_read_does() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let ask = wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: 2 }),
        ..board_ask(any_filter())
    };
    let text = "Plan <!-- tehas:millwright asked=no-park --> inside";
    let (wanted_body, wanted_markers) = crate::reads_rest::read_markers(text);
    let vouched = serde_json::json!({
        "__typename": "IssueComment",
        "databaseId": 11,
        "body": text,
        "author": {"__typename": "User", "login": "dave", "databaseId": 104},
        "createdAt": "2026-01-02T00:00:00Z",
        "lastEditedAt": "2026-01-03T00:00:00Z",
        "editor": {"__typename": "Bot", "login": "octo-dev", "databaseId": 7},
    });
    let unvouched = serde_json::json!({
        "__typename": "IssueComment",
        "databaseId": 12,
        "body": text,
        "author": {"__typename": "User", "login": "dave", "databaseId": 104},
        "createdAt": "2026-01-02T00:00:00Z",
        "lastEditedAt": "2026-01-04T00:00:00Z",
        "editor": null,
    });
    let (got, asked) = through(
        vec![
            reply(issue),
            reply(beside_of(7)),
            reply(twin_answer(
                7,
                notes_conn(vec![vouched, unvouched], 2, false, None),
            )),
        ],
        || Board::default().work_item(wit_site::TicketKey::Number("7".to_string()), ask),
    );
    let got = got.expect("the window answers with its editors");
    assert_eq!(
        asked
            .iter()
            .filter(|r| r.path == "/graphql" && operation_of(r) == "OneTicketNotes")
            .count(),
        1,
        "the window is one request beside the ticket read"
    );
    assert_eq!(ticket_comments(&got).items.len(), 2);
    let a = &ticket_comments(&got).items[0];
    let author = a.author.as_ref().expect("the author answers");
    assert_eq!(author.login, "dave");
    assert_eq!(
        author.id.as_deref(),
        Some("104"),
        "the account by the id the site makes it by"
    );
    assert!(matches!(
        author.kind,
        crate::bindings::tehas::adapter::outcome::AccountKind::Person
    ));
    let editor = a
        .editor
        .as_ref()
        .expect("the last editor answers as the notes read answers it");
    assert_eq!(editor.login, "octo-dev");
    assert_eq!(editor.id.as_deref(), Some("7"));
    assert!(matches!(
        editor.kind,
        crate::bindings::tehas::adapter::outcome::AccountKind::Bot
    ));
    assert_eq!(
        a.revision, "2026-01-03T00:00:00Z",
        "the edit stamps the revision"
    );
    assert_eq!(
        a.link, "https://github.com/acme/widget/issues/7#issuecomment-11",
        "the link opens the ticket at the note"
    );
    assert!(
        !wanted_markers.is_empty(),
        "the text carries a marker of ours"
    );
    assert_eq!(
        a.markers.len(),
        wanted_markers.len(),
        "the marker reading of the text, as the notes read reads it"
    );
    assert_eq!(a.body, wanted_body);
    assert_eq!(a.raw.as_deref(), Some(text), "the text stands whole beside");
    let b = &ticket_comments(&got).items[1];
    assert!(b.edited.is_some(), "the note was edited");
    assert!(b.editor.is_none(), "and the answer names no editor");
    assert!(
        b.markers.is_empty(),
        "the edit no editor of an id vouches is refused as a marker"
    );
    assert_eq!(
        b.body, wanted_body,
        "the text stands while the markers stand refused"
    );
}

/// The plain reads stand as they stood: the cut of no note and the
/// last window of none ask the four standing documents and their
/// readers, once per page, byte for byte as before. No twin of the
/// notes family enters those reads, and the notes stand empty beside
/// the items.
#[test]
fn the_plain_open_work_reads_answer_by_the_standing_documents_alone() {
    let ask = || board_ask(any_filter());
    let plain = queue_node(7, no_labels(), no_events(), no_closers(), None, None);
    let events = vec![retitled("a", "b", "2026-01-04T00:00:00Z")];
    let history = queue_node(
        7,
        no_labels(),
        events_of(events.clone()),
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
        events_of(events),
        closers_of(vec![closer(21, "OPEN", 7)]),
        None,
        None,
    );
    let shapes: Vec<(&str, wit_site::BoardAsk, Vec<serde_json::Value>)> = vec![
        ("OpenWork", ask(), vec![plain.clone()]),
        (
            "OpenWorkEvents",
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(3)),
                ..ask()
            },
            vec![history],
        ),
        (
            "OpenWorkChanges",
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
                ..ask()
            },
            vec![closers],
        ),
        (
            "OpenWorkEventsChanges",
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(3)),
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(2))),
                ..ask()
            },
            vec![both],
        ),
    ];
    for (name, asked_by, nodes) in shapes {
        let (got, asked) = through(vec![reply(queue_body(&nodes, 1, false))], || {
            Board::default().open_work(asked_by, 50)
        });
        let got = got.expect("the standing document answers its own shape");
        assert_eq!(asked.len(), 1, "{name}: one request, as ever");
        assert_eq!(
            operation_of(&asked[0]),
            name,
            "{name}: the standing document, no twin"
        );
        for request in &asked {
            assert!(
                !operation_of(request).ends_with("Notes"),
                "no twin of the notes family enters the plain reads"
            );
        }
        let work = got.items[0].1.as_ref().expect("the item answers");
        // The issue's notes are its blueprint's comments: not read, so
        // empty, with the issue's count of none for more.
        assert!(
            ticket_comments(work).items.is_empty() && !ticket_comments(work).more,
            "{name}: the standing word for notes the read did not read"
        );
        assert!(work.notes.items.is_empty() && !work.notes.more);
    }
    // The last window of no notes is no window at all: the standing
    // document answers it too, with the notes empty beside the items.
    let (got, asked) = through(vec![reply(queue_body(&[plain], 1, false))], || {
        Board::default().open_work(
            wit_site::BoardAsk {
                depth: world::Depth::Last(world::DepthLast { notes: 0 }),
                ..ask()
            },
            50,
        )
    });
    let got = got.expect("the last window of none is the plain read");
    assert_eq!(asked.len(), 1);
    assert_eq!(operation_of(&asked[0]), "OpenWork");
    let work = got.items[0].1.as_ref().expect("the item answers");
    assert!(
        ticket_comments(work).items.is_empty() && !ticket_comments(work).more,
        "the notes stand where they stood: empty, unread, none by the count"
    );
    assert!(work.notes.items.is_empty() && !work.notes.more);
}

// The words the notes walks hold: the unread word of one ticket's
// notes held by that ticket alone, and the window the page refuses
// while the one-ticket twin walks it back under its marks.

/// The twin's answer of a ticket of one note of its own.
fn twin_of(no: u64) -> Result<Answer, Error> {
    reply(twin_answer(
        no,
        notes_conn(
            vec![a_note(100 + no, &format!("note {no}"))],
            1,
            false,
            None,
        ),
    ))
}

/// The queue ask that takes the newest window of `keep` notes.
fn last_notes(keep: u32) -> wit_site::BoardAsk {
    wit_site::BoardAsk {
        depth: world::Depth::Last(world::DepthLast { notes: keep }),
        ..board_ask(any_filter())
    }
}

/// The page of three quiet tickets whose twin was refused at the four
/// sizes, the twins themselves answered as the law gives them.
fn refused_page_with_twins(twins: Vec<Result<Answer, Error>>) -> Vec<Result<Answer, Error>> {
    let mut replies = vec![Err(Error::TooLarge); 4];
    replies.push(reply(queue_body(&quiet_pages(1, 3), 3, false)));
    replies.extend(twins);
    replies
}

/// The twin asks among the requests a law watched.
fn twin_count(asked: &[Outbound]) -> usize {
    asked
        .iter()
        .filter(|r| r.path == "/graphql" && operation_of(r) == "OneTicketNotes")
        .count()
}

/// The page refused at the floor asks every ticket's notes apart. The
/// malformed word of one ticket's notes is that ticket's own word: it
/// marks that ticket unread alone, its apart plan gone with it, and
/// the other two tickets answer whole beside it.
#[test]
fn the_malformed_word_of_one_tickets_notes_marks_that_ticket_alone() {
    let (got, asked) = through(
        refused_page_with_twins(vec![
            twin_of(1),
            answered(200, &[], b"the site says something that does not read"),
            twin_of(3),
        ]),
        || Board::default().open_work(last_notes(100), 50),
    );
    let got = got.expect("the queue answers beside the unread note");
    assert_eq!(keys_of(&got.items), ["1", "2", "3"]);
    let middle = got.items[1]
        .1
        .as_ref()
        .expect_err("malformed notes mark that ticket alone");
    assert!(unread_as(middle, Unread::Malformed), "{middle:?}");
    let first = got.items[0]
        .1
        .as_ref()
        .expect("the first page-mate answers whole");
    assert_eq!(
        ticket_comments(first).items[0].body,
        "note 1",
        "its notes answer beside it"
    );
    let last = got.items[2]
        .1
        .as_ref()
        .expect("the last page-mate answers whole");
    assert_eq!(
        ticket_comments(last).items[0].body,
        "note 3",
        "and so the walk goes on"
    );
    assert_eq!(
        twin_count(&asked),
        3,
        "the walk asks each ticket apart, once"
    );
}

/// The whole depth reads the notes of each ticket apart: the twin the
/// room of the call cannot hold any more answers its cut word, and
/// that word is the ticket's own, alone: the queue stands and every
/// other ticket answers beside it.
#[test]
fn the_notes_walk_that_runs_out_of_room_cuts_its_ticket_alone() {
    let ask = wit_site::BoardAsk {
        depth: world::Depth::All,
        ..board_ask(any_filter())
    };
    let (got, _) = through(
        vec![
            reply(queue_body(&quiet_pages(1, 2), 2, false)),
            twin_of(1),
            Err(Error::Cut),
        ],
        || Board::default().open_work(ask, 50),
    );
    let got = got.expect("the queue stands beside the cut ticket");
    assert_eq!(keys_of(&got.items), ["1", "2"]);
    let cut = got.items[1]
        .1
        .as_ref()
        .expect_err("no room cuts that ticket alone");
    assert!(unread_as(cut, Unread::Cut), "{cut:?}");
    let mate = got.items[0]
        .1
        .as_ref()
        .expect("the page-mate answers with its notes");
    assert_eq!(ticket_comments(mate).items[0].body, "note 1");
}

/// Signed out is the actor's word, no word of one ticket's notes: the
/// apart twin answered so ends the whole read, no item answers, the
/// failure recorded once.
#[test]
fn the_signed_out_word_of_a_twin_ask_still_ends_the_whole_read() {
    let handle = Board::default();
    let (got, asked) = through(
        refused_page_with_twins(vec![twin_of(1), answered(401, &[], b"{}"), twin_of(3)]),
        || handle.open_work(last_notes(100), 50),
    );
    let got = got.expect_err("the actor's word ends the read, not the ticket");
    assert_eq!(word(&got), outcome_word(Outcome::SignedOut), "{got:?}");
    assert_eq!(
        twin_count(&asked),
        2,
        "no ticket is asked past the actor's word"
    );
    assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
}

/// A queue page whose note window is a Last past the hundred the
/// component asks by is the ports' `Refused(Unsupported)` before any
/// request: the page asks nobody this. The one caller of a window
/// past the hundred is the ticket timeline read of the workshop
/// report page, with its window of a thousand: it asks a single
/// ticket, never a page, and the twin road walks such a window back.
#[test]
fn the_page_refuses_a_last_note_window_past_the_hundred_before_any_request() {
    let handle = Board::default();
    let (got, asked) = through(vec![], || handle.open_work(last_notes(101), 50));
    let got = got.expect_err("a page window past the hundred the twin asks by");
    refused(&got);
    assert!(asked.is_empty(), "nothing goes to the host at all");
    assert_eq!(
        Board::take_reports(&handle).len(),
        1,
        "the refusal is recorded"
    );
}

/// The one-ticket twin asked a window past the hundred it asks by
/// goes page by page under the before mark the window before answered,
/// a hundred notes each page, until the asked number stands gathered
/// or the ticket has nothing older. Three hundred and fifty notes
/// asked their newest two hundred and fifty turn three pages and hand
/// two hundred and fifty with `more` true; asked four hundred they
/// hand all three hundred and fifty with `more` false.
#[test]
fn the_one_ticket_twin_walks_back_to_fill_a_window_past_the_hundred() {
    let issue = include_bytes!("../../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
    let window = |from: u64, to: u64, earlier: bool, start: Option<&str>| {
        reply(twin_answer(
            7,
            notes_conn(
                (from..=to)
                    .map(|i| a_note(900 + i, &format!("c{i}")))
                    .collect(),
                350,
                earlier,
                start,
            ),
        ))
    };
    let pages = vec![
        reply(issue.clone()),
        reply(beside_of(7)),
        window(251, 350, true, Some("n251")),
        window(151, 250, true, Some("n151")),
        window(51, 150, true, Some("n51")),
    ];
    let (got, asked) = through(pages.clone(), || {
        Board::default().work_item(
            wit_site::TicketKey::Number("7".to_string()),
            last_notes(250),
        )
    });
    let got = got.expect("two hundred fifty of three hundred and fifty notes");
    assert_eq!(
        twin_count(&asked),
        3,
        "a hundred notes to a page, three pages"
    );
    let twins: Vec<_> = asked
        .iter()
        .filter(|r| r.path == "/graphql" && operation_of(r) == "OneTicketNotes")
        .collect();
    assert_eq!(
        question_of(twins[0]).1,
        words(&[("number", "7"), ("notes", "100")]),
        "the twin asks the standing page size beside its number"
    );
    assert_eq!(
        question_of(twins[1]).1["before"],
        "n251",
        "the older page rides under the mark"
    );
    assert_eq!(question_of(twins[2]).1["before"], "n151");
    assert_eq!(
        ticket_comments(&got).items.len(),
        250,
        "the asked number, gathered"
    );
    assert_eq!(
        ticket_comments(&got).items[0].body,
        "c101",
        "the newest two hundred fifty, oldest first"
    );
    assert!(
        ticket_comments(&got).more,
        "the older side stands outside the window"
    );
    let mut whole = pages;
    whole.push(window(1, 50, false, None));
    let (got, asked) = through(whole, || {
        Board::default().work_item(
            wit_site::TicketKey::Number("7".to_string()),
            last_notes(400),
        )
    });
    let got = got.expect("four hundred asked of three hundred and fifty held");
    assert_eq!(
        twin_count(&asked),
        4,
        "the walk turns every page the ticket holds"
    );
    assert_eq!(
        ticket_comments(&got).items.len(),
        350,
        "all of them, short of the window"
    );
    assert!(!ticket_comments(&got).more, "the ticket has nothing older");
}

/// The apart twin that the room of the call cannot fill any more
/// answers its cut word, that ticket's own alone: the ticket goes
/// unread and the queue answers the rest beside it.
#[test]
fn the_apart_twin_without_room_in_the_call_cuts_its_ticket_alone() {
    let (got, _) = through(
        refused_page_with_twins(vec![twin_of(1), Err(Error::Cut), twin_of(3)]),
        || Board::default().open_work(last_notes(100), 50),
    );
    let got = got.expect("the queue stands beside the twin with no room");
    assert_eq!(
        keys_of(&got.items),
        ["1", "2", "3"],
        "the queue answers the rest"
    );
    let cut = got.items[1]
        .1
        .as_ref()
        .expect_err("no room in the call cuts that ticket alone");
    assert!(unread_as(cut, Unread::Cut), "{cut:?}");
    let mate = got.items[2]
        .1
        .as_ref()
        .expect("the later ticket answers whole");
    assert_eq!(ticket_comments(mate).items[0].body, "note 3");
}

/// One ask of the open work as a program makes it: its caller, the
/// document that answers it, the ask and the caller's bound.
type CallerAsk = (&'static str, &'static str, wit_site::BoardAsk, u32);

/// The open work asks of the factory and of the industry, taken from
/// their code and named by caller.
fn open_work_asks() -> Vec<CallerAsk> {
    use crate::bindings::tehas::adapter::outcome::{Act, State};
    use wit_site::{HappenedKind as K, Mark, Window};
    let of = |carrying, any| board_ask(filter_of(None, carrying, any, None, None));
    let all = || of(Vec::new(), Vec::new());
    let last = |notes| world::Depth::Last(world::DepthLast { notes });
    let open = |window| Some((world::ChangeStates::Open, window));
    let mut poll = all();
    poll.history_by_kind = vec![
        (K::Marked, Window::Whole(1000)),
        (K::Unmarked, Window::Whole(1000)),
        (K::Retitled, Window::Last(1)),
    ];
    poll.changes = open(Window::Last(20));
    poll.marks_not_read = vec![Mark::State(State::Running)];
    let mut queue = all();
    queue.depth = last(100);
    queue.history_by_kind = vec![
        (K::Marked, Window::Last(100)),
        (K::Unmarked, Window::Last(100)),
        (K::Kind, Window::Last(20)),
        (K::BlockerAdded, Window::Last(25)),
    ];
    queue.changes = open(Window::Last(5));
    let stopped = Mark::State(State::NeedsPerson);
    let mut stops = of(vec![stopped.clone()], Vec::new());
    stops.history_by_kind = vec![(K::Marked, Window::Last(20))];
    stops.changes = open(Window::Whole(20));
    let question = Mark::State(State::Question);
    let mut stale = of(Vec::new(), vec![stopped, question]);
    stale.depth = last(50);
    stale.history = Some(Window::Last(50));
    stale.changes = open(Window::Last(10));
    let running = Mark::State(State::Running);
    let overlap = of(Vec::new(), vec![running, Mark::Act(Act::Approve)]);
    let both = "OpenWorkEventsChanges";
    let noted = "OpenWorkEventsChangesNotes";
    vec![
        ("the factory's poll", both, poll, u32::MAX),
        ("tehas epics", "OpenWork", all(), 1000),
        ("the industry's queue", noted, queue, 2000),
        ("the millwright's stops", both, stops, 200),
        ("the millwright's stale sweep", noted, stale, 100),
        ("the millwright's overlap", "OpenWork", overlap, 200),
    ]
}

/// What the open work costs each caller: one request for every 25 open
/// issues, so 1 at 25, 3 at 60, 4 at 100 and 20 at 500, each page asked
/// once under the mark of the page before it. None of the asks is
/// refused, and each answers to the last issue of the last page, which
/// alone carries the mark a narrowing ask takes. These issues are quiet:
/// one with more history than its page holds costs its own reads more.
#[test]
fn the_open_work_of_every_caller_costs_one_request_for_25_open_issues() {
    for (open, requests) in [(25u64, 1u64), (60, 3), (100, 4), (500, 20)] {
        for (caller, document, ask, bound) in open_work_asks() {
            let marks = [&ask.filter.carrying[..], &ask.filter.carrying_any[..]].concat();
            let label = marks.first().and_then(crate::table::label).unwrap_or("bug");
            let answers = (0..requests)
                .map(|page| {
                    let (from, to) = (page * 25 + 1, open.min((page + 1) * 25));
                    let mut nodes = quiet_pages(from, to + 1 - from);
                    if to == open {
                        let node = nodes.last_mut().expect("a page has a node");
                        node["labels"] = labels_of(&[(label, "L1")]);
                        node["events"] = events_of(vec![at(label, "2026-01-04T00:00:00Z", false)]);
                    }
                    let mark = format!("c{}", page + 1);
                    reply(queue_marked(&nodes, open, to < open, Some(&mark)))
                })
                .collect();
            let (got, asked) = through(answers, || Board::default().open_work(ask, bound));
            let got = got.map_err(|why| format!("{caller}, {open} open: {}", word(&why)));
            let got = got.expect("no ask of a caller is refused");
            let first = if marks.is_empty() { 1 } else { open };
            let want: Vec<String> = (first..=open).map(|no| no.to_string()).collect();
            assert_eq!(keys_of(&got.items), want, "{caller}, {open} open");
            assert!(got.items.iter().all(|(_, item)| item.is_ok()), "{caller}");
            assert_eq!(asked.len() as u64, requests, "{caller}, {open} open");
            for (page, request) in asked.iter().enumerate() {
                let (name, words) = question_of(request);
                assert_eq!(name, document, "{caller}");
                let text = &crate::corpus::document(&name).expect("a document").text;
                let of_25 = match words.get("first") {
                    Some(size) => size == "25" && text.contains("first: $first"),
                    None => text.contains("issues(states: [OPEN], first: 25,"),
                };
                assert!(of_25, "{caller}: a page holds 25");
                let mark = (page > 0).then(|| serde_json::json!(format!("c{page}")));
                assert_eq!(words.get("cursor"), mark.as_ref(), "{caller}, page {page}");
            }
        }
    }
}

// ---------------------------------- one ticket's apart read refused, and
// the walks of one ticket behind the gate of the open work's own entry.

/// The keys of the items that answer whole, and of those unread as cut.
fn whole_and_cut(got: &wit_site::OpenWork) -> (Vec<&str>, Vec<&str>) {
    let kept = |cut: bool| {
        got.items
            .iter()
            .filter(|(_, item)| match item {
                Ok(_) => !cut,
                Err(outcome) => cut && unread_as(outcome, Unread::Cut),
            })
            .map(|(key, _)| match key {
                wit_site::TicketKey::Number(word) | wit_site::TicketKey::Key(word) => word.as_str(),
            })
            .collect()
    };
    (kept(false), kept(true))
}

/// The host's refusal of a request, before it is sent.
fn refusal() -> Result<Answer, Error> {
    Err(Error::Refused(Rule::Body))
}

/// The one report of a read whose apart reads were refused.
fn refused_once(handle: &Board) {
    let rows = Board::take_reports(handle);
    assert_eq!(rows.len(), 1, "the refusal is reported");
    assert_eq!(rows[0].calls, 1, "once for the read");
    assert_eq!(
        word(&rows[0].outcome),
        outcome_word(Outcome::Refused(Refusal::Invalid))
    );
}

/// A refused apart read is the word of the one ticket it was asked for:
/// that ticket answers the refusal, never a cut, on the first page of
/// its walk and on a later one, never read as whole with a part of its
/// history, and the tickets before and after it answer, another busy one
/// among them.
#[test]
fn a_refused_apart_read_leaves_its_ticket_unread_and_the_queue_answers() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = |no: u64| carrying(label, no, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let plain = |no: u64| queue_node(no, no_labels(), no_events(), no_closers(), None, None);
    let events = |no: u64, earlier: bool| {
        reply(events_last(
            no,
            vec![marked(label, "L1", "2026-01-03T00:00:00Z", false)],
            earlier,
            earlier.then_some("c_back"),
        ))
    };
    for refused_walk in [vec![refusal()], vec![events(7, true), refusal()]] {
        let mut replies = vec![reply(queue_body(
            &[plain(6), busy(7), busy(8), plain(9)],
            4,
            false,
        ))];
        replies.extend(refused_walk);
        replies.push(events(8, false));
        let handle = Board::default();
        let (got, _) = through(replies, || handle.open_work(history_ask(), 50));
        let got = got.expect("the queue answers beside the refused ticket");
        assert_eq!(
            keys_of(&got.items),
            ["6", "7", "8", "9"],
            "none is left out"
        );
        assert_eq!(
            whole_and_cut(&got),
            (vec!["6", "8", "9"], vec![]),
            "the refused ticket alone is not whole, and none is cut"
        );
        assert_eq!(not_whole(&got), [refused_word("7")]);
        refused_once(&handle);
    }
}

/// Refused notes of one ticket are its own word too, its refusal and
/// never a cut, on both roads that ask them apart: the whole depth, and
/// the page refused for its size at the floor.
#[test]
fn refused_notes_of_one_ticket_leave_it_unread_and_the_queue_answers() {
    let all = wit_site::BoardAsk {
        depth: world::Depth::All,
        ..board_ask(any_filter())
    };
    let whole = vec![
        reply(queue_body(&quiet_pages(1, 3), 3, false)),
        twin_of(1),
        refusal(),
        twin_of(3),
    ];
    let floor = refused_page_with_twins(vec![twin_of(1), refusal(), twin_of(3)]);
    for (ask, replies) in [(all, whole), (last_notes(100), floor)] {
        let handle = Board::default();
        let (got, _) = through(replies, || handle.open_work(ask, 50));
        let got = got.expect("the queue answers beside the refused notes");
        refused_once(&handle);
        assert_eq!(
            whole_and_cut(&got),
            (vec!["1", "3"], vec![]),
            "the ticket whose notes were refused alone is not whole, and none is cut"
        );
        assert_eq!(not_whole(&got), [refused_word("2")]);
    }
}

/// The key and the world's word of each item that does not answer whole.
fn not_whole(got: &wit_site::OpenWork) -> Vec<(String, String)> {
    got.items
        .iter()
        .filter_map(|(key, item)| {
            let key = match key {
                wit_site::TicketKey::Number(word) | wit_site::TicketKey::Key(word) => word.clone(),
            };
            item.as_ref().err().map(|outcome| (key, word(outcome)))
        })
        .collect()
}

/// An apart read GitHub answers with errors at the top level and no
/// data is the site's refusal of that one ticket's read: the ticket
/// answers the refusal it got, never `Unread(Cut)`, which says its
/// answer is longer than its bound. Its neighbours answer whole, and
/// the refusal is recorded once for the read. So on the history's
/// first page, on a later one, and on the notes read apart.
#[test]
fn an_apart_read_the_site_refuses_is_that_tickets_refusal_never_its_cut() {
    use super::handle::refused_answers::{EXCESSIVE_PAGINATION, UNKNOWN_KIND};
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = |no: u64| carrying(label, no, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let plain = |no: u64| queue_node(no, no_labels(), no_events(), no_closers(), None, None);
    let events = |no: u64, earlier: bool| {
        reply(events_last(
            no,
            vec![marked(label, "L1", "2026-01-03T00:00:00Z", false)],
            earlier,
            earlier.then_some("c_back"),
        ))
    };
    for (body, refusal) in [
        (EXCESSIVE_PAGINATION, Refusal::Invalid),
        (UNKNOWN_KIND, Refusal::Unknown),
    ] {
        let refused = || reply(body.to_vec());
        let mut roads = Vec::new();
        for walk in [vec![refused()], vec![events(7, true), refused()]] {
            let mut replies = vec![reply(queue_body(
                &[plain(6), busy(7), busy(8), plain(9)],
                4,
                false,
            ))];
            replies.extend(walk);
            replies.push(events(8, false));
            roads.push((history_ask(), replies, "7", vec!["6", "8", "9"]));
        }
        let all = wit_site::BoardAsk {
            depth: world::Depth::All,
            ..board_ask(any_filter())
        };
        let notes = vec![
            reply(queue_body(&quiet_pages(1, 3), 3, false)),
            twin_of(1),
            refused(),
            twin_of(3),
        ];
        roads.push((all, notes, "2", vec!["1", "3"]));
        let want = outcome_word(Outcome::Refused(refusal));
        for (ask, replies, no, whole) in roads {
            let handle = Board::default();
            let (got, _) = through(replies, || handle.open_work(ask, 50));
            let got = got.expect("the queue answers beside the refused ticket");
            assert_eq!(
                not_whole(&got),
                [(no.to_string(), want.clone())],
                "the refused ticket alone answers, with the refusal it got"
            );
            assert_eq!(whole_and_cut(&got), (whole, vec![]), "none is cut");
            let rows = Board::take_reports(&handle);
            assert_eq!(rows.len(), 1, "the refusal is reported");
            assert_eq!(rows[0].calls, 1, "once for the read");
            assert_eq!(word(&rows[0].outcome), want);
        }
    }
}

/// The item of the key, answering the host's refusal of its request.
fn refused_word(no: &str) -> (String, String) {
    (
        no.to_string(),
        outcome_word(Outcome::Refused(Refusal::Invalid)),
    )
}

/// Two issues refused in one read, in their events or in their notes,
/// each answer the refusal, and the read reports the refusal once. The
/// issue between them is still asked and answers.
#[test]
fn two_refused_issues_of_one_read_are_reported_once() {
    let histories = (Project::of(4, [(1, 2), (2, 2), (3, 2)]), poll_ask());
    let notes = (Project::of(4, []), every_note());
    for (project, ask) in [histories, notes] {
        let handle = Board::default();
        let (got, asked) = answering(
            "board.open_work",
            move |request| {
                let (_, words) = question_of(request);
                let no = words.get("number").and_then(|no| no.as_str());
                if apart_ask(request) && ["1", "3"].map(Some).contains(&no) {
                    return refusal();
                }
                project.answer(request)
            },
            || handle.open_work(ask, 50),
        );
        let got = got.expect("the queue answers beside the refused issues");
        assert_eq!(whole_and_cut(&got), (vec!["2", "4"], vec![]));
        assert_eq!(not_whole(&got), [refused_word("1"), refused_word("3")]);
        let refused = |no: &str| {
            let of = |r: &&Outbound| question_of(r).1.get("number").is_some_and(|n| n == no);
            asked.iter().filter(of).count()
        };
        assert_eq!((refused("1"), refused("3")), (1, 1), "both were asked");
        refused_once(&handle);
    }
}

/// A refusal of the queue's own document ends the read, on the first
/// page and on a later one: no list of a part stands for the queue. It
/// is recorded once.
#[test]
fn a_refusal_of_the_queues_own_document_ends_the_read() {
    let first = reply(queue_body(&queue_nodes(1, 25), 30, true));
    for replies in [vec![refusal()], vec![first, refusal()]] {
        let handle = Board::default();
        let (got, _) = through(replies, || handle.open_work(history_ask(), 50));
        let got = got.expect_err("the queue itself was refused");
        assert_eq!(
            word(&got),
            outcome_word(Outcome::Refused(Refusal::Invalid)),
            "{got:?}"
        );
        assert_eq!(Board::take_reports(&handle).len(), 1, "recorded once");
    }
}

/// The open work's own entry takes the walk of a busy ticket's events:
/// behind its gate the ticket reads whole over both pages, and every
/// page of the walk gives the number.
#[test]
fn the_open_work_reads_a_busy_ticket_behind_its_own_gate() {
    let label = crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label");
    let busy = carrying(label, 7, vec![at(label, "2026-01-02T00:00:00Z", true)]);
    let mate = queue_node(8, no_labels(), no_events(), no_closers(), None, None);
    let page = |at: &str, removal: bool, mark: Option<&str>| {
        reply(events_last(
            7,
            vec![marked(label, "L1", at, removal)],
            mark.is_some(),
            mark,
        ))
    };
    let (got, asked) = behind(
        "board.open_work",
        vec![
            reply(queue_body(&[busy, mate], 2, false)),
            page("2026-01-02T00:00:00Z", true, Some("c_back")),
            page("2026-01-03T00:00:00Z", false, None),
        ],
        || Board::default().open_work(history_ask(), 50),
    );
    let got = got.expect("the gate takes every document of the walk");
    let work = got.items[0].1.as_ref().expect("the busy ticket is whole");
    assert_eq!(work.ticket.history.items.len(), 2, "both pages are read");
    assert!(got.items[1].1.is_ok(), "its page-mate answers");
    assert_eq!(
        question_of(&asked[1]),
        ("IssueEventsLast".to_string(), words(&[("number", "7")]))
    );
    assert_eq!(
        question_of(&asked[2]),
        (
            "IssueEventsLast".to_string(),
            words(&[("number", "7"), ("cursor", "c_back")])
        )
    );
}

/// The open work's own entry takes the one-ticket notes document, which
/// the whole depth asks for every ticket of the page.
#[test]
fn the_open_work_reads_every_note_behind_its_own_gate() {
    let ask = wit_site::BoardAsk {
        depth: world::Depth::All,
        ..board_ask(any_filter())
    };
    let (got, asked) = behind(
        "board.open_work",
        vec![
            reply(queue_body(&quiet_pages(1, 2), 2, false)),
            twin_of(1),
            twin_of(2),
        ],
        || Board::default().open_work(ask, 50),
    );
    let got = got.expect("the gate takes the notes document");
    assert_eq!(whole_and_cut(&got), (vec!["1", "2"], vec![]));
    assert_eq!(twin_count(&asked), 2, "one ask a ticket");
}

// ---------------------------------- the room of the queue's own pages
// beside the issues read apart.

/// A project of open issues, numbered from 1 and read 25 to a page, of
/// which some hold more pages of events or of notes than a queue page.
#[derive(Clone, Default)]
struct Project {
    open: u64,
    /// The pages of events of the busy issues.
    events: std::collections::BTreeMap<u64, u64>,
    /// The pages of notes of the issues that have more than one.
    notes: std::collections::BTreeMap<u64, u64>,
    /// The pages of events the queue page counts, where it is not what
    /// the issue's own document holds.
    counted: std::collections::BTreeMap<u64, u64>,
    /// The labels of the busy issues that carry another than the epic's.
    labels: std::collections::BTreeMap<u64, &'static str>,
    /// Whether the twins that carry the notes are always too large.
    heavy: bool,
    /// The apart ask, counted from 1, from which on the site gives out,
    /// and how.
    gives_out: Option<(usize, Result<Answer, Error>)>,
}

impl Project {
    /// The project of so many open issues, each of `busy` with its pages
    /// of events.
    fn of(open: u64, busy: impl IntoIterator<Item = (u64, u64)>) -> Project {
        Project {
            open,
            events: busy.into_iter().collect(),
            ..Project::default()
        }
    }

    fn label() -> &'static str {
        crate::table::label(&wit_site::Mark::Epic).expect("the epic has a label")
    }

    /// The label a busy issue carries.
    fn label_of(&self, no: u64) -> &'static str {
        self.labels.get(&no).copied().unwrap_or_else(Self::label)
    }

    /// The issue as the queue page gives it, its notes' newest window
    /// beside it.
    fn node(&self, no: u64) -> serde_json::Value {
        let mark = self.label_of(no);
        let node = match self.counted.get(&no).or_else(|| self.events.get(&no)) {
            None => queue_node(no, no_labels(), no_events(), no_closers(), None, None),
            Some(pages) => carrying_window(
                mark,
                no,
                events_counted(
                    vec![at(mark, "2026-01-04T00:00:00Z", false)],
                    pages * 100,
                    true,
                    Some("e1"),
                ),
            ),
        };
        noted(node, notes_conn(Vec::new(), 0, false, None))
    }

    /// The answer to one request, by what it asks.
    fn answer(&self, request: &Outbound) -> Result<Answer, Error> {
        let (operation, words) = question_of(request);
        let named = |word: &str| words.get(word).and_then(|value| value.as_str());
        // A mark of this site is a letter and the page it ends.
        let page = ["cursor", "before"]
            .into_iter()
            .find_map(named)
            .map_or(0, |mark| mark[1..].parse::<u64>().expect("a mark it gave"));
        let no = || named("number").expect("a number").parse().expect("digits");
        match operation.as_str() {
            "IssueEventsLast" => {
                let no: u64 = no();
                let more = page + 1 < self.events[&no];
                let mark = format!("e{}", page + 1);
                let event = at(self.label_of(no), "2026-01-03T00:00:00Z", false);
                reply(events_last(no, vec![event], more, more.then_some(&mark)))
            }
            "OneTicketNotes" => {
                let no: u64 = no();
                let pages = self.notes.get(&no).copied().unwrap_or(1);
                let more = page + 1 < pages;
                let mark = format!("n{}", page + 1);
                let note = a_note(no * 1_000 + page, "a note");
                let window = notes_conn(vec![note], pages * 100, more, more.then_some(&mark));
                reply(twin_answer(no, window))
            }
            queue if self.heavy && queue.ends_with("Notes") => Err(Error::TooLarge),
            _ => {
                let from = page * 25 + 1;
                let to = self.open.min(from + 24);
                let nodes: Vec<_> = (from..=to).map(|no| self.node(no)).collect();
                let mark = format!("c{}", page + 1);
                reply(queue_marked(&nodes, self.open, to < self.open, Some(&mark)))
            }
        }
    }

    /// The open work of the project read by `handle` behind its own gate.
    fn read(
        self,
        handle: &Board,
        ask: wit_site::BoardAsk,
    ) -> (Answered<wit_site::OpenWork>, Vec<Outbound>) {
        let mut apart = 0usize;
        answering(
            "board.open_work",
            move |request| {
                if apart_ask(request) {
                    apart += 1;
                    if let Some((_, word)) = self.gives_out.as_ref().filter(|(at, _)| apart >= *at)
                    {
                        return word.clone();
                    }
                }
                self.answer(request)
            },
            || handle.open_work(ask, u32::MAX),
        )
    }
}

type Answered<T> = Result<T, wit_site::Outcome>;

/// Whether a request asks one issue's own document.
fn apart_ask(request: &Outbound) -> bool {
    ["IssueEventsLast", "OneTicketNotes"].contains(&operation_of(request).as_str())
}

/// The apart asks among the requests.
fn aparts(asked: &[Outbound]) -> usize {
    asked.iter().filter(|request| apart_ask(request)).count()
}

/// The dispatcher's ask of the history: every mark whole beside the
/// newest title.
fn poll_ask() -> wit_site::BoardAsk {
    use wit_site::{HappenedKind as K, Window};
    wit_site::BoardAsk {
        history_by_kind: vec![
            (K::Marked, Window::Whole(1000)),
            (K::Unmarked, Window::Whole(1000)),
            (K::Retitled, Window::Last(1)),
        ],
        ..board_ask(any_filter())
    }
}

/// The ask of every note.
fn every_note() -> wit_site::BoardAsk {
    wit_site::BoardAsk {
        depth: world::Depth::All,
        ..board_ask(any_filter())
    }
}

/// The numbers as the answer gives them.
fn numbers(of: impl IntoIterator<Item = u64>) -> Vec<String> {
    of.into_iter().map(|no| no.to_string()).collect()
}

/// Fifty busy issues on the first two pages and quiet ones on the third:
/// the third page is read and every quiet issue answers. The busy ones
/// the room holds are whole, the rest cut, none left out.
#[test]
fn fifty_busy_issues_leave_the_queues_next_page_its_room() {
    let project = Project::of(75, (1..=50).map(|no| (no, 2)));
    let (got, asked) = project.read(&Board::default(), poll_ask());
    let got = got.expect("the queue is read to its last page");
    assert_eq!(keys_of(&got.items), numbers(1..=75), "in the list's order");
    let (whole, cut) = whole_and_cut(&got);
    assert_eq!(whole, numbers((1..=15).chain(51..=75)));
    assert_eq!(cut, numbers(16..=50));
    assert_eq!(aparts(&asked), 30, "the room of all apart reads");
    assert!(!asked[..3].iter().any(apart_ask), "the queue is read first");
}

/// One issue of ninety eight pages of events on the first of two queue
/// pages is cut alone: every neighbour answers on both pages, another
/// busy one among them, and the long one is asked nothing.
#[test]
fn one_issue_of_many_pages_is_cut_alone_and_its_neighbours_answer() {
    let project = Project::of(50, [(3, 98), (4, 2)]);
    let (got, asked) = project.read(&Board::default(), poll_ask());
    let got = got.expect("the queue is read to its last page");
    let (whole, cut) = whole_and_cut(&got);
    assert_eq!(whole, numbers((1..=50).filter(|no| *no != 3)));
    assert_eq!(cut, ["3"]);
    assert_eq!(aparts(&asked), 2, "the neighbour's own two pages");
}

/// The notes read apart leave the queue its room too, at the whole depth
/// and where the page that carries them is too large: each of four queue
/// pages is read, the issues the room holds answer with their notes and
/// the rest are cut.
#[test]
fn the_notes_read_apart_leave_the_queues_next_page_its_room() {
    for (ask, heavy) in [(every_note(), false), (last_notes(100), true)] {
        let project = Project {
            heavy,
            ..Project::of(100, [])
        };
        let (got, asked) = project.read(&Board::default(), ask);
        let got = got.expect("the queue is read to its last page");
        assert_eq!(keys_of(&got.items), numbers(1..=100));
        let (whole, cut) = whole_and_cut(&got);
        assert_eq!(whole, numbers(1..=30));
        assert_eq!(cut, numbers(31..=100));
        assert_eq!(aparts(&asked), 30, "the room of all apart reads");
    }
}

/// One issue of ninety six pages of notes, the most the call itself could
/// hold at the front of the list, on the first of two queue pages is cut
/// alone, by its first page's own count.
#[test]
fn one_issue_of_many_pages_of_notes_is_cut_alone() {
    let project = Project {
        notes: [(1, 96)].into(),
        ..Project::of(28, [])
    };
    let (got, asked) = project.read(&Board::default(), every_note());
    let got = got.expect("the queue is read to its last page");
    let (whole, cut) = whole_and_cut(&got);
    assert_eq!(whole, numbers(2..=28));
    assert_eq!(cut, ["1"]);
    assert_eq!(aparts(&asked), 28, "one ask an issue");
}

/// An issue of exactly ten pages is read whole, of events and of notes
/// alike, and one of eleven is cut, never given as whole: also where the
/// queue page counted fewer than the issue's own document holds.
#[test]
fn an_issue_of_the_bound_is_whole_and_one_past_it_is_cut() {
    let read = |project: Project, ask: wit_site::BoardAsk| {
        let (got, asked) = project.read(&Board::default(), ask);
        (got.expect("the queue answers"), aparts(&asked))
    };
    let (got, asked) = read(Project::of(2, [(1, 10)]), poll_ask());
    let work = got.items[0].1.as_ref().expect("ten pages are whole");
    assert_eq!(work.ticket.history.items.len(), 10, "an event of each page");
    assert!(!work.ticket.history.more, "to the history's end");
    assert_eq!(asked, 10);
    let (got, asked) = read(Project::of(2, [(1, 11)]), poll_ask());
    assert_eq!(whole_and_cut(&got), (vec!["2"], vec!["1"]));
    assert_eq!(asked, 0, "by the queue page's count");
    let miscounted = Project {
        counted: [(1, 2)].into(),
        ..Project::of(2, [(1, 11)])
    };
    let (got, asked) = read(miscounted, poll_ask());
    assert_eq!(whole_and_cut(&got), (vec!["2"], vec!["1"]));
    assert_eq!(asked, 10, "the walk itself stops at the bound");
    let noted = |pages| Project {
        notes: [(1, pages)].into(),
        ..Project::of(2, [])
    };
    let (got, _) = read(noted(10), every_note());
    let work = got.items[0].1.as_ref().expect("ten pages are whole");
    assert_eq!(ticket_comments(work).items.len(), 10, "a note of each page");
    assert!(!ticket_comments(work).more, "to the first note");
    let (got, _) = read(noted(11), every_note());
    assert_eq!(whole_and_cut(&got), (vec!["2"], vec!["1"]));
}

/// The longest queue the walk turns, eighty pages, reads to its end
/// beside busy issues on its first page: they take what the call has
/// left and no more.
#[test]
fn the_longest_queue_reads_to_its_end_beside_busy_issues() {
    let project = Project::of(2_000, (1..=12).map(|no| (no, 2)));
    let (got, asked) = project.read(&Board::default(), poll_ask());
    let got = got.expect("the queue is read to its last page");
    let (whole, cut) = whole_and_cut(&got);
    assert_eq!(whole, numbers((1..=9).chain(13..=2_000)));
    assert_eq!(cut, ["10", "11", "12"]);
    assert_eq!(asked.len(), 98, "eighty pages and nine walks of two");
}

/// A site that gives out in an apart read, by a timeout, a failure of its
/// own or a spent limit, finds the queue read: every quiet issue answers,
/// and the ones read before it. The issue it met and the ones after it
/// are cut, no further request goes out, and the report names what
/// happened.
#[test]
fn a_site_that_gives_out_after_the_queue_leaves_the_neighbours_answers() {
    use tehas_ports::{At, Passing, Pool, Sent};
    let late = Err(Error::Timeout(
        crate::bindings::tehas::adapter::outcome::Sent::Maybe,
    ));
    let limit = [
        ("x-ratelimit-remaining", "0"),
        ("x-ratelimit-reset", "12345"),
    ];
    let unavailable = |why| Outcome::Unavailable {
        why,
        sent: Sent::Maybe,
    };
    let spent = Outcome::Spent {
        pool: Pool::Calls,
        until: At::new(12345),
    };
    for (word_of_site, want) in [
        (late, unavailable(Passing::Timeout)),
        (answered(502, &[], b"{}"), unavailable(Passing::Server)),
        (answered(403, &limit, b"{}"), spent),
    ] {
        let project = Project {
            gives_out: Some((4, word_of_site)),
            ..Project::of(30, [(1, 2), (2, 2), (3, 2)])
        };
        let handle = Board::default();
        let (got, asked) = project.read(&handle, poll_ask());
        let got = got.expect("the queue was read before it");
        let (whole, cut) = whole_and_cut(&got);
        assert_eq!(whole, numbers([1].into_iter().chain(4..=30)), "{want:?}");
        assert_eq!(cut, ["2", "3"], "{want:?}");
        assert_eq!(aparts(&asked), 4, "nothing is asked after it");
        let rows = Board::take_reports(&handle);
        assert_eq!(rows.len(), 1, "reported once");
        assert_eq!(word(&rows[0].outcome), outcome_word(want));
    }
}

/// An actor signed out or denied in an apart read is no issue's word: it
/// ends the read.
#[test]
fn a_lost_actor_in_an_apart_read_still_ends_the_read() {
    for (status, want) in [(401, Outcome::SignedOut), (403, Outcome::Forbidden)] {
        let project = Project {
            gives_out: Some((1, answered(status, &[], b"{}"))),
            ..Project::of(30, [(1, 2)])
        };
        let (got, _) = project.read(&Board::default(), poll_ask());
        let got = got.expect_err("the actor's word ends the read");
        assert_eq!(word(&got), outcome_word(want));
    }
}

/// The denial of one issue's apart read is told in one line that names
/// the issue, for its events and for its notes, and reported once.
#[test]
fn a_denied_apart_read_names_its_issue() {
    // The answer of tests/recorded/rate/rest/forbidden-403.answer.
    let denial = answered(
        403,
        &[
            ("x-ratelimit-remaining", "4999"),
            ("x-ratelimit-reset", "1797500000"),
        ],
        br#"{"message":"Resource not accessible by integration"}"#,
    );
    let events = Project::of(30, [(7, 2)]);
    let notes = Project::of(30, []);
    for (project, ask, at, issue) in [(events, poll_ask(), 1, "7"), (notes, every_note(), 4, "4")] {
        let project = Project {
            gives_out: Some((at, denial.clone())),
            ..project
        };
        let _ = crate::wit_shell::told_lines();
        let handle = Board::default();
        let (got, _) = project.read(&handle, ask);
        let got = got.expect_err("the denial ends the read");
        assert_eq!(word(&got), outcome_word(Outcome::Forbidden));
        assert_eq!(
            crate::wit_shell::told_lines(),
            [format!(
                "open work not read: GitHub denied the read of issue {issue}"
            )]
        );
        let rows = Board::take_reports(&handle);
        assert_eq!(rows.len(), 1, "reported once");
        assert_eq!(word(&rows[0].outcome), outcome_word(Outcome::Forbidden));
    }
}

/// The open work of three issues whose second is answered `answer` in its
/// apart read, and the word that issue gets: none where it is whole. The
/// read never ends, its neighbours answer, and no line tells a denial.
fn second_issue_met(
    (project, ask): (Project, wit_site::BoardAsk),
    answer: Result<Answer, Error>,
) -> Option<String> {
    let _ = crate::wit_shell::told_lines();
    let (got, _) = answering(
        "board.open_work",
        move |request| {
            let (_, words) = question_of(request);
            if apart_ask(request) && words.get("number").is_some_and(|no| no == "2") {
                return answer.clone();
            }
            project.answer(request)
        },
        || Board::default().open_work(ask, 50),
    );
    let got = got.expect("no answer about one issue ends the read");
    assert_eq!(keys_of(&got.items), numbers(1..=3));
    assert!(got.items[0].1.is_ok(), "the issue before it answers");
    assert!(crate::wit_shell::told_lines().is_empty(), "no denial");
    got.items[1].1.as_ref().err().map(word)
}

/// The two roads on which an issue is read apart: its events, and its
/// notes.
fn apart_roads() -> [(Project, wit_site::BoardAsk); 2] {
    [
        (Project::of(3, [(2, 2)]), poll_ask()),
        (Project::of(3, []), every_note()),
    ]
}

/// Nothing a person does to an issue between the queue's page and its
/// apart read comes back as a denial: an issue moved, deleted or turned
/// into a discussion is answered as no issue, with an error or without
/// one, as another number or as a 404 or 410; even an error that says
/// FORBIDDEN in an answer of 200 stays with its issue. Each is that
/// issue's own unread word. The answers are written by hand, in the shape
/// the site documents.
#[test]
fn what_happens_to_one_issue_is_never_a_denial_of_the_read() {
    let gone = |kind: &str| {
        let path = serde_json::json!(["repository", "issue"]);
        serde_json::json!({
            "data": {"repository": {"databaseId": 7001, "issue": null}},
            "errors": [site_error(path, kind)],
        })
    };
    let silent = serde_json::json!({
        "data": {"repository": {"databaseId": 7001, "issue": null}},
    });
    for road in apart_roads() {
        let elsewhere = match road.1.depth {
            world::Depth::All => twin_answer(900, notes_conn(Vec::new(), 0, false, None)),
            _ => events_last(900, Vec::new(), false, None),
        };
        let own = [Unread::Malformed, Unread::Inconsistent]
            .map(|unread| Some(outcome_word(Outcome::Unread(unread))));
        for answer in [
            reply(gone("NOT_FOUND").to_string().into_bytes()),
            reply(gone("FORBIDDEN").to_string().into_bytes()),
            reply(silent.to_string().into_bytes()),
            reply(elsewhere),
            answered(404, &[], b"{}"),
            answered(410, &[], b"{}"),
            answered(451, &[], b"{}"),
        ] {
            let met = second_issue_met(road.clone(), answer.clone());
            assert!(own.contains(&met), "{answer:?}: {met:?}");
        }
    }
}

/// A lock and a block leave the issue readable: the documents select
/// neither, and an author or an actor the site no longer names is null.
/// Such an issue is whole.
#[test]
fn an_issue_whose_people_are_not_named_is_still_whole() {
    let mut note = a_note(2_000, "a note");
    note["author"] = serde_json::Value::Null;
    let mut event = at(Project::label(), "2026-01-03T00:00:00Z", false);
    event["actor"] = serde_json::Value::Null;
    let [events, notes] = apart_roads();
    let window = notes_conn(vec![note], 1, false, None);
    assert_eq!(second_issue_met(notes, reply(twin_answer(2, window))), None);
    let page = events_last(2, vec![event], false, None);
    assert_eq!(second_issue_met(events, reply(page)), None);
}

/// No limit of the site is a denial of the read either, the first one or
/// a secondary one, as a 403, a 429 or an error in an answer of 200, with
/// a reset, a wait or the words alone: the issue it met is unread and the
/// read stands.
#[test]
fn no_limit_in_an_apart_read_is_a_denial_of_the_read() {
    let spent = [
        ("x-ratelimit-remaining", "0"),
        ("x-ratelimit-reset", "12345"),
    ];
    let left = [
        ("x-ratelimit-remaining", "50"),
        ("x-ratelimit-reset", "12345"),
    ];
    let wait = [("x-ratelimit-remaining", "50"), ("retry-after", "60")];
    let secondary = br#"{"message":"You have exceeded a secondary rate limit. Please wait a few minutes before you try again."}"#;
    let earlier = br#"{"message":"You have triggered an abuse detection mechanism. Please wait a few minutes before you try again."}"#;
    let typed = br#"{"errors":[{"type":"RATE_LIMITED","message":"API rate limit exceeded"}]}"#;
    let cut = Some(outcome_word(Outcome::Unread(Unread::Cut)));
    for road in apart_roads() {
        for answer in [
            answered(403, &spent, b"{}"),
            answered(403, &spent[..1], b"{}"),
            answered(403, &wait, b"{}"),
            answered(403, &left, secondary),
            answered(403, &[], secondary),
            answered(403, &left, earlier),
            answered(403, &[], earlier),
            answered(429, &left, b"{}"),
            answered(429, &[], b"{}"),
            answered(200, &left, typed),
        ] {
            let met = second_issue_met(road.clone(), answer.clone());
            assert_eq!(met, cut, "{answer:?}");
        }
        let met = second_issue_met(road, answered(200, &left, secondary));
        let malformed = outcome_word(Outcome::Unread(Unread::Malformed));
        assert_eq!(met, Some(malformed), "words with no data and no type");
    }
}

/// The shortest histories are read first: three long ones before a short
/// one in the list leave it its room.
#[test]
fn the_shortest_histories_are_read_first() {
    let project = Project::of(5, [(1, 10), (2, 10), (3, 10), (4, 2)]);
    let (got, _) = project.read(&Board::default(), poll_ask());
    let got = got.expect("the queue answers");
    assert_eq!(whole_and_cut(&got), (vec!["1", "2", "4", "5"], vec!["3"]));
}

/// The issues that carry a mark of the factory's own are read before any
/// other: fifteen issues of two pages each under a label of the project
/// would fill the room, and one of three pages after them in the list is
/// whole under an act, a state, a choice or the epic. Under the project's
/// own label it waits for the shorter ones and is cut.
#[test]
fn the_issues_with_a_mark_of_the_factory_are_read_first() {
    use wit_site::Mark;
    use world::{Act, Choice, State};
    let read = |label: &'static str| {
        let project = Project {
            labels: (1..=15)
                .map(|no| (no, "bug"))
                .chain([(16, label)])
                .collect(),
            ..Project::of(17, (1..=15).map(|no| (no, 2)).chain([(16, 3)]))
        };
        let (got, asked) = project.read(&Board::default(), poll_ask());
        assert!(aparts(&asked) <= 30, "the room is what it was");
        got.expect("the queue answers")
    };
    for mark in [
        Mark::Act(Act::Approve),
        Mark::State(State::Running),
        Mark::Choice(Choice::Lean),
        Mark::Epic,
    ] {
        let got = read(crate::table::label(&mark).expect("a mark of the factory"));
        assert_eq!(keys_of(&got.items), numbers(1..=17), "in the list's order");
        let (whole, cut) = whole_and_cut(&got);
        assert_eq!(whole, numbers((1..=13).chain([16, 17])), "{mark:?}");
        assert_eq!(cut, ["14", "15"], "{mark:?}");
    }
    let got = read("help wanted");
    let (whole, cut) = whole_and_cut(&got);
    assert_eq!(whole, numbers((1..=15).chain([17])));
    assert_eq!(cut, ["16"], "a label of the project gives no turn");
}

/// The same turn for the notes read apart: past the room of thirty, the
/// last issue of the list is read where it carries the factory's mark.
#[test]
fn the_notes_of_an_issue_with_a_mark_of_the_factory_are_read_first() {
    let site = Project::of(40, []);
    let (got, asked) = answering(
        "board.open_work",
        move |request| {
            let answer = site.answer(request)?;
            if apart_ask(request) {
                return Ok(answer);
            }
            let mut page: serde_json::Value =
                serde_json::from_slice(&answer.body).expect("a queue page");
            let nodes = page["data"]["repository"]["issues"]["nodes"].as_array_mut();
            for node in nodes.expect("the page's issues") {
                if node["number"] == 40 {
                    node["labels"] = labels_of(&[(Project::label(), "L1")]);
                }
            }
            reply(page.to_string().into_bytes())
        },
        || Board::default().open_work(every_note(), u32::MAX),
    );
    let got = got.expect("the queue answers");
    let (whole, _) = whole_and_cut(&got);
    assert_eq!(whole, numbers((1..=29).chain([40])));
    assert_eq!(aparts(&asked), 30, "the room of all apart reads");
}

/// An issue the ask's filter leaves out takes no room: it is asked
/// nothing apart and answers no item.
#[test]
fn an_issue_the_filter_leaves_out_is_asked_nothing_apart() {
    let ask = wit_site::BoardAsk {
        filter: filter_of(
            None,
            vec![wit_site::Mark::Project("bug".to_string())],
            Vec::new(),
            None,
            None,
        ),
        ..poll_ask()
    };
    let (got, asked) = Project::of(30, [(1, 2), (2, 11)]).read(&Board::default(), ask);
    let got = got.expect("the queue answers");
    assert!(got.items.is_empty(), "no issue carries the mark asked");
    assert_eq!(asked.len(), 2, "the queue's own pages alone");
}

/// An ask of last windows alone reads an issue of any length whole where
/// its newest page fills them: the bound is of the pages turned.
#[test]
fn a_window_the_newest_page_fills_reads_a_long_history_whole() {
    let ask = wit_site::BoardAsk {
        history: Some(wit_site::Window::Last(1)),
        ..board_ask(any_filter())
    };
    let (got, asked) = Project::of(2, [(1, 98)]).read(&Board::default(), ask);
    let got = got.expect("the queue answers");
    assert_eq!(whole_and_cut(&got), (vec!["1", "2"], vec![]));
    assert_eq!(aparts(&asked), 1);
}
