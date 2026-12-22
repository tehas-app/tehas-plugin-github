//! The site's words, pure: text in, answer out, no transport. The cases
//! are the sources' own shapes: the factory's `remote_repo` and
//! `item_link` (console/ports/src/remote.rs:40-139), its list pages
//! (console/src/queue.rs:433, :495) and its commit address
//! (console/ops/src/setup.rs:1755), industry's `references`
//! (crates/millwright/src/factory/read.rs:438-482), the remote forms
//! (crates/github-client/src/lib.rs:80-87) and the tickets page
//! (crates/industry-loop/src/alerts.rs:87-96), and the crate's own
//! marker check (`markers_edit::foreign_text`).

use github_adapter::site_words::{
    commit_address, holds_marker, item_at, named, page_link, remote_project, Item, Named, Page,
};

/// `named` answers the three forms at once, in the order they stand:
/// the bare `#3` of the site's own project, the `owner/repo#7` of
/// another read as a ticket, and a pull request address read as a
/// change, each with the page a person opens it at and its byte range
/// in the text, inside, on a character's edge, in order and free of its
/// neighbours (read.rs:438-482).
#[test]
fn named_names_the_items_of_a_text_in_order_with_their_ranges_in_the_text() {
    let own = "acme/widget";
    let text = "See #3 and other/repo#7 at https://github.com/other/repo/pull/4.";
    let got = named(text, own);
    assert_eq!(
        got,
        [
            Named {
                project: "acme/widget".to_string(),
                own: true,
                item: Item::Ticket(3),
                link: "https://github.com/acme/widget/issues/3".to_string(),
                at: 4,
                len: 2,
            },
            Named {
                project: "other/repo".to_string(),
                own: false,
                item: Item::Ticket(7),
                link: "https://github.com/other/repo/issues/7".to_string(),
                at: 11,
                len: 12,
            },
            Named {
                project: "other/repo".to_string(),
                own: false,
                item: Item::Change(4),
                link: "https://github.com/other/repo/pull/4".to_string(),
                at: 27,
                len: 36,
            },
        ],
        "{text:?}"
    );
    let mut last = 0;
    for n in &got {
        assert!(
            n.at >= last
                && n.at + n.len <= text.len()
                && text.is_char_boundary(n.at)
                && text.is_char_boundary(n.at + n.len),
            "{n:?} lies whole in {text:?}"
        );
        last = n.at + n.len;
    }
}

/// A whole address named behind its scheme takes the scheme into its
/// range: `at` is the address's first byte and `len` its full length,
/// where the text writes `https://` before the host. The same holds for
/// a project whose two words carry case, for a slash standing after the
/// number, for an address in angle brackets and in a Markdown link: the
/// slash, the brackets and the link's parentheses stay outside the
/// range (read.rs:438-482, the address form of a name).
#[test]
fn an_address_named_behind_its_scheme_takes_the_scheme_into_its_range() {
    for (text, address, project) in [
        (
            "see https://github.com/a/b/issues/9 now",
            "https://github.com/a/b/issues/9",
            "a/b",
        ),
        (
            "Fixes https://github.com/Acme/Widget/pull/12.",
            "https://github.com/Acme/Widget/pull/12",
            "Acme/Widget",
        ),
        (
            "see https://github.com/a/b/pull/3/ done",
            "https://github.com/a/b/pull/3",
            "a/b",
        ),
        (
            "<https://github.com/a/b/issues/7>",
            "https://github.com/a/b/issues/7",
            "a/b",
        ),
        (
            "[the page](https://github.com/a/b/pull/4)",
            "https://github.com/a/b/pull/4",
            "a/b",
        ),
    ] {
        let got = named(text, "a/b");
        assert_eq!(got.len(), 1, "{text:?}");
        let n = &got[0];
        assert_eq!(
            &text[n.at..n.at + n.len],
            address,
            "{text:?} is not named whole"
        );
        assert_eq!(
            n.at,
            text.find(address).unwrap(),
            "{text:?} does not open the range on the address's first byte"
        );
        assert_eq!(n.project, project, "{text:?} keeps the project's words");
    }
}

/// An address of no scheme keeps the range it has, opening at the
/// host, and an address inside a code span still names nothing: the
/// reading begins where the address begins, and what stands between
/// backticks is code (read.rs:410-431, :436, :463).
#[test]
fn an_address_of_no_scheme_keeps_the_range_from_the_host_and_code_names_nothing() {
    let text = "no scheme github.com/a/b/issues/9 here";
    let address = "github.com/a/b/issues/9";
    let got = named(text, "a/b");
    assert_eq!(got.len(), 1, "{text:?}");
    let n = &got[0];
    assert_eq!(
        &text[n.at..n.at + n.len],
        address,
        "{text:?} is not named whole"
    );
    assert_eq!(
        n.at,
        text.find(address).unwrap(),
        "the host opens the range"
    );
    for text in [
        "run `https://github.com/a/b/issues/9` here",
        "a ``code https://github.com/a/b/pull/2`` run",
    ] {
        assert_eq!(named(text, "a/b"), Vec::<Named>::new(), "{text:?}");
    }
}

