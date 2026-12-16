    use super::recorded_transport;
    use super::recorded_transport::{answer_of, exchanges, Form, Recorded};
    use super::*;
    use crate::transport::{Answer, Error, Outbound, Rule};
    use wit_site::{GuestBoard, GuestCodeHost, GuestTickets};

    mod blueprint_writes;
    mod blueprints;
    mod board;
    mod code_host;
    mod code_host_writes;
    mod handle;
    mod identity;
    mod ticket_writes;
    mod tickets;

    /// The fake host of one thread's law: the requests it was asked, and
    /// the replies it gives in turn, the last one again for every ask
    /// past them.
    type Faked = (Vec<Outbound>, Vec<Result<Answer, Error>>);

    thread_local! {
        static FAKED: RefCell<Option<Faked>> = const { RefCell::new(None) };
        static REPLAY: RefCell<Option<Recorded>> = const { RefCell::new(None) };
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

    /// Whether an answer is the ports' unread word `want`.
    fn unread_as(outcome: &wit_site::Outcome, want: Unread) -> bool {
        word(outcome) == word(&crate::bindings::outcome_to_world(Outcome::Unread(want)))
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
    pub(crate) fn word(outcome: &wit_site::Outcome) -> String {
        format!("{outcome:?}")
    }

    /// An answer of one host word, with the headers and body it carries.
    pub(crate) fn answered(
        status: u16,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<Answer, Error> {
        Ok(Answer {
            status,
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            body: body.to_vec(),
        })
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

    /// Whether `ask` answers the ports' `Refused(Unsupported)` before any
    /// request.
    fn refused_unasked<V>(ask: impl FnOnce() -> Result<V, wit_site::Outcome>) -> bool {
        let (got, asked) = through(Vec::new(), ask);
        unsupported(&got) && asked.is_empty()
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
