use super::tests::{refused, served_of};
use super::*;
use wit_site::GuestCodeHost;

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
            ("code_host", "releases", "code_host.releases"),
            ("code_host", "branch", "Branch"),
            ("code_host", "resolve-tag", "OneTag"),
            ("code_host", "tags", "Tags"),
            ("code_host", "branch-checks", "BranchChecks"),
            // The board's files, which the code host answers.
            ("code_host", "changed-files", "BoardMoreFiles"),
            // The code host realm: the changes page on the document of
            // its filter, and the change's timeline.
            ("code_host", "changes", "PullsList"),
            ("code_host", "changes-viewer", "PullsListViewer"),
            ("code_host", "changes-numbers", "PullsByNumber"),
            ("code_host", "changes-numbers-viewer", "PullsByNumberViewer"),
            ("code_host", "activity", "PullEvents"),
            // The changes with their bodies.
            ("code_host", "changes-bodies", "PullsListBodies"),
            (
                "code_host",
                "changes-viewer-bodies",
                "PullsListViewerBodies",
            ),
            ("code_host", "changes-numbers-bodies", "PullsByNumberBodies"),
            (
                "code_host",
                "changes-numbers-viewer-bodies",
                "PullsByNumberViewerBodies",
            ),
            // The reads of one repository and one issue over rest.
            ("code_host", "facts", "repos.get"),
            ("code_host", "remote", "repos.get"),
            ("code_host", "change", "pulls.get"),
            ("code_host", "change-comments", "tickets.notes"),
            ("code_host", "change-files", "BoardMoreFiles"),
            ("code_host", "change-reviews", "pulls.reviews"),
            ("code_host", "change-notes", "pulls.review_comments"),
            ("code_host", "change-edits", "ChangeEdits"),
            ("code_host", "reviews", "pulls.reviews"),
            ("code_host", "review-comments", "pulls.review_comments"),
            ("code_host", "conversation", "tickets.notes"),
            // The releases singles, the file and the tarball the sinks
            // answer, and the board's work item under the board's name.
            ("code_host", "release", "code_host.release"),
            ("code_host", "latest-release", "code_host.latest_release"),
            ("code_host", "latest-release-seen", "repos.get"),
            ("code_host", "recent-releases", "code_host.recent_releases"),
            ("code_host", "download", "code_host.release"),
            ("code_host", "download-file", "code_host.release_file"),
            ("code_host", "archive", "code_host.source_archive"),
        ];
        let got = served_of("code_host");
        assert_eq!(got, want);
    }

    /// The reads with no reader and no route answer the ports'
    /// `Refused(Unsupported)`, recorded, with nothing asked: the changes
    /// and their comments a cursor resumes after, the tickets closed
    /// since a time and a target's tickets, whose lists read no blocker,
    /// part or mention beside them.
    #[test]
    fn the_reads_without_a_reader_refuse() {
        let code = CodeHost::default();
        refused(
            &code
                .delta(None, 5)
                .expect_err("no document answers the changes a cursor resumes after"),
        );
    }