/// A short form that could be a ticket or a change is a ticket
/// (read.rs:438, the bare `#n` of the epic's own repository, and
/// `part_of`, which names no kind), while the two kinds of address name
/// their own: an issue page a ticket, a pull request page a change
/// (remote.rs:102-106).
#[test]
fn a_short_form_is_read_as_a_ticket_and_the_two_kinds_of_address_theirs() {
    for n in named("Fixes #12, owner/repo#34", "acme/widget") {
        assert!(matches!(n.item, Item::Ticket(_)), "{}", n.link);
    }
    let got = named("see https://github.com/a/b/pull/9 done", "a/b");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].item, Item::Change(9));
    let got = named("see https://github.com/a/b/issues/9 done", "a/b");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].item, Item::Ticket(9));
}

/// The text is read whole or not at all: two names whose byte ranges
/// would overlap leave the text unnamed. This is the reading's one
/// whole-or-nothing rule, and `#12/a#3` is its shape: the bare `#12`
/// runs past the byte where the word `12/a` of the next name begins
/// (read.rs:441-460, the word scan meeting the bare number).
#[test]
fn a_name_whose_range_would_cross_another_names_nothing_at_all() {
    assert_eq!(named("#12/a#3", "acme/widget"), Vec::<Named>::new());
}

/// The forms that name nothing: a number inside a code span, a `#` a
/// letter, `/`, `&` or `=` ends its word before, a number that runs
/// into letters or an underscore, a number of no digits, of zero, or of
/// more than nine digits, a word that is no `owner/name`, and an
/// address held by a name's character (read.rs:398-405, :436, :453-460,
/// :463).
#[test]
fn the_forms_the_reading_refuses_name_nothing() {
    for text in [
        "run `#3` here",
        "a ``code #3`` run",
        "v1#2",
        "a&#3",
        "a=4#3",
        "x/#3",
        "Fixes #12abc",
        "Fixes #12_x",
        "Fixes #0.",
        "Fixes #1234567890",
        "tool#3",
        "xgithub.com/a/b/issues/3",
        "no repo here",
    ] {
        assert_eq!(named(text, "acme/widget"), Vec::<Named>::new(), "{text:?}");
    }
}

/// A project that cannot be names nothing in the bare form, whose
/// project the caller gives: no page is built of a project that is no
/// `owner/name` (the rule `web_words::Instance::held` holds alike).
#[test]
fn a_bare_number_of_a_project_that_cannot_be_names_nothing() {
    assert_eq!(named("see #5", "not a project!!"), Vec::<Named>::new());
    assert_eq!(named("see #5", ""), Vec::<Named>::new());
}

/// An address of the site is read back whole: its one item standing
/// from the address's first byte to its last, its anchor kept and set
/// aside, the case of the project kept and the own flag comparing
/// without case (remote.rs:77-108).
#[test]
fn an_address_is_read_back_whole_with_the_item_it_names() {
    let address = "https://github.com/acme/widget/issues/7";
    assert_eq!(
        item_at(address, "acme/widget"),
        Some(Named {
            project: "acme/widget".to_string(),
            own: true,
            item: Item::Ticket(7),
            link: address.to_string(),
            at: 0,
            len: address.len(),
        })
    );
    let address = "https://github.com/Acme/Widget/pull/12#top";
    let got = item_at(address, "acme/widget").expect("an anchor is set aside, the address read");
    assert_eq!(got.project, "Acme/Widget", "the case is kept");
    assert!(got.own, "the own flag compares as the site compares");
    assert_eq!(got.item, Item::Change(12));
    assert_eq!(got.at, 0);
    assert_eq!(got.len, address.len(), "from the first byte to the last");
    assert_eq!(got.link, "https://github.com/Acme/Widget/pull/12");
}

/// An address that is no item page names nothing: another scheme or
/// host, no scheme, an address around the page, a trailing slash, a
/// query, an anchor that is no word, another kind of page, more path
/// after the number, and a number that is no number (remote.rs:77-108,
/// strict: what it does not take is None, never a guess).
#[test]
fn an_address_of_no_item_page_names_nothing() {
    for address in [
        "http://github.com/acme/widget/issues/7",
        "github.com/acme/widget/issues/7",
        "https://gitlab.com/acme/widget/issues/7",
        "https://GitHub.com/acme/widget/issues/7",
        " see https://github.com/acme/widget/issues/7",
        "https://github.com/acme/widget/issues/7/",
        "https://github.com/acme/widget/issues/7?x=1",
        "https://github.com/acme/widget/issues/7#!!",
        "https://github.com/acme/widget/issues/7#",
        "https://github.com/acme/widget/releases/7",
        "https://github.com/acme/widget/issues/7/comments",
        "https://github.com/acme/widget/issues/07",
        "https://github.com/acme/widget/issues/0",
        "https://github.com/acme/widget/issues/7x",
        "https://github.com/acme/widget/issues/x",
        "",
    ] {
        assert_eq!(item_at(address, "acme/widget"), None, "{address:?}");
    }
}

