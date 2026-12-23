use super::super::wit_site::{GuestCodeHost, GuestCodeHostWrites, GuestRuns};
use super::*;

/// Whether the tally holds one row alone, the ports'
/// `Refused(Unsupported)` met `calls` times.
fn refusals(rows: &[wit_site::Report], calls: u32) -> bool {
    rows.len() == 1 && rows[0].calls == calls && unsupported(&Err::<(), _>(rows[0].outcome))
}

/// What world 3.1.0 added and this component does not serve yet: each
/// method answers the ports' `Refused(Unsupported)`, and nothing is sent
/// (tehas-app/tehas-plugin-github#372). A method served leaves this law.
#[test]
fn the_methods_world_3_1_0_added_are_refused_with_nothing_sent() {
    name_the_instance();
    let no = || "7".to_string();
    let head = || "e1".repeat(20);

    let host = CodeHost::default();
    assert!(refused_unasked(|| host.diff(no(), "1048576".to_string())));
    assert!(refused_unasked(|| host.merge_ways()));
    let rows = GuestCodeHost::take_reports(&host);
    assert!(refusals(&rows, 2), "{rows:?}");

    let writes = CodeHostWrites {
        by: by(),
        ..Default::default()
    };
    for draft in [true, false] {
        assert!(refused_unasked(|| writes.set_draft(no(), draft)));
    }
    for how in [
        wit_site::MergeHow::Merge,
        wit_site::MergeHow::Squash,
        wit_site::MergeHow::Rebase,
        wit_site::MergeHow::Site,
    ] {
        for subject in [None, Some("a subject".to_string())] {
            for drop_head in [false, true] {
                assert!(refused_unasked(|| {
                    writes.merge_as(no(), head(), how, subject.clone(), drop_head)
                }));
            }
        }
    }
    let rows = GuestCodeHostWrites::take_reports(&writes);
    assert!(refusals(&rows, 18), "{rows:?}");

    assert!(refused_unasked(|| {
        Runs::open(by().expect("an actor"), "cycle.report".to_string())
    }));
    let runs = Runs::default();
    let every = wit_site::RunFilter {
        head_commit: None,
        branch: None,
        workflow: None,
    };
    assert!(refused_unasked(|| runs.list_runs(every, 10)));
    assert!(refused_unasked(|| runs.run("30433642".to_string())));
    let rows = GuestRuns::take_reports(&runs);
    assert!(refusals(&rows, 2), "{rows:?}");
}
