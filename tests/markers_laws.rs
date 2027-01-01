//! The reader of markers held to the factory's own laws: the row shapes
//! that stood without a law, and the dead text wall of v2.1.3
//! `markers_dead.rs` and the quote and code law of its `markers.rs`,
//! each named for its rule, read as item 7's own text. A marker standing
//! inside a block quote or inside code is no marker, and dead text holds
//! no marker. The constructs the served reads never meet (an HTML block,
//! an escaped wrapper, a link's destination, a table, a list's nesting)
//! stay where the factory holds them, as the reader's header says.

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::reads_rest;

const SIG: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const M: &str = "<!-- tehas:finish issue=7 result=opened -->";

fn shape(m: &wit::Marker) -> String {
    format!("{m:?}")
}

fn one(got: &(String, Vec<wit::Marker>)) -> Option<String> {
    got.1.first().filter(|_| got.1.len() == 1).map(shape)
}

fn read(text: &str) -> (String, Vec<wit::Marker>) {
    reads_rest::read_markers_of(text, Some(7))
}

/// The debug text of the unreadable form of a row of the table.
fn bad(kind: wit_out::MarkerKind) -> String {
    let m = wit::Marker::Unreadable(wit_out::MarkerUnreadable { kind });
    format!("{m:?}")
}

fn blocked(by: &[String]) -> wit::Marker {
    wit::Marker::Blocked(wit_out::MarkerBlocked {
        by: by
            .iter()
            .map(|n| wit_out::RefTicketKey::Here(wit_out::TicketKey::Number(n.clone())))
            .collect(),
    })
}

fn finish() -> wit::Marker {
    wit::Marker::Finish(wit_out::FinishMarker {
        blueprint: "7".to_string(),
        result: wit_out::FinishResult::Opened,
        by_poll: false,
    })
}

fn park() -> wit::Marker {
    wit::Marker::Park(wit_out::ParkMarker {
        blueprint: "7".to_string(),
        step: "develop".to_string(),
        kind: String::new(),
        provider: true,
        sig: SIG.to_string(),
    })
}

fn nums(n: usize) -> Vec<String> {
    (1..=n).map(|i| i.to_string()).collect()
}

fn around(fields: &str) -> String {
    format!("Before.\n<!-- tehas:blocked by={fields} -->\nAfter.")
}

fn park_text(sig: &str) -> String {
    format!("<!-- tehas:park issue=7 step=develop kind= provider=1 sig={sig} -->")
}

/// `text` read whole: it holds no marker and keeps its bytes.
fn held(text: &str) {
    let got = read(text);
    assert!(got.1.is_empty(), "{text:?} holds no marker: {:?}", got.1);
    assert_eq!(got.0, text, "dead text keeps its bytes");
}

/// A `by=` list past the row's cap of twenty reads `Unreadable`, never cut.
#[test]
fn a_by_list_of_twenty_one_numbers_is_unreadable_and_never_cut() {
    let got = read(&around(&nums(21).join(",")));
    assert_eq!(one(&got), Some(bad(wit_out::MarkerKind::Blocked)));
    assert_eq!(got.0, "Before.\nAfter.", "the unreadable wrapper goes out");
    let want = nums(20);
    let got = read(&around(&want.join(",")));
    assert_eq!(one(&got), Some(shape(&blocked(&want))), "twenty, whole");
    assert_eq!(got.0, "Before.\nAfter.");
}

/// A part of a `by=` list is held to the number rule like the whole.
#[test]
fn a_by_part_that_is_empty_or_leads_with_zero_or_holds_ten_digits_is_unreadable() {
    for by in ["3,", ",3", "03", "3,04,5", "1234567890", "3,1234567890"] {
        let got = read(&around(by));
        assert_eq!(one(&got), Some(bad(wit_out::MarkerKind::Blocked)), "{by}");
        assert_eq!(got.0, "Before.\nAfter.", "{by} goes out of the text");
    }
}

/// A park marker malformed on the reading side is `Unreadable` of the
/// park kind: a wrong provider, a capital step, a word too many, a short sig.
#[test]
fn a_park_malformed_on_the_reading_side_is_unreadable_of_its_kind() {
    let whole = park_text(SIG);
    assert_eq!(one(&read(&whole)), Some(shape(&park())), "the form reads");
    for cut in [
        whole.replace("provider=1", "provider=2"),
        whole.replace("step=develop", "step=Develop"),
        whole.replace(" -->", " extra=1 -->"),
        park_text(&SIG[..63]),
    ] {
        let got = read(&cut);
        assert_eq!(one(&got), Some(bad(wit_out::MarkerKind::Park)), "{cut}");
        assert_eq!(got.0, "", "{cut} goes out of the text");
    }
}

/// A marker inside a block quote is no marker, wrapped or bare (v2.1.3
/// `markers.rs`, `a_marker_in_a_quote_or_in_code_is_no_marker`).
#[test]
fn a_marker_inside_a_block_quote_is_no_marker() {
    let q = "> <!-- tehas:blocked by=3 -->\n";
    let b = "  > as it said: tehas:blocked by=3\n";
    held(q);
    held(b);
}

