use super::tests::{by, created, key, mark, text, through};
use super::*;
use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
use crate::transport::{Answer, Error};
use wit_site::GuestTicketWrites;

/// A step whose parts would ask more writes than the method entry
/// carries stops at its first part, refused, before any request: the
/// count the entry names is held first, nothing of the step goes, and
/// the refusal is one row of the handle's tally under the tickets
/// port word.
#[test]
fn a_step_past_the_entrys_count_stops_at_its_first_part_unasked() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    // Note, three marks off, one on, the close: five parts against
    // the four writes the entry allows.
    let step = wit_site::Step {
        note: Some("note".to_string()),
        markers: Vec::new(),
        unmark: vec![mark(), mark(), mark()],
        mark: vec![mark()],
        close: Some(wit_site::CloseReason::Done),
    };
    let ((applied, posted), asked) = through(Vec::new(), || tickets.apply(key(), step));
    assert!(applied.done.is_empty() && posted.is_none(), "{applied:?}");
    let (part, outcome) = applied.stopped.expect("the step stopped");
    assert!(matches!(part, wit_site::StepPart::Note), "{part:?}");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    assert!(
        asked.is_empty(),
        "the refused step asked the host: {asked:?}"
    );
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1, "{rows:?}");
}

/// A step that goes is applied part by part through its realm
/// function; the part that stops it answers with what it met, and
/// that outcome is one row of the handle's tally, under the tickets
/// port word: the note timed out unsettled, so the step stopped at a
/// write that may have landed.
#[test]
fn the_part_that_stops_a_step_is_written_to_the_tally_once() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let issue = Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0}"#.to_vec(),
        });
    let timed_out = Err(Error::Timeout(WorldSent::Maybe));
    let step = wit_site::Step {
        note: Some("note.".to_string()),
        markers: Vec::new(),
        unmark: Vec::new(),
        mark: Vec::new(),
        close: Some(wit_site::CloseReason::Done),
    };
    let ((applied, posted), asked) = through(vec![issue, timed_out], || tickets.apply(key(), step));
    assert!(applied.done.is_empty() && posted.is_none(), "{applied:?}");
    let (part, outcome) = applied.stopped.expect("the step stopped");
    assert!(matches!(part, wit_site::StepPart::Note), "{part:?}");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unavailable(u) if matches!(u.sent, WorldSent::Maybe)
        ),
        "{outcome:?}"
    );
    // The note's read, its POST, and the one settle read of the notes.
    assert_eq!(asked.len(), 3, "{asked:?}");
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1, "{rows:?}");
}

/// A ticket filed goes through the funnel to its one `POST`; the
/// answer that names no filed issue is refused as unread, once, on
/// the handle's tally under the tickets port word.
#[test]
fn a_filed_ticket_asks_its_one_post_and_records_its_failure_once() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let new = wit_site::NewTicket {
        title: "A plan".to_string(),
        text: text(),
        markers: Vec::new(),
        marks: vec![mark()],
        kind: Some(wit_site::Kind::Bug),
        priority: world::Priority::Normal,
        target: Some("12".to_string()),
        parent: None,
    };
    let (got, asked) = through(vec![created()], || tickets.file(new));
    assert_eq!(asked.len(), 1, "{asked:?}");
    let got = got.expect_err("a 201 with no number files nothing");
    assert!(
        matches!(got, wit_site::Outcome::Unread(world::Unread::Malformed)),
        "{got:?}"
    );
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1, "{rows:?}");
}

/// The kind set goes through the funnel to its one `PATCH`; the answer
/// that names the type asked stands, asked once, with nothing on the
/// handle's tally.
#[test]
fn the_kind_set_asks_its_one_patch_and_stands_on_its_answer() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let answer = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"type":{"name":"Task"}}"#.to_vec(),
    });
    let (got, asked) = through(vec![answer], || {
        tickets.set_kind(key(), Some(wit_site::Kind::Task))
    });
    got.expect("the kind set");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// The target set reads the issue first and, finding another milestone
/// on it, sends its one `PATCH`; the answer that names the milestone
/// asked stands, with nothing on the tally.
#[test]
fn the_target_set_reads_the_issue_first_and_sends_one_patch() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let issue = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0,"milestone":null}"#.to_vec(),
    });
    let answer = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"milestone":{"number":3,"title":"Q1","state":"open","due_on":null}}"#
            .to_vec(),
    });
    let (got, asked) = through(vec![issue, answer], || {
        tickets.set_target(key(), Some("3".to_string()))
    });
    got.expect("the target set");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// A target the issue already has is done with the read alone: the
