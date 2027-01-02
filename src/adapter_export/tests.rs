use super::real_table;
use super::recorded_transport;
use super::recorded_transport::{answer_of, exchanges, Form, Recorded};
use super::*;
use crate::transport::{Answer, Error, Outbound, Rule};
use wit_site::{GuestBoard, GuestCodeHost, GuestTickets};

mod blueprint_writes;
mod blueprints;
pub(crate) mod board;
mod code_host;
mod code_host_writes;
mod deltas;
mod editors;
mod handle;
mod identity;
mod marked;
mod runs;
mod texts;
mod ticket_reads;
mod ticket_writes;
mod tickets;
mod unseen;
mod work_items;
mod writers;

/// The fake host of one thread's law: the requests it was asked, and
/// the replies it gives in turn, the last one again for every ask
/// past them.
type Faked = (Vec<Outbound>, Vec<Result<Answer, Error>>);

/// A site of one thread's law, which answers each request by what it
/// asks, whatever the order the asks come in.
type Answering = Box<dyn FnMut(&Outbound) -> Result<Answer, Error>>;

thread_local! {
    static ANSWERING: RefCell<Option<Answering>> = const { RefCell::new(None) };
    static GATE: RefCell<Option<&'static str>> = const { RefCell::new(None) };
    static FAKED: RefCell<Option<Faked>> = const { RefCell::new(None) };
    static REPLAY: RefCell<Option<Recorded>> = const { RefCell::new(None) };
}

/// What the shell answers in a unit law: the thread's recorded host
/// where the law replays the recorded exchanges, else the thread's
/// fake host, or, where the law set neither, the host's refusal of a
/// route it does not hold, so no law ever reaches the world's import.
pub(super) fn faked(request: &Outbound) -> Result<Answer, Error> {
    held_to_the_call(request);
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
        // Behind the gate of a method, a request its entry does not
        // take is refused there, and no reply of the law is used up.
        if GATE.with(|gate| {
            gate.borrow()
                .is_some_and(|method| !let_through(method, request))
        }) {
            return Err(Error::Refused(Rule::Route));
        }
        if let Some(answer) =
            ANSWERING.with(|site| site.borrow_mut().as_mut().map(|answers| answers(request)))
        {
            return answer;
        }
        match replies.len() {
            0 => Err(Error::Refused(Rule::Route)),
            1 => replies[0].clone(),
            _ => replies.remove(0),
        }
    })
}

/// The committed table. The gates of the host look into it at every request
/// of every law, so it is read once.
static TABLE: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(real_table::table);

/// The operations the entry `entry` of the committed `methods` map
/// lists: the routes the host lets a call of that entry send. An entry
/// the map does not hold lists none, and the host lets it send nothing.
fn entry_operations(entry: &str) -> Vec<String> {
    TABLE["methods"][entry]["operations"]
        .as_array()
        .map_or_else(Vec::new, |ops| {
            ops.iter()
                .map(|op| op.as_str().expect("an operation").to_string())
                .collect()
        })
}

/// Whether `request` is a request of the route `operation`: its origin,
/// its method and its path template, and for a persisted read the
/// operation its body names, as the host matches a request to the
/// routes of the call in flight.
fn of_route(request: &Outbound, operation: &str) -> bool {
    let Some(route) = mapping().and_then(|m| m.route(operation)) else {
        return false;
    };
    let named = |body: &[u8]| {
        serde_json::from_slice::<serde_json::Value>(body)
            .ok()
            .and_then(|v| v["operation"].as_str().map(str::to_string))
    };
    route.origin == request.origin
        && route.method.as_deref() == Some(request.method.as_str())
        && route.path.as_deref() == Some(request.path.as_str())
        && (route.kind != routes::Kind::Graphql
            || request.body.as_deref().and_then(named).as_deref() == Some(operation))
}

/// The host's gate over every request of a unit law: a request made
/// in a port call is held to the routes that call's entry lists, as
/// the host holds it, and one outside them fails the law, whatever a
/// fake would have answered. A request no port call stands behind (a
/// law that drives a funnel itself) has no entry to be held to.
fn held_to_the_call(request: &Outbound) {
    let Some(entry) = call_in_flight() else {
        return;
    };
    assert!(
        entry_operations(entry)
            .iter()
            .any(|op| of_route(request, op)),
        "{entry} asks {} {} {} of {}, a route its entry of src/routes.json \
         does not list: the host refuses it",
        request.method,
        request.path,
        request
            .body
            .as_deref()
            .map(String::from_utf8_lossy)
            .unwrap_or_default(),
        request.origin,
    );
}

/// The port word of a realm's trait, `GuestCodeHost` the port
/// `code-host`.
fn port_of_trait(name: &str) -> String {
    let mut port = String::new();
    for c in name.trim_start_matches("Guest").chars() {
        if c.is_ascii_uppercase() && !port.is_empty() {
            port.push('-');
        }
        port.push(c.to_ascii_lowercase());
    }
    port
}

/// Every method entry of the committed `methods` map is opened as its
/// call by its port method, first thing, and by that entry's own name:
/// the call in flight every request is held to stands behind every
/// port method the host gates. A port method no entry names opens no
/// call, and no opening names an entry the map does not hold.
#[test]
fn every_port_method_of_an_entry_opens_its_call_first() {
    let sources = [
        include_str!("blueprint_writes.rs"),
        include_str!("blueprints.rs"),
        include_str!("board.rs"),
        include_str!("code_host.rs"),
        include_str!("code_host_writes.rs"),
        include_str!("identity.rs"),
        include_str!("runs.rs"),
        include_str!("ticket_writes.rs"),
        include_str!("tickets.rs"),
    ];
    let table: serde_json::Value =
        serde_json::from_str(include_str!("../routes.json")).expect("the committed table");
    let entries: BTreeSet<String> = table["methods"]
        .as_object()
        .expect("a methods map")
        .keys()
        .cloned()
        .collect();
    let mut opened: BTreeSet<String> = BTreeSet::new();
    let mut openings = 0;
    for source in sources {
        openings += source.matches("in_call(\"").count();
        let mut port: Option<String> = None;
        let mut lines = source.lines();
        while let Some(line) = lines.next() {
            if let Some(rest) = line.strip_prefix("impl wit_site::") {
                port = rest
                    .split_whitespace()
                    .next()
                    .filter(|name| name.starts_with("Guest"))
                    .map(port_of_trait);
                continue;
            }
            if line == "}" {
                port = None;
                continue;
            }
            let Some(port) = &port else {
                continue;
            };
            let Some(name) = line
                .strip_prefix("    fn ")
                .and_then(|rest| rest.split(['(', '<']).next())
            else {
                continue;
            };
            let entry = format!("{port}.{name}");
            if !entries.contains(&entry) {
                continue;
            }
            let mut signature = line;
            while !(signature.starts_with("    ")
                && !signature.starts_with("     ")
                && signature.ends_with('{'))
            {
                signature = lines.next().expect("the signature ends");
            }
            assert_eq!(
                lines.next().map(str::trim),
                Some(format!("let _call = in_call(\"{entry}\");").as_str()),
                "{entry}: the port method does not open its call first"
            );
            assert!(opened.insert(entry.clone()), "{entry}: opened twice");
        }
    }
    assert_eq!(
        opened, entries,
        "every entry of the methods map is opened by its port method"
    );
    assert_eq!(
        openings,
        opened.len(),
        "a call opened outside its port method"
    );
}

