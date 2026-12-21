//! The markers of an industry, read and written by the crate's one
//! reader and one render: the hold of a queue, om's fingerprint, and the
//! millwright's own question, each carried as `Marker::Project` beside
//! the factory's kinds. The laws are tehas-industry v2.1.3's
//! `crates/github-client/src/ports/tests/project_markers.rs`, kept
//! verbatim by name with the same samples and the same expectations,
//! read through `reads_rest::read_markers_of` and the world's marker
//! shapes. The bytes are the ones 1.0 wrote
//! (`crates/github-client/src/ports/marker_text.rs` and `marker_write.rs`
//! at tag v2.1.3); the write laws hold
//! the render to them, and the frozen port rule that a project's own
//! served marker text is empty while the write road writes its bytes.

use tehas_ports::{Outcome, Refusal};

use github_adapter::adapter_export::Site;
use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::{markers_edit, reads_rest};

/// The name of industry's hold marker, a project marker on a comment
/// (v2.1.3 crates/queue/src/ticket.rs:327).
const HOLD: &str = "industry:hold";
/// The name of the millwright's own question (v2.1.3
/// crates/queue/src/ticket.rs:334).
const ASKED: &str = "industry:asked";
/// The name of om's marker on an issue it filed (v2.1.3
/// crates/queue/src/ticket.rs:338).
const OM: &str = "industry:om";
/// om's word in the text 1.0 wrote.
const OM_WORD: &str = "tehas-om";
/// The comment's opening, as the rows write it, up to the kind's word.
const OPEN: &str = "<!-- ";
/// A fingerprint as om filed it: 16 lower-case hex digits.
const PRINT: &str = "0123456789abcdef";
/// The word of the millwright's row, the one the factory's table holds.
const MILLWRIGHT: &str = "tehas:millwright";

/// A project marker of `name`, found by `key`, its fields as written.
fn project(name: &str, key: Option<&str>, fields: &[(&str, &str)]) -> wit::Marker {
    wit::Marker::Project(wit_out::MarkerProject {
        name: name.to_string(),
        key: key.map(str::to_string),
        fields: fields
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    })
}

/// A hold with its fields, found by none.
fn held(fields: &[(&str, &str)]) -> wit::Marker {
    project(HOLD, None, fields)
}

/// om's marker with the fingerprint, found by it.
fn fingerprint() -> wit::Marker {
    project(
        OM,
        Some(&format!("fingerprint={PRINT}")),
        &[("fingerprint", PRINT)],
    )
}

/// The millwright's own question of `key`, found by its key.
fn asked(key: &str) -> wit::Marker {
    project(ASKED, Some(&format!("asked={key}")), &[("asked", key)])
}

/// The unreadable form of a project marker of `name`.
fn unreadable(name: &str) -> wit::Marker {
    wit::Marker::Unreadable(wit_out::MarkerUnreadable {
        kind: wit_out::MarkerKind::Project(name.to_string()),
    })
}

/// The unreadable form of the millwright's kind.
fn unreadable_millwright() -> wit::Marker {
    wit::Marker::Unreadable(wit_out::MarkerUnreadable {
        kind: wit_out::MarkerKind::Millwright,
    })
}

/// A marker held by its debug text: the world's records answer `Debug`
/// and not `PartialEq`, so a whole comparison of markers is a comparison
/// of their debug texts, as the rest laws have it.
fn shape(m: &wit::Marker) -> String {
    format!("{m:?}")
}

/// The markers held by their debug texts, in the order they stand.
fn shapes(markers: &[wit::Marker]) -> Vec<String> {
    markers.iter().map(shape).collect()
}

/// The markers of `text` and the text without them, read as no item's
/// own: every marker is the text's own.
fn read(text: &str) -> (String, Vec<wit::Marker>) {
    reads_rest::read_markers_of(text, None)
}

/// An edit that changes no marker.
fn no_edit() -> wit::MarkerEdit {
    wit::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    }
}

