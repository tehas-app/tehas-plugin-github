//! The closing words of a change's text, held to the factory's reading of
//! them: `closes_issue` of console/core/src/issue_pull.rs and `says_closes`
//! of console/github/src/port/code_host/change.rs, each case copied with
//! its expected answer from the factory's own laws (tehas-app/tehas-factory,
//! the revision the plugin's parity reads).

mod closing_before;

use github_adapter::closing::{closes_issue, says_closes};

/// The parity law of `closes_issue`: every case of the factory's
/// `a_body_closes_an_issue_only_when_a_word_of_closing_names_it`
/// (console/core/src/issue_pull.rs:128-158, the cases at :130-154), each
/// asked of #7 with the factory's expected answer.
#[test]
fn closes_issue_answers_every_factory_case_as_the_factory_does() {
    for (text, yes) in [
        ("Fixes #7.", true),
        ("Fixes #7", true),
        ("Closes #7", true),
        ("resolves #7 in one line", true),
        ("Resolved #7", true),
        ("close: #7", true),
        ("This fixes #7.", true),
        ("FIXED #7", true),
        ("Fixes #70.", false),
        ("see #7", false),
        ("Fixes #7x", false),
        ("Fixes#7", false),
        ("unfixes #7", false),
        ("some textfixes #7", false),
        ("This does not fix #7.", false),
        ("not fixed #7", false),
        ("no test fixes #7", false),
        ("never resolved #7", false),
        ("This doesn't fix #7.", false),
        ("it isn't fixed #7", false),
        ("nothing here, but it fixes #7", true),
        ("##7", false),
        ("", false),
    ] {
        assert_eq!(closes_issue(text, 7), yes, "{text:?} closes #7: {yes}");
    }
}

/// The bodies the factory's `names_change` law reads (issue_pull.rs:179-207,
/// the bodies at :186-201): what closes #7 there closes it here, the head
/// branch, which `closes_issue` does not read, left out.
#[test]
fn closes_issue_reads_the_factory_bodies_of_a_change_as_the_factory_does() {
    for (text, yes) in [
        ("Fixes #7.", true),
        ("Resolved #7", true),
        ("fixes:#7", true),
        ("", false),
        ("see #7", false),
        ("Fixes #70.", false),
        ("see issue #70 and fix #7x", false),
        ("some textfixes #7", false),
        ("This does not fix #7.", false),
        ("Fixes #7x", false),
    ] {
        assert_eq!(closes_issue(text, 7), yes, "{text:?} closes #7: {yes}");
    }
}

/// The parity law of `says_closes`: the factory's listed bodies
/// (console/github/tests/changes_bodies.rs:44-66), each read without its
/// own markers, and what the factory's law says each closes (:315-337).
/// #3's body is given as the reader leaves it, its marker taken out (:315).
#[test]
fn says_closes_answers_the_factory_bodies_as_the_factory_does() {
    let cases: [(&str, &[u64]); 5] = [
        ("Adds the parts list.", &[]),
        (
            "## Summary\n\nWidgets count their parts.\n\nFixes #7.",
            &[7],
        ),
        (
            "Notes only.\n\n> Fixes #8.\n\n```\nCloses #9\n```\n\nSee `fixes #10` in the guide.",
            &[8, 9],
        ),
        ("", &[]),
        ("Resolves #2", &[2]),
    ];
    for (text, closes) in cases {
        assert_eq!(says_closes(text), closes, "{text:?}");
    }
}

/// Each number once, in the order it first stands; a number no blueprint
/// can carry (0, or past a u64) names nothing, as the factory's
/// `BlueprintNo::new` and `parse` leave it out (change.rs:905-916).
#[test]
fn says_closes_names_each_blueprint_once_in_order_and_no_number_that_is_none() {
    assert_eq!(
        says_closes("Fixes #9, fixes #8 and fixes #9."),
        [9, 8],
        "each once, in order"
    );
    assert_eq!(says_closes("Fixes #0."), Vec::<u64>::new());
    assert_eq!(
        says_closes("Fixes #99999999999999999999999."),
        Vec::<u64>::new()
    );
    assert_eq!(
        says_closes("see #7, and #8 is not fixed"),
        Vec::<u64>::new()
    );
}