/// The gate of the unit laws is the host's: a request of a route the
/// call's entry lists passes, and one it does not list fails the law.
#[test]
fn the_unit_laws_host_holds_a_request_to_the_call_in_flight() {
    let m = mapping().expect("the committed mapping");
    let count = |filter: &str| {
        routes::request(
            m,
            crate::reads_lists::SEARCH_COUNT,
            &Call {
                arguments: Vec::new(),
                query: Vec::new(),
                variables: vec![("q".to_string(), filter.to_string())],
                body: None,
                trigger: None,
            },
        )
        .expect("the count request")
    };
    let targets = routes::request(
        m,
        crate::reads_lists::TARGETS,
        &Call {
            arguments: Vec::new(),
            query: vec![
                ("per_page".to_string(), "100".to_string()),
                ("state".to_string(), "all".to_string()),
                ("page".to_string(), "1".to_string()),
            ],
            variables: Vec::new(),
            body: None,
            trigger: None,
        },
    )
    .expect("the targets request");
    {
        let _call = in_call("tickets.count");
        held_to_the_call(&count("repo:acme/widget is:issue"));
        held_to_the_call(&targets);
    }
    let refused = std::panic::catch_unwind(|| {
        let _call = in_call("tickets.notes");
        held_to_the_call(&targets);
    });
    assert!(refused.is_err(), "tickets.notes lists no targets route");
    assert_eq!(call_in_flight(), None, "the call closes with its opening");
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
/// them. They hold what an answer says, and the factory host's replay law
/// (tehas-app/tehas-factory#4569) checks the body of each graphql
/// exchange against what its gate sends for the port call the
/// plugin's replay names, and holds the requests alone, never what an
/// answer holds. So the answer side cases need answers composed here
/// until recordings of them land. The list shrinks as they land under
/// tehas-app/tehas-factory#4606.
const COMPOSING_LAWS: &[&str] = &[
    // The items a token may not see: no answer to the documents that ask the
    // summaries is recorded.
    "an_open_one_the_token_may_not_see_is_told_and_a_closed_one_is_not",
    "more_completed_parts_than_there_are_add_none_and_fail_no_read",
    "a_ticket_without_its_count_is_unread",
    "a_list_that_is_not_whole_keeps_its_word",
    "a_list_of_several_pages_is_counted_once_and_whole",
    "a_count_past_every_list_is_cut",
    // A ticket's text and its last edit from one answer, and the marked
    // search over edited texts: no recording of the document exists.
    "a_tickets_text_and_its_last_edit_are_of_one_moment",
    "a_text_question_without_an_answer_fails_the_read",
    "a_ticket_whose_text_has_no_answer_takes_no_other_with_it",
    "the_longest_text_is_given_whole_and_line_ends_move_no_revision",
    "a_ticket_is_marked_by_the_text_of_its_last_edit",
    "a_note_marks_only_where_its_text_is_the_one_of_its_last_edit",
    "a_note_without_the_text_of_its_last_edit_refuses_where_its_editor_could_vouch",
    // The editor of a text and the text from two answers of two moments.
    "a_note_is_never_told_with_the_editor_of_another_text",
    "a_note_edited_between_the_two_questions_is_told_with_its_editor",
    "a_second_asking_without_an_answer_leaves_the_first_one",
    "a_second_asking_keeps_the_reports_of_an_earlier_call",
    "an_edit_without_a_version_to_hold_names_no_editor",
    "a_note_has_the_time_of_the_edit_it_names",
    "a_batch_answers_each_asked_key_once_in_the_order_asked",
    "a_batch_read_of_a_project_the_site_holds_not_fails_not_found",
    "a_change_filter_the_pulls_list_cannot_express_is_refused_before_any_request",
    "a_filter_the_document_cannot_express_is_refused_before_any_request",
    // The filtered walks of `src/reads_lists.rs` answer with composed
    // pages: the kept filter, the page words and the search string.
    "the_filtered_walks_answer_what_the_documents_now_carry",
    // The pages past the first of a whole window: no recording holds one.
    "the_ticket_with_the_whole_window_reads_its_history_to_the_end",
    "the_further_event_pages_of_all_changes_have_one_limit",
    // The walked parts: pages no recording holds, the moved count and
    // the mark that answers twice.
    "the_parts_walk_answers_a_world_beyond_one_page_whole",
    "the_parts_walk_asks_a_moved_count_once_more_and_holds_the_walk_to_its_words",
    "the_queue_walk_halves_on_the_word_the_guard_gives",
    "a_history_answers_the_kinds_asked_and_every_event_for_none",
    "a_history_keeps_its_only_and_refuses_a_kind_no_item_type_gives",
    "a_keyed_read_asks_only_a_number_and_answers_only_that_number",
    "a_keyed_read_holds_the_item_asked_before_the_word_of_its_nodes",
    "a_work_item_answers_history_and_closers_from_the_tickets_own_documents",
    "an_open_changes_ask_the_document_cannot_answer_is_refused_before_any_request",
    "an_open_work_ask_no_reader_vouches_is_refused_before_any_request",
    "an_open_work_ask_the_page_carries_is_answered_from_the_page",
    "an_open_work_filter_of_no_word_is_refused_before_any_request",
    "an_open_work_filter_the_page_narrows_is_answered_from_the_page", // The walked open-work queue: pages no recording holds, the marks
    // the pages answer, the drift re-ask and the shared count.
    "a_count_that_moves_between_pages_is_asked_once_more_and_a_second_move_fails",
    "a_queue_past_the_bound_of_an_unfiltered_ask_is_cut_before_any_item",
    "a_number_named_twice_in_the_walk_is_inconsistent",
    "a_mark_named_twice_in_the_walk_is_inconsistent",
    "the_walk_stops_cut_at_the_eightieth_page",
    // The price of the open work for each caller by the number of its
    // open issues, and of thirty numbers asked in parts of ten.
    "the_open_work_of_every_caller_costs_one_request_for_25_open_issues",
    // The open work by its labels: no answer to its documents is recorded.
    "an_ask_by_marks_costs_a_request_for_25_issues_that_carry_one",
    "an_ask_without_marks_to_take_any_of_sends_what_it_sent",
    "a_smaller_page_keeps_the_labels_and_the_mark",
    "an_issue_of_the_answer_without_a_label_asked_is_left_out",
    "an_ask_of_every_mark_of_the_factory_goes_by_label",
    "thirty_numbers_asked_in_parts_of_ten_cost_three_requests",
    // The errors of the walked page by their paths and the busy
    // ticket's apart walkback under the marks its document gives.
    "an_error_under_one_issue_of_the_page_fails_that_item_alone_and_the_poll_lives",
    "an_error_outside_the_issue_nodes_fails_the_walk_whole",
    "an_error_naming_no_place_the_read_can_name_fails_the_walk_whole",
    "a_busy_ticket_whose_apart_walkback_vouches_the_marks_reads_whole",
    "a_busy_ticket_with_no_room_left_for_its_walkback_is_cut_alone_while_its_page_mates_answer",
    "a_busy_ticket_walked_to_the_end_without_vouches_is_inconsistent_alone",
    "a_busy_history_read_never_asks_the_queue_page_again",
    // The whole ask reads the busy ticket to the end of its document;
    // last windows alone stop the walk at a vouched page that holds
    // each kind's newest.
    "the_whole_ask_of_the_queue_reads_the_busy_ticket_to_its_end",
    "last_windows_stop_the_walk_where_the_marks_vouch_and_their_counts_stand_gathered",
    // The one second across the page edge settles by the contract:
    // the removal outvouches and leaves after the addition, and two
    // of one kind keep the site's order the gathering gives them.
    "a_mark_taken_off_and_put_on_in_one_second_across_the_page_edge_never_vouches",
    "the_one_second_across_the_page_edge_leaves_addition_before_removal",
    "two_events_of_one_kind_in_one_second_across_the_page_edge_keep_the_sites_order",
    "the_apart_history_leaves_carrying_the_number_the_component_holds",
    "a_filtered_ask_walks_the_whole_list_and_answers_the_marks_it_narrows_to",
    "sixty_pages_and_a_moving_count_leave_no_room_for_the_second_walk",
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
    // The walked pulls list: pages no recording of these keys holds,
    // the cursor the walk carries and the keeps across the pages.
    "the_changes_walk_pages_a_busy_project_to_its_end",
    "a_filtered_changes_read_walks_a_page_that_says_more_follow",
    "a_time_filtered_changes_read_walks_to_the_stamp_and_stops",
    "a_changes_page_saying_more_with_no_cursor_is_malformed",
    "a_multi_mark_changes_read_holds_every_mark_across_the_pages",
    // The what read: no recording of the aliased question of items
    // stands here yet, and its answer side cases hold what no
    // recording gives.
    "the_items_read_answers_what_each_number_names",
    "the_items_read_asks_the_items_document_of_the_numbers_in_flight",
    // The notes page asks its edited items their editors of the
    // by-number document: no recording of that exchange stands here
    // yet, and the page's own answer side holds what none gives.
    "the_rest_lists_answer_whole_or_cut_and_never_ask_a_page_of_zero",
    // The edits of one note: the by-number document asked page by page
    // until the comment's database id answers it. No recording of that
    // exchange stands here yet; the walk's answer side holds what no
    // recording gives.
    "note_edits_asks_the_single_comment_read_then_the_document_by_the_number",
    "note_edits_answers_an_empty_history_for_a_comment_never_edited",
    "note_edits_carries_the_cursor_to_the_page_that_answers_the_comment",
    "note_edits_refuses_a_comment_the_pages_do_not_answer",
    "note_edits_cuts_a_history_past_the_hundred_the_document_holds",
    "note_edits_a_page_that_says_more_and_gives_no_mark_is_cut",
    "note_edits_a_failing_read_is_the_answer_and_no_further_page_is_asked",
    "notes_answers_each_edited_item_its_editor_by_one_question_an_item",
    "notes_ask_the_history_of_a_marked_note_with_equal_stamps",
    "notes_leave_a_marked_note_without_an_edit_unedited",
    "notes_strip_markers_of_a_marked_note_with_no_named_editor",
    "find_marked_serves_a_body_marker_whose_body_the_answer_says_never_moved",
    "find_marked_serves_a_body_marker_that_our_own_account_edited",
    "find_marked_serves_a_body_marker_a_maintainer_edited",
    "find_marked_a_body_editor_below_triage_does_not_mark_and_the_notes_are_read_yet",
    "find_marked_serves_a_note_marker_that_our_own_account_edited",
    "find_marked_serves_a_note_marker_a_triage_account_edited",
    "find_marked_leaves_a_note_marker_a_stranger_edited_and_goes_on",
    "find_marked_refuses_the_whole_call_when_an_edited_body_names_no_editor",
    "find_marked_refuses_the_whole_call_when_the_note_pages_end_without_the_answer",
    "find_marked_refuses_the_whole_call_on_a_note_editor_of_no_id",
    "find_marked_refuses_the_whole_call_when_the_standing_question_gives_no_answer",
    "find_marked_asks_one_standing_for_an_account_that_edits_body_and_note",
    "find_marked_counts_a_foreign_bot_that_edited_body_and_note",
    "find_marked_judges_the_edit_without_an_editor_only_on_its_own_note",
    "find_marked_reads_a_custom_role_by_its_old_word",
    "find_marked_refuses_the_whole_call_when_an_edit_or_standing_ask_ends_not_found",
    "find_marked_refuses_the_whole_call_on_a_custom_role_answer_of_another_account",
    "find_marked_vouches_our_note_found_on_the_second_page_of_edits",
    // A note of equal stamps is asked of its history: no recording of a
    // note edited in its own second exists (tehas-app/tehas-plugin-github#320).
    "find_marked_vouches_a_marker_standing_in_one_of_our_notes",
    "find_marked_asks_the_history_of_a_note_whose_stamps_are_equal",
    // The made site of the marked search answers the history of its
    // notes, each never edited: no recording of it exists
    // (tehas-app/tehas-plugin-github#320).
    "a_note_is_found_though_one_before_it_is_deleted_between_two_pages",
    "a_note_that_is_counted_and_not_given_is_no_not_there",
    "a_note_that_is_not_listed_yet_is_no_not_there",
    "a_reading_of_one_ticket_is_never_held_to_that_of_another",
    "a_search_over_many_tickets_that_count_more_notes_than_they_list_has_an_answer",
    "a_search_that_does_not_come_to_every_ticket_gives_no_part_of_them",
    "a_search_with_no_requests_left_is_no_not_there",
    "a_ticket_is_found_after_a_full_page_of_the_list_that_names_no_next_one",
    "a_ticket_is_found_though_an_item_leaves_a_middle_page_of_the_list",
    "a_ticket_is_found_though_an_item_leaves_the_list_between_two_pages",
    "a_ticket_is_found_though_a_page_of_the_list_before_it_is_not_full",
    "a_ticket_that_counts_more_notes_than_it_lists_is_a_doubt_where_it_moves",
    "a_ticket_that_counts_more_notes_than_it_lists_is_no_lasting_doubt",
    "a_ticket_that_is_not_read_whole_is_a_doubt_for_its_own_markers_alone",
    // The tags in the document's order, beside a made page the recorded one.
    "the_recent_tags_answer_in_the_documents_order",
    // A tag with no time of its own among the others.
    "a_recent_tag_with_no_time_stands_by_its_commit",
    // The cut to the first asked, `more` where one was left out.
    "the_recent_tags_are_cut_to_the_first_and_more_says_one_was_left_out",
    // A page saying more on no cursor is the standing read's word.
    "a_recent_tags_page_saying_more_with_nothing_to_say_so_is_the_reads_word",
    // A refused page fails the call, never a short list.
    "a_failing_recent_tags_read_fails_the_call",
    // The ask of the workshop's ticket page: no recording holds one
    // ticket with closing changes of every state.
    "the_ticket_pages_ask_answers_the_closing_changes_of_every_state",
    // Links past the page, most of them closed without a merge: no
    // recording holds so many.
    "closed_links_past_the_page_hide_no_open_change_of_a_ticket",
    "closed_links_past_the_page_hide_no_merged_change_of_a_batch",
    // The tags read walks its pages under the one walker's rules: the
    // second page asks under the cursor the page before gave; no
    // recording of a two-page answer of Tags stands here yet.
    "the_tags_walk_turns_the_pages_under_the_cursor_the_page_gives",
    // The repeat, the drift asked once more, the bound and the cap.
    "the_tags_walk_refuses_a_repeat_a_drift_and_cuts_at_the_bound_and_cap",
    // The twice way: a count moving twice leaves the second word.
    "a_tags_count_moving_twice_leaves_the_second_inconsistent_standing",
    // A tag of no commit, left out of the walk: no recording holds one.
    "the_tags_walk_leaves_out_a_tag_of_no_commit_and_stays_whole",
    // The windows last walk the walked documents page by page under the
    // component's own cursor: no recording of a two-page answer of
    // IssueEventsLast or PullEventsLast stands here yet, and the marks
    // the pages hand on are what no single recording gives.
    "the_history_last_window_walks_the_last_document_under_the_pages_marks",
    "the_history_last_window_says_more_on_the_overshoot_and_asks_no_second_page",
    "the_history_last_window_keeps_only_the_kinds_asked",
    // The digest and the first history page in one answer, the walk on
    // from that page's mark: the recording holds the beside, not the
    // page the window walks.
    "the_ticket_with_a_window_of_history_pages_beside_the_digest",
    "the_activity_last_window_walks_the_last_document_under_the_pages_marks",
    // The three deltas: no recording of the issues and pull requests
    // connections of the cursor answers stands here yet, and each law
    // holds what no single recording gives (the take across the two
    // lists, the marks of a second, the page the changes cursor
    // resumes at). The comment pages they ride are rest answers
    // composed beside them.
    "the_ticket_delta_reads_its_issues_and_carries_the_cursor",
    "the_ticket_delta_pages_on_by_its_cursor_with_none_given_twice",
    "the_blueprint_delta_takes_issues_and_their_comments",
    "the_change_delta_takes_pull_requests_and_their_comments_alone",
    "the_change_delta_resumes_at_the_page_its_cursor_holds",
    // The filter of the closed page, the closed walk and the list: each
    // law needs a page that holds the ticket the filter names beside
    // the ones it does not, or an empty answer to count the request by,
    // and no recording gives either; the closers twin's rows are composed.
    "a_closed_work_filter_the_queue_cannot_carry_is_refused_before_any_request",
    "the_closed_list_answers_the_newest_merged_closers_and_cuts_only_the_page_past_its_ten",
    "the_target_list_answers_the_open_closers_of_a_members_ask",
    "six_open_closers_cut_their_own_ticket_alone_while_the_neighbour_answers",
    "the_whole_ask_orders_the_closers_open_first_and_the_ended_newest",
    "the_whole_window_still_reads_every_state_of_the_twin",
    "a_closed_since_walk_refuses_a_broad_ask_and_keeps_only_the_tickets_its_words_name",
    "the_tickets_list_asks_the_filling_operation_and_keeps_only_the_tickets_its_words_name",
    // The open changes read, composed page by page: the walk and its
    // laws, the files walk, the closers, the events, the numbered
    // shape, the one count — no recording of these composed answers
    // stands here yet (the recordings answer the same shapes in
    // `replay_board_more_pages` and the board's recorded laws).
    "the_open_changes_walk_carries_no_word_but_the_pages_mark",
    "the_walk_falls_when_a_page_disagrees_with_the_count_it_pinned",
    "the_walk_falls_when_a_page_repeats_a_number_or_a_cursor",
    "the_walk_cuts_at_the_fiftieth_page",
    "the_walk_cuts_before_a_second_page_when_the_kept_changes_exceed_the_bound",
    "a_walk_page_that_says_more_with_no_mark_to_read_under_is_malformed",
    "the_walk_of_an_empty_board_answers_no_changes",
    "the_files_pages_carry_the_number_and_their_own_marks_alone",
    "the_files_walk_falls_on_a_drifted_count_and_cuts_before_a_second_page",
    "the_closings_ask_each_blueprint_once_and_skip_one_that_is_not_there",
    "the_events_are_asked_of_the_kept_changes_alone_and_carry_their_number",
    "the_whole_events_window_reads_on_for_ten_pages_and_no_more",
    "the_last_events_window_walks_under_the_component_number",
    "the_numbered_ask_carries_exactly_the_number_of_the_call",
    "the_changes_filter_words_are_refused_unasked_or_taken_by_value",
    "a_numbered_ask_cuts_before_any_request_and_falls_on_a_forged_word",
    "a_number_the_site_holds_no_change_for_is_left_out_while_the_project_stands",
    "numbers_the_site_holds_none_for_answer_an_empty_list_while_the_project_stands",
    "a_number_gone_with_the_project_itself_fails_the_whole_read",
    "a_change_gone_before_its_events_window_is_left_out_while_the_project_stands",
    "a_change_gone_with_the_project_itself_fails_the_events_read",
    "a_change_gone_before_its_last_window_is_left_out_while_the_project_stands",
    "the_budget_cuts_before_the_hundredth_request_of_the_read",
    "the_five_caller_asks_of_the_open_changes_read_stand_and_price_their_requests",
    // The files and activity questions of one change, each held to its
    // number: composed answers of the number word, no recording gives
    // a whole forward page or the disagreeing number.
    "changed_files_asks_the_number_it_was_given_and_no_other_word",
    "changed_files_walks_every_page_under_the_mark_of_the_page_before",
    "changed_files_past_a_bound_are_cut_and_no_page_follows",
    "changed_files_that_fail_or_disagree_in_the_middle_are_not_answered",
    "the_activity_requests_carry_the_number_and_hold_the_answer_to_it",
    // The person's own read beside the stored query (tehas-
    // app/tehas-plugin-github#296): the factory arm of `me` answers the
    // stored query on the fake host from the realm's own recording of
    // it; no replayed law of the identity realm asks that row.
    "the_factory_handle_still_asks_the_stored_viewer",
    // The notes family (tehas-app/tehas-plugin-github#300): the page
    // twins, the halving of a page too large for its own size and the
    // one-ticket twin walked back under its marks — composed answers,
    // no recording gives a queue page with note windows beside it.
    "the_notes_page_of_the_busy_queue_reads_the_newest_hundred_bodies_in_one_request_beside_the_page",
    "no_page_is_asked_twice_at_the_same_size_and_a_smaller_page_is_re_asked_from_the_same_cursor",
    "the_staged_busy_page_halves_from_the_twenty_fifth_and_stands_at_the_floor_five",
    "the_next_page_is_asked_at_the_size_that_answered_the_last",
    "the_newest_window_tells_more_and_is_never_cut_for_the_number_of_notes",
    "every_note_walked_back_under_the_marks_is_cut_only_at_the_bound_of_the_call",
    "the_one_ticket_twin_answers_the_editor_of_every_note_as_the_notes_read_does",
    "the_plain_open_work_reads_answer_by_the_standing_documents_alone",
    "the_malformed_word_of_one_tickets_notes_marks_that_ticket_alone",
    "the_notes_walk_that_runs_out_of_room_cuts_its_ticket_alone",
    "the_signed_out_word_of_a_twin_ask_still_ends_the_whole_read",
    "the_page_refuses_a_last_note_window_past_the_hundred_before_any_request",
    "the_one_ticket_twin_walks_back_to_fill_a_window_past_the_hundred",
    "the_apart_twin_without_room_in_the_call_cuts_its_ticket_alone",
    // One ticket's apart read refused beside a queue that answers, and
    // the walks of one ticket behind the gate of their own method: no
    // recording gives a queue page beside the pages of one ticket.
    "a_refused_apart_read_leaves_its_ticket_unread_and_the_queue_answers",
    "refused_notes_of_one_ticket_leave_it_unread_and_the_queue_answers",
    "two_refused_issues_of_one_read_are_reported_once",
    "a_refusal_of_the_queues_own_document_ends_the_read",
    "the_open_work_reads_a_busy_ticket_behind_its_own_gate",
    "the_open_work_reads_every_note_behind_its_own_gate",
    // The room of the apart reads beside the queue's own pages: queues of
    // many pages with issues of many pages of their own, which no
    // recording holds.
    "fifty_busy_issues_leave_the_queues_next_page_its_room",
    "one_issue_of_many_pages_is_cut_alone_and_its_neighbours_answer",
    "the_notes_read_apart_leave_the_queues_next_page_its_room",
    "one_issue_of_many_pages_of_notes_is_cut_alone",
    "an_issue_of_the_bound_is_whole_and_one_past_it_is_cut",
    "the_longest_queue_reads_to_its_end_beside_busy_issues",
    "a_site_that_gives_out_after_the_queue_leaves_the_neighbours_answers",
    "a_lost_actor_in_an_apart_read_still_ends_the_read",
    "a_denied_apart_read_names_its_issue",
    "what_happens_to_one_issue_is_never_a_denial_of_the_read",
    "an_issue_whose_people_are_not_named_is_still_whole",
    "no_limit_in_an_apart_read_is_a_denial_of_the_read",
    "the_shortest_histories_are_read_first",
    "the_issues_with_a_mark_of_the_factory_are_read_first",
    "the_notes_of_an_issue_with_a_mark_of_the_factory_are_read_first",
    "an_issue_the_filter_leaves_out_is_asked_nothing_apart",
    "a_window_the_newest_page_fills_reads_a_long_history_whole",
    "the_history_last_window_stands_behind_its_own_gate",
    "the_ticket_with_a_window_of_history_stands_behind_its_own_gate",
    // The site's refusal of a whole persisted answer (tehas-app/tehas-
    // plugin-github#323): errors at the top level with no data, beside
    // the spent-budget word and a partial answer, composed under
    // tests/recorded/refused/graphql; no exchange of a document holds
    // an answer in which GitHub ran nothing.
    "an_excessive_pagination_answer_of_recent_tickets_is_refused_invalid",
    "a_resource_limits_answer_of_recent_tickets_is_refused_invalid",
    "an_unknown_type_of_recent_tickets_is_an_unknown_refusal",
    "a_type_that_is_no_plain_word_is_an_unnamed_refusal",
    "a_rate_limited_answer_of_recent_tickets_stays_spent",
    "a_partial_answer_of_recent_tickets_reads_as_before",
    "an_excessive_pagination_queue_page_is_refused_invalid",
    "an_unknown_type_on_the_queue_page_is_an_unknown_refusal",
    "a_type_that_is_no_plain_word_on_the_queue_page_is_unnamed",
    "an_apart_read_the_site_refuses_is_that_tickets_refusal_never_its_cut",
    // The notes of an issue as its own blueprint's comments, the ports'
    // contract for a ticket that is one item with its blueprint: a queue
    // page with a person's blocked marker in an issue's note window, which
    // no recording gives, as for the notes family above.
    "an_open_issues_notes_are_its_blueprints_comments_and_carry_a_persons_blocked_marker",
    // Several tickets in one question, the parts' times, the label names
    // and a ticket's move: no recording of their documents exists
    // (tests/replay/NOT_SERVED.md names each).
    "each_of_several_tickets_is_its_own_work_item",
    "several_tickets_are_asked_in_one_question",
    "ten_tickets_end_honestly_at_the_requests_of_a_call",
    "a_question_that_fails_among_others_keeps_every_key_in_its_place",
    "tickets_too_large_together_are_asked_one_by_one",
    "ten_tickets_all_too_large_take_thirteen_requests",
    "tickets_asked_one_by_one_end_honestly_at_the_requests_of_a_call",
    "the_greatest_of_ten_tickets_is_cut_for_the_room_of_one_answer",
    "a_ticket_that_grows_past_the_room_of_one_answer_is_cut_alone",
    "a_change_of_many_links_reads_the_same_together_and_alone",
    "a_moved_ticket_asks_for_no_links_beside_one_that_does",
    "no_ticket_of_several_hides_a_change_whose_links_have_no_answer",
    "no_links_are_asked_for_once_a_call_has_ended",
    "ten_tickets_ask_thirteen_requests_at_most_with_links_among_them",
    "tickets_asked_one_by_one_ask_for_links_after_eight_requests_at_most",
    "an_error_of_one_ticket_is_its_own",
    "a_fault_of_the_whole_question_is_every_tickets",
    "a_fault_beside_the_question_leaves_the_tickets_read",
    "a_ticket_the_requests_do_not_reach_is_cut_alone",
    "an_ask_not_served_is_refused_for_every_ticket_with_nothing_sent",
    "a_move_is_told_where_the_ask_names_the_unknown_kind",
    "the_queue_asks_the_documents_of_a_move_for_the_unknown_kind_alone",
    "a_page_too_large_is_asked_of_the_twin_that_carries_the_same",
    "the_ports_laws_of_a_parts_time_hold",
    "a_link_or_a_move_not_shown_is_cut_and_one_without_a_time_gives_none",
    "a_move_counted_and_left_out_is_no_older_time",
    "a_count_above_the_newest_event_leaves_its_time",
    "a_move_into_the_project_is_the_unknown_kind_of_a_history",
    "a_part_that_fails_fails_alone",
    "a_fault_of_the_whole_question_is_every_parts",
    "a_part_that_cannot_be_asked_sends_nothing",
    "the_ports_laws_of_the_label_names_hold",
    "the_label_names_walk_the_marks_pages",
    // The check suites of a branch's head past the first hundred: no
    // recording holds so many.
    "a_red_check_past_the_first_hundred_suites_is_a_fail",
    "a_red_check_of_github_actions_reads_red_through_the_whole_read",
    "the_runs_of_all_the_suites_pages_fold_as_one_list",
    "the_checks_of_a_branch_ask_the_pages_the_count_needs",
    "a_head_that_moves_between_two_pages_is_read_once_more",
    "a_suites_list_that_never_ends_is_cut",
    "checks_beside_errors_are_never_read_as_whole",
    // The smaller pages of the lists that carry texts: answers of the
    // full size, composed page by page as each question asks for them.
    "changes_with_long_bodies_come_back_whole_by_smaller_pages",
    "changes_with_bodies_are_cut_at_a_thousand_at_every_page_size",
    "changes_too_large_at_the_smallest_page_are_an_error",
    "full_open_issues_come_back_by_smaller_pages",
    "the_open_work_returns_to_the_larger_page_after_a_smaller_one",
    "open_work_too_large_at_the_smallest_page_is_an_error",
    "the_editors_of_notes_with_long_histories_are_all_named",
    "editors_too_large_at_the_smallest_page_are_an_error",
    "a_note_with_too_long_a_history_is_cut_and_the_note_beside_it_answers",
    "a_body_with_too_long_a_history_is_cut_and_the_others_answer",
    // The room one answer holds: composed as the laws above are.
    "open_issues_past_the_room_of_one_answer_are_each_cut_alone",
    "the_factorys_own_issues_are_answered_before_the_others",
    "a_thousand_ordinary_open_issues_are_all_whole",
    "open_issues_whose_notes_have_no_room_are_each_cut_alone",
    "open_issues_with_longer_texts_fill_the_room_with_the_short_ones",
    "open_issues_of_many_short_parts_are_held_to_what_the_host_lifts",
    "open_work_gives_an_issues_text_once_whole_with_its_markers",
    "the_room_counted_is_never_under_the_answer_written",
    "histories_past_the_room_of_one_answer_are_each_cut_alone",
    "changes_past_the_room_of_one_answer_are_cut",
    // The pages GitHub gives no answer to, which no recording holds.
    "a_page_github_gives_no_answer_to_is_asked_smaller",
    "a_change_of_a_page_without_merge_state_says_it_is_not_known",
    "changes_by_number_are_asked_one_by_one_where_all_get_no_answer",
    "a_failure_a_smaller_page_does_not_cure_is_asked_no_smaller",
    // A count that moves while the pages are read.
    "a_count_that_moves_between_smaller_pages_is_no_error",
    "smaller_pages_that_end_short_of_a_standing_count_are_inconsistent",
    "suites_that_come_while_the_pages_are_read_are_read_too",
    // The reads beside a change of more links or labels than a page of
    // them holds: no recording holds so many.
    "a_change_of_full_pages_reads_whole_in_every_changes_list",
    "the_open_changes_stand_beside_one_of_many_links",
    "the_open_changes_stand_beside_one_of_many_labels",
    "the_open_changes_with_bodies_stand_beside_one_of_many_links",
    "the_open_changes_with_bodies_stand_beside_one_of_many_labels",
    "the_changes_of_every_state_stand_beside_a_closed_one_of_many_links",
    "the_changes_of_every_state_stand_beside_a_closed_one_of_many_labels",
    "the_own_changes_stand_beside_anothers_of_many_links",
    "the_own_changes_stand_beside_anothers_of_many_labels",
    "the_own_changes_of_every_state_stand_beside_anothers_of_many_links",
    "the_own_changes_of_every_state_stand_beside_anothers_of_many_labels",
    "the_changes_of_a_named_account_stand_beside_anothers_of_many_links",
    "the_changes_of_a_named_account_stand_beside_anothers_of_many_labels",
    "the_change_delta_stands_beside_one_of_many_links",
    "the_change_delta_stands_beside_one_of_many_labels",
    "the_changes_by_number_are_cut_with_one_of_many_links",
    "the_changes_by_number_are_cut_with_one_of_many_labels",
    "a_change_of_full_pages_reads_whole_in_every_board_read",
    "the_boards_open_changes_stand_beside_one_of_many_links",
    "the_boards_open_changes_stand_beside_one_of_many_labels",
    "the_boards_open_changes_with_files_stand_beside_one_of_many_links",
    "the_boards_open_changes_with_files_stand_beside_one_of_many_labels",
    "the_boards_changes_of_an_account_stand_beside_anothers_of_many_links",
    "the_boards_changes_of_an_account_stand_beside_anothers_of_many_labels",
    "the_boards_numbered_changes_are_cut_with_one_of_many_links",
    "the_boards_numbered_changes_are_cut_with_one_of_many_labels",
    "an_open_ticket_stands_with_its_changes_beside_one_of_many_links",
    "an_open_ticket_stands_with_its_changes_beside_one_of_many_labels",
    "an_open_ticket_stands_beside_a_ticket_with_a_change_of_many_links",
    "an_open_ticket_stands_beside_a_ticket_with_a_change_of_many_labels",
    "a_closed_ticket_stands_with_its_changes_beside_one_of_many_links",
    "a_closed_ticket_stands_with_its_changes_beside_one_of_many_labels",
    "a_closed_ticket_stands_beside_a_ticket_with_a_change_of_many_links",
    "a_closed_ticket_stands_beside_a_ticket_with_a_change_of_many_labels",
    "a_targets_ticket_stands_with_its_changes_beside_one_of_many_links",
    "a_targets_ticket_stands_with_its_changes_beside_one_of_many_labels",
    "a_targets_ticket_stands_beside_a_ticket_with_a_change_of_many_links",
    "a_targets_ticket_stands_beside_a_ticket_with_a_change_of_many_labels",
    "a_ticket_of_several_stands_with_its_changes_beside_one_of_many_links",
    "a_ticket_of_several_stands_with_its_changes_beside_one_of_many_labels",
    "a_ticket_of_several_stands_beside_a_ticket_with_a_change_of_many_links",
    "a_ticket_of_several_stands_beside_a_ticket_with_a_change_of_many_labels",
    "one_ticket_stands_with_its_changes_beside_one_of_many_links",
    "one_ticket_stands_with_its_changes_beside_one_of_many_labels",
    "a_change_of_full_pages_reads_whole_in_the_tickets_closed_since",
    "the_tickets_closed_since_stand_beside_a_change_of_many_links",
    "the_tickets_closed_since_stand_beside_a_change_of_many_labels",
    "the_links_past_a_lists_page_are_read_a_hundred_at_a_time",
    "a_change_of_more_than_five_hundred_links_is_left_out_only_from_a_fork",
    "a_change_left_out_counts_for_the_total_of_the_list",
    "a_host_that_does_not_know_the_question_for_links_leaves_the_change_out",
    "one_call_asks_five_questions_for_links_and_leaves_the_rest_out",
    "a_change_of_the_repository_is_read_whole_behind_five_from_forks",
    "a_change_named_by_its_number_is_whole_or_cut_and_never_missing",
    "a_filter_of_closed_blueprints_reads_the_links_past_the_page",
    "a_change_the_ask_leaves_out_is_asked_no_question_for_its_links",
    "a_question_for_links_that_the_host_ends_never_costs_the_list",
    "a_list_of_more_than_eight_pages_asks_no_question_for_links",
    "a_question_for_links_that_the_site_fails_leaves_that_change_out",
    "a_question_for_links_past_the_sites_limit_fails_the_read",
    "the_log_says_why_a_change_was_left_out",
    "the_change_delta_asks_for_links_before_its_comments",
    "a_change_of_many_labels_is_left_out_unless_it_is_asked_for",
    "the_board_asks_for_links_after_everything_else_of_its_changes",
    "the_board_asks_for_links_after_the_notes_of_its_tickets",
    "the_board_with_its_blueprints_leaves_a_change_of_many_links_out",
    "the_reads_of_tickets_ask_for_links_after_eight_requests_at_most",
    "one_ticket_asks_for_links_after_eight_requests_at_most",
    "a_sibling_is_found_by_a_link_past_the_lists_page",
    "a_merged_change_of_many_links_is_whole_after_eight_pages_at_most",
    "an_answer_of_links_that_does_not_add_up_leaves_the_change_out",
    "every_request_of_a_read_counts_before_the_questions_for_links",
    "a_change_of_many_links_stands_among_the_siblings_of_the_others",
    "a_numbered_change_of_the_board_is_read_with_all_its_links",
    "a_change_under_two_tickets_is_asked_for_its_links_once",
    "two_open_tickets_stand_without_a_change_that_was_left_out",
    "a_ticket_with_its_open_changes_alone_stands_without_one_from_a_fork",
    "a_ticket_keeps_the_word_of_its_page_that_there_are_more",
    "a_change_that_is_left_out_takes_no_place_among_the_open_ones",
    "a_change_that_is_left_out_takes_no_place_in_the_window",
    "a_change_of_the_board_that_is_left_out_takes_no_place_in_the_bound",
    "a_change_that_is_left_out_takes_no_place_in_the_bound",
    "where_the_branch_is_decides_alone_in_every_read_that_lists_changes",
    "the_questions_for_links_take_what_the_boards_own_pages_leave",
    "a_list_without_a_whole_change_of_the_repository_is_cut",
    "a_change_of_the_repository_has_all_the_questions_beside_one_from_a_fork",
    "a_change_from_a_fork_never_costs_the_list",
    "a_change_whose_fork_is_gone_is_one_from_a_fork",
    "a_change_that_does_not_say_where_its_branch_is_fails_the_read",
    "a_link_the_list_does_not_give_is_asked_for",
    "a_link_of_another_project_past_the_page_is_read_as_its_own",
    "the_log_has_one_line_for_all_the_changes_left_out",
    "a_list_asks_five_requests_past_its_own_at_most",
    "no_read_that_lists_changes_answers_without_one_of_the_repository",
    "no_read_that_lists_changes_fails_for_one_from_a_fork",
    "every_ticket_of_the_board_says_that_a_change_of_it_was_left_out",
    "siblings_beside_a_change_not_whole_are_cut",
    "one_ticket_with_a_change_of_the_repository_not_whole_is_cut",
    "one_ticket_never_answers_without_a_change_of_the_repository",
    "every_read_that_lists_changes_asks_five_requests_more_at_most",
    "siblings_are_open_and_held_to_the_room_of_one_answer",
    "a_read_by_number_after_a_cut_list_never_answers_without_the_change",
    "one_ticket_says_that_a_change_of_it_was_left_out",
    "a_ticket_with_a_change_of_the_repository_not_whole_is_cut_alone",
    "the_siblings_of_a_long_list_are_found_by_what_they_close",
    "eleven_changes_from_forks_leave_the_ticket_whole",
    "a_ticket_asked_for_all_its_open_changes_gives_ten",
    "ten_and_eleven_from_forks_answer_alike",
    "a_change_of_the_repository_past_the_page_is_told",
    "more_than_ten_of_the_repository_cut_their_ticket_alone",
    "a_list_not_read_to_its_end_proves_nothing",
    "a_question_for_the_open_changes_past_a_limit_fails_the_read",
    "an_own_change_of_many_links_leaves_no_ticket_certain",
    "a_change_past_the_page_of_many_labels_cuts_the_ticket",
    "a_change_that_ended_while_it_was_asked_for_cuts_the_ticket",
    "a_change_from_a_fork_of_many_links_cuts_no_ticket",
    "a_page_and_a_list_that_disagree_cut_the_ticket",
    "one_list_serves_every_ticket_of_the_call",
    "the_open_changes_take_nothing_from_the_other_questions",
    "a_call_asks_five_questions_past_the_list_of_open_changes",
    "the_questions_past_the_list_go_where_they_make_most_tickets_whole",
    "a_read_keeps_its_bound_of_requests_with_every_ticket_cut",
    "the_open_changes_are_read_as_far_as_the_queue_leaves_pages",
    "nothing_more_is_asked_where_every_closer_was_given",
    "a_ticket_of_every_state_counts_what_ended_beside_the_open_ones",
    "twenty_from_forks_leave_the_closed_list_whole",
    "a_merged_change_past_the_page_is_never_passed_over",
    "the_changes_of_another_project_are_none_of_the_ticket",
    "a_failure_behind_the_question_is_the_word_of_each_short_ticket",
    "ten_tickets_too_large_together_leave_one_page_for_the_open_changes",
    "the_links_past_the_list_take_the_room_the_tickets_leave",
    "a_change_of_no_told_origin_is_none_from_a_fork",
    "a_page_with_more_behind_it_and_no_mark_is_not_the_end",
    "the_pages_of_the_closed_list_count_with_those_of_the_open_changes",
    "the_changes_that_ended_take_no_place_from_the_open_ones",
    "the_log_line_stays_the_same_while_the_tickets_do",
    "the_changes_past_the_page_take_the_room_the_answer_has_left",
    "a_page_past_its_end_with_a_change_twice_does_not_add_up",
    "a_delta_of_the_longest_texts_is_read_by_smaller_pages",
    "a_delta_of_a_hundred_long_texts_is_read_by_smaller_pages",
    "a_delta_gives_no_more_than_one_answer_carries",
    "one_longest_text_all_in_escapes_is_read_alone",
    "every_call_moves_where_only_a_page_of_one_is_finished_in_time",
    "issues_of_one_second_are_read_by_pages_of_one",
    "the_comments_beside_a_long_list_are_all_read",
    "a_comment_on_an_item_still_to_come_does_not_start_the_list_again",
    "comments_on_many_items_read_before_are_read_by_several_calls",
    "an_item_that_never_comes_holds_the_list_in_plain_words_on_a_made_answer",
    "an_ordinary_delta_asks_its_standing_document_alone",
    "a_host_without_the_smaller_page_is_told_the_page_is_too_large",
    "a_page_past_the_resource_limits_is_asked_smaller_in_both_forms",
    "what_stands_before_an_item_past_the_resource_limits_is_given",
    "a_later_page_that_fails_leaves_what_came_before_it",
    "a_walk_over_taken_changes_moves_with_every_call",
    "a_comment_on_a_new_change_keeps_the_place_of_the_list",
    "comments_of_one_second_are_never_passed_over",
    "comments_that_never_come_are_no_empty_answer",
    "the_comments_go_from_a_hundred_to_the_smallest_page",
    "a_read_asks_no_page_past_the_room_of_an_answer",
    "the_second_pass_begins_at_the_size_of_the_first",
    "a_learnt_size_is_kept_on_its_connection_and_grows_again",
    "the_three_deltas_of_one_poll_end_in_time",
    "a_poll_that_meets_what_never_comes_ends_in_time",
    "an_ordinary_project_is_caught_up_with_nothing_lost_or_given_twice",
    "a_second_pass_that_fails_leaves_the_place_of_the_first",
    "a_comment_of_the_other_kind_is_not_asked_about",
    "a_page_link_that_is_not_the_comments_own_is_no_word_on_its_kind",
    "a_poll_whose_last_list_meets_what_is_not_finished_ends_in_time",
    "a_refusal_anywhere_on_the_connection_makes_the_calls_short",
    "three_full_calls_share_one_poll",
    "a_read_of_taken_issues_alone_is_a_failure_and_no_empty_answer",
    "a_comment_on_a_change_before_the_place_starts_the_list_again",
    "a_comment_on_a_change_still_to_come_is_no_second_pass",
    "a_cut_between_changes_of_one_second_loses_none",
    "projects_in_motion_lose_nothing_and_give_nothing_twice",
    "what_is_touched_while_its_list_is_read_comes_once_in_its_last_state",
    // Every read of a comment, over one comment:
    // `src/adapter_export/tests/writers.rs`.
    "every_read_of_a_comment_names_its_writer_and_editor_by_their_numbers",
    "a_comment_by_an_account_whose_number_does_not_read_is_no_answer",
    "no_read_with_a_comment_is_left_out_of_the_law_of_the_writers",
    "a_review_its_note_and_an_event_name_their_own_writers",
    // The changes delta over changes not whole, and over a second still
    // going on: `src/adapter_export/tests/deltas.rs`.
    "a_change_of_many_links_comes_whole_in_its_place",
    "a_change_of_many_links_comes_whole_before_any_count_of_comments",
    "a_change_of_many_links_comes_whole_behind_a_long_list_of_taken_ones",
    "several_changes_of_many_links_come_one_after_another",
    "a_change_too_large_to_be_read_whole_is_passed_and_named",
    "a_change_of_the_repository_waits_where_its_links_have_no_answer",
    "a_change_from_a_fork_holds_no_list_where_its_links_have_no_answer",
    "a_large_project_is_read_from_no_cursor_and_every_call_keeps_its_place",
    "a_poll_with_a_change_of_many_links_ends_in_time",
    "a_change_of_many_links_waits_where_the_call_has_no_time_for_them",
    "the_links_of_the_first_change_come_before_the_pages_behind_it",
    "what_is_touched_in_the_second_of_a_read_comes_with_the_next_ones",
    "a_list_of_one_second_is_read_to_its_end",
    "a_long_list_of_one_second_without_a_date_is_read_to_its_end",
    "an_answer_without_its_time_is_a_doubt_and_no_loss",
    "a_call_without_changes_asks_two_questions",
    "a_change_held_back_is_said_to_wait_until_its_seconds_are_over",
    "a_change_held_back_is_said_to_wait_beside_a_comment_that_stands",
    "a_bad_answer_beside_a_change_held_back_loses_nothing",
    "comments_without_an_answer_behind_a_change_left_out_still_come",
    "a_change_whose_links_are_not_all_given_holds_no_list",
    "a_change_is_left_out_by_no_single_answer_that_is_short",
    "a_change_from_a_fork_without_an_answer_comes_with_a_later_read",
    "a_change_from_a_fork_is_asked_for_three_times_and_no_more",
    "a_change_that_is_gone_is_not_asked_for_again",
    "a_place_keeps_twenty_changes_and_names_every_other",
    "a_cursor_with_no_room_keeps_no_change_and_every_taken_item",
    "a_change_that_never_answers_keeps_no_other_from_its_turn",
    "a_question_by_number_without_an_answer_is_a_try",
    "a_change_asked_for_again_takes_only_the_room_that_is_left",
    "three_changes_without_an_answer_say_more_for_six_calls",
    "an_answer_that_is_of_no_change_ends_the_questions_and_is_no_try",
    "a_change_is_asked_for_again_behind_a_comment_that_stands",
    "a_change_the_bound_stops_before_is_not_kept_as_well",
    "a_change_touched_while_it_is_to_be_asked_for_comes_once",
    "a_change_the_answer_has_no_room_for_is_not_asked_for",
    "a_change_on_a_later_page_is_no_first_one",
    "a_change_touched_in_every_second_holds_back_no_other",
    "a_date_that_is_behind_makes_a_change_late_and_no_more",
    // Issues touched while their list is read: a site in motion, which no
    // recording is of.
    "a_call_of_issues_that_wait_asks_no_more_than_one_that_gives",
    "a_call_of_changes_that_wait_asks_no_more_than_one_that_gives",
    "a_comment_on_an_issue_that_waits_comes_once",
    "a_comment_that_stands_beside_an_issue_that_waits_asks_nothing_twice",
    "a_hundred_runs_behind_a_touch_each_ask_the_same",
    "a_page_without_its_time_is_in_doubt_for_as_long_as_a_call_lasts",
    "a_change_from_a_fork_first_met_by_an_answer_of_no_change_holds_no_other",
    "what_is_held_back_comes_once_when_the_minute_is_over",
    "an_issue_touched_again_and_again_holds_back_no_other",
    "a_list_at_rest_without_its_time_is_read_to_its_end",
    "a_late_page_gives_nothing_past_the_first_one",
    "the_time_of_the_first_page_counts_for_those_behind_it_without_one",
    "a_date_that_stands_still_holds_back_until_something_newer_is_listed",
    "a_date_that_a_later_page_shows_to_be_wrong_holds_nothing_back",
    "a_call_with_nothing_but_what_waits_fails_where_the_comments_have_no_answer",
    "changes_from_forks_and_one_that_waits_together_hold_back_no_other",
    "a_call_of_taken_changes_that_did_not_end_says_more_waits",
    "a_call_of_taken_changes_keeps_its_place_before_the_held_seconds",
    "a_page_without_its_time_before_a_dated_one_keeps_the_earlier_place",
    "a_read_that_finds_nothing_leaves_the_place_before_the_last_second",
    "a_fourth_change_from_a_fork_without_an_answer_is_kept_and_holds_no_other",
    "a_fourth_change_from_a_fork_met_by_an_answer_of_no_change_is_kept_beside_the_list",
    // The changes of the repository before those from forks.
    "changes_of_the_repository_come_in_the_call_that_lists_them",
    "the_links_of_the_repository_are_asked_for_first",
    "changes_from_forks_take_turns",
    "every_change_that_waited_and_is_left_out_is_named",
    "a_page_of_changes_from_forks_is_given_or_named",
    "a_long_history_gives_every_change_from_a_fork",
    "a_change_touched_in_a_long_read_comes_in_its_newest_state_last",
    "an_answer_of_no_change_is_said_by_the_next_read_of_the_list",
    "a_change_from_a_fork_without_a_place_comes_when_it_is_touched_again",
    "a_change_from_a_fork_waits_a_hundred_calls_for_a_question",
    "the_changes_that_need_the_most_questions_are_left_out_first",
    "a_change_from_a_fork_waits_through_any_number_of_full_answers",
    "a_change_of_the_repository_is_put_off_by_one_call_at_most",
    "a_change_that_waited_takes_no_room_of_new_comments",
    "a_change_from_a_fork_before_them_keeps_no_other_where_pages_take_long",
    "a_cursor_near_its_end_leaves_the_repository_its_pace",
    "a_place_of_an_earlier_version_is_read",
    "a_project_touched_in_every_second_is_read_on_call_by_call",
    "an_issue_touched_beside_a_question_comes_in_its_last_state",
    "an_issue_waits_with_the_place_before_it_until_its_seconds_are_over",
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

/// A long text, as an answer of the site carries it.
pub(crate) fn full_text() -> String {
    "\u{10348}".repeat(65_536)
}

/// The bytes one answer of a whole read may take at the host.
pub(crate) const ONE_FRAME: usize = 1 << 20;

/// An answer as the host hands it on, or its word that it is too large,
/// which is the word of the component too.
pub(crate) fn sent(body: Vec<u8>) -> Result<Answer, Error> {
    match body.len() > 16 << 20 {
        true => Err(Error::TooLarge),
        false => answered(200, &[], &body),
    }
}

/// The operation of a persisted question and the words it carries.
pub(crate) fn question(request: &Outbound) -> (String, serde_json::Value) {
    let body: serde_json::Value = request
        .body
        .as_deref()
        .and_then(|body| serde_json::from_slice(body).ok())
        .expect("a persisted question");
    let operation = body["operation"].as_str().expect("an operation");
    (operation.to_string(), body["variables"].clone())
}

/// The page of `all` a question asks for, as the site cuts it: the
/// `first` it names, else the document's own `size`, after the mark it
/// carries under `mark`; beside it whether more follow and the mark of
/// the last one given. A mark names a place in the list, so it holds at
/// any page size.
pub(crate) fn part<T: Clone>(
    all: &[T],
    words: &serde_json::Value,
    mark: &str,
    size: usize,
) -> (Vec<T>, bool, Option<String>) {
    let word = |name: &str| words[name].as_str();
    let size = word("first").map_or(size, |n| n.parse().expect("a page size"));
    let from: usize = word(mark).map_or(0, |mark| mark[1..].parse().expect("a mark"));
    let to = (from + size).min(all.len());
    (
        all[from..to].to_vec(),
        to < all.len(),
        (to > from).then(|| format!("c{to}")),
    )
}

/// The account of the changes the laws of many links read beside.
pub(crate) const OWN: u64 = 101;

/// The account of the change with many links or labels, which opens its
/// changes from a fork.
pub(crate) const OTHER: u64 = 102;

/// Another account than the one asking, which opens its changes from branches
/// of the repository, as [`OWN`] does.
pub(crate) const MEMBER: u64 = 103;

/// Four kinds of change by whose they are: of [`OWN`] from a fork, of nobody
/// the site still names from a branch of the repository, and of [`OWN`] with
/// more labels than a list gives, from such a branch and from a fork.
pub(crate) const OWN_FORK: u64 = 104;
pub(crate) const NOBODY: u64 = 105;
pub(crate) const OWN_LABELS: u64 = 106;
pub(crate) const OWN_FORK_LABELS: u64 = 107;

/// Whether the changes of `by` come from a fork.
pub(crate) fn by_fork(by: u64) -> bool {
    [OTHER, OWN_FORK, OWN_FORK_LABELS].contains(&by)
}

/// `node` as the change of account `by`, its branch in the repository or in
/// a fork.
pub(crate) fn change_by(mut node: serde_json::Value, by: u64) -> serde_json::Value {
    if [OWN_LABELS, OWN_FORK_LABELS].contains(&by) {
        node = labelled(node, 101);
    }
    let account = match by {
        OWN_FORK | OWN_LABELS | OWN_FORK_LABELS => OWN,
        _ => by,
    };
    node["isCrossRepository"] = by_fork(by).into();
    node["author"] = match by {
        NOBODY => serde_json::Value::Null,
        _ => serde_json::json!(
            {"__typename": "User", "login": format!("u{account}"), "databaseId": account}),
    };
    node
}

/// Makes a change node one of many links or labels in the project of id
/// `here`: the count the site gives, and as many as its document asks.
pub(crate) type Many = fn(serde_json::Value, u64) -> serde_json::Value;

/// `node` closing `total` issues, of which a document asks fifty.
pub(crate) fn closing(mut node: serde_json::Value, here: u64, total: u64) -> serde_json::Value {
    node["closingIssuesReferences"] = serde_json::json!({"totalCount": total,
        "nodes": (1..=total.min(50)).map(|n| serde_json::json!({"number": 1000 + n,
            "repository": {"databaseId": here, "nameWithOwner": "acme/widget"}}))
            .collect::<Vec<_>>()});
    node
}

/// The question for the links of one change, a page of a hundred of them.
const LINKS: &str = "ChangeCloses";

/// The site's answer to the question for the links of one change, each
/// change of `held` by its number and the count of its links as [`closing`]
/// writes them. Another question, or one for a change not held, is refused.
pub(crate) fn links_site(
    request: &Outbound,
    here: u64,
    held: &[(u64, u64)],
) -> Result<Answer, Error> {
    let refused = Err(Error::Refused(Rule::Route));
    let (name, words) = question(request);
    if name != LINKS {
        return refused;
    }
    let number: u64 = words["number"].as_str().unwrap().parse().unwrap();
    let Some((_, total)) = held.iter().find(|(no, _)| *no == number) else {
        return refused;
    };
    let all: Vec<_> = (1..=*total)
        .map(|n| {
            serde_json::json!({"number": 1000 + n,
                "repository": {"databaseId": here, "nameWithOwner": "acme/widget"}})
        })
        .collect();
    let (nodes, more, next) = part(&all, &words, "after", 100);
    let body = serde_json::json!({"data": {"repository": {"databaseId": here,
        "pullRequest": {"number": number,
            "closingIssuesReferences": {"totalCount": total,
                "pageInfo": {"hasNextPage": more, "endCursor": next},
                "nodes": nodes}}}}});
    sent(body.to_string().into_bytes())
}

/// The changes whose links were asked, in the order asked, one entry for
/// each question. They are never the first request of a call, and after the
/// first of them comes no request of another kind.
pub(crate) fn links_asked(asked: &[Outbound]) -> Vec<u64> {
    let links = |request: &&Outbound| request.path == "/graphql" && question(request).0 == LINKS;
    let first = asked.iter().position(|request| links(&request));
    assert_ne!(first, Some(0), "links asked first");
    let late: Vec<_> = asked[first.unwrap_or(asked.len())..]
        .iter()
        .filter(|request| !links(request))
        .collect();
    assert!(late.is_empty(), "asked after the links: {late:?}");
    let of_links: Vec<_> = asked
        .iter()
        .filter(|request| request.path == "/graphql")
        .map(question)
        .map(|(name, words)| (name == LINKS, words))
        .collect();
    of_links
        .iter()
        .filter(|(links, _)| *links)
        .map(|(_, words)| words["number"].as_str().unwrap().parse().unwrap())
        .collect()
}

/// `node` carrying `total` labels, of which a document asks a hundred.
fn labelled(mut node: serde_json::Value, total: u64) -> serde_json::Value {
    node["labels"] = serde_json::json!({"totalCount": total,
        "nodes": (1..=total.min(100)).map(|n| serde_json::json!({"name": format!("area {n}")}))
            .collect::<Vec<_>>()});
    node
}

/// A change of one link more than a page of them holds.
pub(crate) fn many_links(node: serde_json::Value, here: u64) -> serde_json::Value {
    closing(node, here, 51)
}

/// A change of one label more than a page of them holds.
pub(crate) fn many_labels(node: serde_json::Value, _: u64) -> serde_json::Value {
    labelled(node, 101)
}

/// A change whose links and labels fill the one page of each.
pub(crate) fn full_pages(node: serde_json::Value, here: u64) -> serde_json::Value {
    labelled(closing(node, here, 50), 100)
}

/// The numbers of the changes read, but for number 2, the one of many
/// links or labels: whether that one is read too is not held here.
pub(crate) fn beside_the_second<'a>(numbers: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    numbers.into_iter().filter(|no| *no != "2").collect()
}

/// The numbers of the changes of a list, but for number 2.
pub(crate) fn listed(changes: &[wit_site::ChangeDigest]) -> Vec<&str> {
    beside_the_second(numbers_of(changes))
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

/// [`through`] behind the gate of `method`: a request the method's entry
/// of the committed table does not take is refused before any reply, as
/// the host refuses it.
pub(crate) fn behind<R>(
    method: &'static str,
    replies: Vec<Result<Answer, Error>>,
    law: impl FnOnce() -> R,
) -> (R, Vec<Outbound>) {
    GATE.with(|gate| *gate.borrow_mut() = Some(method));
    let got = through(replies, law);
    GATE.with(|gate| gate.borrow_mut().take());
    got
}

/// [`behind`] the gate of `method`, the site answering each request by
/// what it asks in place of replies given in turn.
pub(crate) fn answering<R>(
    method: &'static str,
    site: impl FnMut(&Outbound) -> Result<Answer, Error> + 'static,
    law: impl FnOnce() -> R,
) -> (R, Vec<Outbound>) {
    ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(site)));
    let got = behind(method, Vec::new(), law);
    ANSWERING.with(|held| held.borrow_mut().take());
    got
}