/// The hold of 1.0's own sample, read by the reader: the same words and
/// the same markers as the 1.0 text test holds, the hold read from the
/// first line and its line taken out of the text, the rest kept whole.
#[test]
fn a_one_zero_hold_comment_reads_as_a_project_marker() {
    let text = format!(
        "{OPEN}{HOLD} by=jules waited_on=1,2 -->\nHeld by jules: later It waited on #1 and #2.\n\nAdd `tehas:ready` again to release it."
    );
    let want = held(&[("by", "jules"), ("waited_on", "1,2")]);
    let r = read(&text);
    assert_eq!(shapes(&r.1), [shape(&want)]);
    assert!(r.0.starts_with("Held by jules: later"), "{}", r.0);
    let (m, rest) = reads_rest::project_line(&text, HOLD).expect("a hold opens the text");
    assert_eq!(shape(&m), shape(&want));
    assert!(rest.starts_with("Held by jules: later"));
    // The same comment as GitHub's web editor keeps it, with CRLF endings.
    let crlf = format!("{OPEN}{HOLD} by=jules waited_on=1,2 -->\r\nHeld by jules: later\r\n");
    let r = read(&crlf);
    assert_eq!(shapes(&r.1), [shape(&want)]);
    assert!(r.0.starts_with("Held by jules: later"), "{}", r.0);
    for text in [
        format!("\n{OPEN}{HOLD} by=jules -->\nHeld by jules: later"),
        format!("> {OPEN}{HOLD} by=jules -->\n> Held by jules: later"),
        format!("{OPEN}{HOLD} by=jules"),
        format!("{OPEN}{HOLD} by jules -->"),
    ] {
        assert_eq!(
            shapes(&read(&text).1),
            [shape(&unreadable(HOLD))],
            "{text:?}"
        );
    }
    for text in [
        "Held by jules: later".to_owned(),
        String::new(),
        format!("We talked about `{OPEN}{HOLD} by=jules -->` here."),
        format!("first\n{OPEN}{HOLD} by=jules -->\nHeld by jules: later"),
    ] {
        assert!(read(&text).1.is_empty(), "{text:?}");
    }
}

/// The hold as 1.0 wrote it, its written text read back by the reader:
/// the hold line out, the words of the text standing.
#[test]
fn a_hold_as_one_zero_wrote_it_reads_back() {
    let text = format!("{OPEN}{HOLD} by=jules waited_on=4 -->\nHeld by jules: later");
    let r = read(&text);
    assert_eq!(
        shapes(&r.1),
        [shape(&held(&[("by", "jules"), ("waited_on", "4")]))]
    );
    assert_eq!(r.0, "Held by jules: later");
}

/// A hold and a factory marker in one text: both read, each at the
/// position it stands.
#[test]
fn a_hold_stands_beside_tehas_markers_in_order() {
    let text = format!("{OPEN}{HOLD} by=jules -->\nHeld.\n\n<!-- tehas:hold-cleared -->");
    let r = read(&text);
    assert_eq!(
        shapes(&r.1),
        [
            shape(&held(&[("by", "jules")])),
            shape(&wit::Marker::HoldCleared)
        ]
    );
    assert_eq!(r.0, "Held.");
}

/// om's body as industry 1.0 files it: its head line, the text, and the
/// marker last; the marker reads as a project marker found by its
/// fingerprint, and goes out of the text with its line.
#[test]
fn oms_fingerprint_reads_as_a_project_marker_found_by_it() {
    let body = format!("Filed by om.\n\nThe finding.\n\n{OPEN}{OM_WORD} fingerprint={PRINT} -->\n");
    let r = read(&body);
    assert_eq!(shapes(&r.1), [shape(&fingerprint())]);
    assert_eq!(r.0, "Filed by om.\n\nThe finding.");
}

/// What does not read as om's fingerprint is `Unreadable` of om's kind;
/// a quoted or a code-spanned one stays text.
#[test]
fn oms_fingerprint_that_does_not_read_is_unreadable_and_a_quoted_one_text() {
    for bad in [
        format!("{OPEN}{OM_WORD} fingerprint=0123 -->"),
        format!("{OPEN}{OM_WORD} fingerprint=0123456789ABCDEF -->"),
        format!("{OPEN}{OM_WORD} fingerprint={PRINT} extra=1 -->"),
        format!("{OPEN}{OM_WORD} fingerprint={PRINT}"),
    ] {
        assert_eq!(shapes(&read(&bad).1), [shape(&unreadable(OM))], "{bad}");
    }
    let quoted = format!("> {OPEN}{OM_WORD} fingerprint={PRINT} -->");
    assert!(read(&quoted).1.is_empty());
    let code = format!("`{OPEN}{OM_WORD} fingerprint={PRINT} -->`");
    assert!(read(&code).1.is_empty());
}

