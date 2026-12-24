use super::super::wit_site::GuestCodeHostWrites;
use super::*;

/// Whether the tally holds one row alone, the ports'
/// `Refused(Unsupported)` met `calls` times.
fn refusals(rows: &[wit_site::Report], calls: u32) -> bool {
    rows.len() == 1 && rows[0].calls == calls && unsupported(&Err::<(), _>(rows[0].outcome))
}

/// The one write world 3.1.0 added that this component does not serve
/// yet, `set-draft`: it answers the ports' `Refused(Unsupported)`, and
/// nothing is sent (tehas-app/tehas-plugin-github#372). Once served, it
/// leaves this law.
#[test]
fn set_draft_is_refused_with_nothing_sent() {
    name_the_instance();
    let no = || "7".to_string();

    let writes = CodeHostWrites {
        by: by(),
        ..Default::default()
    };
    for draft in [true, false] {
        assert!(refused_unasked(|| writes.set_draft(no(), draft)));
    }
    let rows = GuestCodeHostWrites::take_reports(&writes);
    assert!(refusals(&rows, 2), "{rows:?}");
}

/// The reads the world adds that this component does not serve yet, the
/// names of the labels, since when a ticket is a part, and several work
/// items: each answers the ports' `Refused(Unsupported)`, a read of keys
/// for every key in the order asked and recorded once, and nothing is
/// sent. No key asks nothing and records nothing. A read once served
/// leaves this law.
#[test]
fn the_reads_not_served_yet_are_refused_with_nothing_sent() {
    name_the_instance();
    let keys: Vec<_> = ["9", "7", "9"]
        .map(|n| wit_site::TicketKey::Number(n.to_string()))
        .into();
    let asked = format!("{keys:?}");
    let ask = || board_ask(any_filter());

    let tickets = Tickets::default();
    assert!(refused_unasked(|| tickets.label_names(5)));
    let (got, sent) = through(Vec::new(), || tickets.parts_since(keys.clone()));
    assert!(sent.is_empty(), "{sent:?}");
    assert!(got.iter().all(|(_, answer)| unsupported(answer)));
    let answered: Vec<_> = got.into_iter().map(|(key, _)| key).collect();
    assert_eq!(format!("{answered:?}"), asked);
    assert!(tickets.parts_since(Vec::new()).is_empty());
    let rows = GuestTickets::take_reports(&tickets);
    assert!(refusals(&rows, 2), "{rows:?}");

    let board = Board::default();
    let (got, sent) = through(Vec::new(), || board.work_items(keys.clone(), ask()));
    assert!(sent.is_empty(), "{sent:?}");
    assert!(got.iter().all(|(_, answer)| unsupported(answer)));
    let answered: Vec<_> = got.into_iter().map(|(key, _)| key).collect();
    assert_eq!(format!("{answered:?}"), asked);
    assert!(board.work_items(Vec::new(), ask()).is_empty());
    let rows = GuestBoard::take_reports(&board);
    assert!(refusals(&rows, 1), "{rows:?}");
}

/// What the reads of a handle do not tell goes by the actor it was opened
/// by, on both ports, with no request: nothing is named for the factory's
/// own account, by its own token or a given one, and both words for a
/// person and for every other actor.
#[test]
fn only_the_factorys_own_handles_name_nothing_untold() {
    use super::super::wit_site::GuestBlueprints;
    let key = || "someone".to_string();
    let both = "[Untold::TextEdits, Untold::Closes]";
    for (by, want) in [
        (wit_site::Actor::Ours(world::Scope::Full), "[]"),
        (wit_site::Actor::Ours(world::Scope::Cycle), "[]"),
        (wit_site::Actor::Given(key()), "[]"),
        (wit_site::Actor::Person(key()), both),
        (wit_site::Actor::Operator, both),
        (wit_site::Actor::Deploy(key()), both),
        (wit_site::Actor::Anonymous, both),
    ] {
        let host = CodeHost {
            by: Some(by.clone()),
            ..Default::default()
        };
        let blueprints = Blueprints {
            by: Some(by.clone()),
            ..Default::default()
        };
        let (told, sent) = through(Vec::new(), || (host.untold(), blueprints.untold()));
        assert!(sent.is_empty(), "{sent:?}");
        assert_eq!(format!("{:?}", told.0), want, "{by:?}");
        assert_eq!(format!("{:?}", told.1), want, "{by:?}");
    }
}