/// A marker on a line that lazily continues a quote's paragraph is text
/// too (v2.1.3 `markers_dead.rs`, lazy continuation).
#[test]
fn a_marker_on_a_line_that_lazily_continues_a_quote_is_text() {
    for text in ["> quoted\nlazy {M}", "> quoted\nlazy\nmore {M}"] {
        held(&text.replace("{M}", M));
    }
}

/// A blank line ends the quote, and the marker after it is alive (v2.1.3
/// `markers_dead.rs`, the blank line ends the quote).
#[test]
fn a_blank_line_ends_the_quote_and_the_marker_after_it_reads() {
    let got = read(&format!("> quoted\n\n{M}"));
    assert_eq!(one(&got), Some(shape(&finish())), "after the blank");
    assert_eq!(got.0, "> quoted");
}

/// A marker indented as code after a blank line is text: four spaces and
/// a tab, at the start and on later lines (v2.1.3 `markers_dead.rs`).
#[test]
fn a_marker_in_an_indented_code_block_after_a_blank_line_is_text() {
    for text in [
        "para\n\n    {M}",
        "para\n\n\t{M}",
        "    {M}",
        "para\n\n    code\n\n    {M}",
    ] {
        held(&text.replace("{M}", M));
    }
}

/// The wall's edge under a paragraph: an indented line continues it and
/// its marker reads (v2.1.3 `markers_dead.rs`, paragraph continuation).
#[test]
fn a_line_indented_under_a_paragraph_continues_it_and_its_marker_reads() {
    let got = read(&format!("para\n    {M}"));
    assert_eq!(one(&got), Some(shape(&finish())), "indented reads");
    assert_eq!(got.0, "para");
}

/// A marker inside a fenced block is text, fences and all, open or never
/// closed (v2.1.3 `markers.rs`, the fenced rows of the quote and code law).
#[test]
fn a_marker_in_a_fenced_block_is_text() {
    for text in ["```\n{M}\n```\n", "```\nnever closed\n{M}\n"] {
        held(&text.replace("{M}", M));
    }
    held("~~~text\ntehas:blocked by=3\n~~~\nAfter.\n");
}

/// A marker inside a code span is text and its words stay, one backtick
/// or two (v2.1.3 `markers.rs`, the span rows of the quote and code law).
#[test]
fn a_marker_in_a_code_span_is_text_and_its_words_stay() {
    held("Write `<!-- tehas:blocked by=3 -->` to hold it.\n");
    held("Or ``tehas:blocked by=3`` bare.\n");
}

/// A code span across line ends holds its marker as code; a blank line
/// ends the paragraph so the marker reads (v2.1.3 `markers_dead.rs`).
#[test]
fn a_code_span_across_line_ends_holds_its_marker_as_code() {
    held(&format!("a `x\nb {M} `"));
    let after = read(&format!("a `x\n\nb {M} `"));
    assert_eq!(one(&after), Some(shape(&finish())), "blank ends the span");
}

/// The indent of a line counts in COLUMNS, not in characters: a tab
/// advances to the next fourth column (v2.1.3 `markers.rs`, `Cursor`),
/// four columns or more is indented code, three or less may open.
///
/// A marker behind a leading TAB stands at column four: it is indented
/// code, so it is text (v2.1.3 `markers.rs`, the indent of a line).
#[test]
fn a_marker_behind_a_leading_tab_is_text() {
    for text in ["\t{M}", "para\n\n\t{M}"] {
        held(&text.replace("{M}", M));
    }
}

/// A marker behind a space and a tab stands at column four too: the tab
/// advances to the next fourth column, so it is text.
#[test]
fn a_marker_behind_a_space_and_a_tab_is_text() {
    for text in [" \t{M}", "para\n\n \t{M}"] {
        held(&text.replace("{M}", M));
    }
}

/// A marker behind three spaces and a tab stands at column four: the
/// tab advances past the wall, so it is text.
#[test]
fn a_marker_behind_three_spaces_and_a_tab_is_text() {
    for text in ["   \t{M}", "para\n\n   \t{M}"] {
        held(&text.replace("{M}", M));
    }
}

/// A fence closes at a line of its marks indented three columns or
/// less: a tab before the closer stands at column four, so such a line
/// closes nothing and the marker behind it stays inside the fence
/// (v2.1.3 `markers.rs`, the fence closer).
#[test]
fn a_fence_closed_by_a_line_with_a_tab_before_the_closer_closes_nothing() {
    for text in ["```\na\n\t```\n{M}\n", "```\na\n  \t```\n{M}\n"] {
        held(&text.replace("{M}", M));
    }
    // The same bodies close, and the marker reads, when the closer
    // line carries spaces only: the tab, not the spaces, is what holds.
    let open = read("```\na\n```\n{M}\n".replace("{M}", M).as_str());
    assert_eq!(one(&open), Some(shape(&finish())), "a plain closer closes");
}