/// The millwright's own question, 1.0's form of the millwright's word
/// with `asked=` and its key alone, reads as a project marker found by
/// its key; a field beside it is no question of the millwright's: its
/// row reads it, and it does not read.
#[test]
fn the_millwrights_own_question_reads_as_a_project_marker_found_by_its_key() {
    let text = format!("Reply in a comment.\n{OPEN}{MILLWRIGHT} asked=no-park -->");
    let r = reads_rest::read_markers_of(&text, Some(7));
    assert_eq!(shapes(&r.1), [shape(&asked("no-park"))]);
    assert_eq!(r.0, "Reply in a comment.");
    // A field beside it is no question of the millwright's: its row reads
    // it, and it does not read.
    let both = format!("{OPEN}{MILLWRIGHT} issue=7 asked=no-park -->");
    assert_eq!(
        shapes(&reads_rest::read_markers_of(&both, Some(7)).1),
        [shape(&unreadable_millwright())]
    );
    let quoted = format!("> {OPEN}{MILLWRIGHT} asked=no-park -->");
    assert!(read(&quoted).1.is_empty());
}

/// A millwright question whose key is no marker key reads by the
/// millwright's row, as `Unreadable` of its kind; the fixed key 1.0
/// wrote reads as the project marker.
#[test]
fn a_millwright_question_whose_key_is_no_marker_key_reads_by_the_millwright_row() {
    for key in ["<b>x</b>", "=x"] {
        let text = format!("{OPEN}{MILLWRIGHT} asked={key} -->");
        assert_eq!(
            shapes(&read(&text).1),
            [shape(&unreadable_millwright())],
            "{key}"
        );
    }
    // The fixed key 1.0 wrote (millwright's check.rs) reads.
    let text = format!("{OPEN}{MILLWRIGHT} asked=no-park -->");
    assert!(
        matches!(
            read(&text).1.as_slice(),
            [wit::Marker::Project(p)] if p.key.as_deref() == Some("asked=no-park")
        ),
        "{text}"
    );
}

/// The typed names are the queue's, the one owner; the 1.0 text stays
/// as 1.0 wrote it. No queue crate stands here, so the reader's own
/// names are pinned to the literals 1.0's queue holds.
#[test]
fn industrys_marker_names_are_the_queues() {
    assert_eq!(reads_rest::HOLD, HOLD);
    assert_eq!(reads_rest::ASKED, ASKED);
    assert_eq!(reads_rest::OM, OM);
    assert_eq!(reads_rest::OM_WORD, OM_WORD);
    assert_eq!(reads_rest::OM_FINGERPRINT, "fingerprint");
    assert_eq!(reads_rest::ASKED_FIELD, "asked");
    for name in [HOLD, ASKED, OM] {
        assert!(!name.is_empty(), "{name}");
    }
}

/// The hold's one written form, the bytes 1.0's text writer wrote, and
/// it reads back as the one marker with an empty text.
#[test]
fn the_hold_marker_renders_in_the_bytes_one_zero_wrote() {
    let m = held(&[("by", "jules"), ("waited_on", "4")]);
    let words = markers_edit::render(&m);
    assert!(
        words.is_some(),
        "the hold renders: a project of its bytes was refused"
    );
    let words = words.expect("the hold renders");
    assert_eq!(
        words.as_str(),
        "<!-- industry:hold by=jules waited_on=4 -->"
    );
    let (text, back) = read(words.as_str());
    assert!(text.is_empty(), "{text:?}");
    assert_eq!(shapes(&back), [shape(&m)]);
}

/// om's fingerprint's one written form, the bytes 1.0's om wrote, and it
/// reads back as the one marker found by its fingerprint.
#[test]
fn the_om_fingerprint_renders_in_the_bytes_one_zero_wrote() {
    let m = fingerprint();
    let words = markers_edit::render(&m);
    assert!(
        words.is_some(),
        "the fingerprint renders: a project of its bytes was refused"
    );
    let words = words.expect("the fingerprint renders");
    assert_eq!(
        words.as_str(),
        "<!-- tehas-om fingerprint=0123456789abcdef -->"
    );
    let (text, back) = read(words.as_str());
    assert!(text.is_empty(), "{text:?}");
    assert_eq!(shapes(&back), [shape(&m)]);
}