/// Whether the entry of `method` takes `request`, by the repository's
/// one judge of a send ([`real_table::judge`]): one of the entry's own
/// operations is the one asked, and the words the component gave are the
/// ones its route leaves to the component, none of them missing. A
/// persisted request names its operation; a rest request is the route of
/// its method and path template.
fn let_through(method: &str, request: &Outbound) -> bool {
    let table = &*TABLE;
    let body: serde_json::Value = request
        .body
        .as_deref()
        .and_then(|body| serde_json::from_slice(body).ok())
        .unwrap_or_default();
    let variables: Vec<(String, String)> = body["variables"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, word)| {
            let word = word
                .as_str()
                .map_or_else(|| word.to_string(), str::to_string);
            (name.clone(), word)
        })
        .collect();
    let send = real_table::Send {
        arguments: &request.args,
        query: &request.query,
        variables: &variables,
    };
    real_table::entry_operations_of(table, method)
        .iter()
        .filter(|operation| {
            let route = real_table::route_of(table, operation);
            route["method"] == request.method.as_str()
                && route["path"] == request.path.as_str()
                && (route["kind"] != "graphql" || body["operation"] == operation.as_str())
        })
        .any(|operation| real_table::judge(table, method, operation, &send).is_ok())
}

/// Every document the last release does not hold is one of [`ADDED`]: a
/// host that lacks its route answers it `Refused(Unsupported)`, by the
/// document's own name.
#[test]
fn a_document_added_since_the_release_is_named_as_one() {
    let released: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/operations/released.json")).expect("JSON");
    for operation in crate::corpus::persisted().expect("the list") {
        let operation = operation.name.as_str();
        let old = released["operations"].get(operation).is_some();
        assert!(
            old || ADDED.contains(&operation),
            "{operation} is not named"
        );
        let refused = not_carried(operation, Error::Refused(Rule::Route));
        assert_eq!(
            refused == Outcome::Refused(Refusal::Unsupported),
            !old,
            "{operation}: {refused:?}"
        );
    }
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

/// Whether an answer came back with exactly this `Unread` on it.
pub(crate) fn unread_of<V>(got: &Result<V, wit_site::Outcome>, want: Unread) -> bool {
    matches!(got, Err(why) if unread_as(why, want))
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
fn batch_words<K: std::fmt::Debug, V>(got: &[(K, Result<V, wit_site::Outcome>)]) -> Vec<String> {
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

/// The words the host names of the project this copy serves, for every
/// unit law that needs the project named.
pub(super) fn name_the_project() {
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
    let want = crate::reads_graphql::tags_page(&recording("rec-widget/releases/g-Tags.json"))
        .expect("the recorded tags read")
        .tags;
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
    let (number, page) =
        crate::reads_graphql::history_numbered(&recording("rec-widget/g-IssueEvents-7.json"))
            .expect("the recorded history names its issue");
    assert_eq!(number, 7);
    let page = page.expect("the recorded history reads");
    let want: Vec<wit_site::TicketEvent> = page.events.into_iter().map(|(_, e)| e).collect();
    let got = got.expect("the history");
    assert!(!got.items.is_empty() && !got.more);
    assert_eq!(format!("{:?}", got.items), format!("{want:?}"));
    keys
}

/// Ticket `no` at depth cut: the issue's rest read (`issues.get`), then
/// what stands beside it (`IssueFirstCounted`, the number, no cursor), each
/// its recorded exchange.
fn replay_one_ticket(no: u32) -> (wit_site::Ticket, Keys) {
    let (got, keys) = replayed(
        "acme",
        "widget",
        serde_json::json!({ "number": no }),
        || {
            Tickets::default().ticket(
                wit_site::TicketKey::Number(no.to_string()),
                wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
                None,
            )
        },
    );
    (got.expect("the ticket"), keys)
}

/// Tickets 7 and 18 of the seeded project at depth cut: 7 has two parts
/// and no blocker, 18 one blocker and no part, and neither reads its
/// history at this depth.
fn replay_ticket() -> Keys {
    let (seven, mut keys) = replay_one_ticket(7);
    assert_eq!(seven.digest.title, "A fixture ticket");
    assert_eq!(seven.parts.len(), 2);
    assert_eq!(seven.blockers.len(), 0);
    assert!(seven.history.items.is_empty() && seven.history.more);
    let (eighteen, more) = replay_one_ticket(18);
    assert_eq!(eighteen.digest.title, "Wait on the fixture ticket");
    assert_eq!(eighteen.parts.len(), 0);
    assert_eq!(eighteen.blockers.len(), 1);
    assert!(eighteen.history.items.is_empty() && eighteen.history.more);
    keys.extend(more);
    keys
}

/// The list of every ticket (`IssueList`, no state, label, milestone
/// or cursor): the recorded list, whole.
fn replay_list() -> Keys {
    let (got, keys) = replayed("acme", "widget", serde_json::json!({}), || {
        Tickets::default().list(any_filter(), 50)
    });
    let want: Vec<wit_site::TicketDigest> =
        crate::reads_graphql::issue_page(&recording("rec-widget/g-IssueList-all.json"))
            .expect("the recorded list reads")
            .nodes
            .into_iter()
            .collect::<Result<_, _>>()
            .expect("each recorded ticket reads");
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
        "rec-widget/g-PullsList-all-created.json",
    ));
    keys.extend(replay_changes(
        world::ChangeStates::Open,
        "rec-widget/g-PullsList-open-created.json",
    ));
    keys.extend(replay_changes_by_me());
    keys.extend(replay_changes_by_account());
    keys.extend(replay_changes_closing());
    keys.extend(replay_changes_merged_since());
    keys.extend(replay_changes_updated_since());
    keys.extend(replay_board_files());
    keys.extend(replay_board_siblings());
    keys.extend(replay_board_more_pages());
    keys.extend(replay_ticket());
    keys.extend(handle::replay_edited_blueprint());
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

/// 2026-12-22T06:33:26Z: between the updates of the seeded project's
/// open changes 20 (06:33:24) and 22 (06:33:27).
const AFTER_20: i64 = 1_797_921_206;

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
/// its viewer. The viewer is the factory's App, which opened none of
/// the five changes the list holds, all Bob's: none is the handle's.
/// Held to the same list with Bob, 102, as the viewer, the handle's
/// own are all five; with no viewer, none.
fn replay_changes_by_me() -> Keys {
    let filter = wit_site::ChangeFilter {
        author: Some(world::Author::Me),
        ..change_filter(world::ChangeStates::All)
    };
    let words = pulls_words(world::ChangeStates::All, false);
    let (got, keys) = replay_filtered("acme", "widget", words, filter.clone());
    assert_eq!(numbers_of(&got.expect("the changes")), Vec::<&str>::new());
    let listed =
        crate::reads_graphql::changes(&recording("rec-widget/g-PullsListViewer-all-created.json"))
            .expect("the recorded list beside its viewer reads");
    assert_eq!(numbers_of(&listed), ["20", "21", "22", "23", "24"]);
    let mine = |viewer: Option<&str>| -> Vec<&str> {
        listed
            .iter()
            .filter(|change| change_taken(&filter, viewer, change))
            .map(|change| change.no.as_str())
            .collect()
    };
    assert_eq!(mine(Some("102")), ["20", "21", "22", "23", "24"]);
    assert_eq!(mine(Some("932")), Vec::<&str>::new());
    assert_eq!(mine(None), Vec::<&str>::new());
    keys
}

/// The changes of another account (`PullsList`, filtered here on the
/// author's id the list selects): Bob, 102, opened all five, and
/// alice, 101, none.
fn replay_changes_by_account() -> Keys {
    let mut keys = Vec::new();
    for (id, want) in [("102", vec!["20", "21", "22", "23", "24"]), ("101", vec![])] {
        let filter = wit_site::ChangeFilter {
            author: Some(world::Author::Account(id.to_string())),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, asked) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), want, "{id}");
        keys.extend(asked);
    }
    keys
}