/// issue is asked, nothing is sent.
#[test]
fn a_target_already_there_is_done_with_nothing_sent() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let issue = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0,"milestone":{"number":3,"title":"Q1","state":"open","due_on":null}}"#.to_vec(),
    });
    let (got, asked) = through(vec![issue], || {
        tickets.set_target(key(), Some("3".to_string()))
    });
    got.expect("the target already there");
    assert_eq!(asked.len(), 1, "the set asked beyond the read: {asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// The assign reads the account first and sends its one `POST`: the
/// account read, then the assignees post whose answer lists the account
/// asked. Two asks, one of them a write, with nothing on the tally.
#[test]
fn the_assign_reads_the_account_first_and_sends_one_post() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let account = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id":102,"login":"Bob","type":"User"}"#.to_vec(),
    });
    let posted = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"number":7,"assignees":[{"id":102,"login":"Bob"}]}"#.to_vec(),
    });
    let (got, asked) = through(vec![account, posted], || {
        tickets.assign(key(), "102".to_string())
    });
    got.expect("the ticket assigned");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[1].method, "POST");
    let body = String::from_utf8(asked[1].body.clone().expect("a body"));
    assert_eq!(body.expect("text"), r#"{"assignees":["Bob"]}"#);
    assert!(tickets.take_reports().is_empty());
}

/// A bot is not assignable: the account is read, nothing is sent, and
/// the refusal is one row of the handle's tally.
#[test]
fn an_assign_of_a_bot_is_refused_with_nothing_sent() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let account = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id":900,"login":"tehas-bot[bot]","type":"Bot"}"#.to_vec(),
    });
    let (got, asked) = through(vec![account], || tickets.assign(key(), "900".to_string()));
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(world::Refusal::Invalid))
        ),
        "{got:?}"
    );
    assert_eq!(asked.len(), 1, "the post was sent after all: {asked:?}");
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
}

/// An answer that drops the assignee without a word is refused: the
/// write never rests on its status alone, and the refusal is one row.
#[test]
fn an_assign_whose_answer_drops_the_assignee_is_refused() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let account = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id":102,"login":"Bob","type":"User"}"#.to_vec(),
    });
    let posted = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"number":7,"assignees":[]}"#.to_vec(),
    });
    let (got, asked) = through(vec![account, posted], || {
        tickets.assign(key(), "102".to_string())
    });
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(world::Refusal::Invalid))
        ),
        "{got:?}"
    );
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// A part added reads the child's parent and the child, and posts once
/// to the parent's sub-issues, carrying the figure the child's own read
/// answered: three asks, one of them a write, with nothing on the tally.
#[test]
fn the_add_part_reads_the_parent_and_the_child_and_posts_once() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let no_parent = Ok(Answer {
        status: 404,
        headers: Vec::new(),
        body: br#"{"message":"Not Found"}"#.to_vec(),
    });
    let child = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id":3001230012,"number":12,"html_url":"https://github.com/acme/widget/issues/12","title":"Part","body":"","state":"open","comments":0}"#.to_vec(),
    });
    let posted = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"id":3001230007,"number":7,"title":"Plan","state":"open"}"#.to_vec(),
    });
    let (got, asked) = through(vec![no_parent, child, posted], || {
        tickets.add_part(key(), wit_site::TicketKey::Number("12".to_string()))
    });
    got.expect("the part added");
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert_eq!(asked[0].method, "GET");
    assert_eq!(asked[1].method, "GET");
    assert_eq!(asked[2].method, "POST");
    let body = String::from_utf8(asked[2].body.clone().expect("a body"));
    assert_eq!(body.expect("text"), r#"{"sub_issue_id":3001230012}"#);
    assert!(tickets.take_reports().is_empty());
}

