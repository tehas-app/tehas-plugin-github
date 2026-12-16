use super::tests::{any_filter, board_ask, refused, served_of};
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
    #[test]
    fn the_served_reads_are_the_reads_the_component_answers() {
        let want: Vec<(&str, &str, &str)> = vec![
            // The board realm: the queue page, the aliased blockers and
            // the open changes.
            ("board", "open-work", "OpenWork"),
            ("board", "as-blockers", "ItemsWithState"),
            ("board", "open-changes", "BoardPulls"),
            ("board", "open-changes-files", "BoardPullsFiles"),
            ("board", "work-item", "issues.get"),
            ("board", "work-item-beside", "IssueFirst"),
            ("board", "work-item-edit", "BodyEdit"),
            ("board", "work-item-seen", "repos.get"),
        ];
        let got = served_of("board");
        assert_eq!(got, want);
    }

    /// The reads with no reader and no route answer the ports'
    /// `Refused(Unsupported)`, recorded, with nothing asked: the changes
    /// and their comments a cursor resumes after, the tickets closed
    /// since a time and a target's tickets, whose lists read no blocker,
    /// part or mention beside them.
    #[test]
    fn the_reads_without_a_reader_refuse() {
        let board = Board::default();
        refused(
            &board
                .closed_work(board_ask(any_filter()), 0, 5)
                .expect_err("no document answers the closed queue whole"),
        );
        refused(
            &board
                .target_work(board_ask(any_filter()), "3".to_string(), 5)
                .expect_err("no document answers a target's queue whole"),
        );
    }
