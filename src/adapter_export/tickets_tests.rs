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
            ("tickets", "notes", "tickets.notes"),
            // The ticket realm: the history, the edits, the links, the
            // lists, the vocabulary, the search and the closers.
            ("tickets", "history", "IssueEvents"),
            ("tickets", "blockers", "IssueBlockers"),
            ("tickets", "parts", "IssueParts"),
            ("tickets", "recent", "SearchIssues"),
            ("tickets", "search", "SearchIssues"),
            ("tickets", "closed-since", "ClosedSince"),
            ("tickets", "kinds", "IssueTypes"),
            ("tickets", "marks", "LabelsWithIds"),
            ("tickets", "list", "IssueList"),
            ("tickets", "count", "SearchCount"),
            ("tickets", "several-with-closers", "IssuesWithClosers"),
            ("tickets", "several", "IssuesWithClosers"),
            // What a number names, and what each of several numbers
            // names, the one aliased question of the shared number space.
            ("tickets", "what-is", "Items"),
            ("tickets", "what-are", "Items"),
            ("tickets", "ticket", "issues.get"),
            ("tickets", "ticket-beside", "IssueFirst"),
            ("tickets", "ticket-seen", "repos.get"),
            // The targets, and the change whole and its three lists.
            ("tickets", "targets", "tickets.targets"),
            // What one account opened since a time, the rest list with
            // the account's word as its creator.
            ("tickets", "filed-by", "tickets.filed_by"),
        ];
        let got = served_of("tickets");
        assert_eq!(got, want);
    }
