    use super::*;
    use super::super::wit_site::GuestTickets;

    /// Each filtered read keeps its filter and answers the ports'
    /// `Refused(Unsupported)`, through its handle and before any request,
    /// for a filter its document cannot express. The rules: `count` and
    /// `recent` ask the site's search, which carries open or closed and
    /// every mark of `carrying`, and no kind, target or `carrying_any`;
    /// `list` asks the issues list, which carries open or closed, one
    /// mark (its labels take any of several, never every one) and the
    /// target, and no kind or `carrying_any`; `closed-since` asks the
    /// closed issues since a time, which carries no mark, kind or target,
    /// and a filter that asks for open tickets is `Refused(Invalid)`. A
    /// mark of no word is the caller's bad input, `Refused(Invalid)`. A
    /// filter each read can express asks the host once.
    #[test]
    fn a_filter_the_document_cannot_express_is_refused_before_any_request() {
        use crate::bindings::tehas::adapter::outcome::State;
        let epic = || wit_site::Mark::Epic;
        let running = || wit_site::Mark::State(State::Running);
        let any_of = || filter_of(None, Vec::new(), vec![epic(), running()], None, None);
        let kind = || {
            filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Bug),
                None,
            )
        };
        let target = || filter_of(None, Vec::new(), Vec::new(), None, Some("3".to_string()));
        let two = || filter_of(None, vec![epic(), running()], Vec::new(), None, None);
        let one = || filter_of(Some(true), vec![epic()], Vec::new(), None, None);
        let at = 1_770_000_000;
        let none = || answered(200, &[], b"{}");
        for filter in [any_of(), kind(), target()] {
            let (got, asked) = through(vec![none()], || Tickets::default().count(filter.clone()));
            refused(&got.expect_err("count refused"));
            assert!(asked.is_empty(), "count asked for {filter:?}");
            let (got, asked) = through(vec![none()], || {
                Tickets::default().recent(filter.clone(), 10)
            });
            refused(&got.expect_err("recent refused"));
            assert!(asked.is_empty(), "recent asked for {filter:?}");
        }
        for filter in [any_of(), kind(), two()] {
            let (got, asked) =
                through(vec![none()], || Tickets::default().list(filter.clone(), 50));
            refused(&got.expect_err("list refused"));
            assert!(asked.is_empty(), "list asked for {filter:?}");
        }
        for filter in [
            any_of(),
            kind(),
            target(),
            two(),
            filter_of(None, vec![epic()], Vec::new(), None, None),
        ] {
            let (got, asked) = through(vec![none()], || {
                Tickets::default().closed_since(filter.clone(), at, 50)
            });
            refused(&got.expect_err("closed-since refused"));
            assert!(asked.is_empty(), "closed-since asked for {filter:?}");
        }
        let open = filter_of(Some(true), Vec::new(), Vec::new(), None, None);
        let (got, asked) = through(vec![none()], || {
            Tickets::default().closed_since(open, at, 50)
        });
        assert!(invalid(&got.expect_err("closed-since of open tickets")));
        assert!(asked.is_empty());
        let unknown = filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None);
        let (got, asked) = through(vec![none()], || Tickets::default().count(unknown));
        assert!(invalid(&got.expect_err("a mark of no word")));
        assert!(asked.is_empty());
        // What each document expresses asks the host, once.
        let (_, asked) = through(vec![none()], || Tickets::default().count(two()));
        assert_eq!(asked.len(), 1, "count of every one of two marks");
        let (_, asked) = through(vec![none()], || Tickets::default().recent(two(), 10));
        assert_eq!(asked.len(), 1, "recent of every one of two marks");
        let (_, asked) = through(vec![none()], || Tickets::default().list(one(), 50));
        assert_eq!(asked.len(), 1, "list of one mark");
        let (_, asked) = through(vec![none()], || Tickets::default().list(target(), 50));
        assert_eq!(asked.len(), 1, "list of a target");
        let closed = filter_of(Some(false), Vec::new(), Vec::new(), None, None);
        let (_, asked) = through(vec![none()], || {
            Tickets::default().closed_since(closed, at, 50)
        });
        assert_eq!(asked.len(), 1, "closed-since of every close");
    }

    /// One closed ticket node of the ClosedSince document's shape, closed
    /// and last updated at the times given.
    fn closed_node(number: u64, closed: &str, updated: &str) -> String {
        format!(
            r#"{{"number":{number},"title":"r","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"https://github.com/acme/widget/issues/{number}","createdAt":"2025-01-01T00:00:00Z","updatedAt":"{updated}","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"closedAt":"{closed}","closes":{{"nodes":[]}},"subIssues":{{"totalCount":0}},"closedByPullRequestsReferences":{{"totalCount":0,"nodes":[]}}}}"#
        )
    }

    /// The closed-since document's `since` is the site's issue filter,
    /// which takes a ticket updated at or after the time, not one closed
    /// then. The read keeps the tickets whose closing time is at or after
    /// `since` alone, a ticket closed before it and touched after it left
    /// out, and only then holds the list to the bound: the ticket left out
    /// is never counted toward a cut.
    #[test]
    fn closed_since_keeps_the_tickets_closed_since_not_those_touched_since() {
        let since = 1_796_083_200; // 2026-12-01T00:00:00Z
        let body = format!(
            r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{},{},{}]}}}}}}}}"#,
            closed_node(3, "2025-06-01T00:00:00Z", "2026-12-05T00:00:00Z"),
            closed_node(4, "2026-12-01T00:00:00Z", "2026-12-01T00:00:00Z"),
            closed_node(5, "2026-12-03T00:00:00Z", "2026-12-03T00:00:00Z"),
        );
        let closed = filter_of(Some(false), Vec::new(), Vec::new(), None, None);
        let (got, asked) = through(vec![answered(200, &[], body.as_bytes())], || {
            Tickets::default().closed_since(closed.clone(), since, 2)
        });
        assert_eq!(asked.len(), 1);
        let got = got.expect("the tickets closed since");
        let numbers: Vec<String> = got
            .iter()
            .map(|ticket| format!("{:?}", ticket.digest.key))
            .collect();
        assert_eq!(
            numbers,
            [
                format!("{:?}", wit_site::TicketKey::Number("4".to_string())),
                format!("{:?}", wit_site::TicketKey::Number("5".to_string())),
            ]
        );
        assert!(got.iter().all(|ticket| ticket.closed >= since));
    }

    /// A history answer of a reopening, a closing and a marking, as a
    /// host that filled every item type would get it.
    fn history_of_three() -> Vec<u8> {
        let events = [
            r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null}"#,
            r#"{"__typename":"ClosedEvent","createdAt":"2026-01-02T00:00:00Z","actor":null,"stateReason":"COMPLETED","closer":null}"#,
            r#"{"__typename":"LabeledEvent","createdAt":"2026-01-03T00:00:00Z","actor":null,"id":"LE_1","label":{"id":"LA_1","name":"epic"}}"#,
        ];
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// `tickets.history` keeps its `only`: each kind of happening maps
    /// onto the item types of the IssueEvents document's `$types`, which
    /// the host fills from the call's `only`, and the read keeps the
    /// events of the kinds asked alone. A kind no item type gives (the
    /// priority, the unknown) and an empty `only` are the ports'
    /// `Refused(Unsupported)`, recorded on the handle's tally, before any
    /// request. None reads every kind, as before.
    #[test]
    fn a_history_keeps_its_only_and_refuses_a_kind_no_item_type_gives() {
        use wit_site::HappenedKind as K;
        // The item types each kind asks, every one a type the document
        // selects.
        assert_eq!(
            crate::reads_graphql::history_item_types(Some(&[K::Closed, K::Targeted])),
            Some(vec![
                "MILESTONED_EVENT",
                "DEMILESTONED_EVENT",
                "CLOSED_EVENT"
            ])
        );
        let every = crate::reads_graphql::history_item_types(None).expect("every type");
        assert_eq!(every.len(), 14);
        let text = &crate::corpus::document("IssueEvents")
            .expect("the history document")
            .text;
        assert!(text.contains("$types: [IssueTimelineItemsItemType!]!"));
        for item in &every {
            let typename = crate::reads_graphql::typename_of(item);
            assert!(
                text.contains(&format!("... on {typename} ")),
                "{item} is not selected"
            );
        }
        // A kind no item type gives, and an empty only, are refused.
        for only in [
            vec![K::Priority],
            vec![K::Unknown],
            vec![K::Closed, K::Priority],
            vec![],
        ] {
            assert_eq!(crate::reads_graphql::history_item_types(Some(&only)), None);
            let handle = Tickets::default();
            let (got, asked) = through(vec![answered(200, &[], &history_of_three())], || {
                handle.history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(10),
                    Some(only.clone()),
                )
            });
            refused(&got.expect_err("an only no item type gives"));
            assert!(asked.is_empty(), "history asked for {only:?}");
            assert!(
                tallied_unsupported(&Tickets::take_reports(&handle)),
                "{only:?} is not on the tally"
            );
        }
        // A subset asks once, the host filling the types, and answers the
        // events of the kinds asked alone.
        let kinds = |only: Option<Vec<K>>| {
            let (got, asked) = through(vec![answered(200, &[], &history_of_three())], || {
                Tickets::default().history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(10),
                    only,
                )
            });
            assert_eq!(asked.len(), 1);
            let sent: serde_json::Value =
                serde_json::from_slice(asked[0].body.as_deref().expect("a body")).expect("json");
            // The bytes handed to the http import are exactly the object
            // the host's gate takes: `operation` and empty `variables`,
            // nothing beside them.
            assert_eq!(
                sent,
                serde_json::json!({ "operation": "IssueEvents", "variables": {} }),
                "the history asks with exactly the object the host's gate takes"
            );
            got.expect("the history").items
        };
        let closed = kinds(Some(vec![K::Closed]));
        assert_eq!(closed.len(), 1);
        assert!(matches!(closed[0].what, world::Happened::Closed(_)));
        let two = kinds(Some(vec![K::Reopened, K::Marked]));
        assert_eq!(two.len(), 2);
        assert!(matches!(two[0].what, world::Happened::Reopened));
        assert!(matches!(two[1].what, world::Happened::Marked(_)));
        assert_eq!(kinds(None).len(), 3);
    }

    /// A history answer of nodes of asked item types that read as no kind
    /// of their own: a milestoning of a milestone not the issue's now (the
    /// issue holds none), an assignment of an account that is no user or
    /// bot, a blocker added with no blocker; beside them a demilestoning
    /// and a node of a type no kind gives.
    fn history_of_unknowns() -> Vec<u8> {
        let events = [
            r#"{"__typename":"MilestonedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null,"milestoneTitle":"v1"}"#,
            r#"{"__typename":"AssignedEvent","createdAt":"2026-01-02T00:00:00Z","actor":null,"assignee":{"__typename":"Mannequin","login":"ghost"}}"#,
            r#"{"__typename":"BlockedByAddedEvent","createdAt":"2026-01-03T00:00:00Z","actor":null,"blockingIssue":null}"#,
            r#"{"__typename":"CommentDeletedEvent","createdAt":"2026-01-04T00:00:00Z","actor":null}"#,
            r#"{"__typename":"DemilestonedEvent","createdAt":"2026-01-05T00:00:00Z","actor":null,"milestoneTitle":"v1"}"#,
        ];
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// `tickets.history` with `only` keeps the events of the kinds asked:
    /// an event of an asked item type that reads as unknown is of no kind
    /// asked and is not answered. With no `only` every event is answered,
    /// of any type, the unknown among them.
    #[test]
    fn a_history_answers_the_kinds_asked_and_every_event_for_none() {
        use wit_site::HappenedKind as K;
        let read = |only: Option<Vec<K>>| {
            let (got, asked) = through(vec![answered(200, &[], &history_of_unknowns())], || {
                Tickets::default().history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(10),
                    only,
                )
            });
            assert_eq!(asked.len(), 1);
            got.expect("the history").items
        };
        for only in [
            vec![K::Targeted],
            vec![K::Assigned],
            vec![K::BlockerAdded],
            vec![K::Targeted, K::Assigned, K::BlockerAdded],
        ] {
            let items = read(Some(only.clone()));
            assert!(
                !items
                    .iter()
                    .any(|e| matches!(e.what, world::Happened::Unknown)),
                "{only:?} answered an unknown"
            );
            for event in &items {
                assert!(
                    only.contains(&crate::reads_graphql::kind_of_happening(&event.what)),
                    "{only:?} answered {:?}",
                    event.what
                );
            }
        }
        let targeted = read(Some(vec![K::Targeted]));
        assert_eq!(targeted.len(), 1);
        assert!(matches!(targeted[0].what, world::Happened::Targeted(None)));
        assert!(read(Some(vec![K::Assigned])).is_empty());
        // No only: every event, the unknown type among them.
        let every = read(None);
        assert_eq!(every.len(), 5);
        for event in &every[..4] {
            assert!(matches!(event.what, world::Happened::Unknown));
        }
        assert!(matches!(every[4].what, world::Happened::Targeted(None)));
    }

    /// The what read, on the one aliased question of the shared number
    /// space: `what_are` asks the numbers it was given once each, alias i
    /// the i-th number, and answers each of them the item the site names
    /// at its alias: a ticket by its number, a change by its number, and
    /// a number the site holds not, the null its own NOT_FOUND scoped to
    /// the alias vouches for, `NotFound` for that number alone. A node of
    /// a type the ports carry not is that number's `Unread(Inconsistent)`
    /// alone. What names no one number fails the read: a node naming
    /// another number than the one asked at its alias, a node naming no
    /// number at all, an asked alias the answer leaves out, an alias past
    /// the numbers asked, a null no error vouches for, an error that is
    /// no NOT_FOUND, and a NOT_FOUND scoped inside a node, each
    /// `Unread(Malformed)` for every number, as when the host fails.
    /// `what_is` is the same question of the one number, a number word
    /// taken by its value. More numbers than the document's ten aliases,
    /// and a number word that is no number, ask no host.
    #[test]
    fn the_items_read_answers_what_each_number_names() {
        let issue = |n: u64| format!(r#"{{"__typename":"Issue","number":{n}}}"#);
        let pull = |n: u64| format!(r#"{{"__typename":"PullRequest","number":{n}}}"#);
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let both = aliased_answer(&[("s0", issue(7)), ("s1", pull(31))], "null");
        let (got, asked) = through(reply(both.clone()), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), "\"31\" ok".to_string()]
        );
        assert!(
            matches!(
                &got[0].1.as_ref().expect("the ticket"),
                wit_site::Item::Ticket(wit_site::TicketKey::Number(n)) if n == "7"
            ),
            "{:?}",
            got[0].1
        );
        assert!(
            matches!(&got[1].1.as_ref().expect("the change"), wit_site::Item::Change(n) if n == "31"),
            "{:?}",
            got[1].1
        );
        // A null the site's own NOT_FOUND scopes to its alias is that
        // number's NotFound alone; the rest answer.
        let gone = aliased_answer(
            &[("s0", issue(7)), ("s1", "null".to_string())],
            &format!("[{}]", not_found_at("s1")),
        );
        let (got, _) = through(reply(gone), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), format!("\"31\" {not_found}")]
        );
        // A node of a type the ports carry not is its own entry's word.
        let discussion = aliased_answer(
            &[
                ("s0", issue(7)),
                (
                    "s1",
                    r#"{"__typename":"Discussion","number":31}"#.to_string(),
                ),
            ],
            "null",
        );
        let (got, _) = through(reply(discussion), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), format!("\"31\" {inconsistent}")]
        );
        // What names no one number fails the read for every number.
        let failing = [
            // A node naming another number than the one asked at it.
            aliased_answer(&[("s0", issue(7)), ("s1", pull(40))], "null"),
            // A node naming no number at all.
            aliased_answer(
                &[
                    ("s0", issue(7)),
                    ("s1", r#"{"__typename":"PullRequest"}"#.to_string()),
                ],
                "null",
            ),
            // A null the site vouches for nowhere.
            aliased_answer(&[("s0", issue(7)), ("s1", "null".to_string())], "null"),
            // An error that is no NOT_FOUND.
            aliased_answer(
                &[("s0", issue(7)), ("s1", "null".to_string())],
                r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
            ),
            // A NOT_FOUND scoped inside a node: not the site's word that
            // it holds the item not.
            aliased_answer(
                &[("s0", issue(7)), ("s1", "null".to_string())],
                r#"[{"type":"NOT_FOUND","path":["repository","s1","number"]}]"#,
            ),
            // An alias past the numbers asked.
            aliased_answer(
                &[("s0", issue(7)), ("s1", pull(31)), ("s2", issue(5))],
                "null",
            ),
        ];
        for body in &failing {
            let (got, _) = through(reply(body.clone()), || {
                Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
            });
            assert_eq!(
                batch_words(&got),
                [format!("\"7\" {malformed}"), format!("\"31\" {malformed}")],
                "{}",
                String::from_utf8_lossy(body)
            );
        }
        // An asked alias the answer leaves out fails the read too: the
        // one alias of the question of two that the answer holds.
        let (got, _) = through(reply(aliased_answer(&[("s0", issue(7))], "null")), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            [format!("\"7\" {malformed}"), format!("\"31\" {malformed}")]
        );
        // `what_is` is the one question of the one number: the item it
        // names, the site's vouched absence, and the number word taken
        // by its value.
        let one = aliased_answer(&[("s0", issue(7))], "null");
        let (got, asked) = through(reply(one.clone()), || {
            Tickets::default().what_is("7".to_string())
        });
        assert_eq!(asked.len(), 1);
        let ticket = got.expect("the ticket");
        assert!(
            matches!(
                &ticket,
                wit_site::Item::Ticket(wit_site::TicketKey::Number(n)) if n == "7"
            ),
            "{ticket:?}"
        );
        let (got, _) = through(reply(one.clone()), || {
            Tickets::default().what_is("07".to_string())
        });
        let ticket = got.expect("the ticket by its value");
        assert!(
            matches!(
                &ticket,
                wit_site::Item::Ticket(wit_site::TicketKey::Number(n)) if n == "7"
            ),
            "{ticket:?}"
        );
        let the_pull = aliased_answer(&[("s0", pull(31))], "null");
        let (got, _) = through(reply(the_pull), || {
            Tickets::default().what_is("31".to_string())
        });
        let change = got.expect("the change");
        assert!(
            matches!(&change, wit_site::Item::Change(n) if n == "31"),
            "{change:?}"
        );
        let (got, _) = through(
            reply(aliased_answer(
                &[("s0", "null".to_string())],
                &format!("[{}]", not_found_at("s0")),
            )),
            || Tickets::default().what_is("7".to_string()),
        );
        assert_eq!(
            word(&got.expect_err("the site holds no such number")),
            not_found
        );
        for body in &failing {
            let (got, _) = through(reply(body.clone()), || {
                Tickets::default().what_is("7".to_string())
            });
            assert_eq!(
                word(&got.expect_err("the read fails whole")),
                malformed,
                "{}",
                String::from_utf8_lossy(body)
            );
        }
        // More than ten numbers, a number word that is no number, and no
        // numbers at all ask no host.
        let eleven: Vec<String> = (1..=11).map(|i| i.to_string()).collect();
        let (got, asked) = through(reply(one.clone()), || Tickets::default().what_are(eleven));
        assert!(asked.is_empty());
        assert_eq!(got.len(), 11);
        assert!(got
            .iter()
            .all(|(_, answer)| answer.as_ref().is_err_and(invalid)));
        let (got, asked) = through(reply(one.clone()), || {
            Tickets::default().what_are(vec!["7".to_string(), "x".to_string()])
        });
        assert!(asked.is_empty());
        assert_eq!(got.len(), 2);
        assert!(got
            .iter()
            .all(|(_, answer)| answer.as_ref().is_err_and(invalid)));
        let (got, asked) = through(reply(one), || Tickets::default().what_are(Vec::new()));
        assert!(asked.is_empty());
        assert!(got.is_empty());
    }

    /// The what read asks the one persisted question: the body names
    /// `Items` and gives no variable, and the host fills it as it fills
    /// the changes by number: alias k the k-th number beside `usek` true,
    /// every alias past them `0` beside false. The factory host checks
    /// the request it sends and never the numbers an answer holds, so the
    /// fill is held here, and the operation each read asks is the one
    /// the registration names.
    #[test]
    fn the_items_read_asks_the_items_document_of_the_numbers_in_flight() {
        let filled = super::recorded_transport::host_body(
            "acme",
            "widget",
            "Items",
            &by_number_words(&["21", "22"]),
        );
        let mut want = serde_json::json!({ "owner": "acme", "name": "widget" });
        for k in 0..ALIASES {
            let (n, used) = [(21, true), (22, true)]
                .get(k)
                .copied()
                .unwrap_or((0, false));
            want[format!("n{k}")] = n.into();
            want[format!("use{k}")] = used.into();
        }
        assert_eq!(filled["variables"], want);
        let issue = |n: u64| format!(r#"{{"__typename":"Issue","number":{n}}}"#);
        let both = aliased_answer(&[("s0", issue(21)), ("s1", issue(22))], "null");
        let (got, asked) = through(vec![answered(200, &[], &both)], || {
            Tickets::default().what_are(vec!["21".to_string(), "22".to_string()])
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(operation_of(&asked[0]), "Items");
        assert!(got.iter().all(|(_, answer)| answer.is_ok()));
        let one = aliased_answer(&[("s0", issue(21))], "null");
        let (got, asked) = through(vec![answered(200, &[], &one)], || {
            Tickets::default().what_is("21".to_string())
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(operation_of(&asked[0]), "Items");
        assert!(got.is_ok());
    }

    /// The ticket's number is the caller's word in the notes route's
    /// template: it must keep the mapping's `number` rule (a decimal of at
    /// most ten digits) or the read answers `Refused(Invalid)` through its
    /// handle and asks no host, so no separator, query word or empty word
    /// ever reaches the template.
    #[test]
    fn a_notes_number_that_is_no_number_is_refused_before_any_request() {
        for number in [
            "1/../../../../user",
            "",
            "12345678901",
            "1?per_page=1",
            "-1",
            "%2e%2e",
        ] {
            let key = wit_site::TicketKey::Number(number.to_string());
            let (got, asked) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
                Tickets::default().notes(key, wit_site::Window::Whole(10))
            });
            assert!(invalid(&got.expect_err("refused")), "{number:?}");
            assert!(asked.is_empty(), "{number:?} asked the host");
        }
    }

    /// The search document selects no repository of a hit, so a hit's
    /// parent cannot be told here or elsewhere: the recent and search
    /// reads refuse, `Refused(Unsupported)`, any answer in which a hit
    /// names a parent, rather than name a parent of this project as one
    /// of another. A hit with no parent answers.
    #[test]
    fn a_search_hit_with_a_parent_is_refused() {
        let parent =
            r#"{"number":20,"repository":{"databaseId":7101,"nameWithOwner":"acme/widget"}}"#;
        let with = || answered(200, &[], &search_answer(parent));
        let (got, asked) = through(vec![with()], || Tickets::default().recent(any_filter(), 10));
        refused(&got.expect_err("refused"));
        assert_eq!(asked.len(), 1);
        let (got, _) = through(vec![with()], || {
            Tickets::default().search("importer".to_string(), wit_site::Within::Titles, None, 10)
        });
        refused(&got.expect_err("refused"));
        let without = || answered(200, &[], &search_answer("null"));
        let (got, _) = through(vec![without()], || {
            Tickets::default().recent(any_filter(), 10)
        });
        assert_eq!(got.expect("the hit").items.len(), 1);
        let (got, _) = through(vec![without()], || {
            Tickets::default().search("importer".to_string(), wit_site::Within::Titles, None, 10)
        });
        assert_eq!(got.expect("the hit").items.len(), 1);
    }

    #[test]
    fn the_history_read_replays_its_recorded_exchange() {
        assert_eq!(replay_history().len(), 1);
    }

    #[test]
    fn the_ticket_read_replays_its_recorded_exchanges() {
        assert_eq!(replay_ticket().len(), 1);
    }

    #[test]
    fn the_list_read_replays_its_recorded_exchange() {
        assert_eq!(replay_list().len(), 1);
    }

    #[test]
    fn the_kinds_read_replays_its_recorded_exchange() {
        assert_eq!(replay_kinds().len(), 1);
    }