/// The wall spares the line start: a marker at the very start of its
/// line has no indent at all and still reads, tab rules and all.
#[test]
fn a_marker_at_the_very_line_start_still_reads() {
    let at_start = read(&format!("{M}\nAfter."));
    assert_eq!(one(&at_start), Some(shape(&finish())), "line start reads");
    assert_eq!(at_start.0, "After.");
    let in_middle = read(&format!("Before.\n{M}\nAfter."));
    assert_eq!(
        one(&in_middle),
        Some(shape(&finish())),
        "a plain line reads"
    );
}

/// The white-space columns exactly as the factory's reader counts them
/// (v2.1.3 `console/github/src/markers.rs`, `Cursor::indent`): a space
/// one column, a tab to the next fourth column. The reader and that
/// reading must say the same of every white prefix a marker can hide
/// behind: four columns or more is indented code and holds no marker,
/// three or less stands in a paragraph and the marker reads.
fn factory_columns(white: &str) -> usize {
    let mut col = 0;
    for b in white.bytes() {
        match b {
            b' ' => col += 1,
            b'\t' => col += 4 - col % 4,
            _ => break,
        }
    }
    col
}

/// Every white prefix of at most four characters, spaces and tabs: what
/// the factory's reader calls indented code the plugin calls dead, and
/// what it calls a paragraph continuation the plugin reads, the two
/// readings say the same of all these bodies, tab rules and all.
#[test]
fn the_reader_says_the_same_as_the_factory_reader_for_every_white_prefix() {
    let mut prefixes: Vec<String> = Vec::new();
    for len in 1..=4usize {
        for mask in 0u32..(1 << len) {
            let p: String = (0..len)
                .map(|k| if mask >> k & 1 == 1 { '\t' } else { ' ' })
                .collect();
            prefixes.push(p);
        }
    }
    for p in &prefixes {
        let col = factory_columns(p);
        for text in [format!("{p}{M}"), format!("para\n\n{p}{M}")] {
            let got = read(&text);
            if col >= 4 {
                assert!(
                    got.1.is_empty(),
                    "{text:?} stands at column {col}: the factory calls it
                     indented code and the plugin must hold it dead: {:?}",
                    got.1
                );
            } else {
                assert_eq!(
                    one(&got),
                    Some(shape(&finish())),
                    "{text:?} stands at column {col}: the factory reads the
                     marker and the plugin must read it too"
                );
            }
        }
    }
}

/// The wall blanks at least what the older byte count blanked: every
/// prefix of four bytes or more was indented code to the older reading,
/// and every such prefix stands at four columns or more under the
/// columns too, so the plugin holds all of them dead.
#[test]
fn the_reader_blanks_at_least_the_older_byte_count_reading() {
    for len in 4..=5usize {
        for mask in 0u32..(1 << len) {
            let p: String = (0..len)
                .map(|k| if mask >> k & 1 == 1 { '\t' } else { ' ' })
                .collect();
            assert!(
                read(&format!("{p}{M}")).1.is_empty(),
                "{p:?} is indented code by the four-byte count and by the
                 columns alike: the marker must not read"
            );
        }
    }
}

/// The processor time of this thread, in seconds: other programs do
/// not lengthen it.
fn spent() -> f64 {
    let stat = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
    stat.split(' ').next().unwrap().parse::<f64>().unwrap() / 1e9
}

/// Texts of the largest size that the site takes are read within the
/// bound, whatever marks stand in them.
#[test]
fn the_markers_of_a_text_of_the_largest_size_are_read_in_time() {
    const MOST: usize = 65_536;
    let many = |piece: &str| piece.repeat(MOST / piece.len());
    let half = |a: &str, b: &str| {
        format!(
            "{}{}",
            a.repeat(MOST / 2 / a.len()),
            b.repeat(MOST / 2 / b.len())
        )
    };
    for text in [
        many("<!-- tehas:x\n"),
        many("<!--tehas:x-->"),
        many("<!-- tehas:x -->\n"),
        many(" tehas:park issue=7"),
        many("<!-- tehas:last-attempt issue=7 -->\n"),
        many("<!-- tehas-om x"),
        half("<!-- tehas-om fingerprint=0", " ") + "-->",
        half("> \n\n", "<!-- tehas:x\n"),
        half("> \n\n", " tehas:park issue=7\n"),
        many(" \n"),
        many("`a` b\n\n"),
        many("=<!--tehas:park\r"),
        half("-->", "<!--tehas:x\n"),
    ] {
        let begun = spent();
        reads_rest::read_markers_of(&text, Some(7));
        reads_rest::others_of(&text, 7);
        reads_rest::live_text(&text);
        let took = spent() - begun;
        let front: String = text.chars().take(24).collect();
        assert!(took < 0.5, "{front:?}: {took} s");
    }
}
