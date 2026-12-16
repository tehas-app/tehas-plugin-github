use super::tests::{RefusedCall, by, created, edit, held, law};
use super::*;
use wit_site::GuestBlueprintWrites;

    /// Every write method on an opened handle answers the ports'
    /// `Refused(Unsupported)` while its realm has not landed, and every
    /// method the release does not serve answers it for good: the served
    /// ones through their realm module's function, the rest through the
    /// gates. None asks the host anything, though the fake host would
    /// answer every request with a 201, and each call is one count of the
    /// handle's one row on its tally. The law that the handles open is the
    /// interface test `tests/writes_open.rs`, which drives them through
    /// the world's own resource imports.
    #[test]
    fn every_write_on_an_opened_handle_is_refused_unasked_and_recorded() {
        let blueprints = BlueprintWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let mut blueprint_calls: Vec<RefusedCall<BlueprintWrites>> = vec![(
            "close",
            held(|h: &BlueprintWrites| h.close("3".to_string(), true)),
        )];
        // The comment edit is held here only while its switch is off;
        // served, a handle of any actor but ours is `Forbidden` (the law
        // `a_served_comment_edit_through_another_handle_is_forbidden_unasked`).
        if !writes_blueprints::EDIT_COMMENT_SERVED {
            blueprint_calls.push((
                "edit-comment",
                held(move |h: &BlueprintWrites| {
                    h.edit_comment(
                        "9".to_string(),
                        "body".to_string(),
                        edit(),
                        "r1".to_string(),
                    )
                }),
            ));
        }
        law(
            &blueprints,
            blueprint_calls,
            BlueprintWrites::take_reports,
            created,
        );
    }
