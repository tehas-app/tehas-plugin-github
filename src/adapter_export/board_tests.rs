use super::tests::{any_filter, board_ask, mark, refused, served_of};
use super::*;
use wit_site::GuestBoard;

/// The served reads, whole: the two rest reads, the viewer read,
/// the persisted code host reads, the ticket realm's reads, the
/// blueprint realm's edits and the board's files, each named beside the
/// port and method it answers and the operation of the mapping it
/// calls. A read joins [`SERVED_READS`] only when the component
/// answers it whole: its method gives the call (a persisted read
/// gives no word, the host fills every variable of a persisted
/// operation), the mapping names its route, its document stands in
/// the corpus, and a typed reader reads its answer into the ports'
/// value. This law is the list the registration must match.
/// The law that would have seen the cursor's source: a read that asks
/// its list twice speaks the cursor itself, so the route table must
/// hold that word as the component's, a `cursor` of source `adapter`
/// and no source `argument`: an argument the component cannot fill is
/// a walk whose every page is page one. The request side of the same
/// law stands in `src/adapter_export/tests/board.rs`, where the walked
/// pages answer under the mark the page before gave.
#[test]
fn the_walked_reads_hold_their_cursor_as_the_components_own_word() {
    let mapping = crate::routes::parse(include_str!("../routes.json"))
        .expect("the shipped table reads as a mapping");
    for operation in [
        "OpenWorkCounted",
        "OpenWorkEventsCounted",
        "OpenWorkChangesCounted",
        "OpenWorkEventsChangesCounted",
        "OpenWorkEventsChangesCountedMarked",
        "IssueEventsLast",
    ] {
        let route = mapping.route(operation).expect("the operation has a route");
        let cursor = route
            .variables
            .iter()
            .find(|word| word.name == "cursor")
            .expect("the operation asks a cursor");
        assert_eq!(cursor.ty, "cursor", "{operation}: the mark is a cursor");
        assert_eq!(
            cursor.source, "adapter",
            "{operation}: the mark is the component's word to speak"
        );
    }
}

#[test]
fn the_served_reads_are_the_reads_the_component_answers() {
    let want: Vec<(&str, &str, &str)> = vec![
        // The board realm: the queue page with its events and closers
        // pages, the aliased blockers and the open changes.
        ("board", "open-work", "OpenWorkCounted"),
        ("board", "open-work-events", "OpenWorkEventsCounted"),
        ("board", "open-work-changes", "OpenWorkChangesCounted"),
        (
            "board",
            "open-work-events-changes",
            "OpenWorkEventsChangesCounted",
        ),
        // The events pages that select a ticket's move too.
        (
            "board",
            "open-work-events-moved",
            "OpenWorkEventsMovedCounted",
        ),
        (
            "board",
            "open-work-events-changes-moved",
            "OpenWorkEventsChangesMovedCounted",
        ),
        // The changes of a ticket that its page did not give.
        ("board", "open-pulls", "OpenPulls"),
        ("board", "change-alone", "PullByNumber"),
        // The page of the issues that carry one of the labels asked.
        (
            "board",
            "open-work-events-changes-marked",
            "OpenWorkEventsChangesCountedMarked",
        ),
        ("board", "as-blockers", "ItemsWithState"),
        ("board", "open-changes", "BoardPulls"),
        ("board", "open-changes-files", "BoardPullsFiles"),
        // The closed queue and a target's tickets, each on its own
        // document and its closers twin.
        ("board", "closed-work", "BoardClosedCounted"),
        ("board", "closed-work-closers", "BoardClosedClosersCounted"),
        ("board", "target-work", "BoardTargetCounted"),
        ("board", "target-work-closers", "BoardTargetClosersCounted"),
        ("board", "open-changes-more-files", "BoardMoreFiles"),
        ("board", "open-changes-one", "BoardOnePull"),
        ("board", "open-changes-events", "PullEvents"),
        ("board", "open-changes-events-last", "PullEventsLast"),
        ("board", "open-changes-blueprint", "issues.get"),
        ("board", "open-changes-seen", "repos.get"),
        // The links of a change past the page its list gave.
        ("board", "change-links", "ChangeCloses"),
        ("board", "work-item", "issues.get"),
        ("board", "work-item-beside", "IssueFirstCounted"),
        ("board", "work-item-edit", "IssueText"),
        ("board", "work-item-seen", "repos.get"),
        ("board", "work-item-events", "IssueEventsLast"),
        ("board", "work-item-events-moved", "IssueEventsLastMoved"),
        ("board", "work-item-closers", "IssuesWithClosers"),
        ("board", "work-item-every-closer", "OneTicketClosers"),
        // Several tickets in one question.
        ("board", "work-items", "WorkItemsCounted"),
        ("board", "ticket-closers", "TicketClosers"),
    ];
    let got = served_of("board");
    assert_eq!(got, want);
}