/// A child whose parent is the ticket asked is done with the reads and
/// nothing sent: the parent is asked, and the child's own read names
/// the repository the parent's number must stand in before the wait is
/// called done.
#[test]
fn a_part_already_there_is_done_with_nothing_sent() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let parent = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0}"#.to_vec(),
    });
    let child = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id":3001230012,"number":12,"html_url":"https://github.com/acme/widget/issues/12","title":"Part","body":"","state":"open","comments":0}"#.to_vec(),
    });
    let (got, asked) = through(vec![parent, child], || {
        tickets.add_part(key(), wit_site::TicketKey::Number("12".to_string()))
    });
    got.expect("the part already there");
    assert_eq!(asked.len(), 2, "the post asked beyond the reads: {asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// Another parent is refused and the child is never moved: the parent
/// is asked once, nothing else is asked, and the refusal is one row.
#[test]
fn another_parent_is_refused_and_the_child_never_moves() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let parent = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":9,"html_url":"https://github.com/acme/widget/issues/9","title":"Other","body":"","state":"open","comments":0}"#.to_vec(),
    });
    let (got, asked) = through(vec![parent], || {
        tickets.add_part(key(), wit_site::TicketKey::Number("12".to_string()))
    });
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(world::Refusal::Invalid))
        ),
        "{got:?}"
    );
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// A ticket asked to be its own part is refused the cycle before any
/// request, and the refusal is one row.
#[test]
fn a_ticket_asked_to_be_its_own_part_is_refused_unasked() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let (got, asked) = through(Vec::new(), || tickets.add_part(key(), key()));
    assert!(
        matches!(got, Err(wit_site::Outcome::Refused(world::Refusal::Cycle))),
        "{got:?}"
    );
    assert!(asked.is_empty(), "the cycle asked the host: {asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// The issue `number`, its `id` figure, as a read of the issue answers.
fn issue_answer(number: u64, id: u64) -> Result<Answer, Error> {
    Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: format!(
            r#"{{"id":{id},"number":{number},"html_url":"https://github.com/acme/widget/issues/{number}","title":"Plan","body":"","state":"open","comments":0}}"#
        )
        .into_bytes(),
    })
}

/// The waiting list of an issue, as the blocked-by read answers it:
/// one member per number asked.
fn waiting(numbers: &[u64]) -> Result<Answer, Error> {
    let list: Vec<String> = numbers
        .iter()
        .map(|n| format!(r#"{{"id":30012300{n},"number":{n}}}"#))
        .collect();
    Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: format!("[{}]", list.join(",")).into_bytes(),
    })
}

