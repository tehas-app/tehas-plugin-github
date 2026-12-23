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