/// The millwright's own question's one written form, the bytes 1.0's
/// millwright wrote, and it reads back as the one marker found by its
/// key.
#[test]
fn the_millwrights_question_renders_in_the_bytes_one_zero_wrote() {
    let m = asked("no-park");
    let words = markers_edit::render(&m);
    assert!(
        words.is_some(),
        "the question renders: a project of its bytes was refused"
    );
    let words = words.expect("the question renders");
    assert_eq!(words.as_str(), "<!-- tehas:millwright asked=no-park -->");
    let (text, back) = read(words.as_str());
    assert!(text.is_empty(), "{text:?}");
    assert_eq!(shapes(&back), [shape(&m)]);
}

/// A project marker the write road cannot lay down reads back as no
/// marker: a fingerprint that is no fingerprint, two fields of om's or
/// the millwright's one-field kind, a field that holds white space, and
/// a key that is not the one its fields make are refused `invalid`; a
/// name 1.0 wrote no form of is refused `unsupported`, as before.
#[test]
fn a_project_marker_that_cannot_read_back_refuses_the_write() {
    let invalid = Err(Outcome::Refused(Refusal::Invalid));
    let unsupported = Err(Outcome::Refused(Refusal::Unsupported));
    for m in [
        // The reader finds no fingerprint in it.
        project(OM, Some("fingerprint=0123"), &[("fingerprint", "0123")]),
        // Om's kind writes one field, the fingerprint.
        project(
            OM,
            Some(&format!("fingerprint={PRINT}")),
            &[("fingerprint", PRINT), ("extra", "1")],
        ),
        // The millwright's question writes one field, asked.
        project(
            ASKED,
            Some("asked=no-park"),
            &[("asked", "no-park"), ("extra", "1")],
        ),
    ] {
        assert_eq!(
            markers_edit::written("Text.", std::slice::from_ref(&m), 7),
            invalid,
            "{m:?}"
        );
    }
    assert_eq!(
        markers_edit::written("Text.", &[held(&[("by jules", "x")])], 7),
        invalid,
        "a field name holds no white space"
    );
    assert_eq!(
        markers_edit::written("Text.", &[held(&[("by", "ju les")])], 7),
        invalid,
        "a field value holds no white space"
    );
    assert_eq!(
        markers_edit::written("Text.", &[held(&[("by", "<!--")])], 7),
        invalid,
        "a field holds no comment opening"
    );
    // A key that is not the one the fields make does not read back, so
    // the write refuses it (v2.1.3 marker_write.rs:183 and its doc).
    for m in [
        project(HOLD, Some("by=jules"), &[("by", "jules")]),
        project(OM, None, &[("fingerprint", PRINT)]),
        project(
            OM,
            Some("fingerprint=0123456789abcdee"),
            &[("fingerprint", PRINT)],
        ),
        project(ASKED, None, &[("asked", "no-park")]),
        project(ASKED, Some("asked=no-park "), &[("asked", "no-park")]),
    ] {
        assert_eq!(
            markers_edit::written("Text.", std::slice::from_ref(&m), 7),
            invalid,
            "a key that is not the one the fields make: {m:?}"
        );
    }
    assert_eq!(
        markers_edit::written("Text.", &[project("acme-hold", None, &[])], 7),
        unsupported,
        "a name 1.0 wrote no form of"
    );
}

/// The frozen port rule (tehas-factory console/ports/src/marker.rs at
/// writable, console/ports/src/site.rs at marker_text): a project's own
/// names as `""` there, its text is the consumer's. The served
/// `marker_text` of each of the three is the empty string while the
/// write road's render writes their bytes.
#[test]
fn the_three_served_marker_texts_are_empty_while_render_writes_them() {
    for m in [held(&[("by", "jules")]), fingerprint(), asked("no-park")] {
        assert_eq!(
            <Site as wit::Guest>::marker_text(m.clone()),
            String::new(),
            "the served text of {m:?} is the consumer's, not the port's"
        );
        assert!(markers_edit::render(&m).is_some(), "the road writes {m:?}");
    }
}