/// The wait begun reads both issues and both waiting lists, and posts
/// once to the issue's blocked-by list, carrying the figure the other
/// issue's read answered its `id` by: five asks, one of them a write,
/// with nothing on the tally.
#[test]
fn the_wait_on_reads_both_issues_and_posts_the_figure_it_answered() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let posted = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"id":3001230007,"number":7,"title":"Plan","state":"open"}"#.to_vec(),
    });
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[]),
            waiting(&[]),
            posted,
        ],
        || {
            tickets.wait_on(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    got.expect("the ticket made to wait");
    assert_eq!(asked.len(), 5, "{asked:?}");
    assert!(asked[..4].iter().all(|r| r.method == "GET"), "{asked:?}");
    assert_eq!(asked[4].method, "POST");
    let body = String::from_utf8(asked[4].body.clone().expect("a body"));
    assert_eq!(body.expect("text"), r#"{"issue_id":3001230008}"#);
    assert!(tickets.take_reports().is_empty());
}

/// A wait already there is done with nothing sent: the reads of both
/// issues and both waiting lists go, the post does not.
#[test]
fn a_wait_already_there_is_done_with_nothing_sent() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[8]),
            waiting(&[]),
        ],
        || {
            tickets.wait_on(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    got.expect("the wait already there");
    assert_eq!(asked.len(), 4, "the post asked beyond the reads: {asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// A wait that would close a loop is refused the cycle: the reads go,
/// the post does not, and the refusal is one row of the tally.
#[test]
fn a_wait_that_would_close_a_loop_is_refused_and_never_posts() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[]),
            waiting(&[7]),
        ],
        || {
            tickets.wait_on(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    assert!(
        matches!(got, Err(wit_site::Outcome::Refused(world::Refusal::Cycle))),
        "{got:?}"
    );
    assert_eq!(asked.len(), 4, "the post went after the cycle: {asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// A ticket asked to wait on itself is refused the cycle before any
/// request, and a change is refused as unsupported before any request
/// too: one row of the tally each, and the host asked nothing.
#[test]
fn a_ticket_asked_to_wait_on_itself_or_a_change_is_refused_unasked() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let (got, asked) = through(Vec::new(), || {
        tickets.wait_on(
            key(),
            wit_site::Item::Ticket(wit_site::TicketKey::Number("7".to_string())),
        )
    });
    assert!(
        matches!(got, Err(wit_site::Outcome::Refused(world::Refusal::Cycle))),
        "{got:?}"
    );
    assert!(asked.is_empty(), "the cycle asked the host: {asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
    let (got, asked) = through(Vec::new(), || {
        tickets.wait_on(key(), wit_site::Item::Change("31".to_string()))
    });
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(world::Refusal::Unsupported))
        ),
        "{got:?}"
    );
    assert!(asked.is_empty(), "the change asked the host: {asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// The answer of the post that is not one issue
/// is refused as unread, once, on the handle's tally: the write does
/// not rest on its status alone.
#[test]
fn a_wait_whose_answer_is_no_issue_is_refused() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let posted = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"issue":{"number":7},"blocking_issue":{"number":8}}"#.to_vec(),
    });
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[]),
            waiting(&[]),
            posted,
        ],
        || {
            tickets.wait_on(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Unread(world::Unread::Malformed))
        ),
        "{got:?}"
    );
    assert_eq!(asked.len(), 5, "{asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// The take off of a wait reads both issues and both waiting lists, and
/// sends once to the waiting list, its path carrying the figure the
/// other issue's read answered its `id` by: five asks, one of them a
/// write, with nothing on the tally.
#[test]
fn the_stop_waiting_reads_both_and_removes_the_figure_it_answered() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let removed = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"id":3001230007,"number":7,"title":"Plan","state":"open"}"#.to_vec(),
    });
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[8]),
            waiting(&[]),
            removed,
        ],
        || {
            tickets.stop_waiting(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    got.expect("the ticket taken off its wait");
    assert_eq!(asked.len(), 5, "{asked:?}");
    assert!(asked[..4].iter().all(|r| r.method == "GET"), "{asked:?}");
    assert_eq!(asked[4].method, "DELETE");
    assert_eq!(
        asked[4].path,
        "/repos/{owner}/{repo}/issues/{no}/dependencies/blocked_by/{issue_id}"
    );
    assert!(asked[4].body.is_none(), "the remove carries a body");
    assert!(tickets.take_reports().is_empty());
}

/// A wait that is not there is done with the reads alone: both issues
/// and both waiting lists go, the remove does not.
#[test]
fn a_wait_not_there_is_taken_off_with_nothing_sent() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[]),
            waiting(&[7]),
        ],
        || {
            tickets.stop_waiting(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    got.expect("the wait not there");
    assert_eq!(
        asked.len(),
        4,
        "the remove asked beyond the reads: {asked:?}"
    );
    assert!(tickets.take_reports().is_empty());
}

/// A ticket asked to stop waiting on itself is refused the cycle before
/// any request, and a change is refused as unsupported before any read
/// too: one row of the tally each, and the host asked nothing.
#[test]
fn a_ticket_asked_to_stop_waiting_on_itself_or_a_change_is_refused_unasked() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let (got, asked) = through(Vec::new(), || {
        tickets.stop_waiting(
            key(),
            wit_site::Item::Ticket(wit_site::TicketKey::Number("7".to_string())),
        )
    });
    assert!(
        matches!(got, Err(wit_site::Outcome::Refused(world::Refusal::Cycle))),
        "{got:?}"
    );
    assert!(asked.is_empty(), "the cycle asked the host: {asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
    let (got, asked) = through(Vec::new(), || {
        tickets.stop_waiting(key(), wit_site::Item::Change("31".to_string()))
    });
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(world::Refusal::Unsupported))
        ),
        "{got:?}"
    );
    assert!(asked.is_empty(), "the change asked the host: {asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// The answer of the remove that is not one issue
/// is refused as unread, once, on the handle's tally: the write
/// does not rest on its status alone.
#[test]
fn a_take_off_whose_answer_is_no_issue_is_refused() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let removed = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"issue":{"number":7},"blocking_issue":{"number":8}}"#.to_vec(),
    });
    let (got, asked) = through(
        vec![
            issue_answer(7, 3001230007),
            issue_answer(8, 3001230008),
            waiting(&[8]),
            waiting(&[]),
            removed,
        ],
        || {
            tickets.stop_waiting(
                key(),
                wit_site::Item::Ticket(wit_site::TicketKey::Number("8".to_string())),
            )
        },
    );
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Unread(world::Unread::Malformed))
        ),
        "{got:?}"
    );
    assert_eq!(asked.len(), 5, "{asked:?}");
    assert_eq!(tickets.take_reports().len(), 1);
}

/// A milestone made asks its one `POST` and answers its number, the
/// target's id; nothing reaches the tally.
#[test]
fn a_made_target_answers_the_number_of_its_one_post() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let made = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"number":5,"title":"Q1","state":"open","due_on":"2026-12-31T12:00:00Z"}"#
            .to_vec(),
    });
    let (got, asked) = through(vec![made], || tickets.new_target("Q1".to_string(), None));
    assert_eq!(got.expect("the milestone made"), "5");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// A milestone closed asks its one `PATCH`; the answer that shows the
/// state asked stands, with nothing on the tally.
#[test]
fn an_edited_target_asks_its_one_patch_and_stands_on_its_answer() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let answer = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":1,"title":"Q1","state":"closed","due_on":null}"#.to_vec(),
    });
    let (got, asked) = through(vec![answer], || {
        tickets.edit_target("1".to_string(), wit_site::TargetEdit::Close)
    });
    got.expect("the milestone closed");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}
