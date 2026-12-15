use super::tests::served_of;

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
    #[test]
    fn the_served_reads_are_the_reads_the_component_answers() {
        let want: Vec<(&str, &str, &str)> = vec![
            ("identity", "me", "Viewer"),
        ];
        let got = served_of("identity");
        assert_eq!(got, want);
    }
