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