/// The closed read refuses before any request what its document cannot
/// carry, recorded once per call with nothing asked: the queue reads
/// closed tickets alone and carries no mark, so a filter carrying a
/// mark is the ports' `Refused(Unsupported)`, and open tickets asked of
/// the closed read are the caller's bad input, `Refused(Invalid)`; a
/// depth past a cut of no note, a history and a control ticket are past
/// what the page reads. The answers of these refusals are named below;
/// an ask that reached the site would answer some other word, the fake
/// host holding no route here.
#[test]
fn the_closed_read_refuses_what_the_document_cannot_carry() {
    let carrying = wit_site::Filter {
        carrying: vec![mark()],
        ..any_filter()
    };
    let open = wit_site::Filter {
        open: Some(true),
        ..any_filter()
    };
    let board = Board::default();
    refused(
        &board
            .closed_work(board_ask(carrying), 0, 5)
            .expect_err("the closed page carries no mark"),
    );
    let board = Board::default();
    assert!(matches!(
        board
            .closed_work(board_ask(open), 0, 5)
            .expect_err("the closed page lists closed tickets alone"),
        wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
    ));
    let asked = wit_site::BoardAsk {
        history: Some(wit_site::Window::Whole(3)),
        ..board_ask(any_filter())
    };
    let board = Board::default();
    refused(
        &board
            .closed_work(asked, 0, 5)
            .expect_err("the closed page reads no history"),
    );
    let board = Board::default();
    // An asked time no second of the site's calendar can hold is the
    // ports' `Refused(Invalid)` with nothing asked: no stamp of it
    // could the document take. That the ask is not made stands at the
    // reader's own interface (`an_unstamppable_time_refuses_with_
    // nothing_asked` of tests/reads_board_lists_laws.rs).
    assert!(matches!(
        board
            .closed_work(board_ask(any_filter()), 253_402_300_800, 5)
            .expect_err("the year 10000 stands no second the site reads"),
        wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
    ));
    assert_eq!(board.take_reports().len(), 1, "one outcome, recorded once");
}

/// The target read refuses before any request what its document cannot
/// carry, recorded with nothing asked: the list holds every state and
/// narrows none, so a filter that names one state is the ports'
/// `Refused(Unsupported)`, as are a mark, a kind and a second target;
/// the closers window must be whole and no longer than the ten the
/// twin asks.
#[test]
fn the_target_read_refuses_what_the_document_cannot_carry() {
    let one_state = wit_site::Filter {
        open: Some(true),
        ..any_filter()
    };
    let board = Board::default();
    refused(
        &board
            .target_work(board_ask(one_state), "3".to_string(), 5)
            .expect_err("the target list holds every state"),
    );
    let carrying = wit_site::Filter {
        carrying: vec![mark()],
        ..any_filter()
    };
    let board = Board::default();
    refused(
        &board
            .target_work(board_ask(carrying), "3".to_string(), 5)
            .expect_err("the target list carries no mark"),
    );
    let asked = wit_site::BoardAsk {
        changes: Some((world::ChangeStates::All, wit_site::Window::Whole(11))),
        ..board_ask(any_filter())
    };
    let board = Board::default();
    refused(
        &board
            .target_work(asked, "3".to_string(), 5)
            .expect_err("no document answers eleven closers"),
    );
    let asked = wit_site::BoardAsk {
        changes: Some((world::ChangeStates::All, wit_site::Window::Last(3))),
        ..board_ask(any_filter())
    };
    let board = Board::default();
    refused(
        &board
            .target_work(asked, "3".to_string(), 5)
            .expect_err("the twin reads no last page"),
    );
    assert_eq!(board.take_reports().len(), 1, "one outcome, recorded once");
}
