    use super::*;
    use super::super::wit_site::GuestCodeHostWrites;
    use super::Answer;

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