/// An edit that keeps its markers keeps an industry marker's bytes: the
/// hold on the first line and om's fingerprint after the text stand
/// unchanged while the text between them is replaced.
#[test]
fn an_edit_keeps_an_industry_marker_it_read() {
    let hold_line = format!("{OPEN}{HOLD} by=jules -->");
    let om_line = format!("{OPEN}{OM_WORD} fingerprint={PRINT} -->");
    let body = format!("{hold_line}\nText.\n\n{om_line}");
    let got = markers_edit::edited(&body, Some("New."), &no_edit(), 7);
    assert_eq!(
        got,
        Ok(Some(format!("{hold_line}\nNew.\n\n{om_line}"))),
        "the two markers keep their bytes"
    );
}

/// No edit of a body touches or drops one of the three it did not read:
/// an untyped one in a caller's text is refused before any change, and
/// one the reader leaves as text (a quoted hold) refuses the body. The
/// list of openers is what `foreign_text` asks (v2.1.3 marker_write.rs
/// :89-124), and no edit drops a read one of its own.
#[test]
fn no_edit_touches_an_industry_marker_it_did_not_read() {
    for text in [
        "Text with <!-- industry:hold by=jules --> in it".to_string(),
        "Text with <!-- tehas-om fingerprint=0123456789abcdef --> in it".to_string(),
        "Text with <!-- tehas:millwright asked=no-park --> in it".to_string(),
    ] {
        assert!(markers_edit::foreign_text(&text), "{text:?}");
        assert_eq!(
            markers_edit::edited("Text.", Some(&text), &no_edit(), 7),
            Err(Outcome::Refused(Refusal::Invalid)),
            "a caller's text carries an untyped one of the three"
        );
        assert_eq!(
            markers_edit::written(&text, &[], 7),
            Err(Outcome::Refused(Refusal::Invalid)),
            "and no body is written with it"
        );
    }
    // A quoted hold is no marker the reader read: its words stay in the
    // text, and an edit of such a body is refused.
    let quoted = "Text.\n\n> <!-- industry:hold by=jules -->";
    assert_eq!(
        markers_edit::edited(quoted, Some("New."), &no_edit(), 7),
        Err(Outcome::Refused(Refusal::Invalid)),
        "an edit cannot drop a hold it did not read"
    );
    // And a key that is not the one its fields make never writes, in an
    // edit as in a body: the set refuses it before the layout.
    let m = project(HOLD, Some("by=jules"), &[("by", "jules")]);
    let edit = wit::MarkerEdit {
        set: vec![m],
        drop: Vec::new(),
    };
    assert_eq!(
        markers_edit::edited("Text.", Some("New."), &edit, 7),
        Err(Outcome::Refused(Refusal::Invalid)),
        "a key that is not the one its fields make never writes"
    );
}

/// The render of the millwright's own question is its one byte form, and
/// it never equals one of the two millwright openers the factory's
/// millwright rules match: `action=answer` (tehas-factory
/// console/dispatch/src/questions.rs:325-351) and `action=finish`
/// (console/dispatch/src/finish.rs:46-48, :171-211). The millwright
/// comment that carries `issue=` and `action=` still reads as the
/// factory's kind, not as a project one: every factory rule sees the
/// same text it sees today.
#[test]
fn the_asked_marker_never_opens_an_answer_or_a_finish() {
    let m = asked("no-park");
    let words = markers_edit::render(&m);
    assert!(
        words.is_some(),
        "the question renders: a project of its bytes was refused"
    );
    let words = words.expect("the question renders");
    assert_eq!(words.as_str(), "<!-- tehas:millwright asked=no-park -->");
    for opener in [
        "<!-- tehas:millwright issue=7 action=answer -->",
        "<!-- tehas:millwright issue=7 action=finish -->",
    ] {
        assert_ne!(words.as_str(), opener, "the question is no {opener}");
    }
    let (text, markers) = read("<!-- tehas:millwright issue=7 action=answer -->");
    assert!(text.is_empty(), "{text:?}");
    assert_eq!(
        shapes(&markers),
        [shape(&wit::Marker::Millwright(wit_out::MillwrightMarker {
            blueprint: "7".to_string(),
            action: wit_out::MillwrightAction::Answer,
        }))],
        "issue= and action= still read as the millwright's own kind"
    );
}