/// A departure from the factory, kept on purpose: the factory finds the
/// last word's start one byte past the white space before it
/// (issue_pull.rs:76-79), which is no character's boundary where that
/// white space is wider than a byte, and so stops. A text is the site's
/// and the component must answer every one: here the word starts past
/// the whole white space, and the reading is the one the factory means.
#[test]
fn a_wide_space_before_the_closing_word_is_read_and_never_stops_the_reader() {
    assert!(closes_issue("a\u{2003}fixes #7", 7));
    assert!(closes_issue("\u{3000}Closes #7.", 7));
    assert!(!closes_issue("a\u{2003}unfixes #7", 7));
    assert!(!closes_issue("does\u{2003}not\u{2003}fix #7", 7));
    assert_eq!(says_closes("x\u{a0}fixes #7 and\u{2003}closes #8"), [7, 8]);
}

/// The reader that reads a text once answers what the one before it
/// answered. Texts put together at
/// random from what either of them looks at, each number of pieces, the
/// same ones in each run.
#[test]
fn a_text_read_once_says_what_it_said_when_it_was_searched_for_each_reference() {
    const PIECES: [&str; 40] = [
        "#7",
        "#8",
        "#07",
        "#0",
        "#70",
        "#",
        "##7",
        "#7x",
        "#99999999999999999999999",
        "#18446744073709551615",
        "fix",
        "Fixes",
        "closes",
        "RESOLVED",
        "close",
        "unfixes",
        "not",
        "no",
        "never",
        "don't",
        "n't",
        "nothing",
        " ",
        " ",
        " ",
        " ",
        "  ",
        "\n",
        "\t",
        ".",
        ":",
        ",",
        ")",
        "\u{a0}",
        "\u{2003}",
        "\u{3000}",
        "\u{e9}",
        "\u{130}",
        "fixes #7",
        " closes #8.",
    ];
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |most: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state >> 33).unwrap() % most
    };
    let mut named = 0;
    for round in 0..200_000 {
        let text: String = (0..=round % 14)
            .map(|_| PIECES[next(PIECES.len())])
            .collect();
        let said = says_closes(&text);
        assert_eq!(said, closing_before::says_closes(&text), "{text:?}");
        for issue in [0, 7, 8, 70] {
            let closes = closes_issue(&text, issue);
            let before = closing_before::closes_issue(&text, issue);
            assert_eq!(closes, before, "{text:?} closes #{issue}");
        }
        named += usize::from(!said.is_empty());
    }
    assert!(named > 10_000, "only {named} of the texts close anything");
}

/// The processor time of this thread, in seconds: other programs do not
/// lengthen it.
fn spent() -> f64 {
    let stat = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
    let nanos: f64 = stat.split(' ').next().unwrap().parse().unwrap();
    nanos / 1e9
}

/// A text of the largest size that the site takes is read within the bound.
/// A short one first, so that a reader that does not keep it is red soon.
#[test]
fn a_text_of_the_largest_size_is_read_in_time() {
    for size in [4_000, 65_536] {
        let word = "x".repeat(size - 20);
        for text in [
            "#7.".repeat(size / 3),
            "#7 ".repeat(size / 3),
            "fixes #7.".repeat(size / 9),
            format!("{word}.#7.#8.#9"),
            format!("fix{}#7 #7", " ".repeat(size - 20)),
        ] {
            let begun = spent();
            says_closes(&text);
            let took = spent() - begun;
            let front: String = text.chars().take(12).collect();
            assert!(took < 1.0, "{front:?}, {size} signs: {took} s");
        }
    }
}