/// A remote of the site's five own forms gives its project on this
/// host, white space around the remote trimmed, one trailing slash and
/// one `.git` taken off, the case of the two words kept
/// (remote.rs:40-62; github-client lib.rs:80-87).
#[test]
fn a_remote_of_this_host_gives_its_project() {
    for remote in [
        "git@github.com:acme/widget.git",
        "  https://github.com/acme/widget/  ",
        "ssh://git@github.com/acme/widget",
        "ssh://git@ssh.github.com:443/acme/widget.git",
        "ssh://git@ssh.github.com/acme/widget.git",
    ] {
        assert_eq!(
            remote_project(remote).as_deref(),
            Some("acme/widget"),
            "{remote:?}"
        );
    }
}

/// Any other remote names nothing: another host, the host in another
/// case, a port, a user, more path than `owner/name`, a half the site's
/// rule refuses, and a path of no repo at all (remote.rs:29-39;
/// github-client lib.rs:80-87).
#[test]
fn any_other_remote_names_nothing() {
    for remote in [
        "git@gitlab.com:acme/widget.git",
        "https://gitlab.com/acme/widget",
        "https://GitHub.com/acme/widget",
        "https://github.com:8443/acme/widget",
        "https://user@github.com/acme/widget",
        "https://github.com/acme/widget/extra",
        "https://github.com/ac!me/widget",
        "git@github.com:acme",
        "git@github.com:acme/widget/extra.git",
        "",
    ] {
        assert_eq!(remote_project(remote), None, "{remote:?}");
    }
}

/// Each page kind gives its address: the project's own page
/// (alerts.rs:87-92), and the tickets page narrowed by a filter, the
/// filter carried by its percent escapes (queue.rs:433-439 with its
/// `uri`, queue.rs:370-380; the all-issues page of queue.rs:495). An
/// unknown page, a filter the page cannot say, and a project that is no
/// `owner/name` answer nothing.
#[test]
fn each_page_kind_gives_its_address_and_an_unknown_page_none() {
    assert_eq!(
        page_link("acme/widget", &Page::Project),
        Some("https://github.com/acme/widget".to_string())
    );
    assert_eq!(
        page_link("acme/widget", &Page::Tickets("is:issue is:open label:tehas:ready".to_string())),
        Some(
            "https://github.com/acme/widget/issues?q=is%3Aissue%20is%3Aopen%20label%3Atehas%3Aready"
                .to_string()
        )
    );
    assert_eq!(page_link("acme/widget", &Page::Unknown), None);
    assert_eq!(
        page_link("acme/widget", &Page::Tickets(String::new())),
        None
    );
    for page in [Page::Project, Page::Tickets("x".to_string()), Page::Unknown] {
        assert_eq!(page_link("not a repo!!", &page), None, "{page:?}");
    }
}

/// A text that holds one of our markers in any form may not be written
/// as it stands: a wrapped marker, a closing wrapper, a wrapper in
/// another case, a marker bare at a line's start, one in a code span
/// that does not close or between two code spans, where the site cannot
/// tell, one in a quote, and one the reader cannot read. A plain text,
/// of numbers and addresses of its own, is not refused, nor is a marker
/// quoted in a code span or in fenced code, as the plugin's own cite of
/// a marker quotes it (tehas-app/tehas-plugin-github#339;
/// `markers_edit::foreign_text`, the crate's one check).
#[test]
fn a_text_holding_a_marker_in_any_form_is_refused_and_a_plain_text_not() {
    for text in [
        "<!-- tehas:hold-cleared -->",
        "notes\n<!-- /tehas:last-attempt -->\nmore",
        "Pre <!--  TEHAS:blocked by=1 -->",
        "tehas:blocked by=3",
        "See `<!-- tehas:x --> in the guide.",
        "See `a` <!-- tehas:x --> `b` in the guide.",
        "> `<!-- tehas:x -->`",
        "<!-- tehas:question kind=nope issue=1 turn=1 -->",
    ] {
        assert!(holds_marker(text), "{text:?} holds a marker");
    }
    for text in [
        "",
        "Plain words about #3 and https://github.com/a/b/pull/2.",
        "tehas: hold-cleared, with a space",
        "1 < 2 and 3 > 2",
        "See `<!-- tehas:x -->` in the guide.",
        "```\n<!-- tehas:hold-cleared -->\n```",
    ] {
        assert!(!holds_marker(text), "{text:?} is plain");
    }
}

/// The address git records for an account's commits is the noreply
/// form, the account's id and its login joined as GitHub writes them
/// (setup.rs:1755).
#[test]
fn the_commit_address_of_an_account_is_the_noreply_form() {
    assert_eq!(
        commit_address("87654321", "octocat"),
        "87654321+octocat@users.noreply.github.com"
    );
}
