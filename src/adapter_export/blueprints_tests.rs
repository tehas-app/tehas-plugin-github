use super::tests::{answered, served_of, through, word};
use super::*;
use wit_site::GuestBlueprints;

    /// The rest read of issue `no`, its title naming the number and its
    /// body as given: the answer one blueprint read meets, its two times
    /// one so the read holds at the issue's read alone.
    fn issue_answer(no: u64, body: &str) -> Vec<u8> {
        format!(
            r#"{{"number":{no},"html_url":"https://github.com/acme/widget/issues/{no}","title":"plan {no}","body":"{body}","state":"open","labels":[],"assignees":[],"comments":2,"created_at":"2026-02-02T09:00:00Z","updated_at":"2026-02-02T09:00:00Z"}}"#
        )
        .into_bytes()
    }

    /// The batch of single reads: `several` answers every asked number
    /// with the blueprint read of its own, at the depth asked, in the
    /// order asked, each number with its own answer: one failed number
    /// fails its answer alone, recorded, the others keeping theirs, and
    /// an empty batch asks no host at all.
    #[test]
    fn several_answers_each_number_with_its_own_blueprint_read() {
        let depth = || wit_site::Depth::Cut(world::DepthCut { notes: 0 });
        let nos = || vec!["7".to_string(), "31".to_string()];
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let (got, asked) = through(
            vec![
                answered(200, &[], &issue_answer(7, "first")),
                answered(200, &[], &issue_answer(31, "second")),
            ],
            || Blueprints::default().several(nos(), depth()),
        );
        assert_eq!(asked.len(), 2, "one blueprint read each: {asked:?}");
        let keys: Vec<&str> = got.iter().map(|(no, _)| no.as_str()).collect();
        assert_eq!(keys, ["7", "31"], "the order kept");
        let titles: Vec<String> = got
            .iter()
            .map(|(_, answer)| answer.as_ref().expect("answered").title.clone())
            .collect();
        assert_eq!(titles, ["plan 7", "plan 31"]);
        // A failed number fails its answer alone, recorded once, the
        // others keeping theirs.
        let handle = Blueprints::default();
        let (got, asked) = through(
            vec![
                answered(404, &[], b""),
                answered(200, &[], &issue_answer(31, "second")),
            ],
            || handle.several(nos(), depth()),
        );
        assert_eq!(
            asked.len(),
            2,
            "the failed number is read as the others: {asked:?}"
        );
        assert_eq!(
            word(got[0].1.as_ref().expect_err("the failure")),
            not_found
        );
        assert_eq!(got[1].1.as_ref().expect("the survivor").title, "plan 31");
        let rows = Blueprints::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
        assert_eq!(rows[0].calls, 1);
        // No number asks nothing of the site.
        let (got, asked) = through(
            vec![answered(200, &[], &issue_answer(7, "first"))],
            || Blueprints::default().several(Vec::new(), depth()),
        );
        assert!(asked.is_empty(), "the empty batch asks no host: {asked:?}");
        assert!(got.is_empty());
    }

    /// The blueprint's own files: `attachments` reads the blueprint of
    /// the number as `blueprint` reads it at the depth of no notes and
    /// answers the files its body links to on the site's own store, in
    /// the site's form: the same words the pure `attachments-in` gives,
    /// so the ids are the same for the same text. The files ask no
    /// request of their own, a body of no store link answers nothing,
    /// and a blueprint that failed fails the whole answer, recorded.
    #[test]
    fn attachments_answers_the_files_the_blueprints_body_links_to() {
        let links = "see https://github.com/user-attachments/files/3/log.txt and \
                     https://github.com/acme/widget/assets/7/deadbeef";
        let (got, asked) = through(
            vec![answered(200, &[], &issue_answer(7, links))],
            || Blueprints::default().attachments("7".to_string()),
        );
        assert_eq!(
            asked.len(),
            1,
            "the blueprint's read alone, none for the files: {asked:?}"
        );
        let files = got.expect("the files");
        assert_eq!(files.len(), 2, "{files:?}");
        assert_eq!(
            files[0].id,
            "https://github.com/user-attachments/files/3/log.txt"
        );
        assert_eq!(files[0].name.as_deref(), Some("log.txt"));
        assert_eq!(
            files[1].id,
            "https://github.com/acme/widget/assets/7/deadbeef"
        );
        assert_eq!(files[1].name, None);
        let want = crate::web_words::attachments_in(links);
        assert_eq!(
            format!("{files:?}"),
            format!("{want:?}"),
            "the same words attachments-in gives for the same text"
        );
        // A body of no store link answers nothing, the read still whole.
        let (got, asked) = through(
            vec![answered(200, &[], &issue_answer(7, "plain text, no links"))],
            || Blueprints::default().attachments("7".to_string()),
        );
        assert_eq!(asked.len(), 1);
        assert!(got.expect("no files").is_empty());
        // A blueprint that failed fails the whole answer, recorded.
        let handle = Blueprints::default();
        let (got, asked) = through(vec![answered(404, &[], b"")], || {
            handle.attachments("7".to_string())
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(
            word(&got.expect_err("the failed blueprint")),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound))
        );
        let rows = Blueprints::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].calls, 1);
    }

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
            // The blueprint realm: its edits, beside the tickets' notes,
            // its batch of single reads, and the blueprint's own files.
            ("blueprints", "search", "SearchIssues"),
            ("blueprints", "body-edits", "BodiesHistory"),
            ("blueprints", "body-edits-of", "BodiesHistory"),
            ("blueprints", "body-edits-together", "BodiesHistory"),
            ("blueprints", "blueprint", "issues.get"),
            ("blueprints", "blueprint-edit", "BodyEdit"),
            ("blueprints", "blueprint-notes", "tickets.notes"),
            ("blueprints", "comments", "issues.get"),
            ("blueprints", "comments-by-id", "comments.get"),
            ("blueprints", "several", "issues.get"),
            ("blueprints", "attachments", "issues.get"),
        ];
        let got = served_of("blueprints");
        assert_eq!(got, want);
    }