/// A field name or value that carries the comment's close is refused:
/// such a value would close the comment early. The close is looked for
/// as `-->` alone, as v2.1.3 marker_write.rs:149 looks for it, and not
/// with a space before it: white space is refused before the close is
/// ever asked for, so a space could never stand and a value like
/// `a-->b` would pass. The write is `Refused(Invalid)` and nothing goes
/// out: the road renders nothing of such a marker.
#[test]
fn a_field_value_holding_the_comment_close_refuses_the_write() {
    let invalid = Err(Outcome::Refused(Refusal::Invalid));
    for (k, v) in [("by", "a-->b"), ("by", "-->"), ("waited_on-->1", "2")] {
        let m = held(&[(k, v)]);
        assert_eq!(
            markers_edit::written("Text.", std::slice::from_ref(&m), 7),
            invalid,
            "a field {k}={v:?} holding the close is refused"
        );
        assert!(
            markers_edit::render(&m).is_none(),
            "and the road sends nothing of {k}={v:?}"
        );
    }
}

/// A hold written without a space before its close reads, as v2.1.3
/// marker_text.rs:361 strips it: `project_line` takes the close `-->`
/// off the line and the fields alone stand between the word and it. A
/// hold written `by=x-->` is the field `by` with value `x`, read from
/// the first line and taken out of the text, and not `Unreadable` of
/// its kind.
#[test]
fn a_hold_written_without_a_space_before_its_close_reads() {
    let text = format!("{OPEN}{HOLD} by=x-->");
    let r = read(&text);
    assert_eq!(shapes(&r.1), [shape(&held(&[("by", "x")]))], "{text}");
    assert_eq!(r.0, "", "the hold's own line goes out of the text");
}

/// A tehas marker and a hold cited between backticks in one paragraph
/// are text, and a real marker beside them still reads. The paragraph
/// holds two runs of one length, and the base's span between the runs
/// was turned round and so empty: the citations counted as true
/// markers. The span now runs from the first run to the last, so the
/// two citations sit in it and no marker is read from them.
#[test]
fn a_cited_marker_and_a_cited_hold_are_text_and_the_marker_beside_them_reads() {
    let body = format!(
        "Say `{OPEN}tehas:blocked by=7 -->` and `{OPEN}{HOLD} by=jules -->`, \
         and {OPEN}tehas:blocked by=9 --> too."
    );
    let r = read(&body);
    assert_eq!(
        shapes(&r.1),
        [shape(&wit::Marker::Blocked(wit_out::MarkerBlocked {
            by: vec![wit_out::RefTicketKey::Here(wit_out::TicketKey::Number(
                "9".to_string()
            ))],
        }))],
        "only the marker beside the citations is a marker"
    );
    assert!(
        r.0.contains(&format!("`{OPEN}tehas:blocked by=7 -->`"))
            && r.0.contains(&format!("`{OPEN}{HOLD} by=jules -->`")),
        "the citations keep their bytes: {r0:?}",
        r0 = r.0
    );
    assert!(
        !r.0.contains("tehas:blocked by=9"),
        "the real marker went out of the text"
    );
}

/// The question arm stands before the block row: a millwright marker
/// that carries `asked=` beside `issue=` and `action=` is no question
/// (its inner is not `asked=<key>` alone, and a key of no marker key
/// answers nothing) and its row does not write that field either, so it
/// reads exactly as before the arm stood: `Unreadable` of the
/// millwright's kind, in either field order.
#[test]
fn a_millwright_marker_with_asked_beside_issue_and_action_reads_as_before() {
    for with in [
        format!("{OPEN}{MILLWRIGHT} asked=no-park issue=7 action=answer -->"),
        format!("{OPEN}{MILLWRIGHT} issue=7 action=answer asked=no-park -->"),
    ] {
        assert_eq!(
            shapes(&reads_rest::read_markers_of(&with, Some(7)).1),
            [shape(&unreadable_millwright())],
            "{with} reads as before the question arm"
        );
    }
}