/// The changes that close blueprint 27 of this project (`PullsList`,
/// filtered here on the closing references the list selects): the
/// merged change 21 alone.
fn replay_changes_closing() -> Keys {
    let filter = wit_site::ChangeFilter {
        closing: vec!["27".to_string()],
        ..change_filter(world::ChangeStates::All)
    };
    let words = pulls_words(world::ChangeStates::All, false);
    let (got, keys) = replay_filtered("acme", "widget", words, filter);
    assert_eq!(numbers_of(&got.expect("the changes")), ["21"]);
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

/// The open changes updated since 06:33:26 of the seeding day
/// (`PullsList`, updated newest first, filtered here on the update time
/// the list selects), in the order of their numbers: 22 and 23, not
/// 20, updated before.
fn replay_changes_updated_since() -> Keys {
    let filter = wit_site::ChangeFilter {
        updated_since: Some(AFTER_20),
        ..change_filter(world::ChangeStates::Open)
    };
    let words = pulls_words(world::ChangeStates::Open, true);
    let (got, keys) = replay_filtered("acme", "widget", words, filter);
    assert_eq!(numbers_of(&got.expect("the changes")), ["22", "23"]);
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

/// The walk turns the pages itself: a project of a hundred and one open
/// changes reads whole under the mark the first page answered, and the
/// siblings are answered from the list (no page says more to a read
/// that stopped). A change whose files run to a second page walks on
/// under the files mark the first page gave; one whose files pass the
/// ask's bound per change is cut before that page is asked.
fn replay_board_more_pages() -> Keys {
    let mut keys = Vec::new();
    let (got, asked) = replayed(
        "acme",
        "two-pages",
        serde_json::json!({ "states": ["OPEN"] }),
        || Board::default().open_changes(changes_ask(None, Some(5)), 200),
    );
    let items = got.expect("the whole list, two pages deep");
    assert_eq!(items.len(), 101, "the list ends at its own count");
    assert!(
        items.iter().all(|item| item.siblings.is_empty()),
        "each change closes a blueprint of its own: none has a sibling"
    );
    assert_eq!(asked.len(), 2, "the first page and the one under its mark");
    keys.extend(asked);
    let (got, asked) = replayed(
        "acme",
        "files-paged",
        serde_json::json!({ "states": ["OPEN"] }),
        || Board::default().open_changes(changes_ask(Some(200), None), 50),
    );
    let items = got.expect("the files walk answers whole");
    assert_eq!(
        items[0].files.as_ref().expect("the files asked").len(),
        101,
        "the pages sum to the count the first page pinned"
    );
    assert_eq!(
        asked.len(),
        2,
        "the list page and the files page under its mark"
    );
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
    assert_eq!(
        asked.len(),
        1,
        "the count cuts before the second page is asked"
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
/// `http` import, `{"operation": <name>, "variables": {<words>}}` —
/// the operation's name and the marks and numbers the component
/// speaks, which every tally law reads by name alone.
fn operation_of(request: &Outbound) -> String {
    let body: serde_json::Value =
        serde_json::from_slice(request.body.as_deref().expect("a graphql body"))
            .expect("the adapter's body is JSON");
    assert!(
        body["variables"].is_object(),
        "the adapter's body names no variables: {body}"
    );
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

pub(crate) fn created() -> Result<Answer, Error> {
    Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    })
}
