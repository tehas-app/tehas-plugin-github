    use super::recorded_transport::{answer_of, exchanges, Form, Recorded};
    use super::*;
    use crate::transport::{failure, Answer, Error, Outbound, Rule};
    use wit_site::{
        GuestBlueprintWrites, GuestBlueprints, GuestBoard, GuestCodeHost, GuestCodeHostWrites,
        GuestTicketWrites, GuestTickets,
    };

    /// The fake host of one thread's law: the requests it was asked, and
    /// the replies it gives in turn, the last one again for every ask
    /// past them.
    type Faked = (Vec<Outbound>, Vec<Result<Answer, Error>>);

    thread_local! {
        static FAKED: RefCell<Option<Faked>> = const { RefCell::new(None) };
        static REPLAY: RefCell<Option<Recorded>> = const { RefCell::new(None) };
    }

    /// A mark gives its label as GitHub spells it, a pure function of the
    /// typed mark by the code's one table, so a write may name the label
    /// in its path; a project's own mark names itself; a mark that is no
    /// word gives none.
    #[test]
    fn a_mark_gives_its_label_as_the_calls_word() {
        use crate::bindings::tehas::adapter::outcome::{Act, State};
        assert_eq!(
            mark_words(&wit_site::Mark::State(State::Running)),
            ["tehas:running"]
        );
        assert_eq!(
            mark_words(&wit_site::Mark::State(State::NeedsPerson)),
            ["needs-human-attention"]
        );
        assert_eq!(
            mark_words(&wit_site::Mark::Act(Act::Approve)),
            ["tehas:ready"]
        );
        assert_eq!(mark_words(&wit_site::Mark::Epic), ["epic"]);
        assert_eq!(
            mark_words(&wit_site::Mark::Project("area-x".to_string())),
            ["area-x"]
        );
        assert!(mark_words(&wit_site::Mark::Unknown).is_empty());
        assert!(mark_words(&wit_site::Mark::Act(Act::Unknown)).is_empty());
    }

    /// A call's markers join its words through the render, each marker
    /// one word after the call's own; the export's render is the one
    /// render of the markers table, and a marker it cannot write gives
    /// none.
    #[test]
    fn a_calls_markers_join_its_words_through_the_render() {
        fn render(marker: &wit_site::Marker) -> Option<String> {
            match marker {
                wit_site::Marker::HoldCleared => Some("<!-- tehas:hold-cleared -->".to_string()),
                _ => None,
            }
        }
        let markers = [wit_site::Marker::HoldCleared, wit_site::Marker::Unknown];
        assert_eq!(
            marked_with(vec!["7".to_string()], &markers, render),
            ["7", "<!-- tehas:hold-cleared -->"]
        );
        assert_eq!(
            marked(vec!["7".to_string()], &markers),
            ["7", "<!-- tehas:hold-cleared -->"]
        );
        let unwritable = [wit_site::Marker::Unknown];
        assert_eq!(marked(vec!["7".to_string()], &unwritable), ["7"]);
        let edit = wit_site::MarkerEdit {
            set: vec![wit_site::Marker::HoldCleared],
            drop: Vec::new(),
        };
        assert_eq!(
            marked_with(Vec::new(), &edit.set, render),
            ["<!-- tehas:hold-cleared -->"]
        );
    }

    /// What the shell answers in a unit law: the thread's recorded host
    /// where the law replays the recorded exchanges, else the thread's
    /// fake host, or, where the law set neither, the host's refusal of a
    /// route it does not hold, so no law ever reaches the world's import.
    pub(super) fn faked(request: &Outbound) -> Result<Answer, Error> {
        let replayed = REPLAY.with(|replay| {
            replay
                .borrow_mut()
                .as_mut()
                .map(|host| host.request(request))
        });
        if let Some(answer) = replayed {
            return answer;
        }
        FAKED.with(|faked| {
            let mut faked = faked.borrow_mut();
            let Some((asked, replies)) = faked.as_mut() else {
                return Err(Error::Refused(Rule::Route));
            };
            composed_graphql_allowed(request);
            asked.push(request.clone());
            match replies.len() {
                0 => Err(Error::Refused(Rule::Route)),
                1 => replies[0].clone(),
                _ => replies.remove(0),
            }
        })
    }

    /// The unit laws that answer a graphql request with an answer
    /// composed in code rather than a recording: each holds a case no
    /// recording of the document's shape holds (a status, a site that
    /// holds nothing, a malformed, cut or inconsistent answer, a node of
    /// another number or name, the one ask a refused filter's twin makes).
    /// The list is closed: a graphql request any other unit law asks is
    /// answered by its exchange through the recorded host ([`replayed`]),
    /// or as the site not reached where a row of
    /// `tests/replay/NOT_SERVED.md` names it, or fails the law.
    ///
    /// The laws past the first twenty two each name their reason above
    /// them. They hold what an answer says, and the factory host's replay
    /// holds the request bodies alone: it checks the body each graphql
    /// exchange sends against what its gate sends, and never what an
    /// answer holds. So the answer side cases need answers composed here
    /// until recordings of them land. The list shrinks as they land under
    /// tehas-app/tehas-factory#4606.
    const COMPOSING_LAWS: &[&str] = &[
        "a_batch_answers_each_asked_key_once_in_the_order_asked",
        "a_batch_read_of_a_project_the_site_holds_not_fails_not_found",
        "a_change_filter_the_pulls_list_cannot_express_is_refused_before_any_request",
        "a_filter_the_document_cannot_express_is_refused_before_any_request",
        "a_history_answers_the_kinds_asked_and_every_event_for_none",
        "a_history_keeps_its_only_and_refuses_a_kind_no_item_type_gives",
        "a_keyed_read_asks_only_a_number_and_answers_only_that_number",
        "a_keyed_read_holds_the_item_asked_before_the_word_of_its_nodes",
        "an_open_changes_ask_the_document_cannot_answer_is_refused_before_any_request",
        "an_open_work_ask_the_document_cannot_fill_is_refused_before_any_request",
        "an_open_work_filter_the_document_cannot_express_is_refused_before_any_request",
        "an_unread_answer_names_its_word_through_the_funnel",
        "a_read_keyed_by_a_name_asks_only_a_name_the_mapping_takes_and_answers_only_that_name",
        "a_search_hit_with_a_parent_is_refused",
        "a_search_of_more_raw_nodes_than_its_first_reads_malformed",
        "a_single_read_of_a_key_the_site_holds_not_is_not_found",
        "a_single_read_of_a_project_the_site_holds_not_is_not_found",
        "a_whole_list_past_its_bound_is_cut",
        "a_window_whole_answers_within_its_bound_or_is_cut",
        // A touched issue, its body's last edit beside it: no recording
        // of the board's own reads of issue 7 exists.
        "a_work_item_is_the_ticket_with_the_queue_pages_shape_beside_it",
        "branch_checks_of_no_check_name_is_refused_before_any_request",
        "closed_since_keeps_the_tickets_closed_since_not_those_touched_since",
        "the_together_read_fails_only_where_no_one_number_is_named",
        // A node of another number or name: the changes by number.
        "the_changes_by_number_hold_each_slot_to_the_number_asked",
        // A node of another state or head: the lists the site filters.
        "a_change_of_another_state_or_head_than_asked_is_inconsistent",
        // Malformed: an answer without the project id its document selects.
        "a_changes_answer_without_its_project_id_is_malformed",
        // A page that says more follow, no recording under this key.
        "a_time_filtered_changes_read_refuses_a_page_that_says_more_follow",
        // The what read: no recording of the aliased question of items
        // stands here yet, and its answer side cases hold what no
        // recording gives.
        "the_items_read_answers_what_each_number_names",
        "the_items_read_asks_the_items_document_of_the_numbers_in_flight",
    ];

    /// A graphql request answered by the thread's fake host fails the law
    /// unless the law is one of [`COMPOSING_LAWS`]: no other law answers a
    /// graphql read with an answer composed in code. A rest request is
    /// not held here.
    fn composed_graphql_allowed(request: &Outbound) {
        if request.path != "/graphql" {
            return;
        }
        let thread = std::thread::current();
        let law = thread
            .name()
            .and_then(|name| name.rsplit("::").next())
            .unwrap_or_default();
        assert!(
            COMPOSING_LAWS.contains(&law),
            "{law}: a graphql request with no exchange and no row of \
             tests/replay/NOT_SERVED.md, answered by a composed answer"
        );
    }

    /// Runs `law` with the handles' shell answering from `replies`, and
    /// gives back what the law returned beside every request it asked.
    pub(crate) fn through<R>(
        replies: Vec<Result<Answer, Error>>,
        law: impl FnOnce() -> R,
    ) -> (R, Vec<Outbound>) {
        FAKED.with(|faked| *faked.borrow_mut() = Some((Vec::new(), replies)));
        let got = law();
        let asked = FAKED
            .with(|faked| faked.borrow_mut().take())
            .map(|(asked, _)| asked)
            .unwrap_or_default();
        (got, asked)
    }

    /// A filter that narrows nothing.
    pub(crate) fn any_filter() -> wit_site::Filter {
        wit_site::Filter {
            open: None,
            carrying: Vec::new(),
            carrying_any: Vec::new(),
            kind: None,
            target: None,
            blocker: None,
            part: None,
            mention: None,
        }
    }

    /// A SearchIssues answer of one hit, its `parent` as given (the
    /// document's own selection shape: the hit selects no repository of
    /// its own, the parent its number and its repository).
    fn search_answer(parent: &str) -> Vec<u8> {
        format!(
            r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{{"number":21,"title":"Part two","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/21","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":{parent}}}]}}}}}}"#
        )
        .into_bytes()
    }

    /// Whether an answer is the ports' `Refused(Invalid)`.
    fn invalid(outcome: &wit_site::Outcome) -> bool {
        matches!(
            outcome,
            wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
        )
    }

    /// The filters of the laws: the marks it carries every one of, the
    /// marks it carries any of, a kind and a target, each as given.
    fn filter_of(
        open: Option<bool>,
        carrying: Vec<wit_site::Mark>,
        carrying_any: Vec<wit_site::Mark>,
        kind: Option<wit_site::Kind>,
        target: Option<String>,
    ) -> wit_site::Filter {
        wit_site::Filter {
            open,
            carrying,
            carrying_any,
            kind,
            target,
            blocker: None,
            part: None,
            mention: None,
        }
    }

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

    /// A change filter that narrows nothing past the states it takes.
    fn change_filter(states: world::ChangeStates) -> wit_site::ChangeFilter {
        wit_site::ChangeFilter {
            states,
            author: None,
            head: None,
            carrying: Vec::new(),
            closing: Vec::new(),
            merged_since: None,
            updated_since: None,
            numbers: Vec::new(),
            bodies: false,
        }
    }

    /// The change filters past the states, the head and one mark, each
    /// beside its name: an author, closing blueprints, a merge time, an
    /// update time, numbers, more than one mark (the labels take a change
    /// carrying any of several, where `carrying` means every one) and
    /// bodies (no document selects one). The board's open changes carry
    /// none of them; the changes read carries the first five, filtering
    /// them itself, and refuses the last two.
    fn change_filters_no_list_carries() -> Vec<(&'static str, wit_site::ChangeFilter)> {
        use crate::bindings::tehas::adapter::outcome::State;
        let base = || change_filter(world::ChangeStates::Open);
        vec![
            (
                "author",
                wit_site::ChangeFilter {
                    author: Some(world::Author::Me),
                    ..base()
                },
            ),
            (
                "closing",
                wit_site::ChangeFilter {
                    closing: vec!["3".to_string()],
                    ..base()
                },
            ),
            (
                "merged since",
                wit_site::ChangeFilter {
                    merged_since: Some(1_770_000_000),
                    ..base()
                },
            ),
            (
                "updated since",
                wit_site::ChangeFilter {
                    updated_since: Some(1_770_000_000),
                    ..base()
                },
            ),
            (
                "numbers",
                wit_site::ChangeFilter {
                    numbers: vec!["9".to_string()],
                    ..base()
                },
            ),
            (
                "two marks",
                wit_site::ChangeFilter {
                    carrying: vec![wit_site::Mark::Epic, wit_site::Mark::State(State::Running)],
                    ..base()
                },
            ),
            (
                "bodies",
                wit_site::ChangeFilter {
                    bodies: true,
                    ..base()
                },
            ),
        ]
    }

    /// Whether the handle's tally holds the one row of the ports'
    /// `Refused(Unsupported)`, met once.
    fn tallied_unsupported(rows: &[wit_site::Report]) -> bool {
        rows.len() == 1 && rows[0].calls == 1 && {
            let outcome = &rows[0].outcome;
            matches!(
                outcome,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Unsupported
                )
            )
        }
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

    /// The branch checks document requires a check name: with none, every
    /// check of the branch cannot be asked, and the read answers the
    /// ports' `Refused(Unsupported)`, recorded on the handle's tally,
    /// before any request. With a name it asks once.
    #[test]
    fn branch_checks_of_no_check_name_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let handle = CodeHost::default();
        let (got, asked) = through(vec![none()], || {
            handle.branch_checks("main".to_string(), None)
        });
        refused(&got.expect_err("every check refused"));
        assert!(asked.is_empty(), "branch checks of no name asked");
        assert!(tallied_unsupported(&CodeHost::take_reports(&handle)));
        let (_, asked) = through(vec![none()], || {
            CodeHost::default().branch_checks("main".to_string(), Some("build".to_string()))
        });
        assert_eq!(asked.len(), 1, "branch checks of one name");
    }

    /// A single read's answer: a null at `repository.<field>` beside the
    /// errors given.
    fn null_at(field: &str, errors: &str) -> Vec<u8> {
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"{field}":null}}}},"errors":{errors}}}"#
        )
        .into_bytes()
    }

    /// One error of the given type, scoped to `repository.<field>`.
    fn error_at(kind: &str, field: &str) -> String {
        format!(r#"[{{"type":"{kind}","path":["repository","{field}"],"message":"x"}}]"#)
    }

    /// One single read run through its handle: its failure, if it fails.
    type SingleRead = Box<dyn Fn() -> Option<wit_site::Outcome>>;

    /// The single keyed graphql reads, each beside the field its document
    /// asks the one item at, run through its handle.
    fn single_reads() -> Vec<(&'static str, &'static str, SingleRead)> {
        let key = || wit_site::TicketKey::Number("999999".to_string());
        vec![
            (
                "history",
                "issue",
                Box::new(move || {
                    Tickets::default()
                        .history(key(), wit_site::Window::Whole(10), None)
                        .err()
                }),
            ),
            (
                "blockers",
                "issue",
                Box::new(move || Tickets::default().blockers(key()).err()),
            ),
            (
                "parts",
                "issue",
                Box::new(move || Tickets::default().parts(key()).err()),
            ),
            (
                "changed-files",
                "pullRequest",
                Box::new(|| {
                    CodeHost::default()
                        .changed_files("999999".to_string(), 10)
                        .err()
                }),
            ),
            (
                "activity",
                "pullRequest",
                Box::new(|| {
                    CodeHost::default()
                        .activity("999999".to_string(), wit_site::Window::Whole(10))
                        .err()
                }),
            ),
            (
                "body-edits",
                "s0",
                Box::new(|| {
                    Blueprints::default()
                        .body_edits("999999".to_string(), 10)
                        .err()
                }),
            ),
        ]
    }

    /// A single keyed graphql read answers the ports' `NotFound` where the
    /// site holds nothing under the key: a null at the asked field that a
    /// NOT_FOUND error scoped to that same field vouches for, the rule the
    /// aliased batch reads hold for one alias. Every other error beside
    /// the null (another type, or a NOT_FOUND scoped elsewhere), and a null
    /// no error vouches for, stays `Unread(Malformed)`. The tag resolve read
    /// asks a ref, which the site answers null with no error when it holds
    /// none: that null is its `NotFound`.
    #[test]
    fn a_single_read_of_a_key_the_site_holds_not_is_not_found() {
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        for (name, field, read) in single_reads() {
            let cases = [
                (null_at(field, &error_at("NOT_FOUND", field)), &not_found),
                (null_at(field, &error_at("FORBIDDEN", field)), &malformed),
                (
                    null_at(field, &error_at("NOT_FOUND", "elsewhere")),
                    &malformed,
                ),
                (null_at(field, "null"), &malformed),
            ];
            for (body, want) in cases {
                let (got, asked) = through(vec![answered(200, &[], &body)], &read);
                assert_eq!(asked.len(), 1, "{name}");
                let got = got.map(|outcome| word(&outcome));
                assert_eq!(
                    got.as_ref(),
                    Some(want),
                    "{name}: {}",
                    String::from_utf8_lossy(&body)
                );
            }
        }
        let (got, _) = through(vec![answered(200, &[], &null_at("ref", "null"))], || {
            CodeHost::default().resolve_tag("v9.9.9".to_string())
        });
        assert_eq!(
            got.err().map(|outcome| word(&outcome)).as_ref(),
            Some(&not_found),
            "resolve-tag of a ref the site holds not"
        );
        let (got, _) = through(
            vec![answered(
                200,
                &[],
                &null_at("ref", &error_at("FORBIDDEN", "ref")),
            )],
            || CodeHost::default().resolve_tag("v9.9.9".to_string()),
        );
        assert_eq!(
            got.err().map(|outcome| word(&outcome)).as_ref(),
            Some(&malformed)
        );
        // The NotFound reaches the handle's tally as the read met it.
        let handle = Tickets::default();
        let body = null_at("issue", &error_at("NOT_FOUND", "issue"));
        let _ = through(vec![answered(200, &[], &body)], || {
            handle.parts(wit_site::TicketKey::Number("999999".to_string()))
        });
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
    }

    /// A single keyed read answers the ports' `NotFound` where the site
    /// holds no project at all: `data.repository` null beside a NOT_FOUND
    /// scoped to `["repository"]` holds nothing under any key asked below
    /// it. A repository null with no error, with a FORBIDDEN, or with a
    /// NOT_FOUND scoped to the asked field below it stays
    /// `Unread(Malformed)`. The tag resolve read holds the same rule, and
    /// the NotFound reaches the handle's tally.
    #[test]
    fn a_single_read_of_a_project_the_site_holds_not_is_not_found() {
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let gone = |errors: &str| {
            format!(r#"{{"data":{{"repository":null}},"errors":{errors}}}"#).into_bytes()
        };
        let at_repository =
            |kind: &str| format!(r#"[{{"type":"{kind}","path":["repository"],"message":"x"}}]"#);
        let mut reads: Vec<(&str, &str, SingleRead)> = single_reads();
        reads.push((
            "resolve-tag",
            "ref",
            Box::new(|| CodeHost::default().resolve_tag("v9.9.9".to_string()).err()),
        ));
        for (name, field, read) in reads {
            let cases = [
                (gone(&at_repository("NOT_FOUND")), &not_found),
                (gone(&at_repository("FORBIDDEN")), &malformed),
                (gone("null"), &malformed),
                (gone(&error_at("NOT_FOUND", field)), &malformed),
            ];
            for (body, want) in cases {
                let (got, asked) = through(vec![answered(200, &[], &body)], &read);
                assert_eq!(asked.len(), 1, "{name}");
                let got = got.map(|outcome| word(&outcome));
                assert_eq!(
                    got.as_ref(),
                    Some(want),
                    "{name}: {}",
                    String::from_utf8_lossy(&body)
                );
            }
        }
        let handle = Tickets::default();
        let _ = through(
            vec![answered(200, &[], &gone(&at_repository("NOT_FOUND")))],
            || handle.parts(wit_site::TicketKey::Number("1".to_string())),
        );
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
    }

    /// A single keyed read checks its key before any request, as a batch
    /// read checks each of its keys: a ticket named by its key text names
    /// no number the document can ask, `Refused(Unsupported)`; a number
    /// that breaks the mapping's number rule is `Refused(Invalid)`; each
    /// recorded once and no host asked. After the answer, the item the
    /// site answered must be the one asked: an issue or a pull request of
    /// another number disagrees with the asking, `Unread(Inconsistent)`,
    /// recorded. The asked number itself answers. The changed files'
    /// document selects no number of its change, so that read checks its
    /// key alone.
    #[test]
    fn a_keyed_read_asks_only_a_number_and_answers_only_that_number() {
        let unsupported = word(&crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Unsupported,
        )));
        let invalid = word(&crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Invalid,
        )));
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let seven =
            String::from_utf8(include_bytes!("../../tests/recorded/edits/site/issue-7.json").to_vec())
                .expect("utf-8");
        let blockers = br#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"blockedBy":{"totalCount":0,"nodes":[]}}}}}"#.to_vec();
        let parts = br#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"subIssues":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec();
        let activity = br#"{"data":{"repository":{"pullRequest":{"number":7,"events":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}}}"#.to_vec();
        let files = br#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec();
        // Each read by the word it asks: a ticket key text, or a number
        // word; its failure's word, or "ok".
        type KeyedRead = Box<dyn Fn(Key) -> String>;
        enum Key {
            Text,
            Number(&'static str),
        }
        fn ticket(key: Key) -> wit_site::TicketKey {
            match key {
                Key::Text => wit_site::TicketKey::Key("elsewhere/7".to_string()),
                Key::Number(n) => wit_site::TicketKey::Number(n.to_string()),
            }
        }
        fn number(key: Key) -> String {
            match key {
                Key::Text => "elsewhere/7".to_string(),
                Key::Number(n) => n.to_string(),
            }
        }
        fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
            got.err().map_or("ok".to_string(), |o| word(&o))
        }
        let reads: Vec<(&str, Vec<u8>, bool, KeyedRead)> = vec![
            (
                "history",
                history_answer(1, false),
                true,
                Box::new(|key| {
                    failed(Tickets::default().history(
                        ticket(key),
                        wit_site::Window::Whole(10),
                        None,
                    ))
                }),
            ),
            (
                "blockers",
                blockers,
                true,
                Box::new(|key| failed(Tickets::default().blockers(ticket(key)))),
            ),
            (
                "parts",
                parts,
                true,
                Box::new(|key| failed(Tickets::default().parts(ticket(key)))),
            ),
            (
                "activity",
                activity,
                true,
                Box::new(|key| {
                    failed(CodeHost::default().activity(number(key), wit_site::Window::Whole(10)))
                }),
            ),
            (
                "body-edits",
                aliased_answer(&[("s0", seven)], "[]"),
                true,
                Box::new(|key| failed(Blueprints::default().body_edits(number(key), 10))),
            ),
            (
                "changed-files",
                files,
                false,
                Box::new(|key| failed(CodeHost::default().changed_files(number(key), 10))),
            ),
        ];
        for (name, body, numbered, read) in reads {
            let tickets = matches!(name, "history" | "blockers" | "parts");
            let text_word = if tickets { &unsupported } else { &invalid };
            let before = [
                (Key::Text, text_word),
                (Key::Number("abc"), &invalid),
                (Key::Number("-7"), &invalid),
                (Key::Number(""), &invalid),
            ];
            for (key, want) in before {
                let (got, asked) = through(vec![answered(200, &[], &body)], || read(key));
                assert_eq!(&got, want, "{name}");
                assert!(asked.is_empty(), "{name} asked the host");
            }
            let (got, asked) = through(vec![answered(200, &[], &body)], || read(Key::Number("7")));
            assert_eq!(got, "ok", "{name} of the number asked");
            assert_eq!(asked.len(), 1, "{name}");
            if numbered {
                let (got, asked) =
                    through(vec![answered(200, &[], &body)], || read(Key::Number("8")));
                assert_eq!(got, inconsistent, "{name} answered for another number");
                assert_eq!(asked.len(), 1, "{name}");
            }
        }
        // Each refusal and each answer of another number is recorded once.
        let handle = Tickets::default();
        let _ = through(Vec::new(), || {
            handle.blockers(wit_site::TicketKey::Key("elsewhere/7".to_string()))
        });
        let _ = through(Vec::new(), || {
            handle.parts(wit_site::TicketKey::Number("abc".to_string()))
        });
        let _ = through(vec![answered(200, &[], &history_answer(1, false))], || {
            handle.history(
                wit_site::TicketKey::Number("8".to_string()),
                wit_site::Window::Whole(10),
                None,
            )
        });
        let rows: Vec<(String, u32)> = Tickets::take_reports(&handle)
            .iter()
            .map(|row| (word(&row.outcome), row.calls))
            .collect();
        assert_eq!(rows, [(unsupported, 1), (invalid, 1), (inconsistent, 1)]);
    }

    /// A read keyed by a ref's name checks the name before any request,
    /// by the mapping's own rule for the document's `ref` argument, which
    /// the host fills with the name under its prefix: a name whose ref
    /// breaks the rule (a control byte, or one byte past its bound) is
    /// `Refused(Invalid)`, recorded once, and no host asked. A name whose
    /// ref meets the bound exactly is asked. After the answer, the ref the
    /// site answered must be the one asked: a ref of another name
    /// disagrees with the asking, `Unread(Inconsistent)`, recorded, a name
    /// that differs in case among them. The asked name itself answers.
    #[test]
    fn a_read_keyed_by_a_name_asks_only_a_name_the_mapping_takes_and_answers_only_that_name() {
        let invalid = word(&crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Invalid,
        )));
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let oid = "0123456789abcdef0123456789abcdef01234567";
        let tag = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"v1.0.0","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
        )
        .into_bytes();
        let branch = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
        )
        .into_bytes();
        let branch_checks = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}","checkSuites":{{"totalCount":0,"nodes":[]}},"status":{{"contexts":[]}}}}}}}}}}}}"#
        )
        .into_bytes();
        fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
            got.err().map_or("ok".to_string(), |o| word(&o))
        }
        // Each read: its name, the prefix its ref is asked under, the
        // name its answer gives, the answer, and the read by the name.
        type NamedRead = Box<dyn Fn(String) -> String>;
        let reads: Vec<(&str, &str, &str, Vec<u8>, NamedRead)> = vec![
            (
                "resolve-tag",
                crate::reads_graphql::TAGS,
                "v1.0.0",
                tag,
                Box::new(|name| failed(CodeHost::default().resolve_tag(name))),
            ),
            (
                "branch",
                crate::reads_graphql::HEADS,
                "main",
                branch,
                Box::new(|name| failed(CodeHost::default().branch(name))),
            ),
            (
                "branch-checks",
                crate::reads_graphql::HEADS,
                "main",
                branch_checks,
                Box::new(|name| {
                    failed(CodeHost::default().branch_checks(name, Some("build".to_string())))
                }),
            ),
        ];
        for (read_name, prefix, answered_name, body, read) in reads {
            let bound = 255 - prefix.len();
            let broken = [
                format!("{answered_name}\n"),
                format!("{answered_name}\u{7f}"),
                "a".repeat(bound + 1),
            ];
            for name in broken {
                let (got, asked) = through(vec![answered(200, &[], &body)], || read(name.clone()));
                assert_eq!(got, invalid, "{read_name} of {name:?}");
                assert!(asked.is_empty(), "{read_name} asked the host of {name:?}");
            }
            let (_, asked) = through(vec![answered(200, &[], &body)], || read("a".repeat(bound)));
            assert_eq!(asked.len(), 1, "{read_name} of a name at the bound");
            let (got, asked) = through(vec![answered(200, &[], &body)], || {
                read(answered_name.to_string())
            });
            assert_eq!(got, "ok", "{read_name} of the name asked");
            assert_eq!(asked.len(), 1, "{read_name}");
            let (got, asked) = through(vec![answered(200, &[], &body)], || {
                read(format!("{answered_name}x"))
            });
            assert_eq!(got, inconsistent, "{read_name} answered for another name");
            assert_eq!(asked.len(), 1, "{read_name}");
        }
        // A name is held as the site spells it: the recorded answer of
        // `Other-Name` is no answer for `other-name`.
        let other = include_bytes!("../../tests/recorded/activity/branch/branch-other-name.json");
        for (asked, want) in [("other-name", inconsistent.as_str()), ("Other-Name", "ok")] {
            let (got, _) = through(vec![answered(200, &[], other)], || {
                failed(CodeHost::default().branch(asked.to_string()))
            });
            assert_eq!(got, want, "branch {asked} answered as Other-Name");
        }
        // Each refusal and each answer of another name is recorded once.
        let handle = CodeHost::default();
        let _ = through(Vec::new(), || handle.resolve_tag("v1\n".to_string()));
        let _ = through(
            vec![answered(
                200,
                &[],
                format!(
                    r#"{{"data":{{"repository":{{"ref":{{"name":"v1.0.0","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
                )
                .as_bytes(),
            )],
            || handle.resolve_tag("v2.0.0".to_string()),
        );
        let rows: Vec<(String, u32)> = CodeHost::take_reports(&handle)
            .iter()
            .map(|row| (word(&row.outcome), row.calls))
            .collect();
        assert_eq!(rows, [(invalid, 1), (inconsistent, 1)]);
    }

    /// The hold comes first: a keyed read answered for another item than
    /// the one asked is `Unread(Inconsistent)`, recorded once, whatever
    /// word that item's own nodes would give (a page that says more, a
    /// count the nodes do not reach, a node that does not read). No word
    /// read from another item's nodes answers for the item asked. The
    /// same answer for the item asked gives its own word.
    #[test]
    fn a_keyed_read_holds_the_item_asked_before_the_word_of_its_nodes() {
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let cut = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Cut,
        )));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let oid = "0123456789abcdef0123456789abcdef01234567";
        fn rows(reports: Vec<wit_site::Report>) -> Vec<(String, u32)> {
            reports
                .iter()
                .map(|row| (word(&row.outcome), row.calls))
                .collect()
        }
        fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
            got.err().map_or("ok".to_string(), |o| word(&o))
        }
        let parts = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"subIssues":{{"totalCount":0,"pageInfo":{{"hasNextPage":true}},"nodes":[]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let blocker = r#"{"number":23,"state":"OPEN","repository":{"databaseId":1,"nameWithOwner":"acme/widget"}}"#;
        let hundred = vec![blocker; 100].join(",");
        let blockers = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"blockedBy":{{"totalCount":150,"nodes":[{hundred}]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let body_edits = |n: &str| {
            aliased_answer(
                &[(
                    "s0",
                    format!(
                        r#"{{"number":{n},"createdAt":"2026-11-20T09:00:00Z","userContentEdits":{{"totalCount":5,"nodes":[]}}}}"#
                    ),
                )],
                "[]",
            )
        };
        let history = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[1]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let activity = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"pullRequest":{{"number":{n},"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[1]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let branch = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","prefix":"refs/heads/","target":{{"__typename":"Tree","oid":"{oid}"}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let suites = vec!["{}"; 100].join(",");
        let branch_checks = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}","checkSuites":{{"totalCount":150,"nodes":[{suites}]}},"status":{{"contexts":[]}}}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let tag = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","target":{{"__typename":"Tree","oid":"{oid}"}}}}}}}}}}"#
            )
            .into_bytes()
        };
        // Each read: its name, the item asked, another item, the answer
        // for an item, the word of that answer for the item asked, and
        // the read of the item asked with its tally.
        type HeldRead = Box<dyn Fn() -> (String, Vec<(String, u32)>)>;
        type HeldRow<'a> = (
            &'a str,
            &'a str,
            &'a str,
            Vec<u8>,
            Vec<u8>,
            &'a String,
            HeldRead,
        );
        let ticket = || wit_site::TicketKey::Number("7".to_string());
        let reads: Vec<HeldRow> = vec![
            (
                "parts",
                "7",
                "8",
                parts("8"),
                parts("7"),
                &cut,
                Box::new(move || {
                    let handle = Tickets::default();
                    let got = failed(handle.parts(ticket()));
                    (got, rows(Tickets::take_reports(&handle)))
                }),
            ),
            (
                "blockers",
                "7",
                "8",
                blockers("8"),
                blockers("7"),
                &cut,
                Box::new(move || {
                    let handle = Tickets::default();
                    let got = failed(handle.blockers(ticket()));
                    (got, rows(Tickets::take_reports(&handle)))
                }),
            ),
            (
                "body-edits",
                "7",
                "8",
                body_edits("8"),
                body_edits("7"),
                &cut,
                Box::new(|| {
                    let handle = Blueprints::default();
                    let got = failed(handle.body_edits("7".to_string(), 10));
                    (got, rows(Blueprints::take_reports(&handle)))
                }),
            ),
            (
                "history",
                "7",
                "8",
                history("8"),
                history("7"),
                &malformed,
                Box::new(move || {
                    let handle = Tickets::default();
                    let got = failed(handle.history(ticket(), wit_site::Window::Whole(10), None));
                    (got, rows(Tickets::take_reports(&handle)))
                }),
            ),
            (
                "activity",
                "7",
                "8",
                activity("8"),
                activity("7"),
                &malformed,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got = failed(handle.activity("7".to_string(), wit_site::Window::Whole(10)));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
            (
                "branch",
                "main",
                "other",
                branch("other"),
                branch("main"),
                &malformed,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got = failed(handle.branch("main".to_string()));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
            (
                "branch-checks",
                "main",
                "other",
                branch_checks("other"),
                branch_checks("main"),
                &cut,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got =
                        failed(handle.branch_checks("main".to_string(), Some("build".to_string())));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
            (
                "resolve-tag",
                "v1",
                "v2",
                tag("v2"),
                tag("v1"),
                &malformed,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got = failed(handle.resolve_tag("v1".to_string()));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
        ];
        let mut wrong = Vec::new();
        for (name, asked_item, other, other_body, own_body, own_word, read) in reads {
            let ((got, tally), asked) = through(vec![answered(200, &[], &other_body)], &read);
            if got != inconsistent || tally != [(inconsistent.clone(), 1)] || asked.len() != 1 {
                wrong.push(format!(
                    "{name} of {asked_item} answered for {other}: {got}, {tally:?}, {} asked",
                    asked.len()
                ));
            }
            let ((got, tally), asked) = through(vec![answered(200, &[], &own_body)], &read);
            if &got != own_word || tally != [(own_word.clone(), 1)] || asked.len() != 1 {
                wrong.push(format!(
                    "{name} of {asked_item} answered for itself: {got}, {tally:?}, {} asked",
                    asked.len()
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The aliased batch reads fail the read `NotFound` where the site
    /// holds no project at all: `data.repository` null beside a
    /// NOT_FOUND scoped to `["repository"]`, as the single keyed reads
    /// do, and a status 404 or 410. The reads that answer a list give it
    /// to every key asked, as a failed read always gave each key; the
    /// together read of body edits fails the whole read `NotFound` at
    /// both, for neither names one number. A repository
    /// null with no error, with a FORBIDDEN, or with a NOT_FOUND scoped
    /// to an alias below it stays `Unread(Malformed)`, and the NotFound
    /// reaches the handle's tally.
    #[test]
    fn a_batch_read_of_a_project_the_site_holds_not_fails_not_found() {
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let gone = |errors: &str| {
            format!(r#"{{"data":{{"repository":null}},"errors":{errors}}}"#).into_bytes()
        };
        let at = |kind: &str, path: &str| {
            format!(r#"[{{"type":"{kind}","path":{path},"message":"x"}}]"#)
        };
        fn numbers() -> Vec<String> {
            vec!["1".to_string(), "2".to_string()]
        }
        fn tickets() -> Vec<wit_site::TicketKey> {
            numbers()
                .into_iter()
                .map(wit_site::TicketKey::Number)
                .collect()
        }
        // Each read's answer, a word per key asked: the outcome's word, or
        // "ok"; a failed together read is its word for the whole.
        fn words<K, V>(answers: Vec<(K, Result<V, wit_site::Outcome>)>) -> Vec<String> {
            answers
                .into_iter()
                .map(|(_, got)| got.err().map_or("ok".to_string(), |o| word(&o)))
                .collect()
        }
        type BatchRead = Box<dyn Fn() -> Result<Vec<String>, String>>;
        let reads: Vec<(&str, BatchRead)> = vec![
            (
                "several",
                Box::new(move || Ok(words(Tickets::default().several(tickets())))),
            ),
            (
                "several-with-closers",
                Box::new(move || Ok(words(Tickets::default().several_with_closers(tickets())))),
            ),
            (
                "body-edits-of",
                Box::new(move || Ok(words(Blueprints::default().body_edits_of(numbers(), 10)))),
            ),
            (
                "body-edits-together",
                Box::new(move || {
                    Blueprints::default()
                        .body_edits_together(numbers(), 10)
                        .map(words)
                        .map_err(|o| word(&o))
                }),
            ),
            (
                "as-blockers",
                Box::new(move || Ok(words(Board::default().as_blockers(numbers())))),
            ),
        ];
        for (name, read) in reads {
            let together = name == "body-edits-together";
            let unread = if together {
                Err(malformed.clone())
            } else {
                Ok(vec![malformed.clone(), malformed.clone()])
            };
            let none = if together {
                Err(not_found.clone())
            } else {
                Ok(vec![not_found.clone(), not_found.clone()])
            };
            let ok = |body: Vec<u8>| (200, body);
            let cases = [
                (
                    ok(gone(&at("NOT_FOUND", r#"["repository"]"#))),
                    none.clone(),
                ),
                ((404, Vec::new()), none.clone()),
                ((410, Vec::new()), none),
                (
                    ok(gone(&at("FORBIDDEN", r#"["repository"]"#))),
                    unread.clone(),
                ),
                (ok(gone("null")), unread.clone()),
                (ok(gone(&at("NOT_FOUND", r#"["repository","s0"]"#))), unread),
            ];
            for ((status, body), want) in cases {
                let (got, asked) = through(vec![answered(status, &[], &body)], &read);
                assert_eq!(asked.len(), 1, "{name}");
                assert_eq!(
                    got,
                    want,
                    "{name}: {status} {}",
                    String::from_utf8_lossy(&body)
                );
            }
        }
        let handle = Tickets::default();
        let _ = through(
            vec![answered(
                200,
                &[],
                &gone(&at("NOT_FOUND", r#"["repository"]"#)),
            )],
            || handle.several(tickets()),
        );
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
    }

    /// The search reads hold the raw nodes of the search to the `first`
    /// the host filled the document with, before a null or a node that is
    /// no issue is dropped: one issue beside ten nodes that are none is
    /// eleven nodes, more than a `first` of one gives, and no answer the
    /// document can give, `Unread(Malformed)`, recorded.
    #[test]
    fn a_search_of_more_raw_nodes_than_its_first_reads_malformed() {
        let padded = String::from_utf8(search_answer("null"))
            .expect("utf-8")
            .replacen(
                r#""nodes":[{"#,
                r#""nodes":[null,null,null,null,null,{},{},{},{},{},{"#,
                1,
            );
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let reply = || vec![answered(200, &[], padded.as_bytes())];
        let handle = Tickets::default();
        let (got, _) = through(reply(), || handle.recent(any_filter(), 1));
        assert_eq!(word(&got.expect_err("recent")), malformed);
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        let (got, _) = through(reply(), || {
            Tickets::default().search("x".to_string(), world::Within::Everything, None, 1)
        });
        assert_eq!(word(&got.expect_err("tickets search")), malformed);
        let (got, _) = through(reply(), || {
            Blueprints::default().search("x".to_string(), world::Within::Everything, None, 1)
        });
        assert_eq!(word(&got.expect_err("blueprints search")), malformed);
        // Eleven raw nodes are within a `first` of eleven.
        let (got, _) = through(reply(), || Tickets::default().recent(any_filter(), 11));
        assert_eq!(got.expect("eleven within eleven").items.len(), 1);
    }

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

    /// A board ask of the given filter, reading nothing else.
    pub(crate) fn board_ask(filter: wit_site::Filter) -> wit_site::BoardAsk {
        wit_site::BoardAsk {
            depth: world::Depth::Cut(world::DepthCut { notes: 0 }),
            history: None,
            history_by_kind: Vec::new(),
            changes: None,
            filter,
            control: None,
            marks_not_read: Vec::new(),
        }
    }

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

    /// `code_host.changes` keeps its change filter: the pulls list carries
    /// the states, the head and one mark, and the component filters an
    /// author, closing blueprints, a merge and an update time and numbers
    /// itself. More than one mark and bodies answer the ports'
    /// `Refused(Unsupported)`, recorded on the handle's tally, before any
    /// request; a mark of no word is the caller's bad input,
    /// `Refused(Invalid)`. What it carries asks once.
    #[test]
    fn a_change_filter_the_pulls_list_cannot_express_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let (refusing, carried_here): (Vec<_>, Vec<_>) = change_filters_no_list_carries()
            .into_iter()
            .partition(|(name, _)| matches!(*name, "two marks"));
        for (name, filter) in carried_here {
            let (_, asked) = through(vec![none()], || CodeHost::default().changes(filter, 50));
            assert_eq!(asked.len(), 1, "changes of {name}");
        }
        for (name, filter) in refusing {
            let handle = CodeHost::default();
            let (got, asked) = through(vec![none()], || handle.changes(filter.clone(), 50));
            refused(&got.expect_err(name));
            assert!(asked.is_empty(), "changes asked for {name}");
            assert!(
                tallied_unsupported(&CodeHost::take_reports(&handle)),
                "{name} is not on the tally"
            );
        }
        let unknown = wit_site::ChangeFilter {
            carrying: vec![wit_site::Mark::Unknown],
            ..change_filter(world::ChangeStates::Open)
        };
        let (got, asked) = through(vec![none()], || CodeHost::default().changes(unknown, 50));
        assert!(invalid(&got.expect_err("a mark of no word")));
        assert!(asked.is_empty());
        let carried = [
            change_filter(world::ChangeStates::All),
            wit_site::ChangeFilter {
                head: Some("feature".to_string()),
                carrying: vec![wit_site::Mark::Epic],
                ..change_filter(world::ChangeStates::Merged)
            },
        ];
        for filter in carried {
            let (_, asked) = through(vec![none()], || {
                CodeHost::default().changes(filter.clone(), 50)
            });
            assert_eq!(asked.len(), 1, "changes of {filter:?}");
        }
    }

    /// Whether an answer is the ports' unread word `want`.
    fn unread_as(outcome: &wit_site::Outcome, want: Unread) -> bool {
        word(outcome) == word(&crate::bindings::outcome_to_world(Outcome::Unread(want)))
    }

    /// A read's answer names why it is no value, through the funnel and
    /// on the handle's tally: a page that says more follows, or a full
    /// page under a larger count, is `Unread(Cut)`; a count that
    /// disagrees with the nodes the answer gives, or an answer that names
    /// one thing twice, is `Unread(Inconsistent)`; and only an answer that
    /// does not parse as its document is `Unread(Malformed)`.
    #[test]
    fn an_unread_answer_names_its_word_through_the_funnel() {
        let reply = |body: &str| vec![answered(200, &[], body.as_bytes())];
        let filter = || any_filter();
        let key = || wit_site::TicketKey::Number("7".to_string());
        type Case = (
            &'static str,
            Unread,
            Box<dyn Fn() -> Option<wit_site::Outcome>>,
        );
        let cases: Vec<Case> = vec![
            (
                r#"{"data":{"repository":{"databaseId":1,"issues":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(move || Tickets::default().list(filter(), 50).err()),
            ),
            (
                r#"{"data":{"repository":{"databaseId":1,"issues":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(move || {
                    Tickets::default()
                        .closed_since(filter(), 1_770_000_000, 50)
                        .err()
                }),
            ),
            (
                r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(|| Tickets::default().kinds().err()),
            ),
            (
                r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":false},"nodes":[{"name":"Bug"},{"name":"Bug"}]}}}}"#,
                Unread::Inconsistent,
                Box::new(|| Tickets::default().kinds().err()),
            ),
            (
                r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(|| Tickets::default().marks(50).err()),
            ),
            (
                r#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"subIssues":{"totalCount":3,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#,
                Unread::Inconsistent,
                Box::new(move || Tickets::default().parts(key()).err()),
            ),
            (
                r#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"blockedBy":{"totalCount":2,"nodes":[]}}}}}"#,
                Unread::Inconsistent,
                Box::new(move || Tickets::default().blockers(key()).err()),
            ),
            (
                r#"{"data":{"repository":{"refs":{"totalCount":150,"pageInfo":{"hasNextPage":true,"endCursor":"c"},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(|| CodeHost::default().tags(500).err()),
            ),
            (
                r#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}}"#,
                Unread::Inconsistent,
                Box::new(|| CodeHost::default().tags(500).err()),
            ),
            (
                r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":true},"nodes":[]}}}}}"#,
                Unread::Cut,
                Box::new(|| CodeHost::default().changed_files("5".to_string(), 50).err()),
            ),
            (
                r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#,
                Unread::Inconsistent,
                Box::new(|| CodeHost::default().changed_files("5".to_string(), 50).err()),
            ),
            (
                "this is no json at all",
                Unread::Malformed,
                Box::new(move || Tickets::default().list(filter(), 50).err()),
            ),
        ];
        for (body, want, read) in cases {
            let (got, asked) = through(reply(body), &read);
            assert_eq!(asked.len(), 1, "{body}");
            assert!(got.is_some(), "a value for {body}");
            let got = got.expect("an unread answer");
            assert!(unread_as(&got, want), "{body}: {got:?}, want {want:?}");
        }
        // The word reaches the handle's tally as the read met it.
        let handle = Tickets::default();
        let body = r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#;
        let _ = through(reply(body), || handle.kinds());
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(unread_as(&rows[0].outcome, Unread::Cut), "{rows:?}");
    }

    /// The page of two comments of the recordings.
    const TWO_COMMENTS: &[u8] = include_bytes!("../../tests/recorded/edits/site/comments-7.json");

    /// The list of three releases of the recordings.
    const THREE_RELEASES: &[u8] =
        include_bytes!("../../tests/recorded/releases/fixture/releases-1.json");

    /// The Link header of a page that has a next one.
    const NEXT: (&str, &str) = (
        "link",
        "<https://api.github.com/repositories/1/issues/7/comments?page=2>; rel=\"next\"",
    );

    /// A history answer of `n` events, the page info saying `more`.
    fn history_answer(n: usize, more: bool) -> Vec<u8> {
        let events = vec![
            r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null}"#;
            n
        ];
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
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

    /// An activity answer of `n` events, the page info saying `more`.
    fn activity_answer(n: usize, more: bool) -> Vec<u8> {
        let events =
            vec![r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z"}"#; n];
        format!(
            r#"{{"data":{{"repository":{{"pullRequest":{{"number":5,"events":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// The window last is refused where the forward documents cannot read
    /// the newest: the history and the activity (the last documents stay
    /// unregistered) and the notes (the comments list reads oldest first,
    /// and no last page is read). Each answers `Refused(Unsupported)`
    /// through its handle and asks no host.
    #[test]
    fn a_window_last_the_documents_cannot_read_is_refused() {
        let key = || wit_site::TicketKey::Number("7".to_string());
        let ok = || answered(200, &[], b"{}");
        let (got, asked) = through(vec![ok()], || {
            Tickets::default().history(key(), wit_site::Window::Last(3), None)
        });
        refused(&got.expect_err("history last"));
        assert!(asked.is_empty());
        let (got, asked) = through(vec![ok()], || {
            CodeHost::default().activity("5".to_string(), wit_site::Window::Last(50))
        });
        refused(&got.expect_err("activity last"));
        assert!(asked.is_empty());
        let (got, asked) = through(vec![ok()], || {
            Tickets::default().notes(key(), wit_site::Window::Last(1))
        });
        refused(&got.expect_err("notes last"));
        assert!(asked.is_empty());
    }

    /// The window whole answers the one page whole, within its bound: the
    /// history and the activity read the forward document's one page, and
    /// a page that says more follows, or more events than the bound, is
    /// `Unread(Cut)`; a page within the bound answers with no word of
    /// more.
    #[test]
    fn a_window_whole_answers_within_its_bound_or_is_cut() {
        let key = || wit_site::TicketKey::Number("7".to_string());
        let whole = wit_site::Window::Whole;
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let (got, _) = through(reply(history_answer(2, false)), || {
            Tickets::default().history(key(), whole(10), None)
        });
        let took = got.expect("the whole history");
        assert_eq!(took.items.len(), 2);
        assert!(!took.more);
        for (body, bound) in [(history_answer(2, true), 10), (history_answer(2, false), 1)] {
            let (got, _) = through(reply(body), || {
                Tickets::default().history(key(), whole(bound), None)
            });
            assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        }
        let (got, _) = through(reply(activity_answer(2, false)), || {
            CodeHost::default().activity("5".to_string(), whole(10))
        });
        let took = got.expect("the whole activity");
        assert_eq!(took.items.len(), 2);
        assert!(!took.more);
        for (body, bound) in [
            (activity_answer(2, true), 10),
            (activity_answer(2, false), 1),
        ] {
            let (got, _) = through(reply(body), || {
                CodeHost::default().activity("5".to_string(), whole(bound))
            });
            assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        }
    }

    /// The notes and the releases read their one page whole: a Link that
    /// names a next page, or more items than the bound, is `Unread(Cut)`,
    /// never a page passed off as the whole list; a page within its bound
    /// answers whole. No page size of zero is ever asked: a bound of zero
    /// asks a page of one, so an item past it is seen and cut.
    #[test]
    fn the_rest_lists_answer_whole_or_cut_and_never_ask_a_page_of_zero() {
        let key = || wit_site::TicketKey::Number("7".to_string());
        let whole = wit_site::Window::Whole;
        let (got, _) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
            Tickets::default().notes(key(), whole(5))
        });
        let took = got.expect("the whole notes");
        assert_eq!(took.items.len(), 2);
        assert!(!took.more);
        let (got, _) = through(vec![answered(200, &[NEXT], TWO_COMMENTS)], || {
            Tickets::default().notes(key(), whole(5))
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, asked) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
            Tickets::default().notes(key(), whole(0))
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
        let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().releases(5)
        });
        assert_eq!(got.expect("the whole releases").len(), 3);
        let (got, _) = through(vec![answered(200, &[NEXT], THREE_RELEASES)], || {
            CodeHost::default().releases(500)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().releases(2)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, asked) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().releases(0)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
    }

    /// The release of a tag: the caller's word is the tag, the one
    /// template variable the route asks, and the release answered is
    /// held to it. The release of another tag disagrees with the asking,
    /// `Unread(Inconsistent)`, recorded; the release asked answers whole,
    /// its files read with it.
    #[test]
    fn the_release_single_answers_the_tag_asked_and_is_held_to_it() {
        let release = recording("releases/fixture/release-v1.1.0.json");
        let (got, asked) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().release("v1.1.0".to_string())
        });
        let got = got.expect("the release of the tag");
        assert_eq!(got.tag, "v1.1.0");
        assert_eq!(got.files.len(), 2);
        assert!(!got.draft);
        assert!(got.published.is_some());
        assert_eq!(asked.len(), 1, "one rest read answers the single");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/tags/{tag}");
        assert_eq!(
            asked[0].args,
            vec![("tag".to_string(), "v1.1.0".to_string())]
        );
        assert!(asked[0].query.is_empty(), "the route lists no keys");
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().release("v9.9.9".to_string())
        });
        assert!(
            unread_as(&got.expect_err("another tag"), Unread::Inconsistent),
            "a release of another tag disagrees with the asking"
        );
    }

    /// The site's latest release: the read carries no word of its own.
    /// A 404 of the latest read tells its two meanings apart by the one
    /// read of the repository: where the repository answers, the site
    /// has no release to mark and the answer is none; where it is
    /// absent too, the site holds no such project, `NotFound`.
    #[test]
    fn the_latest_release_tells_a_site_with_none_from_a_site_not_there() {
        let latest = recording("releases/fixture/latest.json");
        let repo = recording("reads_issue/repos-get-widget.json");
        let (got, asked) = through(vec![answered(200, &[], &latest)], || {
            CodeHost::default().latest_release()
        });
        assert_eq!(got.expect("the latest").expect("some").tag, "v1.1.0");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/latest");
        assert!(asked[0].args.is_empty() && asked[0].query.is_empty());
        let (got, asked) = through(vec![status(404), answered(200, &[], &repo)], || {
            CodeHost::default().latest_release()
        });
        assert!(
            got.expect("no latest").is_none(),
            "a site with none answers none"
        );
        assert_eq!(asked.len(), 2, "the repository read tells the absence");
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}");
        let (got, asked) = through(vec![status(404), status(404)], || {
            CodeHost::default().latest_release()
        });
        assert_eq!(
            word(&got.unwrap_err()),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound))
        );
        assert_eq!(asked.len(), 2);
        let (got, asked) = through(vec![status(403)], || CodeHost::default().latest_release());
        assert!(
            got.is_err(),
            "a refusal passes on with the repository not asked"
        );
        assert_eq!(asked.len(), 1);
    }

    /// The first page of the releases: the caller's word is the size of
    /// the page and the first page under the route's listed keys, the
    /// size capped at the hundred GitHub answers. `more` reads exactly
    /// from the Link header; a page holding more items than the size
    /// asked is no answer the page gives, the ports'
    /// `Unread(Malformed)`, recorded; a `first` of 0 asks none and says
    /// the site holds more where the page it read held an item.
    #[test]
    fn the_recent_releases_take_their_first_and_answer_more_from_the_link() {
        let (got, asked) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().recent_releases(5)
        });
        let took = got.expect("the first five");
        assert_eq!(took.items.len(), 3);
        assert!(!took.more, "no Link header names a next page");
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "5".to_string()));
        assert_eq!(asked[0].query[1], ("page".to_string(), "1".to_string()));
        let (got, _) = through(vec![answered(200, &[NEXT], THREE_RELEASES)], || {
            CodeHost::default().recent_releases(500)
        });
        let took = got.expect("a page that says more");
        assert!(took.more, "the Link header names a next page");
        let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().recent_releases(2)
        });
        assert!(
            unread_as(&got.expect_err("more than asked"), Unread::Malformed),
            "three items on a page of two is no answer the page gives"
        );
        let one = {
            let mut page: Vec<serde_json::Value> =
                serde_json::from_slice(THREE_RELEASES).expect("the list answer");
            page.truncate(1);
            serde_json::to_vec(&page).expect("a page of one")
        };
        let (got, asked) = through(vec![answered(200, &[], &one)], || {
            CodeHost::default().recent_releases(0)
        });
        let took = got.expect("none of none");
        assert!(
            took.items.is_empty() && took.more,
            "the site holds more than none"
        );
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
    }

    /// The file of a release, a sink: the limit word is checked before
    /// any request, a size past the route's own cap refused there, the
    /// release of the tag is read and held, and the file named must be
    /// one of its assets. A name the release does not list is
    /// `NotFound`, recorded; the answer is the asset's own rest read
    /// through the sink route, its number the one word, and no bytes
    /// are asked of the site by the component.
    #[test]
    fn the_download_answers_the_asset_request_of_the_named_file() {
        let release = recording("releases/fixture/release-v1.1.0.json");
        let (got, asked) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                "1048576".to_string(),
            )
        });
        let got = got.expect("the file request");
        assert_eq!(got.origin, "api");
        assert_eq!(got.method, "GET");
        assert_eq!(got.path, "/repos/{owner}/{repo}/releases/assets/{asset}");
        assert_eq!(
            got.args,
            vec![("asset".to_string(), "796197977".to_string())]
        );
        assert_eq!(asked.len(), 1, "the component asks the release alone");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/tags/{tag}");
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "no-such-file.tar.gz".to_string(),
                "1048576".to_string(),
            )
        });
        assert_eq!(
            word(&got.unwrap_err()),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound)),
            "a name the release does not list is no file of it"
        );
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v9.9.9".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                "1048576".to_string(),
            )
        });
        assert!(
            unread_as(&got.expect_err("another tag"), Unread::Inconsistent),
            "the release answered is held to the tag asked"
        );
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                "1073741824".to_string(),
            )
        });
        got.expect("the file request at the route's own cap");
        for limit in [
            "",
            "abc",
            "0",
            "00",
            "1 024",
            "-1",
            &"1".repeat(20),
            "1073741825",
            "10737418240",
            &"9".repeat(19),
        ] {
            let (got, asked) = through(Vec::new(), || {
                CodeHost::default().download(
                    "v1.1.0".to_string(),
                    "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                    limit.to_string(),
                )
            });
            assert!(
                matches!(
                    got.unwrap_err(),
                    wit_site::Outcome::Refused(
                        crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                    )
                ),
                "{limit:?} is no size"
            );
            assert!(
                asked.is_empty(),
                "{limit:?}: a size checked after a request"
            );
        }
    }

    /// The source archive at a commit, a sink like the file: the commit
    /// must be a whole object id, forty or sixty four lowercase hex
    /// bytes, the two formats a site hands out, and the limit a size
    /// within the route's own cap, both before any request; a short id
    /// is refused before any request and wants the whole id. The answer
    /// is the tarball's request at that commit, asked by nothing.
    #[test]
    fn the_archive_answers_the_tarball_of_the_commit() {
        let at = "0123456789abcdef0123456789abcdef01234567".to_string();
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().archive(at.clone(), "1048576".to_string())
        });
        let got = got.expect("the tarball request");
        assert_eq!(got.origin, "api");
        assert_eq!(got.method, "GET");
        assert_eq!(got.path, "/repos/{owner}/{repo}/tarball/{ref}");
        assert_eq!(got.args, vec![("ref".to_string(), at.clone())]);
        assert!(asked.is_empty(), "the component asks nothing for the sink");
        let whole = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string();
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().archive(whole.clone(), "1048576".to_string())
        });
        let got = got.expect("the tarball request at a sixty four byte object");
        assert_eq!(got.args, vec![("ref".to_string(), whole.clone())]);
        assert!(asked.is_empty(), "the component asks nothing for the sink");
        let invalid = |outcome: wit_site::Outcome| {
            matches!(
                outcome,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            )
        };
        for at in [
            "",
            "dead",
            "01234567",
            "deadbeefdeadbeef",
            &"0".repeat(39),
            &"0".repeat(41),
            &"0".repeat(63),
            &"0".repeat(65),
            &"A".repeat(40),
            &"A".repeat(64),
            &"g".repeat(40),
            &"g".repeat(64),
        ] {
            let (got, asked) = through(Vec::new(), || {
                CodeHost::default().archive(at.to_string(), "1048576".to_string())
            });
            assert!(
                invalid(got.unwrap_err()),
                "{at:?} is no whole object id: the short id wants the whole of it"
            );
            assert!(asked.is_empty());
        }
        for limit in ["", "0", "one", "1073741825", "10737418240", &"9".repeat(19)] {
            let (got, asked) = through(Vec::new(), || {
                CodeHost::default().archive(at.clone(), limit.to_string())
            });
            assert!(invalid(got.unwrap_err()), "{limit:?} is no size");
            assert!(asked.is_empty());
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
        let issue = include_bytes!("../../tests/recorded/reads_issue/issues-get-7.json").to_vec();
        let touched =
            include_bytes!("../../tests/recorded/reads_issue/issues-get-7-touched.json").to_vec();
        let edit = include_bytes!("../../tests/recorded/reads_issue/body-edit-7.json").to_vec();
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

    /// A method answers `Unread(Cut)` past its bound: a list the one
    /// answer gives whole but longer than the caller takes is cut, never
    /// handed over longer than the bound. And a search answer of more
    /// hits than the `first` its document was filled with does not parse
    /// as it: `Unread(Malformed)`.
    #[test]
    fn a_whole_list_past_its_bound_is_cut() {
        let reply = |body: &str| vec![answered(200, &[], body.as_bytes())];
        let two_types = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":false},"nodes":[{"id":"LA_1","name":"area1"},{"id":"LA_2","name":"area2"}]}}}}"#;
        let (got, _) = through(reply(two_types), || Tickets::default().marks(1));
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, _) = through(reply(two_types), || Tickets::default().marks(2));
        assert_eq!(got.expect("whole").len(), 2);
        let files = r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false},"nodes":[{"path":"a","additions":1,"deletions":0},{"path":"b","additions":1,"deletions":0}]}}}}}"#;
        let (got, _) = through(reply(files), || {
            CodeHost::default().changed_files("5".to_string(), 1)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let tags = r#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}},{"name":"b","target":{"__typename":"Commit","oid":"bbbbbbb"}}]}}}}"#;
        let (got, _) = through(reply(tags), || CodeHost::default().tags(1));
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let node = |n: u32| {
            format!(
                r#"{{"number":{n},"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{n}","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null}}"#
            )
        };
        let list = format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issues":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{},{}]}}}}}}}}"#,
            node(1),
            node(2)
        );
        let (got, _) = through(reply(&list), || Tickets::default().list(any_filter(), 1));
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let hits = format!(
            r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{},{}]}}}}}}"#,
            node(1),
            node(2)
        );
        let (got, _) = through(reply(&hits), || Tickets::default().recent(any_filter(), 1));
        assert!(unread_as(&got.expect_err("malformed"), Unread::Malformed));
    }

    /// One open ticket node of the aliased documents, numbered `n`.
    fn ticket_node(n: u64) -> String {
        format!(
            r#"{{"__typename":"Issue","number":{n},"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{n}","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"closedByPullRequestsReferences":null,"createdAt":"2026-02-02T09:00:00Z","userContentEdits":{{"totalCount":0,"nodes":[]}}}}"#
        )
    }

    /// An aliased answer: each alias with its node (or `null`), and the
    /// errors the site gave beside them.
    fn aliased_answer(aliases: &[(&str, String)], errors: &str) -> Vec<u8> {
        let joined: Vec<String> = aliases
            .iter()
            .map(|(alias, node)| format!(r#""{alias}":{node}"#))
            .collect();
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,{}}}}},"errors":{errors}}}"#,
            joined.join(",")
        )
        .into_bytes()
    }

    /// A NOT_FOUND error scoped to one alias's path.
    fn not_found_at(alias: &str) -> String {
        format!(
            r#"{{"type":"NOT_FOUND","path":["repository","{alias}"],"message":"Could not resolve"}}"#
        )
    }

    /// The answers of a batch, each key with its outcome word: `ok`, or
    /// the outcome as the world spells it.
    fn batch_words<K: std::fmt::Debug, V>(
        got: &[(K, Result<V, wit_site::Outcome>)],
    ) -> Vec<String> {
        got.iter()
            .map(|(key, answer)| match answer {
                Ok(_) => format!("{key:?} ok"),
                Err(outcome) => format!("{key:?} {}", word(outcome)),
            })
            .collect()
    }

    /// The batch reads answer the keys asked: alias i is the i-th asked
    /// key, and each asked key has exactly one answer, in the order asked.
    /// A null alias that carries a NOT_FOUND error scoped to its own path
    /// is `NotFound` for that key alone; any other error, an answer that
    /// leaves an asked key out, one that names a number not asked, and
    /// one with an alias past the keys, each fail the read, and every key
    /// then answers the read's outcome, as it does when the host fails.
    /// More than ten keys, the aliases a document holds, are refused,
    /// `Refused(Invalid)` for each, and a key that is no number cannot be
    /// asked by number, `Refused(Unsupported)` for each; neither asks the
    /// host. No key is ever dropped, and none is made up.
    #[test]
    fn a_batch_answers_each_asked_key_once_in_the_order_asked() {
        let n = |k: &str| wit_site::TicketKey::Number(k.to_string());
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let found = || {
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", "null".to_string())],
                &format!("[{}]", not_found_at("s1")),
            )
        };
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let (got, asked) = through(reply(found()), || {
            Tickets::default().several(vec![n("7"), n("31")])
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(
            batch_words(&got),
            [
                format!("{:?} ok", n("7")),
                format!("{:?} {not_found}", n("31"))
            ]
        );
        let (got, _) = through(reply(found()), || {
            Tickets::default().several_with_closers(vec![n("7"), n("31")])
        });
        assert_eq!(
            batch_words(&got),
            [
                format!("{:?} ok", n("7")),
                format!("{:?} {not_found}", n("31"))
            ]
        );
        let blockers = || {
            aliased_answer(
                &[
                    (
                        "s0",
                        r#"{"__typename":"Issue","number":3,"state":"OPEN"}"#.to_string(),
                    ),
                    ("s1", "null".to_string()),
                ],
                &format!("[{}]", not_found_at("s1")),
            )
        };
        let (got, _) = through(reply(blockers()), || {
            Board::default().as_blockers(vec!["3".to_string(), "999999".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            ["\"3\" ok".to_string(), format!("\"999999\" {not_found}")]
        );
        let (got, _) = through(reply(found()), || {
            Blueprints::default().body_edits_of(vec!["7".to_string(), "31".to_string()], 10)
        });
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), format!("\"31\" {not_found}")]
        );
        // What fails the read gives every asked key the read's outcome.
        let failing = [
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", "null".to_string())],
                r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
            ),
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", ticket_node(31))],
                &format!("[{}]", not_found_at("s1")),
            ),
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", "null".to_string())],
                "null",
            ),
            aliased_answer(&[("s0", ticket_node(7))], "null"),
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", ticket_node(424242))],
                "null",
            ),
            aliased_answer(
                &[
                    ("s0", ticket_node(7)),
                    ("s1", ticket_node(31)),
                    ("s2", ticket_node(5)),
                ],
                "null",
            ),
        ];
        for body in failing {
            let (got, _) = through(reply(body.clone()), || {
                Tickets::default().several(vec![n("7"), n("31")])
            });
            assert_eq!(
                batch_words(&got),
                [
                    format!("{:?} {malformed}", n("7")),
                    format!("{:?} {malformed}", n("31"))
                ],
                "{}",
                String::from_utf8_lossy(&body)
            );
        }
        let (got, _) = through(vec![answered(503, &[], b"")], || {
            Tickets::default().several(vec![n("7"), n("31")])
        });
        assert_eq!(got.len(), 2, "a failed read still answers each key");
        assert!(got.iter().all(|(_, a)| a.is_err()));
        // More than ten keys, and a key that is no number, ask no host.
        let eleven: Vec<wit_site::TicketKey> = (1..=11).map(|i| n(&i.to_string())).collect();
        let (got, asked) = through(reply(found()), || {
            Tickets::default().several(eleven.clone())
        });
        assert!(asked.is_empty());
        assert_eq!(got.len(), 11);
        assert!(got.iter().all(|(_, a)| a.as_ref().is_err_and(invalid)));
        let keyed = vec![n("7"), wit_site::TicketKey::Key("elsewhere/7".to_string())];
        let (got, asked) = through(reply(found()), || Tickets::default().several(keyed.clone()));
        assert!(asked.is_empty());
        assert_eq!(got.len(), 2);
        for (answer, key) in got.iter().zip(&keyed) {
            assert_eq!(format!("{:?}", answer.0), format!("{key:?}"));
            refused(answer.1.as_ref().expect_err("refused"));
        }
        let numbers: Vec<String> = (1..=11).map(|i| i.to_string()).collect();
        let (got, asked) = through(reply(blockers()), || {
            Board::default().as_blockers(numbers.clone())
        });
        assert!(asked.is_empty());
        assert_eq!(got.len(), 11);
        let (got, asked) = through(reply(found()), || Tickets::default().several(Vec::new()));
        assert!(asked.is_empty());
        assert!(got.is_empty());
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
        let seven = text(include_bytes!("../../tests/recorded/edits/site/issue-7.json"));
        let eight = text(include_bytes!("../../tests/recorded/edits/site/issue-8.json"));
        let off = text(include_bytes!(
            "../../tests/recorded/edits/count-off/issue-7.json"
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

    /// The reads the corpus holds no whole document for answer the ports'
    /// `Refused(Unsupported)` through their handles and ask no host: the
    /// checks at a commit (the one checks document asks a ref by name and
    /// a check name it requires) and the recent tags (the tags document
    /// lists refs by name, not by time).
    #[test]
    fn the_reads_of_no_whole_document_refuse_before_any_request() {
        let ok = || answered(200, &[], b"{}");
        let (got, asked) = through(vec![ok()], || {
            CodeHost::default().checks("3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e".to_string(), None)
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "checks asked the host");
        let (got, asked) = through(vec![ok()], || CodeHost::default().recent_tags(5));
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "recent-tags asked the host");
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

    /// The three reads of a comment's history ask the site by the
    /// comment's global id, which names no repository: the answer could
    /// be a comment of any repository the credential reads. Until the
    /// factory's document selects the comment's repository, each answers
    /// the ports' `Refused(Unsupported)` through its handle and asks no
    /// host; the batch answers each asked id so, one answer per id.
    #[test]
    fn the_comment_history_reads_refuse_before_any_request() {
        let body = br#"{"data":{"repository":{"id":"R_kgDOV9AT5Q"},"nodes":[]}}"#;
        let ok = || answered(200, &[], body);
        let (got, asked) = through(vec![ok()], || {
            Tickets::default().note_edits("IC_kwDOV9AT5c8AAAABrNMQ6A".to_string(), 10)
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "note-edits asked the host");
        let (got, asked) = through(vec![ok()], || {
            Blueprints::default().comment_edits("IC_kwDOV9AT5c8AAAABrNMQ6A".to_string(), 10)
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "comment-edits asked the host");
        let ids = vec!["IC_a".to_string(), "IC_b".to_string()];
        let (got, asked) = through(vec![ok()], || {
            Blueprints::default().comment_edits_of(ids.clone(), 10)
        });
        assert!(asked.is_empty(), "comment-edits-of asked the host");
        assert_eq!(got.len(), 2, "one answer per asked id");
        for ((id, answer), want) in got.iter().zip(&ids) {
            assert_eq!(id, want);
            refused(answer.as_ref().expect_err("refused"));
        }
    }

    /// What every unwired method answers, in the world's words: the
    /// outcome is the world's own, shared through the outcome interface.
    pub(crate) fn refused(outcome: &wit_site::Outcome) {
        assert!(
            matches!(
                outcome,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Unsupported
                )
            ),
            "{outcome:?}"
        );
    }

    /// The three realms, in the order the manifest names them, so the
    /// host's realm of the instance meets the one the supplier answers.
    #[test]
    fn the_realms_are_the_manifests_three_in_order() {
        assert_eq!(
            <Site as wit_site::Guest>::realms(),
            vec![
                wit_site::Realm::CodeHost,
                wit_site::Realm::Issues,
                wit_site::Realm::Tickets,
            ]
        );
    }

    /// The committed mapping reads: the component can answer from it
    /// without a file, a network or a clock (10.2: the core is pure,
    /// these bytes are its whole knowledge of the routes).
    #[test]
    fn the_committed_mapping_reads() {
        assert!(mapping().is_some(), "the component cannot read its mapping");
    }

    /// The operations that answer through the shell are exactly the
    /// served reads of the mapping, and the registration word counts
    /// them: an operation joins `readable` and raises `SERVED` together,
    /// never one without the other.
    #[test]
    fn the_served_reads_are_registered_together_with_the_count() {
        let want: BTreeSet<String> = SERVED_READS
            .iter()
            .map(|read| read.operation.to_string())
            .collect();
        assert_eq!(*readable(), want);
        assert_eq!(
            SERVED.load(std::sync::atomic::Ordering::SeqCst),
            readable().len(),
            "the count and the set disagree"
        );
    }


    /// The gates open for each served read: the mapping names its route,
    /// something is served, and it is readable, so the funnel asks the
    /// shell for it rather than refusing. A served read that is not
    /// named `port.method` is a graphql read: its document must stand in
    /// the persisted corpus, or it is not served at all.
    #[test]
    fn the_served_reads_open_the_gates() {
        let m = mapping().expect("the committed mapping");
        for read in SERVED_READS {
            assert!(
                matches!(serving(read.port, read.method), Serving::Ask { .. }),
                "{}.{} is a served read and must ask, not refuse",
                read.port,
                read.method
            );
            assert!(
                m.route(read.operation).is_some(),
                "no route for {}",
                read.operation
            );
            if !read.operation.contains('.') {
                assert!(
                    crate::corpus::document(read.operation).is_some(),
                    "{} is served without a persisted document",
                    read.operation
                );
            }
        }
    }

    /// A graphql operation the corpus does not hold reaches no host: the
    /// funnel reads its unbuildable call as its invalid input, fail
    /// closed, before any request (the route-level law is
    /// `tests/operations_laws.rs`).
    #[test]
    fn an_operation_with_no_document_refuses_before_any_request() {
        let m = routes::Mapping {
            mapping: routes::MAPPING,
            origins: vec![routes::Origin {
                id: "api".to_string(),
                host: String::new(),
                credential: "factory".to_string(),
            }],
            routes: vec![routes::Route {
                operation: "Ghost".to_string(),
                kind: routes::Kind::Graphql,
                method: Some("POST".to_string()),
                path: Some("/graphql".to_string()),
                origin: "api".to_string(),
                keys: Vec::new(),
                pools: vec!["calls".to_string()],
                credential: "factory".to_string(),
                accept: None,
                expect_size: None,
                limit: None,
                when: None,
                variables: Vec::new(),
            }],
            methods: Default::default(),
        };
        let mut host = fake(status(200));
        let got = ask(&mut host, &m, "Ghost", &no_words());
        assert!(host.asked.is_empty(), "a ghost operation asked the host");
        assert!(
            matches!(
                got,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            ),
            "{got:?}"
        );
    }

    /// An operation the component does not register answers as the trait
    /// says, the ports' `Refused(Unsupported)`, whether or not the
    /// mapping happens to hold its route: fail closed, never fail open.
    #[test]
    fn an_unregistered_operation_refuses() {
        // Reads of a realm that opens but whose route the mapping
        // does not hold, so no word can be given for them:
        refused(&answer("code_host", "compare"));
        refused(&answer("tickets", "members"));
        // Routes the mapping holds that this round does not register:
        // the attachments' sinks ride an origin of their own, and the
        // writes wait for their realm to open at all.
        refused(&answer("code_host", "release_download"));
        refused(&answer("labels", "create"));
        refused(&answer("labels", "update"));
    }

    /// Each served read carries the caller's own words to the funnel:
    /// the number of the ticket and the page size of the window for
    /// the notes read, the size of the list for the releases read, and
    /// nothing else. A ticket named by a key and not a number gives no
    /// word for the route's `number`: no host is asked and the answer
    /// is the ports' invalid input, fail closed.
    #[test]
    fn the_served_reads_carry_their_words() {
        let m = mapping().expect("the committed mapping");
        let key = wit_site::TicketKey::Number("12".to_string());
        let window = wit_site::Window::Whole(100);
        let mut host = fake(status(200));
        let _ = ask(&mut host, m, "tickets.notes", &notes_words(&key, &window));
        assert_eq!(host.asked.len(), 1);
        let asked = &host.asked[0];
        assert_eq!(asked.origin, "api");
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.path, "/repos/{owner}/{repo}/issues/{number}/comments");
        assert_eq!(asked.args, vec![("number".to_string(), "12".to_string())]);
        assert_eq!(
            asked.query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        assert!(asked.headers.is_empty());
        assert!(asked.body.is_none());

        // The whole window rides the same keys, the first page with it,
        // and no page asks more than the page size GitHub answers.
        let mut host = fake(status(200));
        let _ = ask(
            &mut host,
            m,
            "tickets.notes",
            &notes_words(&key, &wit_site::Window::Whole(50)),
        );
        assert_eq!(
            host.asked[0].query,
            vec![
                ("per_page".to_string(), "50".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        let mut host = fake(status(200));
        let _ = ask(
            &mut host,
            m,
            "tickets.notes",
            &notes_words(&key, &wit_site::Window::Whole(u32::MAX)),
        );
        assert_eq!(
            host.asked[0].query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        let mut host = fake(status(200));
        let _ = ask(&mut host, m, "code_host.releases", &releases_words(100));
        let asked = &host.asked[0];
        assert_eq!(asked.origin, "api");
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.path, "/repos/{owner}/{repo}/releases");
        assert!(asked.args.is_empty());
        assert_eq!(
            asked.query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        let mut host = fake(status(200));
        let _ = ask(
            &mut host,
            m,
            "code_host.releases",
            &releases_words(u32::MAX),
        );
        assert_eq!(
            host.asked[0].query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );

        // A keyed ticket has no number for the route: the words build
        // nothing, no host is asked, and the answer is invalid.
        let mut host = fake(status(200));
        let got = ask(
            &mut host,
            m,
            "tickets.notes",
            &notes_words(
                &wit_site::TicketKey::Key("somewhere/else".to_string()),
                &window,
            ),
        );
        assert!(host.asked.is_empty(), "a request left on no number");
        assert!(
            matches!(
                got,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            ),
            "{got:?}"
        );
    }

    /// A served read whose answer the tables cannot decode fails closed
    /// and is never answered as data: a 2xx body the core cannot read
    /// comes back as the ports' unread word, a failure status as its
    /// named outcome, and neither ever as a value made up here.
    #[test]
    fn a_served_read_that_cannot_be_decoded_fails_closed() {
        let m = mapping().expect("the committed mapping");
        let handle = Tickets::default();
        let got = handle.answered_by(
            &mut fake(answered(200, &[], b"no answer of the port")),
            m,
            "tickets.notes",
            &notes_call(),
        );
        assert!(
            matches!(got, wit_site::Outcome::Unread(_)),
            "an undecodable 2xx must read as unread, never as data: {got:?}"
        );
        let got = handle.answered_by(&mut fake(status(404)), m, "tickets.notes", &notes_call());
        assert!(
            matches!(got, wit_site::Outcome::NotFound),
            "a missing item reads as its named outcome: {got:?}"
        );
    }

    /// The registration names the shell's own answerer: the function
    /// that carries a request to the world's `http.request` is the
    /// shell's `Gate`, held where the host always reaches (the realms).
    #[test]
    fn the_shell_answers_with_the_gate() {
        let ask: Ask = *SHELL.get_or_init(|| <Gate as Transport>::request);
        let want: Ask = <Gate as Transport>::request;
        assert!(std::ptr::fn_addr_eq(ask, want));
    }

    /// A method the mapping does not name at all answers as the trait
    /// says: the ports' `Refused(Unsupported)`.
    #[test]
    fn a_method_outside_the_mapping_refuses() {
        refused(&answer("identity", "standing"));
        refused(&answer("code_host", "compare"));
    }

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

    /// The write cap of the methods map runs: the export gives each write
    /// method's writer the most writes its entry names, and a stub realm
    /// that would send a second write under an entry of `writes: 1`
    /// (`ticket-writes.close`) is `Refused(Unsupported)` before the second
    /// request; under an entry of `writes: 2`
    /// (`ticket-writes.ensure_mark`) both are sent; under a name the map
    /// does not hold, none is.
    #[test]
    fn a_write_past_its_methods_count_is_refused_before_it_is_sent() {
        let m = mapping().expect("the committed mapping");
        let handle = TicketWrites {
            reports: RefCell::default(),
            by: None,
            caller: None,
        };
        let close = crate::writes_rest::Write {
            operation: "issues.update",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("state", crate::writes_rest::Field::Word("closed"))]),
            trigger: None,
            taken: None,
        };
        let twice = |w: &mut Writer<'_, Fake>| {
            w.send(&close, |_, _, _| Ok(()))?;
            w.send(&close, |_, _, _| Ok(()))
        };
        for (method, sent, answered) in [
            ("ticket-writes.close", 1, false),
            ("ticket-writes.ensure_mark", 2, true),
            ("ticket-writes.no-such-method", 0, false),
        ] {
            let mut host = fake(status(200));
            let got = handle.wrote_by(&mut host, Some(m), method, vec!["7".to_string()], twice);
            assert_eq!(got.is_ok(), answered, "{method}: {got:?}");
            if let Err(outcome) = &got {
                refused(outcome);
            }
            assert_eq!(host.asked.len(), sent, "{method}");
        }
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



    /// A step that would ask more writes than the method entry carries
    /// stops at its first part, in the world's order, with the refusal,
    /// before any request: nothing is done, nothing is posted, and the
    /// host is not asked.
    #[test]
    fn a_step_stops_at_its_first_part_refused() {
        let step =
            |note: Option<String>, unmark: Vec<wit_site::Mark>, mark: Vec<wit_site::Mark>| {
                wit_site::Step {
                    note,
                    markers: Vec::new(),
                    unmark,
                    mark,
                    close: Some(wit_site::CloseReason::Done),
                }
            };
        // Four marks, the note and the close: six parts against the
        // four writes the entry allows, whichever part comes first.
        let m = wit_site::Mark::Unknown;
        let four = || vec![m.clone(), m.clone(), m.clone(), m.clone()];
        for (given, first) in [
            (step(Some(String::new()), four(), Vec::new()), "Note"),
            (step(None, four(), Vec::new()), "Unmark"),
            (step(None, Vec::new(), four()), "Mark"),
        ] {
            let writes = TicketWrites::default();
            let (applied, posted) = writes.apply(wit_site::TicketKey::Number(String::new()), given);
            assert!(applied.done.is_empty());
            assert!(posted.is_none());
            let (part, outcome) = applied.stopped.expect("a step that stops");
            assert!(
                format!("{part:?}").starts_with(&format!("StepPart::{first}")),
                "{part:?}"
            );
            refused(&outcome);
        }
    }

    /// A fake host: it keeps every request it is asked and answers each
    /// with the one answer it was given.
    struct Fake {
        asked: Vec<Outbound>,
        reply: Result<Answer, Error>,
    }

    impl Transport for Fake {
        fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
            self.asked.push(request.clone());
            self.reply.clone()
        }
    }

    fn fake(reply: Result<Answer, Error>) -> Fake {
        Fake {
            asked: Vec::new(),
            reply,
        }
    }

    fn status(status: u16) -> Result<Answer, Error> {
        Ok(Answer {
            status,
            headers: vec![("etag".to_string(), "\"a\"".to_string())],
            body: b"{}".to_vec(),
        })
    }

    /// The world's outcome as one comparable word.
    fn word(outcome: &wit_site::Outcome) -> String {
        format!("{outcome:?}")
    }

    /// The caller's words of one notes read.
    fn notes_call() -> Call {
        Call {
            arguments: vec![("number".to_string(), "12".to_string())],
            query: vec![("per_page".to_string(), "100".to_string())],
            variables: Vec::new(),
            body: None,
            trigger: None,
        }
    }

    /// Every field of the request reaches the host whole: the shell adds,
    /// drops and rewrites nothing on the way.
    #[test]
    fn every_outbound_field_crosses_whole() {
        let request = Outbound {
            origin: "api".to_string(),
            method: "PATCH".to_string(),
            path: "/repos/{owner}/{repo}/labels/{name}".to_string(),
            args: vec![("name".to_string(), "a/b c".to_string())],
            query: vec![("page".to_string(), "2".to_string())],
            headers: vec![("accept".to_string(), "application/json".to_string())],
            body: Some(b"{}".to_vec()),
        };
        let mut host = fake(status(200));
        let _ = send(&mut host, &request, Pool::Calls);
        assert_eq!(host.asked.len(), 1);
        let asked = &host.asked[0];
        assert_eq!(asked.origin, request.origin);
        assert_eq!(asked.method, request.method);
        assert_eq!(asked.path, request.path);
        assert_eq!(asked.args, request.args);
        assert_eq!(asked.query, request.query);
        assert_eq!(asked.headers, request.headers);
        assert_eq!(asked.body, request.body);
    }

    /// The request the mapping builds is the one the host is asked.
    #[test]
    fn the_mapping_s_request_reaches_the_host_unchanged() {
        let m = mapping().expect("the committed mapping");
        let mut host = fake(status(200));
        let _ = ask(&mut host, m, "tickets.notes", &notes_call());
        assert_eq!(host.asked.len(), 1);
        let asked = &host.asked[0];
        assert_eq!(asked.origin, "api");
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.path, "/repos/{owner}/{repo}/issues/{number}/comments");
        assert_eq!(asked.args, vec![("number".to_string(), "12".to_string())]);
        assert_eq!(
            asked.query,
            vec![("per_page".to_string(), "100".to_string())]
        );
        assert!(asked.headers.is_empty());
        assert!(asked.body.is_none());
    }

    /// An answer of one host word, with the headers and body it carries.
    fn answered(status: u16, headers: &[(&str, &str)], body: &[u8]) -> Result<Answer, Error> {
        Ok(Answer {
            status,
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            body: body.to_vec(),
        })
    }

    /// Every status reads through the one table into the ports' named
    /// outcome: the signed-out credential, the denial, the missing item,
    /// the server's own failure, and every other non-2xx failing closed
    /// as an unread answer. A 2xx passes to the body arm, which reads as
    /// bytes the component cannot read until a reader is served
    /// (tehas-factory#3325); a failure status is never that arm.
    #[test]
    fn a_status_answer_decodes_to_its_named_outcome() {
        let m = mapping().expect("the committed mapping");
        let want =
            |outcome: tehas_ports::Outcome| word(&crate::bindings::outcome_to_world(outcome));
        let server = || {
            want(tehas_ports::Outcome::Unavailable {
                why: tehas_ports::Passing::Server,
                sent: tehas_ports::Sent::Maybe,
            })
        };
        let cases = [
            (401, want(tehas_ports::Outcome::SignedOut)),
            (403, want(tehas_ports::Outcome::Forbidden)),
            (404, want(tehas_ports::Outcome::NotFound)),
            (410, want(tehas_ports::Outcome::NotFound)),
            (500, server()),
            (503, server()),
            (304, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
            (422, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
            (200, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
        ];
        for (code, want) in cases {
            let got = ask(&mut fake(status(code)), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{code}");
        }
    }

    /// A limit reads as the pool spent until the reset GitHub itself
    /// gave, uncapped: 429, and a 403 whose headers say no budget left or
    /// whose body says GitHub's limit words, each with a readable reset.
    /// The pool is the route's first pool, and the time is the header's
    /// own, in GitHub's words.
    #[test]
    fn a_rate_limit_is_spent_until_the_reset_github_gave() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Spent {
                pool: tehas_ports::Pool::Calls,
                until: tehas_ports::At::new(12345),
            },
        ));
        let cases = [
            (
                429u16,
                &[
                    ("x-ratelimit-remaining", "0"),
                    ("x-ratelimit-reset", "12345"),
                ][..],
                &b"{}"[..],
            ),
            (
                403,
                &[
                    ("x-ratelimit-remaining", "0"),
                    ("x-ratelimit-reset", "12345"),
                ][..],
                &b"{}"[..],
            ),
            (
                403,
                &[("x-ratelimit-reset", "12345")][..],
                &b"API Rate Limit exceeded"[..],
            ),
            (429, &[("x-ratelimit-reset", "12345")][..], &b"{}"[..]),
        ];
        for (code, headers, body) in cases {
            let reply = answered(code, headers, body);
            let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{code} {headers:?}");
        }
    }

    /// A limit with no readable reset is a passing failure, never a
    /// guessed time: 429 with the rate-limit headers absent (the host's
    /// default answer carries none until tehas-factory#3345 grants the
    /// extra), and a reset that is not a decimal of digits.
    #[test]
    fn a_rate_limit_with_no_reset_is_a_passing_failure() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Unavailable {
                why: tehas_ports::Passing::Server,
                sent: tehas_ports::Sent::Maybe,
            },
        ));
        let cases = [
            (429u16, &[][..], &b"{}"[..]),
            (429, &[("x-ratelimit-remaining", "0")][..], &b"{}"[..]),
            (403, &[("x-ratelimit-remaining", "0")][..], &b"{}"[..]),
            (
                403,
                &[("x-ratelimit-reset", "not a time")][..],
                &b"secondary rate limit"[..],
            ),
            (429, &[("x-ratelimit-reset", "-5")][..], &b"{}"[..]),
            (429, &[("etag", "\"a\"")][..], &b"API RATE LIMIT"[..]),
        ];
        for (code, headers, body) in cases {
            let reply = answered(code, headers, body);
            let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{code} {headers:?}");
        }
    }

    /// A 403 that is no limit is the plain denial: no zero remaining, no
    /// limit words, no reset to read.
    #[test]
    fn a_403_that_is_no_limit_is_forbidden() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Forbidden,
        ));
        let cases = [
            (&[][..], &b"{}"[..]),
            (&[("x-ratelimit-remaining", "5")][..], &b"{}"[..]),
            (&[("etag", "\"a\"")][..], &b"no words of a limit here"[..]),
        ];
        for (headers, body) in cases {
            let reply = answered(403, headers, body);
            let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{headers:?}");
        }
    }

    /// An answer header is read whatever case the host let it through in:
    /// the rate-limit words spelled as the spec names them still find the
    /// reset and the zero.
    #[test]
    fn an_answer_header_is_read_whatever_its_case() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Spent {
                pool: tehas_ports::Pool::Calls,
                until: tehas_ports::At::new(12345),
            },
        ));
        let reply = answered(
            429,
            &[
                ("X-RateLimit-Remaining", "0"),
                ("X-RateLimit-Reset", "12345"),
            ],
            b"{}",
        );
        let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
        assert_eq!(word(&got), want);
    }

    /// A failed call on a handle is counted once per outcome it met, and
    /// taken once: the first take reads one row per port and outcome,
    /// with the calls it met, and the second reads only what the calls
    /// met since. Every row comes through the one recorder production
    /// uses: the status and error rows through [`Handle::answered_by`]
    /// with a fake host, the refusal through a served method's answer.
    #[test]
    fn each_failed_call_is_counted_once_and_taken_once() {
        let m = mapping().expect("the committed mapping");
        let handle = Tickets::default();
        for _ in 0..3 {
            let _ = handle.answered_by(&mut fake(status(404)), m, "tickets.notes", &notes_call());
        }
        let _ = handle.answered_by(
            &mut fake(Err(Error::Cut)),
            m,
            "tickets.notes",
            &notes_call(),
        );
        // A method the mapping does not serve yet answers through the
        // funnel too, and its refusal is a met outcome.
        let _ = handle.members("the target".into(), 100);
        let rows = Tickets::take_reports(&handle);
        let got: Vec<(world::PortName, String, u32)> = rows
            .iter()
            .map(|row| (row.port, word(&row.outcome), row.calls))
            .collect();
        let name =
            |outcome: tehas_ports::Outcome| word(&crate::bindings::outcome_to_world(outcome));
        assert_eq!(
            got,
            vec![
                (
                    world::PortName::Tickets,
                    name(tehas_ports::Outcome::NotFound),
                    3,
                ),
                (
                    world::PortName::Tickets,
                    name(tehas_ports::Outcome::Unread(Unread::Cut)),
                    1,
                ),
                (
                    world::PortName::Tickets,
                    name(tehas_ports::Outcome::Refused(Refusal::Unsupported)),
                    1,
                ),
            ],
            "{got:?}"
        );
        assert!(
            Tickets::take_reports(&handle).is_empty(),
            "a second take read rows that were already taken"
        );

        // A write resource's row names the port of the realm it writes:
        // the tickets handle's tally is the tickets port's own word.
        let writes = TicketWrites::default();
        let _ = writes.mark(
            wit_site::TicketKey::Number(String::new()),
            wit_site::Mark::Unknown,
        );
        let rows = TicketWrites::take_reports(&writes);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].port, world::PortName::Tickets);
        assert_eq!(rows[0].calls, 1);
    }

    /// Each error of the host answers as its named outcome, and the
    /// adapter asks once: it never sends a request again on its own.
    #[test]
    fn an_error_answers_as_its_named_outcome_and_is_never_retried() {
        use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
        let m = mapping().expect("the committed mapping");
        for error in [
            Error::Refused(Rule::Route),
            Error::RefusedAfterSend(Rule::Writes),
            Error::Timeout(WorldSent::Maybe),
            Error::Unavailable(WorldSent::No),
            Error::TooLarge,
            Error::Cut,
            Error::Spent,
        ] {
            let mut host = fake(Err(error));
            let got = ask(&mut host, m, "tickets.notes", &notes_call());
            let want = crate::bindings::outcome_to_world(failure(error).outcome);
            assert_eq!(word(&got), word(&want), "{error:?}");
            assert_eq!(host.asked.len(), 1, "{error:?} was asked again");
        }
    }

    /// The plugin's own bad input reaches no host: it answers as an
    /// invalid input, never as a port not served.
    #[test]
    fn the_plugins_own_bad_input_is_refused_as_invalid() {
        let m = mapping().expect("the committed mapping");
        let mut host = fake(status(200));
        let mut bad = notes_call();
        bad.arguments.clear();
        let got = ask(&mut host, m, "tickets.notes", &bad);
        assert!(host.asked.is_empty());
        assert!(
            matches!(
                got,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            ),
            "{got:?}"
        );
    }

    /// A handle made now has met no call, so its reports are the empty
    /// list, and the three unwired web words answer as unwired, never as
    /// a refusal. The new ticket link is a web link, which the world's
    /// rule holds whole: the component knows no owner or name, so it
    /// answers a reserved link (`.invalid`, RFC 6761) that keeps the rule
    /// and opens nothing, whatever the title and text.
    #[test]
    fn reports_and_web_words_answer_as_unwired() {
        assert!(Tickets::take_reports(&Tickets::default()).is_empty());
        assert!(CodeHost::take_reports(&CodeHost::default()).is_empty());
        for (title, text) in [("", ""), ("A b", "c&d")] {
            let link =
                Tickets::new_ticket_link(&Tickets::default(), title.to_string(), text.to_string());
            assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
            assert_eq!(link, "https://adapter.invalid/");
        }
    }

    // ------------------------------------------- the instance's words
    //
    // The web words of the site build from the words the host names of
    // the one project this copy serves. Until the host names them, every
    // one of them answers as unwired: the empty word, no link, the
    // reserved new ticket link, no file named in a text, and no row in
    // the meter.

    /// The words the host names of the project this copy serves.
    fn name_the_instance() {
        <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
            owner: "acme".to_string(),
            name: "widget".to_string(),
        });
    }

    /// The ticket named by its number, as a body cites it.
    fn ticket_cite(number: &str) -> wit_site::Cite {
        wit_site::Cite::Ticket(world::RefTicketKey::Here(wit_site::TicketKey::Number(
            number.to_string(),
        )))
    }

    /// The ticket named by its key, as a body cites it.
    fn ticket_key_cite(key: &str) -> wit_site::Cite {
        wit_site::Cite::Ticket(world::RefTicketKey::Here(wit_site::TicketKey::Key(
            key.to_string(),
        )))
    }

    /// The ticket of another project, as a body cites it.
    fn ticket_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
        wit_site::Cite::Ticket(world::RefTicketKey::Elsewhere(
            world::RefTicketKeyElsewhere {
                project: project.to_string(),
                item: item.to_string(),
            },
        ))
    }

    /// The blueprint named by its number, as a body cites it.
    fn blueprint_cite(number: &str) -> wit_site::Cite {
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Here(number.to_string()))
    }

    /// The blueprint of another project, as a body cites it.
    fn blueprint_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Elsewhere(
            world::RefBlueprintNoElsewhere {
                project: project.to_string(),
                item: item.to_string(),
            },
        ))
    }

    /// The change named by its number, as a body cites it.
    fn change_cite(number: &str) -> wit_site::Cite {
        wit_site::Cite::Change(world::RefChangeNo::Here(number.to_string()))
    }

    /// The change of another project, as a body cites it.
    fn change_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
        wit_site::Cite::Change(world::RefChangeNo::Elsewhere(world::RefChangeNoElsewhere {
            project: project.to_string(),
            item: item.to_string(),
        }))
    }

    /// The account, as a body cites it.
    fn account_cite(login: &str) -> wit_site::Cite {
        wit_site::Cite::Account(login.to_string())
    }

    /// What each of the three handles that cites answers to `what`.
    fn cited_by_each_handle(what: &wit_site::Cite) -> Vec<String> {
        vec![
            Tickets::cite(&Tickets::default(), what.clone()),
            CodeHost::cite(&CodeHost::default(), what.clone()),
            Blueprints::cite(&Blueprints::default(), what.clone()),
        ]
    }

    /// What each of the three handles that links answers to `what`.
    fn linked_by_each_handle(what: &wit_site::Cite) -> Vec<Option<String>> {
        vec![
            Tickets::link(&Tickets::default(), what.clone()),
            CodeHost::link(&CodeHost::default(), what.clone()),
            Blueprints::link(&Blueprints::default(), what.clone()),
        ]
    }

    /// Once the host has named the project, a cite is the word GitHub
    /// writes for the item: the number held by a sharp sign for an item
    /// of this project, the project before the sharp sign for an item of
    /// another, the at sign before an account, and the marker or the mark
    /// quoted as code. A mark that is no word cites as nothing, and so
    /// does a marker the table cannot write.
    #[test]
    fn naming_the_instance_makes_every_cite_answer_the_site_word() {
        name_the_instance();
        let cases = [
            (ticket_cite("42"), "#42"),
            (ticket_key_cite("TEH-11"), "#TEH-11"),
            (ticket_elsewhere_cite("other/thang", "9"), "other/thang#9"),
            (blueprint_cite("7"), "#7"),
            (
                blueprint_elsewhere_cite("other/thang", "5"),
                "other/thang#5",
            ),
            (change_cite("8"), "#8"),
            (change_elsewhere_cite("other/thang", "6"), "other/thang#6"),
            (account_cite("octo"), "@octo"),
        ];
        for (what, want) in cases {
            for got in cited_by_each_handle(&what) {
                assert_eq!(got, want, "{what:?}");
            }
        }
    }

    /// A cited marker is the one render's words quoted as code, and a
    /// cited mark is the word table's label quoted as code; a mark or a
    /// marker the table cannot write quotes nothing.
    #[test]
    fn a_cited_marker_and_mark_are_the_quoted_table_words() {
        name_the_instance();
        use crate::bindings::tehas::adapter::outcome::{Act, State};
        let cases = [
            (
                wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
                "`<!-- tehas:hold-cleared -->`",
            ),
            (wit_site::Cite::Marker(wit_site::Marker::Unknown), ""),
            (
                wit_site::Cite::Mark(wit_site::Mark::Act(Act::Approve)),
                "`tehas:ready`",
            ),
            (
                wit_site::Cite::Mark(wit_site::Mark::State(State::NeedsPerson)),
                "`needs-human-attention`",
            ),
            (
                wit_site::Cite::Mark(wit_site::Mark::Project("area/ui".to_string())),
                "`area/ui`",
            ),
            (wit_site::Cite::Mark(wit_site::Mark::Act(Act::Unknown)), ""),
            (
                wit_site::Cite::Mark(wit_site::Mark::Project("bad*name".to_string())),
                "",
            ),
        ];
        for (what, want) in cases {
            for got in cited_by_each_handle(&what) {
                assert_eq!(got, want, "{what:?}");
            }
        }
    }

    /// Without the naming, every cite answers the empty word: the web
    /// words of the site come from the instance and are never guessed.
    #[test]
    fn every_cite_answers_unwired_until_the_instance_is_named() {
        for what in [
            ticket_cite("42"),
            ticket_key_cite("TEH-11"),
            blueprint_cite("7"),
            change_cite("8"),
            account_cite("octo"),
            wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
            wit_site::Cite::Mark(wit_site::Mark::Act(
                crate::bindings::tehas::adapter::outcome::Act::Approve,
            )),
        ] {
            for got in cited_by_each_handle(&what) {
                assert_eq!(got, "", "{what:?}");
            }
        }
    }

    /// Once named, the link of an item of this project is its page on
    /// the site: a ticket's and a blueprint's on the issues page of the
    /// named project, a change's on its pull request page, each a web
    /// link the world's rule holds whole. An item of another project, a
    /// ticket no number, an account, a marker and a mark link nothing:
    /// a page built from these words for another project could be
    /// another project's page, a key has no page of its own, and a login
    /// does not say whose page it is.
    #[test]
    fn naming_the_instance_opens_the_pages_of_its_items() {
        name_the_instance();
        let pages = [
            (
                ticket_cite("42"),
                "https://github.com/acme/widget/issues/42",
            ),
            (
                blueprint_cite("7"),
                "https://github.com/acme/widget/issues/7",
            ),
            (change_cite("8"), "https://github.com/acme/widget/pull/8"),
        ];
        for (what, want) in pages {
            for got in linked_by_each_handle(&what) {
                let got = got.expect("a page");
                assert!(tehas_ports::WebLink::new(&got).is_ok(), "{got:?}");
                assert_eq!(got, want, "{what:?}");
            }
        }
        for what in [
            ticket_key_cite("TEH-11"),
            ticket_elsewhere_cite("other/thang", "9"),
            blueprint_elsewhere_cite("other/thang", "5"),
            change_elsewhere_cite("other/thang", "6"),
            account_cite("octo"),
            wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
        ] {
            for got in linked_by_each_handle(&what) {
                assert!(got.is_none(), "{what:?}: {got:?}");
            }
        }
    }

    /// Without the naming, no link answers: the component knows no owner
    /// and no name to build a page from.
    #[test]
    fn every_link_answers_unwired_until_the_instance_is_named() {
        for what in [ticket_cite("42"), blueprint_cite("7"), change_cite("8")] {
            for got in linked_by_each_handle(&what) {
                assert!(got.is_none(), "{what:?}");
            }
        }
    }

    /// Once named, the new ticket link is the page that files a ticket
    /// on the named project, with the title and the text filled in and
    /// each held out of the query's shape. A link too long for a web
    /// link leaves the text out, then the title, and never breaks the
    /// rule.
    #[test]
    fn naming_the_instance_files_tickets_on_the_projects_page() {
        name_the_instance();
        let link =
            Tickets::new_ticket_link(&Tickets::default(), "A b".to_string(), "c&d".to_string());
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(
            link,
            "https://github.com/acme/widget/issues/new?title=A%20b&body=c%26d"
        );
        let long = "x".repeat(9_000);
        let link =
            Tickets::new_ticket_link(&Tickets::default(), "keep me".to_string(), long.clone());
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(
            link,
            "https://github.com/acme/widget/issues/new?title=keep%20me"
        );
        let link = Tickets::new_ticket_link(&Tickets::default(), long.clone(), long);
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(link, "https://github.com/acme/widget/issues/new");
    }

    /// Once named, the files a text links to on the site's store answer
    /// by the site's link shapes: a file link carries its name and an
    /// image link carries none, each once in the order the text links
    /// them, its id the link as it stands in the text. The store is the
    /// site alone: a link of no store shape, and a link of a store the
    /// manifest grants no origin, name no file.
    #[test]
    fn naming_the_instance_names_the_files_a_text_links_to() {
        name_the_instance();
        let text = "see https://github.com/acme/widget/files/12/report%20one.pdf, \
                    https://github.com/acme/widget/assets/7/deadbeef, \
                    https://github.com/user-attachments/files/3/log.txt, \
                    https://user-images.githubusercontent.com/assets/7/deadbeef and \
                    https://example.com/acme/widget/files/1/skip.png";
        let got = Blueprints::attachments_in(&Blueprints::default(), text.to_string());
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(
            got.iter()
                .all(|a| !a.id.contains("user-images.githubusercontent.com")),
            "a store the manifest grants no origin names no file: {got:?}"
        );
        assert_eq!(
            got[0].id,
            "https://github.com/acme/widget/files/12/report%20one.pdf"
        );
        assert_eq!(got[0].link, got[0].id);
        assert_eq!(got[0].name.as_deref(), Some("report%20one.pdf"));
        assert_eq!(
            got[1].id,
            "https://github.com/acme/widget/assets/7/deadbeef"
        );
        assert_eq!(got[1].name, None);
        assert_eq!(
            got[2].id,
            "https://github.com/user-attachments/files/3/log.txt"
        );
        assert_eq!(got[2].name.as_deref(), Some("log.txt"));
        assert!(got.iter().all(|a| a.size.is_none()));
        let twice = format!("{text} and again {text}");
        assert_eq!(
            Blueprints::attachments_in(&Blueprints::default(), twice).len(),
            3,
            "each file once"
        );
    }

    /// Without the naming, no file is named: the rule of the site's own
    /// store is a word of the site, and the component knows no site.
    #[test]
    fn attachments_in_answer_unwired_until_the_instance_is_named() {
        let text = "see https://github.com/acme/widget/files/12/report.pdf and \
                    https://github.com/user-attachments/assets/7/deadbeef";
        assert!(Blueprints::attachments_in(&Blueprints::default(), text.to_string()).is_empty());
    }

    /// Once named, the meter answers each request a handle made: one
    /// call and one point apiece, held under the caller the handle
    /// opened by, the port of the call and the pool the route names.
    #[test]
    fn naming_the_instance_makes_the_meter_count_each_request() {
        name_the_instance();
        let handle = Tickets {
            reports: RefCell::default(),
            caller: Some("cycle.report".to_string()),
        };
        let (got, asked) = through(
            vec![Ok(Answer {
                status: 200,
                headers: Vec::new(),
                body: b"[]".to_vec(),
            })],
            || {
                handle.notes(
                    wit_site::TicketKey::Number("12".to_string()),
                    wit_site::Window::Whole(10),
                )
            },
        );
        got.expect("the notes read");
        assert_eq!(asked.len(), 1);
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].caller, "cycle.report");
        assert_eq!(rows[0].port, world::PortName::Tickets);
        assert_eq!(rows[0].pool, world::Pool::Calls);
        assert_eq!(rows[0].calls, 1);
        assert_eq!(rows[0].points, 1);
        // A second call grows the one row of its kind, and a call of
        // another handle under another caller makes its own row.
        let other = Tickets {
            reports: RefCell::default(),
            caller: Some("dispatch.poll".to_string()),
        };
        let (got, _) = through(
            vec![
                Ok(Answer {
                    status: 200,
                    headers: Vec::new(),
                    body: b"[]".to_vec(),
                }),
                Ok(Answer {
                    status: 200,
                    headers: Vec::new(),
                    body: b"[]".to_vec(),
                }),
            ],
            || {
                handle
                    .notes(
                        wit_site::TicketKey::Number("12".to_string()),
                        wit_site::Window::Whole(10),
                    )
                    .expect("the notes read");
                other
                    .notes(
                        wit_site::TicketKey::Number("13".to_string()),
                        wit_site::Window::Whole(10),
                    )
                    .expect("the notes read");
                true
            },
        );
        assert!(got);
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 2, "{rows:?}");
        let cycle = rows
            .iter()
            .find(|r| r.caller == "cycle.report")
            .expect("the row");
        assert_eq!(cycle.calls, 2);
        assert_eq!(cycle.points, 2);
        let poll = rows
            .iter()
            .find(|r| r.caller == "dispatch.poll")
            .expect("the row");
        assert_eq!(poll.calls, 1);
    }

    /// A write's calls are metered on the writes pool, under the port
    /// of the realm its handle writes.
    #[test]
    fn a_named_instance_meters_writes_on_the_writes_pool() {
        name_the_instance();
        let handle = TicketWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Given("someone".to_string())),
            caller: Some("dispatch.poll".to_string()),
        };
        let created = Ok(Answer {
            status: 201,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        });
        let (got, asked) = through(vec![created], || {
            handle.mark(
                wit_site::TicketKey::Number("12".to_string()),
                wit_site::Mark::Act(crate::bindings::tehas::adapter::outcome::Act::Approve),
            )
        });
        got.expect("the mark");
        assert_eq!(asked.len(), 1);
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].caller, "dispatch.poll");
        assert_eq!(rows[0].port, world::PortName::Tickets);
        assert_eq!(rows[0].pool, world::Pool::Writes);
        assert_eq!(rows[0].calls, 1);
        assert_eq!(rows[0].points, 1);
    }

    /// A write handle's reads are metered on the handle's own writes
    /// line, as the host counts them: the pull request the mark of a
    /// change asks for first, and the mark itself, are one line of the
    /// meter under the realm's port word the host spells the code host
    /// by, two calls and two points, with no line of the read pools.
    #[test]
    fn a_write_handle_reads_on_its_own_writes_line() {
        name_the_instance();
        let handle = CodeHostWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Given("someone".to_string())),
            caller: Some("cycle.report".to_string()),
        };
        let pull = Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: br#"{"number":7,"state":"open","labels":[{"name":"other"}]}"#.to_vec(),
        });
        let added = Ok(Answer {
            status: 201,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        });
        let (got, asked) = through(vec![pull, added], || {
            handle.mark_change(
                "7".to_string(),
                wit_site::Mark::Act(crate::bindings::tehas::adapter::outcome::Act::Approve),
            )
        });
        got.expect("the mark");
        assert_eq!(asked.len(), 2, "the read and the mark, both on the line");
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].caller, "cycle.report");
        assert_eq!(rows[0].port, world::PortName::CodeHost);
        assert_eq!(rows[0].pool, world::Pool::Writes);
        assert_eq!(rows[0].calls, 2);
        assert_eq!(rows[0].points, 2);
    }

    /// Without the naming, the meter answers no row: it is the meter of
    /// an instance the host never named.
    #[test]
    fn the_meter_answers_unwired_until_the_instance_is_named() {
        let handle = Tickets {
            reports: RefCell::default(),
            caller: Some("cycle.report".to_string()),
        };
        let (got, _) = through(
            vec![Ok(Answer {
                status: 200,
                headers: Vec::new(),
                body: b"[]".to_vec(),
            })],
            || {
                handle.notes(
                    wit_site::TicketKey::Number("12".to_string()),
                    wit_site::Window::Whole(10),
                )
            },
        );
        got.expect("the notes read");
        assert!(<Site as wit_site::Guest>::meter().is_empty());
    }

    /// The first naming holds: a later one changes no answer, and the
    /// web words keep the project the component first heard.
    #[test]
    fn the_first_naming_of_the_instance_holds() {
        name_the_instance();
        <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
            owner: "other".to_string(),
            name: "thang".to_string(),
        });
        assert_eq!(Tickets::cite(&Tickets::default(), ticket_cite("42")), "#42");
        let link = Tickets::link(&Tickets::default(), ticket_cite("42")).expect("a page");
        assert_eq!(link, "https://github.com/acme/widget/issues/42");
    }

    /// Words that are no repository answer as no words: the component
    /// builds no web word from a pair it cannot hold as one project, and
    /// keeps every answer unwired rather than a page of a project that
    /// cannot be.
    #[test]
    fn instance_words_that_are_no_repository_answer_as_unnamed() {
        let cases = [
            ("", "widget"),
            ("acme", ""),
            ("ac me", "widget"),
            ("acme", "wi/dget"),
            (".", "widget"),
            ("acme", ".."),
        ];
        for (owner, name) in cases {
            <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
                owner: owner.to_string(),
                name: name.to_string(),
            });
            assert!(
                Tickets::cite(&Tickets::default(), ticket_cite("42")).is_empty(),
                "{owner:?} {name:?}"
            );
            assert!(
                Tickets::link(&Tickets::default(), ticket_cite("42")).is_none(),
                "{owner:?} {name:?}"
            );
            let link =
                Tickets::new_ticket_link(&Tickets::default(), "a".to_string(), "b".to_string());
            assert_eq!(link, NO_TICKET_LINK, "{owner:?} {name:?}");
            assert!(
                Blueprints::attachments_in(
                    &Blueprints::default(),
                    "https://github.com/acme/widget/files/1/a.txt".to_string()
                )
                .is_empty(),
                "{owner:?} {name:?}"
            );
        }
    }

    /// The marks of the closed set name the labels of the word table,
    /// read through the world's export: the acts, the states, the
    /// choices and the epic, the twenty words, so the host can invert
    /// them and a caller writes no word of its own.
    #[test]
    fn every_mark_of_the_closed_set_names_its_label() {
        use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};
        let cases = [
            (wit_site::Mark::Act(Act::Approve), "tehas:ready"),
            (wit_site::Mark::Act(Act::Plan), "tehas:plan"),
            (wit_site::Mark::Act(Act::Refine), "tehas:refine"),
            (wit_site::Mark::Act(Act::Finish), "tehas:finish"),
            (wit_site::Mark::Act(Act::Block), "tehas:blocked"),
            (wit_site::Mark::Act(Act::Pause), "tehas:pause"),
            (wit_site::Mark::State(State::Running), "tehas:running"),
            (wit_site::Mark::State(State::Planning), "tehas:planning"),
            (wit_site::Mark::State(State::Refreshing), "tehas:refreshing"),
            (
                wit_site::Mark::State(State::AwaitingMerge),
                "tehas:awaiting-merge",
            ),
            (wit_site::Mark::State(State::Shipped), "tehas:shipped"),
            (wit_site::Mark::State(State::Question), "tehas:question"),
            (
                wit_site::Mark::State(State::NeedsPerson),
                "needs-human-attention",
            ),
            (wit_site::Mark::State(State::Replaced), "tehas:replaced"),
            (wit_site::Mark::State(State::Refined), "tehas:refined"),
            (
                wit_site::Mark::State(State::Escalated),
                "tehas:millwright-escalated",
            ),
            (wit_site::Mark::State(State::Proposal), "tehas:improvement"),
            (wit_site::Mark::Choice(Choice::Lean), "tehas:lean"),
            (wit_site::Mark::Choice(Choice::Classic), "tehas:classic"),
            (wit_site::Mark::Epic, "epic"),
        ];
        assert_eq!(cases.len(), 20, "the closed set is twenty words");
        for (mark, want) in cases {
            let named = <Site as wit_site::Guest>::mark_name(mark.clone());
            assert_eq!(named, want, "{mark:?}");
        }
    }

    /// A project names itself when its name keeps the rule of the
    /// world's `mark-name` word, and names nothing when it does not.
    #[test]
    fn a_project_mark_names_itself_only_when_valid() {
        for name in ["area/ui", "tehas ok: 1/A-B_c.d", &"x".repeat(50)] {
            assert_eq!(
                <Site as wit_site::Guest>::mark_name(wit_site::Mark::Project(name.to_string())),
                name,
                "{name:?}"
            );
        }
        for name in ["", &"x".repeat(51), "bad*name", "a\tb", "n\u{e9}me"] {
            assert_eq!(
                <Site as wit_site::Guest>::mark_name(wit_site::Mark::Project(name.to_string())),
                "",
                "{name:?}"
            );
        }
    }

    /// A mark that is no word, and every unknown case, name nothing:
    /// they are never written.
    #[test]
    fn unknown_names_nothing() {
        use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};
        for mark in [
            wit_site::Mark::Unknown,
            wit_site::Mark::Act(Act::Unknown),
            wit_site::Mark::State(State::Unknown),
            wit_site::Mark::Choice(Choice::Unknown),
        ] {
            let named = <Site as wit_site::Guest>::mark_name(mark.clone());
            assert_eq!(named, "", "{mark:?}");
        }
    }

    // The replay of the recorded exchanges (`tests/replay/exchanges.json`)
    // through the handles: each law below asks one served graphql read
    // through its handle, the shell answered by the recorded host of the
    // exchange's instance, the port call in flight named as the host
    // fills the persisted operation's variables from it. A request the
    // host fills to a body no exchange holds fails the law.

    /// The graphql requests a replayed law asked, each its instance and
    /// the body the host sent.
    type Keys = Vec<(String, String, serde_json::Value)>;

    /// Runs `law` with the handles' shell answering as the recorded host
    /// of `owner`/`repo`, the port call in flight filling `filled`, and
    /// gives back what the law returned beside every graphql request the
    /// host answered.
    fn replayed<R>(
        owner: &str,
        repo: &str,
        filled: serde_json::Value,
        law: impl FnOnce() -> R,
    ) -> (R, Keys) {
        let (got, host) = replay_host(owner, repo, filled, law);
        assert_eq!(
            host.graphql_not_served(),
            &[],
            "a request of a NOT_SERVED row"
        );
        (got, host.graphql_asked().to_vec())
    }

    /// As [`replayed`], for a law whose graphql requests no recording of
    /// the document's shape answers: each is named by a row of
    /// `tests/replay/NOT_SERVED.md` and answered as the site not reached.
    /// Gives back what the law returned beside each such request; no
    /// exchange answers any.
    fn replayed_not_served<R>(
        owner: &str,
        repo: &str,
        filled: serde_json::Value,
        law: impl FnOnce() -> R,
    ) -> (R, Keys) {
        let (got, host) = replay_host(owner, repo, filled, law);
        assert_eq!(host.graphql_asked(), &[], "a request an exchange holds");
        (got, host.graphql_not_served().to_vec())
    }

    /// Runs `law` with the handles' shell answering as the recorded host
    /// of `owner`/`repo`, the port call in flight filling `filled`, and
    /// gives back what the law returned beside the host.
    fn replay_host<R>(
        owner: &str,
        repo: &str,
        filled: serde_json::Value,
        law: impl FnOnce() -> R,
    ) -> (R, Recorded) {
        let mut host = Recorded::new(owner, repo, &exchanges());
        host.in_flight(filled);
        REPLAY.with(|replay| *replay.borrow_mut() = Some(host));
        let got = law();
        let host = REPLAY
            .with(|replay| replay.borrow_mut().take())
            .expect("the replay's host");
        (got, host)
    }

    /// The bytes of a recording of the body form.
    fn recording(name: &str) -> Vec<u8> {
        answer_of(name, Form::Body).body
    }

    /// The item types the host fills a history's `$types` with for an
    /// `only` of none: every type, in the factory port's order.
    fn every_item_type() -> serde_json::Value {
        serde_json::json!(crate::reads_graphql::history_item_types(None).expect("every type"))
    }

    /// The states the host fills a pulls document's `$states` with.
    fn pull_states(states: world::ChangeStates) -> serde_json::Value {
        serde_json::json!(match states {
            world::ChangeStates::Open => vec!["OPEN"],
            world::ChangeStates::Merged => vec!["MERGED"],
            world::ChangeStates::Closed => vec!["CLOSED"],
            world::ChangeStates::All => vec!["OPEN", "MERGED", "CLOSED"],
        })
    }

    /// The tags read at the releases fixture (`Tags`, no cursor): the
    /// whole of the recorded tags.
    fn replay_tags() -> Keys {
        let (got, keys) = replayed(
            "tehas-app",
            "tehas-rec-releases",
            serde_json::json!({}),
            || CodeHost::default().tags(50),
        );
        let want = crate::reads_graphql::tags(&recording("releases/fixture/tags.json"))
            .expect("the recorded tags read");
        assert_eq!(format!("{:?}", got.expect("the tags")), format!("{want:?}"));
        keys
    }

    #[test]
    fn the_tags_read_replays_its_recorded_exchange() {
        assert_eq!(replay_tags().len(), 1);
    }

    /// The branch read of `main` (`Branch`, the ref the host fills from
    /// the name under `refs/heads/`): the recorded head.
    fn replay_branch() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({ "ref": "refs/heads/main" }),
            || CodeHost::default().branch("main".to_string()),
        );
        assert_eq!(
            got.expect("the branch").as_deref(),
            Some("761ea6d6915b74b5479e29e25019d4d9f09e58c7")
        );
        keys
    }

    #[test]
    fn the_branch_read_replays_its_recorded_exchange() {
        assert_eq!(replay_branch().len(), 1);
    }

    /// The whole history of ticket 7 (`IssueEvents`, the number and every
    /// item type, no cursor): the recorded events, oldest first.
    fn replay_history() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({ "number": 7, "types": every_item_type() }),
            || {
                Tickets::default().history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(100),
                    None,
                )
            },
        );
        let want = crate::reads_graphql::history(&recording("issue-7/history.json"))
            .expect("the recorded history reads");
        let got = got.expect("the history");
        assert!(!got.items.is_empty() && !got.more);
        assert_eq!(format!("{:?}", got.items), format!("{:?}", want.items));
        keys
    }

    #[test]
    fn the_history_read_replays_its_recorded_exchange() {
        assert_eq!(replay_history().len(), 1);
    }

    /// Ticket 20 at depth cut: the issue's rest read (`issues.get`), then
    /// what stands beside it (`IssueFirst`, the number, no cursor), each
    /// its recorded exchange.
    fn replay_ticket() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({ "number": 20 }),
            || {
                Tickets::default().ticket(
                    wit_site::TicketKey::Number("20".to_string()),
                    wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
                    None,
                )
            },
        );
        let got = got.expect("the ticket");
        assert_eq!(got.digest.title, "Ship the importer");
        assert_eq!(got.parts.len(), 3);
        assert_eq!(got.blockers.len(), 1);
        assert!(got.history.items.is_empty() && got.history.more);
        keys
    }

    #[test]
    fn the_ticket_read_replays_its_recorded_exchanges() {
        assert_eq!(replay_ticket().len(), 1);
    }

    /// The facts, the remote and blueprint 7 at depth cut of no notes:
    /// each the rest read its recorded exchange answers, no graphql.
    #[test]
    fn the_rest_reads_of_the_repository_and_the_issue_replay_their_exchanges() {
        let (facts, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            CodeHost::default().facts()
        });
        let facts = facts.expect("the facts");
        assert_eq!(facts.id.as_deref(), Some("7001"));
        assert_eq!(facts.name, "acme/widget");
        assert!(keys.is_empty());
        let (remote, _) = replayed("acme", "widget", serde_json::json!({}), || {
            CodeHost::default().remote(wit_site::Access::Fetch)
        });
        assert_eq!(
            remote.expect("the remote"),
            "https://github.com/acme/widget.git"
        );
        let (blueprint, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            Blueprints::default().blueprint(
                "7".to_string(),
                wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
            )
        });
        let blueprint = blueprint.expect("the blueprint");
        assert_eq!(blueprint.title, "A plan");
        assert!(blueprint.comments.more);
        assert!(keys.is_empty());
    }

    /// The list of every ticket (`IssueList`, no state, label, milestone
    /// or cursor): the recorded list, whole.
    fn replay_list() -> Keys {
        let (got, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            Tickets::default().list(any_filter(), 50)
        });
        let want = crate::reads_graphql::list(&recording("five/list.json"))
            .expect("the recorded list reads");
        assert_eq!(format!("{:?}", got.expect("the list")), format!("{want:?}"));
        keys
    }

    #[test]
    fn the_list_read_replays_its_recorded_exchange() {
        assert_eq!(replay_list().len(), 1);
    }

    /// The kinds (`IssueTypes`, no cursor): the recorded types.
    fn replay_kinds() -> Keys {
        let (got, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            Tickets::default().kinds()
        });
        let want = crate::reads_graphql::kinds(&recording("vocabulary/live/types-first.json"))
            .expect("the recorded kinds read");
        assert_eq!(
            format!("{:?}", got.expect("the kinds")),
            format!("{want:?}")
        );
        keys
    }

    #[test]
    fn the_kinds_read_replays_its_recorded_exchange() {
        assert_eq!(replay_kinds().len(), 1);
    }

    /// The changes of `states` (`PullsList`, oldest created first, no
    /// head, mark or cursor) at the recorded project: `recorded`, whole.
    fn replay_changes(states: world::ChangeStates, recorded: &str) -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({
                "states": pull_states(states),
                "order": "CREATED_AT",
                "direction": "ASC",
            }),
            || CodeHost::default().changes(change_filter(states), 100),
        );
        let want =
            crate::reads_graphql::changes(&recording(recorded)).expect("the recorded changes read");
        assert_eq!(
            format!("{:?}", got.expect("the changes")),
            format!("{want:?}")
        );
        keys
    }

    #[test]
    fn the_changes_reads_replay_their_recorded_exchanges() {
        let all = replay_changes(
            world::ChangeStates::All,
            "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
        );
        let open = replay_changes(
            world::ChangeStates::Open,
            "code-host/widget/changes-OPEN.json",
        );
        assert_eq!((all.len(), open.len()), (1, 1));
    }

    /// Every replayed law, run once.
    fn replay_every_law() -> Keys {
        let mut keys = Vec::new();
        keys.extend(replay_tags());
        keys.extend(replay_branch());
        keys.extend(replay_history());
        keys.extend(replay_list());
        keys.extend(replay_kinds());
        keys.extend(replay_changes(
            world::ChangeStates::All,
            "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
        ));
        keys.extend(replay_changes(
            world::ChangeStates::Open,
            "code-host/widget/changes-OPEN.json",
        ));
        keys.extend(replay_changes_by_me());
        keys.extend(replay_changes_by_account());
        keys.extend(replay_changes_closing());
        keys.extend(replay_changes_merged_since());
        keys.extend(replay_changes_updated_since());
        keys.extend(replay_filtered_more_pages());
        keys.extend(replay_board_files());
        keys.extend(replay_board_siblings());
        keys.extend(replay_board_more_pages());
        keys.extend(replay_ticket());
        keys
    }

    /// Every graphql exchange of `tests/replay/exchanges.json` is asked
    /// by at least one replayed law, and no replayed law asks a graphql
    /// request no exchange holds (the recorded host fails the law on a
    /// miss): the recordings and the laws are one list.
    #[test]
    fn every_graphql_exchange_is_asked_by_a_replayed_law() {
        let asked = replay_every_law();
        let listed: Vec<(String, String, serde_json::Value)> = exchanges()
            .into_iter()
            .filter_map(|x| {
                let body = x.graphql?.body;
                Some((x.owner, x.repo, body))
            })
            .collect();
        let unasked: Vec<&(String, String, serde_json::Value)> =
            listed.iter().filter(|x| !asked.contains(x)).collect();
        assert!(unasked.is_empty(), "exchanges no law asks: {unasked:?}");
        assert!(asked.iter().all(|x| listed.contains(x)));
    }

    /// Every row of the plugin's own law requests in
    /// `tests/replay/NOT_SERVED.md` is asked by a law, and every request
    /// those laws ask is a row: the rows and the laws are one list. A
    /// graphql request of any other unit law is held where it is asked:
    /// the recorded host fails it on a request no exchange and no row
    /// holds, and the fake host fails a composed answer outside
    /// [`COMPOSING_LAWS`].
    #[test]
    fn every_law_request_no_recording_answers_is_a_row_and_asked() {
        let mut asked = replay_changes_by_number();
        asked.extend(replay_time_filtered());
        let rows = super::recorded_transport::not_served_requests();
        assert!(!rows.is_empty(), "no row of the laws' requests");
        let unasked: Vec<_> = rows.iter().filter(|x| !asked.contains(x)).collect();
        assert!(unasked.is_empty(), "rows no law asks: {unasked:?}");
        let unrowed: Vec<_> = asked.iter().filter(|x| !rows.contains(x)).collect();
        assert!(unrowed.is_empty(), "asked with no row: {unrowed:?}");
    }

    // The reads the component filters itself, and the board's files and
    // siblings, each through its handle with its recorded exchange.

    /// The numbers of a whole list of changes, in order.
    fn numbers_of(changes: &[wit_site::ChangeDigest]) -> Vec<&str> {
        changes.iter().map(|change| change.no.as_str()).collect()
    }

    /// The pulls list's words the host fills for `states`, in the order
    /// the filter asks: created oldest first, or updated newest first
    /// where a merge or an update time is named.
    fn pulls_words(states: world::ChangeStates, updated: bool) -> serde_json::Value {
        let (order, direction) = if updated {
            ("UPDATED_AT", "DESC")
        } else {
            ("CREATED_AT", "ASC")
        };
        serde_json::json!({
            "states": pull_states(states),
            "order": order,
            "direction": direction,
        })
    }

    /// 2026-01-03T00:00:00Z.
    const JAN_3: i64 = 1_767_398_400;
    /// 2026-01-05T00:00:00Z.
    const JAN_5: i64 = 1_767_571_200;

    /// A filtered changes read at `owner`/`repo` with the host filling
    /// `words`: what the handle answered beside the requests asked.
    fn replay_filtered(
        owner: &str,
        repo: &str,
        words: serde_json::Value,
        filter: wit_site::ChangeFilter,
    ) -> (Result<wit_site::WholeChangeDigest, wit_site::Outcome>, Keys) {
        replayed(owner, repo, words, || {
            CodeHost::default().changes(filter, 100)
        })
    }

    /// The handle's own changes (`PullsListViewer`): those whose author
    /// is the account asking, every state, from the recorded list beside
    /// its viewer.
    fn replay_changes_by_me() -> Keys {
        let filter = wit_site::ChangeFilter {
            author: Some(world::Author::Me),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(
            numbers_of(&got.expect("the changes")),
            ["19", "20", "21", "23"]
        );
        keys
    }

    /// The changes of another account (`PullsList`, filtered here on the
    /// author's id the list selects).
    fn replay_changes_by_account() -> Keys {
        let filter = wit_site::ChangeFilter {
            author: Some(world::Author::Account("102".to_string())),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), ["22"]);
        keys
    }

    /// The changes that close blueprint 7 of this project (`PullsList`,
    /// filtered here on the closing references the list selects).
    fn replay_changes_closing() -> Keys {
        let filter = wit_site::ChangeFilter {
            closing: vec!["7".to_string()],
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), ["19", "20"]);
        keys
    }

    /// The changes merged since 3 January (`PullsList`, updated newest
    /// first, filtered here on the merge time the list selects).
    fn replay_changes_merged_since() -> Keys {
        let filter = wit_site::ChangeFilter {
            merged_since: Some(JAN_3),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, true);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), ["21"]);
        keys
    }

    /// The open changes updated since 5 January (`PullsList`, updated
    /// newest first, filtered here on the update time the list selects),
    /// in the order of their numbers.
    fn replay_changes_updated_since() -> Keys {
        let filter = wit_site::ChangeFilter {
            updated_since: Some(JAN_5),
            ..change_filter(world::ChangeStates::Open)
        };
        let words = pulls_words(world::ChangeStates::Open, true);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(
            numbers_of(&got.expect("the changes")),
            ["23", "24", "25", "26"]
        );
        keys
    }

    #[test]
    fn the_changes_the_component_filters_replay_their_recorded_exchanges() {
        assert_eq!(replay_changes_by_me().len(), 1);
        assert_eq!(replay_changes_by_account().len(), 1);
        assert_eq!(replay_changes_closing().len(), 1);
        assert_eq!(replay_changes_merged_since().len(), 1);
        assert_eq!(replay_changes_updated_since().len(), 1);
    }

    /// Whether an answer is the ports' `Refused(Unsupported)`.
    fn unsupported<V>(answer: &Result<V, wit_site::Outcome>) -> bool {
        matches!(
            answer,
            Err(wit_site::Outcome::Refused(
                crate::bindings::tehas::adapter::outcome::Refusal::Unsupported
            ))
        )
    }

    /// A read the component filters itself fails closed on a page that
    /// says more follows: it asks once and refuses, never a part of the
    /// list filtered. Recorded: the handle's own changes of a project of
    /// a hundred and one (`PullsListViewer`), and another account's and
    /// a blueprint's closers on a list of two pages (`PullsList`).
    fn replay_filtered_more_pages() -> Keys {
        let mut keys = Vec::new();
        let me = wit_site::ChangeFilter {
            author: Some(world::Author::Me),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, asked) = replay_filtered("acme", "many", words, me);
        assert!(unsupported(&got), "{got:?}");
        assert_eq!(asked.len(), 1);
        keys.extend(asked);
        let account = wit_site::ChangeFilter {
            author: Some(world::Author::Account("101".to_string())),
            ..change_filter(world::ChangeStates::Open)
        };
        let closing = wit_site::ChangeFilter {
            closing: vec!["7".to_string()],
            ..change_filter(world::ChangeStates::Open)
        };
        for filter in [account, closing] {
            let words = pulls_words(world::ChangeStates::Open, false);
            let (got, asked) = replay_filtered("acme", "twice", words, filter);
            assert!(unsupported(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            keys.extend(asked);
        }
        keys
    }

    #[test]
    fn a_filtered_changes_read_refuses_a_page_that_says_more_follow() {
        assert_eq!(replay_filtered_more_pages().len(), 3);
    }

    /// A merge or an update time asks the list updated newest first
    /// (`PullsList`, `UPDATED_AT` `DESC`): at acme/twice, the project of
    /// a list of two pages, no recording of that order exists (its one
    /// recording is of the list created oldest first), so each request is
    /// a row of `tests/replay/NOT_SERVED.md` and answers as the site not
    /// reached, never a part of the list. The refusal of a page that says
    /// more follows is the one check an author and closing blueprints
    /// replay above (`replay_filtered_more_pages`).
    fn replay_time_filtered() -> Keys {
        let mut keys = Vec::new();
        for (states, filter) in [
            (
                world::ChangeStates::All,
                wit_site::ChangeFilter {
                    merged_since: Some(JAN_3),
                    ..change_filter(world::ChangeStates::All)
                },
            ),
            (
                world::ChangeStates::Open,
                wit_site::ChangeFilter {
                    updated_since: Some(JAN_5),
                    ..change_filter(world::ChangeStates::Open)
                },
            ),
        ] {
            let words = pulls_words(states, true);
            let (got, asked) = replayed_not_served("acme", "twice", words, || {
                CodeHost::default().changes(filter, 100)
            });
            assert!(not_reached(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            keys.extend(asked);
        }
        keys
    }

    #[test]
    fn a_time_filtered_changes_read_asks_the_list_updated_newest_first() {
        assert_eq!(replay_time_filtered().len(), 2);
    }

    /// Whether an answer is the ports' `Unavailable` of a request never
    /// sent: the site not reached.
    fn not_reached<V: std::fmt::Debug>(answer: &Result<V, wit_site::Outcome>) -> bool {
        matches!(
            answer,
            Err(wit_site::Outcome::Unavailable(unavailable))
                if unavailable.sent == crate::bindings::tehas::adapter::outcome::Sent::No
        )
    }

    /// The words the host fills the aliased changes by number with for
    /// `numbers`, as the factory's port fills them: slot k the k-th
    /// number and `true`, every slot past them `0` and `false`.
    fn by_number_words(numbers: &[&str]) -> serde_json::Value {
        let mut words = serde_json::Map::new();
        for k in 0..ALIASES {
            let (n, used) = match numbers.get(k) {
                Some(n) => (*n, "true"),
                None => ("0", "false"),
            };
            words.insert(format!("n{k}"), n.into());
            words.insert(format!("use{k}"), used.into());
        }
        serde_json::Value::Object(words)
    }

    /// The changes by number (`PullsByNumber`, and `PullsByNumberViewer`
    /// beside an author of the handle's own), numbers 21 and 22 at
    /// acme/widget: the numbers recordings name their aliases by number,
    /// not as the document does, so no exchange points at them; each
    /// request is a row of `tests/replay/NOT_SERVED.md` and answers as the
    /// site not reached. More numbers than ten aliases are refused before
    /// any request.
    fn replay_changes_by_number() -> Keys {
        let numbers = |author| wit_site::ChangeFilter {
            numbers: vec!["21".to_string(), "22".to_string()],
            author,
            ..change_filter(world::ChangeStates::All)
        };
        let mut keys = Vec::new();
        for author in [None, Some(world::Author::Me)] {
            let filter = numbers(author);
            let words = by_number_words(&["21", "22"]);
            let (got, asked) = replayed_not_served("acme", "widget", words, || {
                CodeHost::default().changes(filter, 100)
            });
            assert!(not_reached(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            keys.extend(asked);
        }
        let eleven = wit_site::ChangeFilter {
            numbers: (1..=11).map(|n| n.to_string()).collect(),
            ..change_filter(world::ChangeStates::All)
        };
        let (got, asked) = replayed("acme", "widget", serde_json::json!({}), || {
            CodeHost::default().changes(eleven, 100)
        });
        assert!(unsupported(&got), "{got:?}");
        assert!(asked.is_empty());
        keys
    }

    #[test]
    fn the_changes_by_number_ask_their_numbers_of_the_aliased_document() {
        assert_eq!(replay_changes_by_number().len(), 2);
    }

    /// A graphql read a law answers with an answer composed in code fails
    /// the law, unless the law is one of [`COMPOSING_LAWS`].
    #[test]
    #[should_panic(expected = "a graphql request with no exchange and no row of")]
    fn a_graphql_answer_composed_in_any_other_law_fails_it() {
        let tags = recording("releases/fixture/tags.json");
        let _ = through(vec![answered(200, &[], &tags)], || {
            CodeHost::default().tags(50)
        });
    }

    /// The board's ask of `files` and `siblings` over every open change.
    fn changes_ask(files: Option<u32>, siblings: Option<u32>) -> wit_site::ChangeAsk {
        wit_site::ChangeAsk {
            filter: change_filter(world::ChangeStates::Open),
            files,
            closing: false,
            siblings,
            activity: None,
        }
    }

    /// The board's open changes with their files (`BoardPullsFiles`):
    /// each change's first page of files, whole.
    fn replay_board_files() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "three-open",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(Some(10), None), 50),
        );
        let items = got.expect("the open changes");
        let files: Vec<(&str, usize)> = items
            .iter()
            .map(|item| {
                let files = item.files.as_ref().expect("the files asked");
                (item.change.no.as_str(), files.len())
            })
            .collect();
        assert_eq!(files, [("21", 2), ("22", 1), ("24", 0)]);
        assert!(items.iter().all(|item| item.siblings.is_empty()));
        keys
    }

    /// The board's open changes with their siblings (`BoardPulls`): the
    /// other open changes that close a blueprint of this project each
    /// closes, read from the list itself.
    fn replay_board_siblings() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "three-open",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(None, Some(5)), 50),
        );
        let items = got.expect("the open changes");
        let siblings: Vec<(&str, Vec<&str>)> = items
            .iter()
            .map(|item| (item.change.no.as_str(), numbers_of(&item.siblings)))
            .collect();
        assert_eq!(
            siblings,
            [("21", vec!["22"]), ("22", vec!["21"]), ("24", vec![])]
        );
        assert!(items.iter().all(|item| item.files.is_none()));
        keys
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

    /// The siblings fail closed on a page that says more follows: they
    /// are read from the list, and a part of it is no list (recorded: a
    /// project of a hundred and one open changes). A change whose files
    /// run to a second page is refused, its page's cursor no word the
    /// host fills; one whose files pass the ask's bound is cut.
    fn replay_board_more_pages() -> Keys {
        let mut keys = Vec::new();
        let (got, asked) = replayed(
            "acme",
            "two-pages",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(None, Some(5)), 200),
        );
        assert!(unsupported(&got), "{got:?}");
        assert_eq!(asked.len(), 1);
        keys.extend(asked);
        let (got, asked) = replayed(
            "acme",
            "files-paged",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(Some(200), None), 50),
        );
        assert!(unsupported(&got), "{got:?}");
        keys.extend(asked);
        let (got, asked) = replayed(
            "acme",
            "files-paged",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(Some(50), None), 50),
        );
        assert!(
            matches!(
                got,
                Err(wit_site::Outcome::Unread(
                    crate::bindings::tehas::adapter::outcome::Unread::Cut
                ))
            ),
            "{got:?}"
        );
        keys.extend(asked);
        keys
    }

    #[test]
    fn the_boards_siblings_and_files_refuse_a_page_they_cannot_read_on() {
        assert_eq!(replay_board_more_pages().len(), 3);
    }

    /// Whether `ask` answers the ports' `Refused(Unsupported)` before any
    /// request.
    fn refused_unasked<V>(ask: impl FnOnce() -> Result<V, wit_site::Outcome>) -> bool {
        let (got, asked) = through(Vec::new(), ask);
        unsupported(&got) && asked.is_empty()
    }

    /// Every filter and ask a served read refuses, `Refused(Unsupported)`,
    /// is a row of `tests/replay/NOT_SERVED.md` with its issue,
    /// tehas-app/tehas-plugin-github#57, and every such row names one of
    /// them. Each refused before any request is asked here; each refused
    /// on what a page answers is held by the law named beside it.
    #[test]
    fn every_filter_or_ask_a_served_read_refuses_is_a_row() {
        use crate::bindings::tehas::adapter::outcome::State;
        let epic = || wit_site::Mark::Epic;
        let running = || wit_site::Mark::State(State::Running);
        let all = || change_filter(world::ChangeStates::All);
        let open = || change_filter(world::ChangeStates::Open);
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
        let one = || filter_of(None, vec![epic()], Vec::new(), None, None);
        let two = || filter_of(None, vec![epic(), running()], Vec::new(), None, None);
        let key = || wit_site::TicketKey::Key("ABC-1".to_string());
        let before: Vec<(&str, bool)> = vec![
            (
                "tickets.ticket with a window of history",
                refused_unasked(|| {
                    Tickets::default().ticket(
                        wit_site::TicketKey::Number("7".to_string()),
                        wit_site::Depth::All,
                        None,
                    )
                }),
            ),
            (
                "code_host.changes carrying more than one mark",
                refused_unasked(|| {
                    CodeHost::default().changes(
                        wit_site::ChangeFilter {
                            carrying: vec![epic(), running()],
                            ..all()
                        },
                        100,
                    )
                }),
            ),
            (
                "code_host.changes with more than ten numbers",
                refused_unasked(|| {
                    CodeHost::default().changes(
                        wit_site::ChangeFilter {
                            numbers: (1..=11).map(|n| n.to_string()).collect(),
                            ..all()
                        },
                        100,
                    )
                }),
            ),
            (
                "board.open-changes with closing blueprints",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            closing: true,
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with activity",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            activity: Some(wit_site::Window::Whole(50)),
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with a filter past the states and the head",
                [
                    wit_site::ChangeFilter {
                        bodies: true,
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        carrying: vec![epic()],
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        author: Some(world::Author::Me),
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        closing: vec!["7".to_string()],
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        merged_since: Some(JAN_3),
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        updated_since: Some(JAN_5),
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        numbers: vec!["21".to_string()],
                        ..open()
                    },
                ]
                .into_iter()
                .all(|filter| {
                    refused_unasked(|| {
                        Board::default().open_changes(
                            wit_site::ChangeAsk {
                                filter,
                                ..changes_ask(None, None)
                            },
                            50,
                        )
                    })
                }),
            ),
            (
                "board.open-changes with siblings of any list but every open change",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: all(),
                            ..changes_ask(None, Some(5))
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-work with a mark, a kind or a target",
                [one(), any_of(), kind(), target()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Board::default().open_work(board_ask(filter), 50))),
            ),
            (
                "board.open-work with notes, a history, a history by kind, the closing changes or a control ticket",
                [
                    wit_site::BoardAsk {
                        depth: world::Depth::All,
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history: Some(wit_site::Window::Whole(100)),
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history_by_kind: vec![(
                            wit_site::HappenedKind::Marked,
                            wit_site::Window::Whole(50),
                        )],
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
                ]
                .into_iter()
                .all(|ask| refused_unasked(|| Board::default().open_work(ask, 50))),
            ),
            (
                "board.work-item with notes, a history, a history by kind, the closing changes or a control ticket, and by a key that is no number",
                [
                    wit_site::BoardAsk {
                        depth: world::Depth::All,
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history: Some(wit_site::Window::Whole(100)),
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history_by_kind: vec![(
                            wit_site::HappenedKind::Marked,
                            wit_site::Window::Whole(50),
                        )],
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
                ]
                .into_iter()
                .all(|ask| {
                    refused_unasked(|| {
                        Board::default().work_item(
                            wit_site::TicketKey::Number("7".to_string()),
                            ask,
                        )
                    })
                })
                    && refused_unasked(|| {
                        Board::default().work_item(key(), board_ask(any_filter()))
                    }),
            ),
            (
                "tickets.list with any of several marks, a kind or more than one mark",
                [any_of(), kind(), two()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Tickets::default().list(filter, 50))),
            ),
            (
                "tickets.recent with any of several marks, a kind or a target",
                [any_of(), kind(), target()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Tickets::default().recent(filter, 10))),
            ),
            (
                "tickets.count with any of several marks, a kind or a target",
                [any_of(), kind(), target()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Tickets::default().count(filter))),
            ),
            (
                "tickets.closed-since with a mark, a kind or a target",
                [one(), any_of(), kind(), target()].into_iter().all(|filter| {
                    refused_unasked(|| Tickets::default().closed_since(filter, 0, 50))
                }),
            ),
            (
                "tickets.history with an `only` of a kind no item type gives, or of no kind",
                [
                    vec![wit_site::HappenedKind::Priority],
                    vec![wit_site::HappenedKind::Unknown],
                    Vec::new(),
                ]
                .into_iter()
                .all(|only| {
                    refused_unasked(|| {
                        Tickets::default().history(
                            wit_site::TicketKey::Number("7".to_string()),
                            wit_site::Window::Whole(100),
                            Some(only),
                        )
                    })
                }),
            ),
            (
                "tickets.history, tickets.blockers, tickets.parts, tickets.several and tickets.several-with-closers by a key that is no number",
                refused_unasked(|| {
                    Tickets::default().history(key(), wit_site::Window::Whole(100), None)
                }) && refused_unasked(|| Tickets::default().blockers(key()))
                    && refused_unasked(|| Tickets::default().parts(key()))
                    && Tickets::default()
                        .several(vec![key()])
                        .iter()
                        .all(|(_, answer)| unsupported(answer))
                    && Tickets::default()
                        .several_with_closers(vec![key()])
                        .iter()
                        .all(|(_, answer)| unsupported(answer)),
            ),
        ];
        // Refused on what a page answers; each held by the law named.
        let on_a_page = [
            // a_filtered_changes_read_refuses_a_page_that_says_more_follow
            "code_host.changes with an author, closing blueprints, a merge time or an update time, on a page that says more follows",
            // the_boards_siblings_and_files_refuse_a_page_they_cannot_read_on
            "board.open-changes with siblings, on a page that says more follows",
            "board.open-changes with files that run to a second page",
            // a_search_hit_with_a_parent_is_refused
            "tickets.recent and tickets.search with a hit that names a parent",
            // comments_of_a_touched_page_are_refused_and_of_a_pull_request_not_found
            // and comments_by_id_holds_each_answer_to_the_comment_asked
            // (tests/reads_issue_laws.rs)
            "blueprints.comments, blueprints.blueprint and blueprints.comments-by-id with a comment edited since it was written",
            // a_change_with_an_edited_conversation_comment_is_refused
            // and a_change_with_files_running_to_a_second_page_is_cut
            // (tests/reads_issue_laws.rs)
            "code_host.change with a conversation comment edited since it was written",
            "code_host.change with files that run to a second page",
        ];
        let rows = super::recorded_transport::refused_ask_rows();
        for (subject, refused) in &before {
            assert!(refused, "{subject}: not refused before any request");
        }
        let subjects: Vec<&str> = before.iter().map(|(s, _)| *s).chain(on_a_page).collect();
        for subject in &subjects {
            let row = rows.iter().find(|(s, _)| s == subject);
            assert_eq!(
                row.map(|(_, issue)| issue.as_str()),
                Some("tehas-app/tehas-plugin-github#57"),
                "{subject}: no row of NOT_SERVED.md"
            );
        }
        let unheld: Vec<_> = rows
            .iter()
            .filter(|(s, _)| !subjects.contains(&s.as_str()))
            .collect();
        assert!(unheld.is_empty(), "rows no refusal holds: {unheld:?}");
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

    /// The recorded change numbered `no` of acme/widget's every change.
    fn widget_change(no: &str) -> wit_site::ChangeDigest {
        crate::reads_graphql::changes(&recording(
            "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
        ))
        .expect("the recorded changes read")
        .into_iter()
        .find(|change| change.no == no)
        .expect("the recorded change")
    }

    /// Numbers are taken by value, as they are asked: a number word with
    /// a leading zero passes the mapping's number rule and is asked as
    /// its value, so "021" takes the change 21 the site answers, never
    /// an empty list for a change that was asked and answered.
    #[test]
    fn a_number_word_takes_the_change_of_its_value() {
        let numbers = |words: &[&str]| wit_site::ChangeFilter {
            numbers: words.iter().map(|w| w.to_string()).collect(),
            ..change_filter(world::ChangeStates::All)
        };
        let change = widget_change("21");
        assert!(matches!(
            CodeHost::default().asked_number("code_host", Some("021")),
            Ok(21)
        ));
        assert!(change_taken(&numbers(&["021"]), None, &change));
        assert!(change_taken(&numbers(&["21"]), None, &change));
        assert!(!change_taken(&numbers(&["22", "0210"]), None, &change));
    }

    /// The operation a request names: the bytes the adapter hands the
    /// `http` import, `{"operation": <name>, "variables": {}}`.
    fn operation_of(request: &Outbound) -> String {
        let body: serde_json::Value =
            serde_json::from_slice(request.body.as_deref().expect("a graphql body"))
                .expect("the adapter's body is JSON");
        assert_eq!(body["variables"], serde_json::json!({}));
        body["operation"]
            .as_str()
            .expect("an operation")
            .to_string()
    }

    /// The node of a numbers recording of acme/widget under its alias
    /// (the recordings name each alias by its number, `n21`).
    fn numbers_node(recorded: &str, alias: &str) -> serde_json::Value {
        let answer: serde_json::Value =
            serde_json::from_slice(&recording(recorded)).expect("the recording is JSON");
        answer["data"]["repository"][alias].clone()
    }

    /// The recorded node of change `no` of acme/widget, 21 or 22.
    fn number_node(no: u64) -> serde_json::Value {
        numbers_node("code-host/widget/numbers-21-22.json", &format!("n{no}"))
    }

    /// An answer of the changes by number in the document's own alias
    /// shape: `viewer` where given, the repository's id and each slot
    /// `sK` given, every other alias left out as the site leaves out an
    /// alias not asked, and `errors` where given.
    fn by_number_answer(
        viewer: Option<serde_json::Value>,
        slots: &[(usize, serde_json::Value)],
        errors: Option<serde_json::Value>,
    ) -> Vec<u8> {
        let mut repository = serde_json::Map::new();
        repository.insert("databaseId".to_string(), 7001.into());
        for (k, node) in slots {
            repository.insert(format!("s{k}"), node.clone());
        }
        let mut data = serde_json::Map::new();
        if let Some(viewer) = viewer {
            data.insert("viewer".to_string(), viewer);
        }
        data.insert("repository".to_string(), repository.into());
        let mut answer = serde_json::json!({ "data": data });
        if let Some(errors) = errors {
            answer["errors"] = errors;
        }
        serde_json::to_vec(&answer).expect("the answer is JSON")
    }

    /// The changes of `numbers` (of the handle's own author where `me`)
    /// answered by `body`: what the handle answered beside the one
    /// operation it asked.
    fn by_number_read(
        numbers: &[&str],
        me: bool,
        body: &[u8],
    ) -> (
        Result<wit_site::WholeChangeDigest, wit_site::Outcome>,
        String,
    ) {
        let filter = wit_site::ChangeFilter {
            numbers: numbers.iter().map(|n| n.to_string()).collect(),
            author: me.then_some(world::Author::Me),
            ..change_filter(world::ChangeStates::All)
        };
        let (got, asked) = through(vec![answered(200, &[], body)], || {
            CodeHost::default().changes(filter, 100)
        });
        assert_eq!(asked.len(), 1, "{numbers:?}");
        (got, operation_of(&asked[0]))
    }

    /// The changes by number read their answer whole, each slot held to
    /// the number asked in it (`PullsByNumber`, `PullsByNumberViewer`).
    /// The request is the host's fill, as the factory's host fills it:
    /// alias k the k-th number beside `usek` true, every alias past them
    /// `0` beside false; the answer, in the document's alias shape, leaves
    /// out each alias not asked. The factory's host checks the request it
    /// sends and never the numbers an answer holds, so this law is the
    /// one check of them: a slot naming another number than the one asked
    /// is `Unread(Inconsistent)`, a slot of a number not asked is
    /// `Unread(Malformed)`, and an author of the handle's own with no
    /// account id answered is `Unread(Malformed)`. A number the site
    /// holds not, a null its NOT_FOUND error scoped to that alias vouches
    /// for, is no change taken; any other error fails the read.
    #[test]
    fn the_changes_by_number_hold_each_slot_to_the_number_asked() {
        let filled = super::recorded_transport::host_body(
            "acme",
            "widget",
            "PullsByNumber",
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
        let both = by_number_answer(None, &[(0, number_node(21)), (1, number_node(22))], None);
        let (got, operation) = by_number_read(&["21", "22"], false, &both);
        assert_eq!(operation, "PullsByNumber");
        assert_eq!(numbers_of(&got.expect("the changes")), ["21", "22"]);
        let one = by_number_answer(None, &[(0, number_node(21))], None);
        let (got, _) = by_number_read(&["021"], false, &one);
        assert_eq!(numbers_of(&got.expect("the change")), ["21"]);
        let other = by_number_answer(None, &[(0, number_node(22))], None);
        let (got, _) = by_number_read(&["21"], false, &other);
        let got = got.expect_err("a node of another number");
        assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
        let (got, _) = by_number_read(&["21"], false, &both);
        let got = got.expect_err("a slot of a number not asked");
        assert!(unread_as(&got, Unread::Malformed), "{got:?}");
        let viewer = |id: serde_json::Value| Some(serde_json::json!({ "databaseId": id }));
        let mine = by_number_answer(
            viewer(900.into()),
            &[(0, number_node(21)), (1, number_node(22))],
            None,
        );
        let (got, operation) = by_number_read(&["21", "22"], true, &mine);
        assert_eq!(operation, "PullsByNumberViewer");
        assert_eq!(numbers_of(&got.expect("the handle's own")), ["21"]);
        for unnamed in [
            by_number_answer(None, &[(0, number_node(21))], None),
            by_number_answer(
                viewer(serde_json::Value::Null),
                &[(0, number_node(21))],
                None,
            ),
        ] {
            let (got, _) = by_number_read(&["21"], true, &unnamed);
            let got = got.expect_err("no account asking");
            assert!(unread_as(&got, Unread::Malformed), "{got:?}");
        }
        let recorded: serde_json::Value =
            serde_json::from_slice(&recording("code-host/widget/numbers-21-99.answer.json"))
                .expect("the recording is JSON");
        let mut vouched = recorded["errors"].clone();
        vouched[0]["path"] = serde_json::json!(["repository", "s1"]);
        assert_eq!(vouched[0]["type"], "NOT_FOUND");
        let gone = [(0, number_node(21)), (1, serde_json::Value::Null)];
        let missing = by_number_answer(None, &gone, Some(vouched.clone()));
        let (got, _) = by_number_read(&["21", "99"], false, &missing);
        assert_eq!(numbers_of(&got.expect("no change for 99")), ["21"]);
        let missing = by_number_answer(viewer(900.into()), &gone, Some(vouched.clone()));
        let (got, _) = by_number_read(&["21", "99"], true, &missing);
        assert_eq!(numbers_of(&got.expect("no change for 99")), ["21"]);
        let mut other = vouched.clone();
        other[0]["type"] = "FORBIDDEN".into();
        let present = [(0, number_node(21)), (1, number_node(22))];
        for unvouched in [
            by_number_answer(None, &gone, Some(other)),
            by_number_answer(None, &present, Some(vouched)),
        ] {
            let (got, _) = by_number_read(&["21", "22"], false, &unvouched);
            let got = got.expect_err("an error no null of its path vouches for");
            assert!(unread_as(&got, Unread::Malformed), "{got:?}");
        }
    }

    /// A recording's answer as JSON, to compose an answer from.
    fn recorded_json(name: &str) -> serde_json::Value {
        serde_json::from_slice(&recording(name)).expect("the recording is JSON")
    }

    /// The board's open changes of three-open with change 21 closed: a
    /// node of another state than the open changes asked.
    fn three_open_one_closed() -> Vec<u8> {
        let mut answer = recorded_json("board/three-open/pulls-first.json");
        let node = &mut answer["data"]["repository"]["pullRequests"]["nodes"][0];
        assert_eq!(node["number"], 21);
        node["state"] = "CLOSED".into();
        node["closedAt"] = "2026-01-10T09:00:00Z".into();
        serde_json::to_vec(&answer).expect("the answer is JSON")
    }

    /// The reads that hand back a list of changes as the site gave it
    /// hold each change to what was asked: GitHub was asked those states
    /// and that head, so an answer naming a change of another state or
    /// another head is `Unread(Inconsistent)`, never a change answered as
    /// one asked. Each path: the changes read the site filters
    /// (`PullsList`), the board's open changes (`BoardPulls`), with their
    /// files (`BoardPullsFiles`) and with their siblings (`BoardPulls`
    /// read whole). Siblings are read beside every open change alone, so
    /// no head is asked there; its case is a change of another state.
    #[test]
    fn a_change_of_another_state_or_head_than_asked_is_inconsistent() {
        let elsewhere = || Some("no-such-branch".to_string());
        let open = || change_filter(world::ChangeStates::Open);
        let closed = || change_filter(world::ChangeStates::Closed);
        let inconsistent =
            |got: Result<Vec<String>, wit_site::Outcome>, asked: usize, what: &str| {
                assert_eq!(asked, 1, "{what}");
                let got = got.expect_err(what);
                assert!(unread_as(&got, Unread::Inconsistent), "{what}: {got:?}");
            };
        let widget = recording("code-host/widget/changes-OPEN.json");
        for (what, filter) in [
            ("changes of another state", closed()),
            (
                "changes of another head",
                wit_site::ChangeFilter {
                    head: elsewhere(),
                    ..open()
                },
            ),
        ] {
            let (got, asked) = through(vec![answered(200, &[], &widget)], || {
                CodeHost::default().changes(filter, 100)
            });
            let got = got.map(|c| numbers_of(&c).iter().map(|n| n.to_string()).collect());
            inconsistent(got, asked.len(), what);
        }
        let three = recording("board/three-open/pulls-first.json");
        for (files, path) in [
            (None, "open changes"),
            (Some(10), "open changes with files"),
        ] {
            for (what, filter) in [
                ("of another state", closed()),
                (
                    "of another head",
                    wit_site::ChangeFilter {
                        head: elsewhere(),
                        ..open()
                    },
                ),
            ] {
                let ask = wit_site::ChangeAsk {
                    filter,
                    ..changes_ask(files, None)
                };
                let (got, asked) = through(vec![answered(200, &[], &three)], || {
                    Board::default().open_changes(ask, 50)
                });
                let got = got.map(|items| items.into_iter().map(|i| i.change.no).collect());
                inconsistent(got, asked.len(), &format!("{path} {what}"));
            }
        }
        let closed_one = three_open_one_closed();
        let (got, asked) = through(vec![answered(200, &[], &closed_one)], || {
            Board::default().open_changes(changes_ask(None, Some(5)), 50)
        });
        let got = got.map(|items| items.into_iter().map(|i| i.change.no).collect());
        inconsistent(
            got,
            asked.len(),
            "open changes with siblings of another state",
        );
    }

    /// A recorded answer with the repository's id taken out, or null.
    fn without_project_id(name: &str, null: bool) -> Vec<u8> {
        let mut answer = recorded_json(name);
        drop_project_id(&mut answer, null);
        serde_json::to_vec(&answer).expect("the answer is JSON")
    }

    /// Takes the repository's id out of an answer, or sets it null.
    fn drop_project_id(answer: &mut serde_json::Value, null: bool) {
        let repository = answer["data"]["repository"]
            .as_object_mut()
            .expect("a repository");
        assert!(repository.contains_key("databaseId"));
        if null {
            repository.insert("databaseId".to_string(), serde_json::Value::Null);
        } else {
            repository.remove("databaseId");
        }
    }

    /// Every document of the changes and the board's open changes selects
    /// the repository's id, and a change reads which project each
    /// blueprint it closes is of by it: an answer without it, or with it
    /// null, cannot say which closing references are of this project, so
    /// it does not parse as its document, `Unread(Malformed)`, never a
    /// list that reads every closing reference as elsewhere. Each path:
    /// the closing blueprints filtered here (`PullsList`), the board's
    /// siblings (`BoardPulls`), the changes by number (`PullsByNumber`),
    /// and the lists the site filters (`PullsList`, `BoardPulls`,
    /// `BoardPullsFiles`).
    #[test]
    fn a_changes_answer_without_its_project_id_is_malformed() {
        let widget = "code-host/widget/changes-OPEN_CLOSED_MERGED.json";
        let three = "board/three-open/pulls-first.json";
        let all = || change_filter(world::ChangeStates::All);
        for null in [false, true] {
            let mut got: Vec<(&str, Result<usize, wit_site::Outcome>, usize)> = Vec::new();
            let closing = wit_site::ChangeFilter {
                closing: vec!["7".to_string()],
                ..all()
            };
            let (read, asked) = through(
                vec![answered(200, &[], &without_project_id(widget, null))],
                || CodeHost::default().changes(closing, 100),
            );
            got.push(("closing", read.map(|c| c.len()), asked.len()));
            let (read, asked) = through(
                vec![answered(200, &[], &without_project_id(widget, null))],
                || CodeHost::default().changes(all(), 100),
            );
            got.push(("changes", read.map(|c| c.len()), asked.len()));
            for (files, siblings, what) in [
                (None, Some(5), "siblings"),
                (Some(10), None, "files"),
                (None, None, "open changes"),
            ] {
                let (read, asked) = through(
                    vec![answered(200, &[], &without_project_id(three, null))],
                    || Board::default().open_changes(changes_ask(files, siblings), 50),
                );
                got.push((what, read.map(|c| c.len()), asked.len()));
            }
            let mut answer: serde_json::Value =
                serde_json::from_slice(&by_number_answer(None, &[(0, number_node(21))], None))
                    .expect("the answer is JSON");
            drop_project_id(&mut answer, null);
            let body = serde_json::to_vec(&answer).expect("the answer is JSON");
            let (read, _) = by_number_read(&["21"], false, &body);
            got.push(("numbers", read.map(|c| c.len()), 1));
            for (what, read, asked) in got {
                assert_eq!(asked, 1, "{what}");
                let read = read.expect_err(what);
                assert!(
                    unread_as(&read, Unread::Malformed),
                    "{what}, null {null}: {read:?}"
                );
            }
        }
    }

    /// A merge or an update time asks the list updated newest first and
    /// is filtered here, so it is answered from a whole page alone: a
    /// page that says more follows is `Refused(Unsupported)`, asked once,
    /// never a part of the list filtered. No recording of acme/twice in
    /// that order exists (tehas-app/tehas-factory#4606), and the refusal
    /// rests on the page's word alone, not on the order of its nodes, so
    /// the law answers the host's body for the read, `PullsList` with
    /// `UPDATED_AT` `DESC` and the states asked, with the recorded first
    /// page of acme/twice.
    #[test]
    fn a_time_filtered_changes_read_refuses_a_page_that_says_more_follow() {
        let first = recording("code-host/twice/changes-OPEN.json");
        let page: serde_json::Value = serde_json::from_slice(&first).expect("the page is JSON");
        assert_eq!(
            page["data"]["repository"]["pullRequests"]["pageInfo"]["hasNextPage"],
            true
        );
        for (states, filter) in [
            (
                world::ChangeStates::All,
                wit_site::ChangeFilter {
                    merged_since: Some(JAN_3),
                    ..change_filter(world::ChangeStates::All)
                },
            ),
            (
                world::ChangeStates::Open,
                wit_site::ChangeFilter {
                    updated_since: Some(JAN_5),
                    ..change_filter(world::ChangeStates::Open)
                },
            ),
        ] {
            let body = super::recorded_transport::host_body(
                "acme",
                "twice",
                "PullsList",
                &pulls_words(states, true),
            );
            let variables = &body["variables"];
            assert_eq!(variables["order"], "UPDATED_AT");
            assert_eq!(variables["direction"], "DESC");
            assert_eq!(variables["states"], pull_states(states));
            let (got, asked) = through(vec![answered(200, &[], &first)], || {
                CodeHost::default().changes(filter, 100)
            });
            assert!(unsupported(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            assert_eq!(operation_of(&asked[0]), "PullsList");
        }
    }

    /// The served reads of one port, in table order: the shared body of
    /// the law each port's test files hold beside their own list.
    pub(crate) fn served_of(port: &str) -> Vec<(&'static str, &'static str, &'static str)> {
        SERVED_READS
            .iter()
            .filter(|read| read.port == port)
            .map(|read| (read.port, read.method, read.operation))
            .collect()
    }

    // The shared words and the shared body of the write-refusal law, cut
    // into one test per writes port: each port's test file holds its own
    // list of calls and drives them through this body.
    pub(crate) fn by() -> Option<wit_site::Actor> {
        Some(wit_site::Actor::Given("someone".to_string()))
    }

    pub(crate) fn key() -> wit_site::TicketKey {
        wit_site::TicketKey::Number("7".to_string())
    }

    pub(crate) fn mark() -> wit_site::Mark {
        wit_site::Mark::Project("needs-work".to_string())
    }

    pub(crate) fn text() -> world::Body {
        world::Body::Text("text".to_string())
    }

    pub(crate) fn edit() -> wit_site::MarkerEdit {
        wit_site::MarkerEdit {
            set: Vec::new(),
            drop: Vec::new(),
        }
    }

    pub(crate) fn sum() -> wit_site::Sum {
        wit_site::Sum {
            sha256: "0".repeat(64),
            len: "1".to_string(),
        }
    }

    pub(crate) fn change() -> wit_site::NewChange {
        wit_site::NewChange {
            head: "topic".to_string(),
            base: "main".to_string(),
            title: "title".to_string(),
            body: text(),
            draft: false,
            closes: vec!["3".to_string()],
        }
    }

    pub(crate) fn commit() -> String {
        "a".repeat(40)
    }

    pub(crate) fn created() -> Result<Answer, Error> {
        Ok(Answer {
            status: 201,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        })
    }

    pub(crate) type Asks<H> = Box<dyn Fn(&H) -> Option<wit_site::Outcome>>;
    pub(crate) type RefusedCall<H> = (&'static str, Asks<H>);

    pub(crate) fn held<H, V>(
        f: impl Fn(&H) -> Result<V, wit_site::Outcome> + 'static,
    ) -> Asks<H> {
        Box::new(move |h| f(h).err())
    }

    pub(crate) fn law<H: Writes>(
        handle: &H,
        calls: Vec<RefusedCall<H>>,
        take: impl Fn(&H) -> Vec<wit_site::Report>,
        created: impl Fn() -> Result<Answer, Error>,
    ) {
        for (name, call) in &calls {
            let (got, asked) = through(vec![created()], || call(handle));
            let got = got.expect("an answer that is refused");
            refused(&got);
            assert!(asked.is_empty(), "{name} asked the host: {asked:?}");
        }
        let rows = take(handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        // A write resource's row names the port of the realm it writes.
        assert_eq!(rows[0].port, port_word(H::PORT));
        refused(&rows[0].outcome);
        assert_eq!(rows[0].calls as usize, calls.len(), "{rows:?}");
    }
