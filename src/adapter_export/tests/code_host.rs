use super::super::wit_site::GuestCodeHost;
use super::*;

/// The branch checks document requires a check name: with none, every
/// check of the branch cannot be asked, and the read answers the
/// ports' `Refused(Unsupported)`, recorded on the handle's tally,
/// before any request. With a name it asks once.
#[test]
fn branch_checks_of_no_check_name_is_refused_before_any_request() {
    let none = || answered(200, &[], b"{}");
    let handle = CodeHost::default();
    let (got, asked) = through(vec![none()], || {
        handle.branch_checks("main".to_string(), None)
    });
    refused(&got.expect_err("every check refused"));
    assert!(asked.is_empty(), "branch checks of no name asked");
    assert!(tallied_unsupported(&CodeHost::take_reports(&handle)));
    let (_, asked) = through(vec![none()], || {
        CodeHost::default().branch_checks("main".to_string(), Some("build".to_string()))
    });
    assert_eq!(asked.len(), 1, "branch checks of one name");
}

/// A read keyed by a ref's name checks the name before any request,
/// by the mapping's own rule for the document's `ref` argument, which
/// the host fills with the name under its prefix: a name whose ref
/// breaks the rule (a control byte, or one byte past its bound) is
/// `Refused(Invalid)`, recorded once, and no host asked. A name whose
/// ref meets the bound exactly is asked. After the answer, the ref the
/// site answered must be the one asked: a ref of another name
/// disagrees with the asking, `Unread(Inconsistent)`, recorded, a name
/// that differs in case among them. The asked name itself answers.
#[test]
fn a_read_keyed_by_a_name_asks_only_a_name_the_mapping_takes_and_answers_only_that_name() {
    let invalid = word(&crate::bindings::outcome_to_world(Outcome::Refused(
        Refusal::Invalid,
    )));
    let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Inconsistent,
    )));
    let oid = "0123456789abcdef0123456789abcdef01234567";
    let tag = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"v1.0.0","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
        )
        .into_bytes();
    let branch = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
        )
        .into_bytes();
    let branch_checks = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}","checkSuites":{{"totalCount":0,"nodes":[]}},"status":{{"contexts":[]}}}}}}}}}}}}"#
        )
        .into_bytes();
    fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
        got.err().map_or("ok".to_string(), |o| word(&o))
    }
    // Each read: its name, the prefix its ref is asked under, the
    // name its answer gives, the answer, and the read by the name.
    type NamedRead = Box<dyn Fn(String) -> String>;
    let reads: Vec<(&str, &str, &str, Vec<u8>, NamedRead)> = vec![
        (
            "resolve-tag",
            crate::reads_graphql::TAGS,
            "v1.0.0",
            tag,
            Box::new(|name| failed(CodeHost::default().resolve_tag(name))),
        ),
        (
            "branch",
            crate::reads_graphql::HEADS,
            "main",
            branch,
            Box::new(|name| failed(CodeHost::default().branch(name))),
        ),
        (
            "branch-checks",
            crate::reads_graphql::HEADS,
            "main",
            branch_checks,
            Box::new(|name| {
                failed(CodeHost::default().branch_checks(name, Some("build".to_string())))
            }),
        ),
    ];
    for (read_name, prefix, answered_name, body, read) in reads {
        let bound = 255 - prefix.len();
        let broken = [
            format!("{answered_name}\n"),
            format!("{answered_name}\u{7f}"),
            "a".repeat(bound + 1),
        ];
        for name in broken {
            let (got, asked) = through(vec![answered(200, &[], &body)], || read(name.clone()));
            assert_eq!(got, invalid, "{read_name} of {name:?}");
            assert!(asked.is_empty(), "{read_name} asked the host of {name:?}");
        }
        let (_, asked) = through(vec![answered(200, &[], &body)], || read("a".repeat(bound)));
        assert_eq!(asked.len(), 1, "{read_name} of a name at the bound");
        let (got, asked) = through(vec![answered(200, &[], &body)], || {
            read(answered_name.to_string())
        });
        assert_eq!(got, "ok", "{read_name} of the name asked");
        assert_eq!(asked.len(), 1, "{read_name}");
        let (got, asked) = through(vec![answered(200, &[], &body)], || {
            read(format!("{answered_name}x"))
        });
        assert_eq!(got, inconsistent, "{read_name} answered for another name");
        assert_eq!(asked.len(), 1, "{read_name}");
    }
    // A name is held as the site spells it: the recorded answer of
    // `Other-Name` is no answer for `other-name`.
    let other = include_bytes!("../../../tests/recorded/activity/branch/branch-other-name.json");
    for (asked, want) in [("other-name", inconsistent.as_str()), ("Other-Name", "ok")] {
        let (got, _) = through(vec![answered(200, &[], other)], || {
            failed(CodeHost::default().branch(asked.to_string()))
        });
        assert_eq!(got, want, "branch {asked} answered as Other-Name");
    }
    // Each refusal and each answer of another name is recorded once.
    let handle = CodeHost::default();
    let _ = through(Vec::new(), || handle.resolve_tag("v1\n".to_string()));
    let _ = through(
            vec![answered(
                200,
                &[],
                format!(
                    r#"{{"data":{{"repository":{{"ref":{{"name":"v1.0.0","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
                )
                .as_bytes(),
            )],
            || handle.resolve_tag("v2.0.0".to_string()),
        );
    let rows: Vec<(String, u32)> = CodeHost::take_reports(&handle)
        .iter()
        .map(|row| (word(&row.outcome), row.calls))
        .collect();
    assert_eq!(rows, [(invalid, 1), (inconsistent, 1)]);
}

/// `code_host.changes` keeps its change filter: the pulls list carries
/// the states, the head and one mark, and the component filters an
/// author, closing blueprints, a merge and an update time and numbers
/// itself. More than one mark and bodies answer the ports'
/// `Refused(Unsupported)`, recorded on the handle's tally, before any
/// request; a mark of no word is the caller's bad input,
/// `Refused(Invalid)`. What it carries asks once.
#[test]
fn a_change_filter_the_pulls_list_cannot_express_is_refused_before_any_request() {
    let none = || answered(200, &[], b"{}");
    // Every filter no pulls list document carries is carried by the
    // read at last: the five on the component's own walk and the last
    // two on the numbers path and the Bodies twin. Only the board's
    // open changes still refuse them all.
    let (refusing, carried_here): (Vec<_>, Vec<_>) = change_filters_no_list_carries()
        .into_iter()
        .partition(|_| false);
    for (name, filter) in carried_here {
        let (_, asked) = through(vec![none()], || CodeHost::default().changes(filter, 50));
        assert_eq!(asked.len(), 1, "changes of {name}");
    }
    for (name, filter) in refusing {
        let handle = CodeHost::default();
        let (got, asked) = through(vec![none()], || handle.changes(filter.clone(), 50));
        refused(&got.expect_err(name));
        assert!(asked.is_empty(), "changes asked for {name}");
        assert!(
            tallied_unsupported(&CodeHost::take_reports(&handle)),
            "{name} is not on the tally"
        );
    }
    let unknown = wit_site::ChangeFilter {
        carrying: vec![wit_site::Mark::Unknown],
        ..change_filter(world::ChangeStates::Open)
    };
    let (got, asked) = through(vec![none()], || CodeHost::default().changes(unknown, 50));
    assert!(invalid(&got.expect_err("a mark of no word")));
    assert!(asked.is_empty());
    let carried = [
        change_filter(world::ChangeStates::All),
        wit_site::ChangeFilter {
            head: Some("feature".to_string()),
            carrying: vec![wit_site::Mark::Epic],
            ..change_filter(world::ChangeStates::Merged)
        },
    ];
    for filter in carried {
        let (_, asked) = through(vec![none()], || {
            CodeHost::default().changes(filter.clone(), 50)
        });
        assert_eq!(asked.len(), 1, "changes of {filter:?}");
    }
}

/// The release of a tag: the caller's word is the tag, the one
/// template variable the route asks, and the release answered is
/// held to it. The release of another tag disagrees with the asking,
/// `Unread(Inconsistent)`, recorded; the release asked answers whole,
/// its files read with it.
#[test]
fn the_release_single_answers_the_tag_asked_and_is_held_to_it() {
    let release = recording("releases/fixture/release-v1.1.0.json");
    let (got, asked) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().release("v1.1.0".to_string())
    });
    let got = got.expect("the release of the tag");
    assert_eq!(got.tag, "v1.1.0");
    assert_eq!(got.files.len(), 2);
    assert!(!got.draft);
    assert!(got.published.is_some());
    assert_eq!(asked.len(), 1, "one rest read answers the single");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/tags/{tag}");
    assert_eq!(
        asked[0].args,
        vec![("tag".to_string(), "v1.1.0".to_string())]
    );
    assert!(asked[0].query.is_empty(), "the route lists no keys");
    let (got, _) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().release("v9.9.9".to_string())
    });
    assert!(
        unread_as(&got.expect_err("another tag"), Unread::Inconsistent),
        "a release of another tag disagrees with the asking"
    );
}

/// The site's latest release: the read carries no word of its own.
/// A 404 of the latest read tells its two meanings apart by the one
/// read of the repository: where the repository answers, the site
/// has no release to mark and the answer is none; where it is
/// absent too, the site holds no such project, `NotFound`.
#[test]
fn the_latest_release_tells_a_site_with_none_from_a_site_not_there() {
    let latest = recording("releases/fixture/latest.json");
    let repo = recording("reads_issue/repos-get-widget.json");
    let (got, asked) = through(vec![answered(200, &[], &latest)], || {
        CodeHost::default().latest_release()
    });
    assert_eq!(got.expect("the latest").expect("some").tag, "v1.1.0");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/latest");
    assert!(asked[0].args.is_empty() && asked[0].query.is_empty());
    let (got, asked) = through(vec![status(404), answered(200, &[], &repo)], || {
        CodeHost::default().latest_release()
    });
    assert!(
        got.expect("no latest").is_none(),
        "a site with none answers none"
    );
    assert_eq!(asked.len(), 2, "the repository read tells the absence");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}");
    let (got, asked) = through(vec![status(404), status(404)], || {
        CodeHost::default().latest_release()
    });
    assert_eq!(
        word(&got.unwrap_err()),
        word(&crate::bindings::outcome_to_world(Outcome::NotFound))
    );
    assert_eq!(asked.len(), 2);
    let (got, asked) = through(vec![status(403)], || CodeHost::default().latest_release());
    assert!(
        got.is_err(),
        "a refusal passes on with the repository not asked"
    );
    assert_eq!(asked.len(), 1);
}

/// The first page of the releases: the caller's word is the size of
/// the page and the first page under the route's listed keys, the
/// size capped at the hundred GitHub answers. `more` reads exactly
/// from the Link header; a page holding more items than the size
/// asked is no answer the page gives, the ports'
/// `Unread(Malformed)`, recorded; a `first` of 0 asks none and says
/// the site holds more where the page it read held an item.
#[test]
fn the_recent_releases_take_their_first_and_answer_more_from_the_link() {
    let (got, asked) = through(vec![answered(200, &[], THREE_RELEASES)], || {
        CodeHost::default().recent_releases(5)
    });
    let took = got.expect("the first five");
    assert_eq!(took.items.len(), 3);
    assert!(!took.more, "no Link header names a next page");
    assert_eq!(asked[0].query[0], ("per_page".to_string(), "5".to_string()));
    assert_eq!(asked[0].query[1], ("page".to_string(), "1".to_string()));
    let (got, _) = through(vec![answered(200, &[NEXT], THREE_RELEASES)], || {
        CodeHost::default().recent_releases(500)
    });
    let took = got.expect("a page that says more");
    assert!(took.more, "the Link header names a next page");
    let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
        CodeHost::default().recent_releases(2)
    });
    assert!(
        unread_as(&got.expect_err("more than asked"), Unread::Malformed),
        "three items on a page of two is no answer the page gives"
    );
    let one = {
        let mut page: Vec<serde_json::Value> =
            serde_json::from_slice(THREE_RELEASES).expect("the list answer");
        page.truncate(1);
        serde_json::to_vec(&page).expect("a page of one")
    };
    let (got, asked) = through(vec![answered(200, &[], &one)], || {
        CodeHost::default().recent_releases(0)
    });
    let took = got.expect("none of none");
    assert!(
        took.items.is_empty() && took.more,
        "the site holds more than none"
    );
    assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
}

/// One page of the planted releases world: the releases numbered
/// `from` to `to`, and the Link header naming page `next` as the next
/// one where it is given.
fn releases_page(from: u64, to: u64, next: Option<u32>) -> Result<Answer, Error> {
    let items: Vec<String> = (from..=to)
        .map(|i| {
            format!(
                r#"{{"id":{i},"tag_name":"v{i}","name":null,"draft":false,"prerelease":false,"published_at":"2026-11-26T14:09:53Z","body":null,"assets":[],"html_url":"https://github.com/acme/widget/releases/tag/v{i}"}}"#
            )
        })
        .collect();
    Ok(Answer {
        status: 200,
        headers: next.map_or_else(Vec::new, |page| {
            vec![(
                "link".to_string(),
                format!(
                    "<https://api.github.com/repos/acme/widget/releases?page={page}>; rel=\"next\""
                ),
            )]
        }),
        body: format!("[{}]", items.join(",")).into_bytes(),
    })
}

/// The planted world of a hundred and seventy one releases answers
/// whole: the walk asks the first page of a hundred, reads its Link
/// header name a next, asks the second page number, and the second
/// page names none. Two pages, a hundred and seventy one items, two
/// requests, nothing cut.
#[test]
fn a_hundred_and_seventy_one_releases_answer_whole_in_two_pages_and_two_requests() {
    let (got, asked) = through(
        vec![
            releases_page(1, 100, Some(2)),
            releases_page(101, 171, None),
        ],
        || CodeHost::default().releases(200),
    );
    let all = got.expect("the list of a hundred and seventy one answers whole");
    assert_eq!(all.len(), 171, "the pages sum to the list");
    assert_eq!(asked.len(), 2, "one request a page, the walk asks no more");
    assert_eq!(
        asked[0].query,
        [
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string())
        ]
    );
    assert_eq!(
        asked[1].query,
        [
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "2".to_string())
        ]
    );
}

/// The walk holds every release once and cuts at the caller's bound,
/// never handing over a short list: a second page that carries the
/// keeps past the bound is `Unread(Cut)`, a release the pages tell
/// twice is `Unread(Inconsistent)`, and a list still saying more at the
/// walk's own page cap is the cut too. A release the pages tell twice
/// asks the whole walk once more, and the second word stands.
#[test]
fn the_releases_walk_cuts_at_the_bound_the_cap_and_a_release_told_twice() {
    let (got, asked) = through(
        vec![releases_page(1, 2, Some(2)), releases_page(3, 4, None)],
        || CodeHost::default().releases(2),
    );
    assert!(unread_as(&got.expect_err("over the bound"), Unread::Cut));
    assert_eq!(
        asked.len(),
        2,
        "the cut comes when the keeps pass the bound"
    );
    let (got, asked) = through(
        vec![
            releases_page(1, 2, Some(2)),
            releases_page(2, 3, None),
            releases_page(1, 2, Some(2)),
            releases_page(2, 3, None),
        ],
        || CodeHost::default().releases(200),
    );
    assert!(
        unread_as(
            &got.expect_err("a release told twice"),
            Unread::Inconsistent
        ),
        "the second copy of a release, once more told, is no answer"
    );
    assert_eq!(asked.len(), 4, "the whole walk is asked once more");
    let running: Vec<Result<Answer, Error>> = (1..=50u32)
        .map(|page| releases_page(page as u64, page as u64, Some(page + 1)))
        .collect();
    let (got, asked) = through(running, || CodeHost::default().releases(100));
    assert!(
        unread_as(&got.expect_err("still running at the cap"), Unread::Cut),
        "a list still saying more at the cap is the cut, not a part"
    );
    assert_eq!(asked.len(), 50, "the walk turns no page past the cap");
}

/// A release published between two pages pushes the last one of page
/// one onto page two: the walk would see it twice and refuse. As the
/// tags walk does, the whole walk is asked once more: the settled
/// pages answer whole in four requests. A release the pages keep
/// telling twice leaves the second `Unread(Inconsistent)` standing,
/// the walk asking its pages once more and no more.
#[test]
fn a_release_published_between_the_pages_is_walked_once_more() {
    let (got, asked) = through(
        vec![
            releases_page(2, 4, Some(2)),
            releases_page(4, 6, None),
            releases_page(3, 5, Some(2)),
            releases_page(6, 8, None),
        ],
        || CodeHost::default().releases(200),
    );
    let all = got.expect("the once more answers the shifting list whole");
    assert_eq!(all.len(), 6, "the six releases of the settled pages");
    assert_eq!(asked.len(), 4, "two pages, the whole walk once more");
    let (got, asked) = through(
        vec![
            releases_page(1, 2, Some(2)),
            releases_page(2, 3, None),
            releases_page(1, 2, Some(2)),
            releases_page(2, 3, None),
        ],
        || CodeHost::default().releases(200),
    );
    assert!(
        unread_as(
            &got.expect_err("the second word stands"),
            Unread::Inconsistent
        ),
        "a release told twice in both readings is no answer"
    );
    assert_eq!(asked.len(), 4, "the walk asks its pages once more, no more");
}

/// The file of a release, a sink: the limit word is checked before
/// any request, a size past the route's own cap refused there, the
/// release of the tag is read and held, and the file named must be
/// one of its assets. A name the release does not list is
/// `NotFound`, recorded; the answer is the asset's own rest read
/// through the sink route, its number the one word, and no bytes
/// are asked of the site by the component.
#[test]
fn the_download_answers_the_asset_request_of_the_named_file() {
    let release = recording("releases/fixture/release-v1.1.0.json");
    let (got, asked) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().download(
            "v1.1.0".to_string(),
            "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
            "1048576".to_string(),
        )
    });
    let got = got.expect("the file request");
    assert_eq!(got.origin, "api");
    assert_eq!(got.method, "GET");
    assert_eq!(got.path, "/repos/{owner}/{repo}/releases/assets/{asset}");
    assert_eq!(
        got.args,
        vec![("asset".to_string(), "796197977".to_string())]
    );
    assert_eq!(asked.len(), 1, "the component asks the release alone");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/tags/{tag}");
    let (got, _) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().download(
            "v1.1.0".to_string(),
            "no-such-file.tar.gz".to_string(),
            "1048576".to_string(),
        )
    });
    assert_eq!(
        word(&got.unwrap_err()),
        word(&crate::bindings::outcome_to_world(Outcome::NotFound)),
        "a name the release does not list is no file of it"
    );
    let (got, _) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().download(
            "v9.9.9".to_string(),
            "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
            "1048576".to_string(),
        )
    });
    assert!(
        unread_as(&got.expect_err("another tag"), Unread::Inconsistent),
        "the release answered is held to the tag asked"
    );
    let (got, _) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().download(
            "v1.1.0".to_string(),
            "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
            "1073741824".to_string(),
        )
    });
    got.expect("the file request at the route's own cap");
    for limit in [
        "",
        "abc",
        "0",
        "00",
        "1 024",
        "-1",
        &"1".repeat(20),
        "1073741825",
        "10737418240",
        &"9".repeat(19),
    ] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                limit.to_string(),
            )
        });
        assert!(
            matches!(
                got.unwrap_err(),
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            ),
            "{limit:?} is no size"
        );
        assert!(
            asked.is_empty(),
            "{limit:?}: a size checked after a request"
        );
    }
}

/// The source archive at a commit, a sink like the file: the commit
/// must be a whole object id, forty or sixty four lowercase hex
/// bytes, the two formats a site hands out, and the limit a size
/// within the route's own cap, both before any request; a short id
/// is refused before any request and wants the whole id. The answer
/// is the tarball's request at that commit, asked by nothing.
#[test]
fn the_archive_answers_the_tarball_of_the_commit() {
    let at = "0123456789abcdef0123456789abcdef01234567".to_string();
    let (got, asked) = through(Vec::new(), || {
        CodeHost::default().archive(at.clone(), "1048576".to_string())
    });
    let got = got.expect("the tarball request");
    assert_eq!(got.origin, "api");
    assert_eq!(got.method, "GET");
    assert_eq!(got.path, "/repos/{owner}/{repo}/tarball/{ref}");
    assert_eq!(got.args, vec![("ref".to_string(), at.clone())]);
    assert!(asked.is_empty(), "the component asks nothing for the sink");
    let whole = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string();
    let (got, asked) = through(Vec::new(), || {
        CodeHost::default().archive(whole.clone(), "1048576".to_string())
    });
    let got = got.expect("the tarball request at a sixty four byte object");
    assert_eq!(got.args, vec![("ref".to_string(), whole.clone())]);
    assert!(asked.is_empty(), "the component asks nothing for the sink");
    let invalid = |outcome: wit_site::Outcome| {
        matches!(
            outcome,
            wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
        )
    };
    for at in [
        "",
        "dead",
        "01234567",
        "deadbeefdeadbeef",
        &"0".repeat(39),
        &"0".repeat(41),
        &"0".repeat(63),
        &"0".repeat(65),
        &"A".repeat(40),
        &"A".repeat(64),
        &"g".repeat(40),
        &"g".repeat(64),
    ] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().archive(at.to_string(), "1048576".to_string())
        });
        assert!(
            invalid(got.unwrap_err()),
            "{at:?} is no whole object id: the short id wants the whole of it"
        );
        assert!(asked.is_empty());
    }
    for limit in ["", "0", "one", "1073741825", "10737418240", &"9".repeat(19)] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().archive(at.clone(), limit.to_string())
        });
        assert!(invalid(got.unwrap_err()), "{limit:?} is no size");
        assert!(asked.is_empty());
    }
}

/// The file of a release rides a store: the component answers the asset
/// request, the recorded host turns it aside with the redirect the site
/// really answers, and the rule of tehas-app/tehas-factory#5526 for a
/// download hop rebuilds the store request from it, signed query, bytes
/// and all (tehas-app/tehas-factory#5526). The address is the measured
/// one; the query values are made up.
#[test]
fn the_download_follows_the_recorded_redirect_to_the_store() {
    use super::recorded_transport::{
        answer_of, exchanges, follow, mapping, method_entries, redirect_chains, Form, Recorded,
    };
    use crate::transport::Transport;
    let chain = redirect_chains()
        .into_iter()
        .find(|c| c.name == "release file")
        .expect("the release file chain");
    let release = recording("releases/fixture/release-v1.1.0.json");
    let (got, asked) = through(vec![answered(200, &[], &release)], || {
        CodeHost::default().download(
            "v1.1.0".to_string(),
            "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
            "1048576".to_string(),
        )
    });
    let got = got.expect("the file request");
    let want = &chain.first.outbound;
    assert_eq!(
        got.origin, want.origin,
        "the asset request of the named file"
    );
    assert_eq!(got.method, want.method, "method");
    assert_eq!(got.path, want.path, "template");
    assert_eq!(got.args, want.args, "the asset's own number");
    assert!(got.query.is_empty() && got.headers.is_empty() && got.body.is_none());
    assert_eq!(asked.len(), 1, "the component asks the release alone");
    let mut all = exchanges();
    all.push(chain.first.clone());
    all.push(chain.follow.clone());
    let mut host = Recorded::new("acme", "widget", &all);
    let answer = host.request(&got).expect("the redirect stands recorded");
    assert_eq!(answer.status, 302, "the site turns the file aside");
    let hop = follow(
        &mapping(),
        &method_entries(),
        "code-host.download",
        "acme",
        "widget",
        &answer,
    )
    .expect("the download hop is held to the table");
    let want = &chain.follow.outbound;
    assert_eq!(hop.origin, want.origin, "the hop rides the store");
    assert_eq!(hop.method, want.method, "method");
    assert_eq!(hop.path, want.path, "the measured path of the store");
    assert_eq!(hop.args, want.args, "the measured words of the store");
    assert_eq!(hop.query, want.query, "the signed query, values made up");
    assert!(hop.headers.is_empty() && hop.body.is_none());
    let stored = host.request(&hop).expect("the store answers the hop");
    assert_eq!(
        stored.status, 200,
        "the bytes stand behind the signed address"
    );
    assert_eq!(
        stored.body,
        answer_of(&chain.follow.recording, Form::Http).body,
        "the bytes are the recording's"
    );
}

/// The archive of a commit rides the code store the same way: asked by
/// nothing, turned aside by the recorded redirect, and the hop the
/// host's rule rebuilds is the tarball request at the store, gzip bytes
/// and all. The address is the measured one; it carries no query.
#[test]
fn the_archive_follows_the_recorded_redirect_to_the_store() {
    use super::recorded_transport::{
        answer_of, exchanges, follow, mapping, method_entries, redirect_chains, Form, Recorded,
    };
    use crate::transport::Transport;
    let chain = redirect_chains()
        .into_iter()
        .find(|c| c.name == "archive")
        .expect("the archive chain");
    let (got, asked) = through(Vec::new(), || {
        CodeHost::default().archive(
            "0123456789abcdef0123456789abcdef01234567".to_string(),
            "1048576".to_string(),
        )
    });
    let got = got.expect("the tarball request");
    let want = &chain.first.outbound;
    assert_eq!(got.origin, want.origin, "the tarball request of the commit");
    assert_eq!(got.method, want.method, "method");
    assert_eq!(got.path, want.path, "template");
    assert_eq!(got.args, want.args, "the whole object id");
    assert!(got.query.is_empty() && got.headers.is_empty() && got.body.is_none());
    assert!(asked.is_empty(), "the component asks nothing for the sink");
    let mut all = exchanges();
    all.push(chain.first.clone());
    all.push(chain.follow.clone());
    let mut host = Recorded::new("acme", "widget", &all);
    let answer = host.request(&got).expect("the redirect stands recorded");
    assert_eq!(answer.status, 302, "the site turns the archive aside");
    let hop = follow(
        &mapping(),
        &method_entries(),
        "code-host.archive",
        "acme",
        "widget",
        &answer,
    )
    .expect("the download hop is held to the table");
    let want = &chain.follow.outbound;
    assert_eq!(hop.origin, want.origin, "the hop rides the code store");
    assert_eq!(hop.method, want.method, "method");
    assert_eq!(hop.path, want.path, "the measured path of the store");
    assert_eq!(
        hop.args, want.args,
        "the whole id alone: the project words are the instance's"
    );
    assert!(hop.query.is_empty() && hop.headers.is_empty() && hop.body.is_none());
    let stored = host.request(&hop).expect("the store answers the hop");
    assert_eq!(stored.status, 200, "the bytes stand behind the address");
    assert_eq!(
        stored.body,
        answer_of(&chain.follow.recording, Form::Http).body,
        "the bytes are the recording's"
    );
}

/// The archive's request leaves with the media type GitHub's REST
/// reference gives the tarball endpoint, `application/vnd.github+json`:
/// the endpoint answers it with the redirect to the code store, and
/// answers `application/octet-stream` with a 415, so no archive is
/// read (tehas-app/tehas-plugin-github#336). The component builds the
/// request with no header; the host sends it with its sink row's own
/// accept and keeps it on the hop to the store.
#[test]
fn the_archive_asks_with_the_media_type_github_gives_the_tarball() {
    use super::recorded_transport::{mapping, sink_headers};
    let (got, asked) = through(Vec::new(), || {
        CodeHost::default().archive(
            "0123456789abcdef0123456789abcdef01234567".to_string(),
            "1048576".to_string(),
        )
    });
    let got = got.expect("the tarball request");
    assert!(asked.is_empty(), "the component asks nothing for the sink");
    let headers = sink_headers(&mapping(), &got).expect("a sink row names the tarball request");
    assert_eq!(
        headers,
        vec![(
            "accept".to_string(),
            "application/vnd.github+json".to_string()
        )],
        "the tarball request leaves with GitHub's own media type, not the one it answers with 415"
    );
}

/// The diff of a change, a sink like the archive: the answer is the
/// request of the pull request's own path, its number the one word, and
/// the component asks nothing. The host finds the diff's row by that
/// request and sends the row's own `accept`, GitHub's media type of a
/// diff. The limit is a word of the port's 64 bits: one past the row's
/// size is a good word, for the port's law asks a whole diff under the
/// largest there is, and the host holds the stream to the smaller.
#[test]
fn the_diff_answers_the_request_of_the_change_under_the_diffs_media_type() {
    use super::recorded_transport::{mapping, sink_headers};
    for limit in ["1", "1048576", "1073741825", "18446744073709551615"] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().diff("7".to_string(), limit.to_string())
        });
        let got = got.expect("the diff's request");
        assert_eq!(got.origin, "api");
        assert_eq!(got.method, "GET");
        assert_eq!(got.path, "/repos/{owner}/{repo}/pulls/{number}");
        assert_eq!(got.args, vec![("number".to_string(), "7".to_string())]);
        assert!(got.query.is_empty() && got.headers.is_empty() && got.body.is_none());
        assert!(asked.is_empty(), "the component asks nothing for the sink");
        assert_eq!(
            sink_headers(&mapping(), &got).expect("a sink row names the diff's request"),
            vec![(
                "accept".to_string(),
                "application/vnd.github.diff".to_string()
            )],
        );
    }
}

/// A number that is no change's and a limit that is no size are the
/// ports' `Refused(Invalid)`, recorded, with nothing asked.
#[test]
fn the_diff_checks_its_number_and_its_limit_before_any_request() {
    let invalid = |no: &str, limit: &str| {
        let host = CodeHost::default();
        let (got, asked) = through(Vec::new(), || host.diff(no.to_string(), limit.to_string()));
        assert_eq!(
            word(&got.expect_err("no word of a diff")),
            word(&crate::bindings::outcome_to_world(Outcome::Refused(
                Refusal::Invalid
            ))),
            "{no:?} under {limit:?}"
        );
        assert!(asked.is_empty(), "{no:?} under {limit:?} was asked");
        assert_eq!(GuestCodeHost::take_reports(&host).len(), 1);
    };
    for no in [
        "",
        "0",
        "00",
        "-7",
        "+7",
        "7/files",
        "seven",
        &"9".repeat(20),
    ] {
        invalid(no, "1048576");
    }
    for limit in [
        "",
        "0",
        "00",
        "-1",
        "+1",
        "1 024",
        "one",
        "18446744073709551616",
    ] {
        invalid("7", limit);
    }
}

/// The diff and the change's own read share an origin, a method and a
/// path, and the host tells them apart by the call in flight alone. So
/// the diff's row stands under the diff's entry and under no other, and
/// no entry names both: every other call that asks a pull request still
/// asks a parsed answer.
#[test]
fn no_call_that_reads_a_change_names_the_diffs_row() {
    let entries = super::recorded_transport::method_entries();
    let naming = |operation: &str| -> Vec<&str> {
        entries
            .iter()
            .filter(|(_, ops)| ops.iter().any(|op| op == operation))
            .map(|(name, _)| name.as_str())
            .collect()
    };
    assert_eq!(naming("code_host.diff"), ["code-host.diff"]);
    let reading = naming("pulls.get");
    assert!(reading.contains(&"code-host.change"), "{reading:?}");
    assert!(!reading.contains(&"code-host.diff"), "{reading:?}");
}

/// The recorded repository read of acme/widget, whose settings allow
/// every way of merging.
fn a_repository() -> serde_json::Value {
    serde_json::from_slice(&recording("rec-widget/repo.json")).expect("the recording is JSON")
}

/// The ways of merging, off one repository read: the recorded project
/// allows all three, and each word is its own setting's (built from the
/// recording, one way on at a time).
#[test]
fn the_merge_ways_are_the_projects_settings() {
    name_the_instance();
    let read = |body: &serde_json::Value| {
        let (got, asked) = through(
            vec![answered(200, &[], body.to_string().as_bytes())],
            || CodeHost::default().merge_ways(),
        );
        assert_eq!(asked.len(), 1, "one read answers the ways");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}");
        let ways = got.expect("the ways");
        (ways.merge, ways.squash, ways.rebase)
    };
    assert_eq!(read(&a_repository()), (true, true, true));
    for want in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut body = a_repository();
        body["allow_merge_commit"] = want.0.into();
        body["allow_squash_merge"] = want.1.into();
        body["allow_rebase_merge"] = want.2.into();
        assert_eq!(read(&body), want);
    }
}

/// An answer that leaves out any of the three settings, as GitHub's does
/// for an account that may not see them, cannot tell the ways: the ports'
/// `Refused(Unsupported)` after the one read, never a way turned off. A
/// project the host has not named is refused the same with nothing asked,
/// and an answer of another project is `Unread(Inconsistent)`.
#[test]
fn the_merge_ways_are_never_guessed() {
    let unnamed = CodeHost::default();
    assert!(refused_unasked(|| unnamed.merge_ways()));
    assert_eq!(GuestCodeHost::take_reports(&unnamed).len(), 1);

    name_the_instance();
    let refusal = |body: &serde_json::Value| {
        let host = CodeHost::default();
        let (got, asked) = through(
            vec![answered(200, &[], body.to_string().as_bytes())],
            || host.merge_ways(),
        );
        assert_eq!(asked.len(), 1, "one read and no second");
        assert_eq!(GuestCodeHost::take_reports(&host).len(), 1);
        got.expect_err("no ways to tell")
    };
    let ways = [
        "allow_merge_commit",
        "allow_squash_merge",
        "allow_rebase_merge",
    ];
    for left_out in [&ways[..], &ways[..1], &ways[1..2], &ways[2..]] {
        let mut body = a_repository();
        for way in left_out {
            body.as_object_mut().expect("an object").remove(*way);
        }
        assert!(
            unsupported(&Err::<(), _>(refusal(&body))),
            "without {left_out:?}"
        );
    }
    let mut other = a_repository();
    other["full_name"] = "acme/gadget".into();
    other["name"] = "gadget".into();
    other["html_url"] = "https://github.com/acme/gadget".into();
    assert!(unread_as(&refusal(&other), Unread::Inconsistent));
}

// The recent tags over the time-ordered document, five laws over
// recorded answers: the tags in the document's order, a tag with no
// time of its own among them, the cut to the first asked with `more`
// where it left one out, a page saying more with nothing to say so, and
// a failing read. Each law asks the time-ordered document once, the
// variables exactly the instance's two words and nothing of the
// component's own — the page of a hundred rides the document's text.

/// The bytes of one recorded answer of the time-ordered tags document.
fn recent_tags_recording(name: &str) -> Vec<u8> {
    recording(&format!("code-host/recent-tags/{name}"))
}

/// The names of the tags a took answers, in order.
fn tag_names(took: &wit_site::TookTag) -> Vec<&str> {
    took.items.iter().map(|tag| tag.name.as_str()).collect()
}

/// The one ask every recent-tags law takes: the time-ordered document,
/// the component's body its operation and no variable of its own.
fn asked_time_ordered_tags(asked: &[Outbound]) {
    assert_eq!(
        asked.len(),
        1,
        "the one question of the time-ordered document"
    );
    assert_eq!(asked[0].origin, "api");
    assert_eq!(asked[0].method, "POST");
    assert_eq!(asked[0].path, "/graphql");
    assert!(asked[0].args.is_empty() && asked[0].query.is_empty());
    assert_eq!(operation_of(&asked[0]), "TagsByTime");
}

/// The tags answer in the document's own order, by the date of the
/// commit each names: the method never re-sorts the list, and a caller
/// asking more than the page holds is answered the page as it stands. A
/// tag made later on an older commit (v1.1.0) comes after one made
/// earlier on a newer commit (v1.2.0).
#[test]
fn the_recent_tags_answer_in_the_documents_order() {
    let page = recent_tags_recording("tags-timed.json");
    let (got, asked) = through(vec![answered(200, &[], &page)], || {
        CodeHost::default().recent_tags(50)
    });
    let took = got.expect("the tags, newest commit first");
    assert_eq!(tag_names(&took), ["v3.0.0", "v2.0.0", "v1.0.0"]);
    assert!(!took.more, "the page says the site holds no more");
    asked_time_ordered_tags(&asked);
    let page = recording("rec-widget/releases/g-TagsByTime-after_null.json");
    let (got, _) = through(vec![answered(200, &[], &page)], || {
        CodeHost::default().recent_tags(2)
    });
    let took = got.expect("the first two");
    assert_eq!(tag_names(&took), ["v1.2.0", "v1.1.0"]);
    assert!(
        took.items[0].at < took.items[1].at,
        "made in the other order"
    );
}

/// A tag with no time of its own, a lightweight one, stands where the
/// document has it, by the date of its commit, and is told with no time.
/// So it does where the list is cut.
#[test]
fn a_recent_tag_with_no_time_stands_by_its_commit() {
    let page = recent_tags_recording("tags-mixed.json");
    let order = ["v4.0.0", "nightly-7", "v2.5.0", "nightly-3"];
    for first in [50, 2] {
        let (got, asked) = through(vec![answered(200, &[], &page)], || {
            CodeHost::default().recent_tags(first)
        });
        let took = got.expect("the tags in the page's order");
        assert_eq!(tag_names(&took), order[..order.len().min(first as usize)]);
        assert!(took.items[1].at.is_none(), "no time is made up for it");
        asked_time_ordered_tags(&asked);
    }
}

/// The list is never longer than the `first` asked, and `more` says that
/// a tag was left out: by a page that says more follow, or by the cut of
/// a last page. A last page given whole says none, also where it holds
/// as many as were asked for.
#[test]
fn the_recent_tags_are_cut_to_the_first_and_more_says_one_was_left_out() {
    let full = recent_tags_recording("tags-full.json");
    let (got, asked) = through(vec![answered(200, &[], &full)], || {
        CodeHost::default().recent_tags(2)
    });
    let took = got.expect("the first two of a full page");
    assert_eq!(tag_names(&took), ["v100.0.0", "v99.0.0"]);
    assert!(took.more, "a page that came back full says more follows");
    asked_time_ordered_tags(&asked);
    let last = recent_tags_recording("tags-last.json");
    for first in [5, 3] {
        let (got, asked) = through(vec![answered(200, &[], &last)], || {
            CodeHost::default().recent_tags(first)
        });
        let took = got.expect("the last page, whole");
        assert_eq!(took.items.len(), 3);
        assert!(!took.more, "{first}: the last page is given whole");
        asked_time_ordered_tags(&asked);
    }
    let (got, asked) = through(vec![answered(200, &[], &last)], || {
        CodeHost::default().recent_tags(2)
    });
    let took = got.expect("the first two of the last page");
    assert_eq!(took.items.len(), 2);
    assert!(took.more, "the third was left out");
    asked_time_ordered_tags(&asked);
}

/// A page saying more follows yet giving nothing to say so — no cursor
/// to read on from — is the standing read's own word, nothing half
/// read: `Unread(Malformed)`, recorded, with its one ask and no second.
#[test]
fn a_recent_tags_page_saying_more_with_nothing_to_say_so_is_the_reads_word() {
    let page = recent_tags_recording("tags-no-cursor.json");
    let (got, asked) = through(vec![answered(200, &[], &page)], || {
        CodeHost::default().recent_tags(2)
    });
    let got = got.expect_err("a page cannot say more on no cursor");
    assert!(unread_as(&got, Unread::Malformed), "{got:?}");
    asked_time_ordered_tags(&asked);
}

/// A failing read is the answer, never a short list: the refusal the
/// site answers the document's one question with passes on whole, and
/// no tags are handed over beside it.
#[test]
fn a_failing_recent_tags_read_fails_the_call() {
    let (got, asked) = through(vec![status(403)], || CodeHost::default().recent_tags(5));
    assert_eq!(
        word(&got.expect_err("the refused read fails the call")),
        word(&crate::bindings::outcome_to_world(Outcome::Forbidden))
    );
    asked_time_ordered_tags(&asked);
}

/// One page of the planted tags world: `count` tags named by `mark`,
/// the count the site says the list holds, and the page info's own
/// word on whether more follows and with what cursor to read on from.
fn tags_answer(total: u64, mark: &str, count: u64, more: bool, cursor: Option<&str>) -> Vec<u8> {
    let nodes: Vec<String> = (0..count)
        .map(|i| {
            format!(
                r#"{{"name":"{mark}{i}","target":{{"__typename":"Commit","oid":"0123456789abcdef0123456789abcdef01234567"}}}}"#
            )
        })
        .collect();
    let end = cursor.map_or_else(|| "null".to_string(), |c| format!("\"{c}\""));
    format!(
        r#"{{"data":{{"repository":{{"refs":{{"totalCount":{total},"pageInfo":{{"hasNextPage":{more},"endCursor":{end}}},"nodes":[{}]}}}}}}}}"#,
        nodes.join(",")
    )
    .into_bytes()
}

/// The tags read walks its pages under the one walker's rules: the
/// first page names no cursor, the second asks under the cursor the
/// page before gave, and the list ends where a page says nothing
/// follows. Two pages answer a hundred and fifty one tags in two
/// requests, the first carrying no word of its own.
#[test]
fn the_tags_walk_turns_the_pages_under_the_cursor_the_page_gives() {
    let first = tags_answer(151, "a", 100, true, Some("c1"));
    let second = tags_answer(151, "b", 51, false, None);
    let (got, asked) = through(
        vec![answered(200, &[], &first), answered(200, &[], &second)],
        || CodeHost::default().tags(200),
    );
    let all = got.expect("the list of a hundred and fifty one tags answers whole");
    assert_eq!(all.len(), 151, "the pages sum to the count pinned");
    assert_eq!(asked.len(), 2, "one request a page");
    assert_eq!(operation_of(&asked[0]), "Tags");
    let body: serde_json::Value =
        serde_json::from_slice(asked[0].body.as_deref().expect("a graphql body")).expect("json");
    assert_eq!(
        body["variables"],
        serde_json::json!({}),
        "the first page names no cursor"
    );
    let body: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_deref().expect("a graphql body")).expect("json");
    assert_eq!(
        body["variables"],
        serde_json::json!({ "after": "c1" }),
        "the walk carries the page mark alone"
    );
}

/// The walk's refusals and cuts, each by the one walker's rules: a
/// cursor that repeats is `Unread(Inconsistent)`, a count that moves
/// between pages asks the whole read once more and the second move
/// stands, a list the caller will not take cuts at the bound, and a
/// list still saying more at the walk's own page cap is the cut.
#[test]
fn the_tags_walk_refuses_a_repeat_a_drift_and_cuts_at_the_bound_and_cap() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &tags_answer(151, "a", 100, true, Some("c1"))),
            answered(200, &[], &tags_answer(151, "b", 51, true, Some("c1"))),
        ],
        || CodeHost::default().tags(200),
    );
    assert!(
        unread_as(&got.expect_err("a cursor told twice"), Unread::Inconsistent),
        "the walk refuses a cursor the pages repeat"
    );
    assert_eq!(asked.len(), 2, "the refusal stops the walk where it stands");
    let drift = || {
        vec![
            answered(200, &[], &tags_answer(200, "a", 100, true, Some("c1"))),
            answered(200, &[], &tags_answer(199, "b", 100, true, Some("c2"))),
            answered(200, &[], &tags_answer(200, "a", 100, true, Some("c1"))),
            answered(200, &[], &tags_answer(200, "b", 100, false, None)),
        ]
    };
    let (got, asked) = through(drift(), || CodeHost::default().tags(200));
    let all = got.expect("the moved count is asked once more and the second stands whole");
    assert_eq!(all.len(), 200, "the read made once more answers whole");
    assert_eq!(
        asked.len(),
        4,
        "two attempts of two pages, the walk asks no more"
    );
    let (got, asked) = through(
        vec![
            answered(200, &[], &tags_answer(200, "a", 100, true, Some("c1"))),
            answered(200, &[], &tags_answer(200, "b", 21, false, None)),
        ],
        || CodeHost::default().tags(120),
    );
    assert!(unread_as(&got.expect_err("over the bound"), Unread::Cut));
    assert_eq!(
        asked.len(),
        2,
        "the bound cuts, never a short list handed over"
    );
    let running: Vec<Result<Answer, Error>> = (1..=50u64)
        .map(|page| {
            answered(
                200,
                &[],
                &tags_answer(
                    5000,
                    &format!("p{page}"),
                    1,
                    true,
                    Some(&format!("c{page}")),
                ),
            )
        })
        .collect();
    let (got, asked) = through(running, || CodeHost::default().tags(100));
    assert!(
        unread_as(&got.expect_err("still running at the cap"), Unread::Cut),
        "a list still saying more at the cap is the cut, not a part"
    );
    assert_eq!(asked.len(), 50, "the walk turns no page past the cap");
}

/// The drift that stands: the read made once more moves again, and the
/// second `Unread(Inconsistent)` is the answer, no third attempt made.
#[test]
fn a_tags_count_moving_twice_leaves_the_second_inconsistent_standing() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &tags_answer(200, "a", 100, true, Some("c1"))),
            answered(200, &[], &tags_answer(199, "b", 100, false, None)),
            answered(200, &[], &tags_answer(200, "a", 100, true, Some("c1"))),
            answered(200, &[], &tags_answer(198, "b", 100, false, None)),
        ],
        || CodeHost::default().tags(200),
    );
    assert!(unread_as(
        &got.expect_err("the second move stands"),
        Unread::Inconsistent
    ));
    assert_eq!(
        asked.len(),
        4,
        "the twice way asks the read once more, no third time"
    );
}

#[test]
fn the_tags_read_replays_its_recorded_exchange() {
    assert_eq!(replay_tags().len(), 1);
}

#[test]
fn the_branch_read_replays_its_recorded_exchange() {
    assert_eq!(replay_branch().len(), 1);
}

#[test]
fn the_changes_reads_replay_their_recorded_exchanges() {
    let all = replay_changes(
        world::ChangeStates::All,
        "rec-widget/g-PullsList-all-created.json",
    );
    let open = replay_changes(
        world::ChangeStates::Open,
        "rec-widget/g-PullsList-open-created.json",
    );
    assert_eq!((all.len(), open.len()), (1, 1));
}

#[test]
fn the_changes_the_component_filters_replay_their_recorded_exchanges() {
    assert_eq!(replay_changes_by_me().len(), 1);
    assert_eq!(replay_changes_by_account().len(), 2);
    assert_eq!(replay_changes_closing().len(), 1);
    assert_eq!(replay_changes_merged_since().len(), 1);
    assert_eq!(replay_changes_updated_since().len(), 1);
}

#[test]
fn a_time_filtered_changes_read_asks_the_list_updated_newest_first() {
    assert_eq!(replay_time_filtered().len(), 2);
}

#[test]
fn the_changes_by_number_ask_their_numbers_of_the_aliased_document() {
    assert_eq!(replay_changes_by_number().len(), 2);
}

/// The recorded change numbered `no` of acme/widget's every change.
fn widget_change(no: &str) -> wit_site::ChangeDigest {
    crate::reads_graphql::changes(&recording(
        "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
    ))
    .expect("the recorded changes read")
    .into_iter()
    .find(|change| change.no == no)
    .expect("the recorded change")
}

/// Numbers are taken by value, as they are asked: a number word with
/// a leading zero passes the mapping's number rule and is asked as
/// its value, so "021" takes the change 21 the site answers, never
/// an empty list for a change that was asked and answered.
#[test]
fn a_number_word_takes_the_change_of_its_value() {
    let numbers = |words: &[&str]| wit_site::ChangeFilter {
        numbers: words.iter().map(|w| w.to_string()).collect(),
        ..change_filter(world::ChangeStates::All)
    };
    let change = widget_change("21");
    assert!(matches!(
        CodeHost::default().asked_number("code_host", Some("021")),
        Ok(21)
    ));
    assert!(change_taken(&numbers(&["021"]), None, &change));
    assert!(change_taken(&numbers(&["21"]), None, &change));
    assert!(!change_taken(&numbers(&["22", "0210"]), None, &change));
}

/// The node of a numbers recording of acme/widget under its alias
/// (the recordings name each alias by its number, `n21`).
fn numbers_node(recorded: &str, alias: &str) -> serde_json::Value {
    let answer: serde_json::Value =
        serde_json::from_slice(&recording(recorded)).expect("the recording is JSON");
    answer["data"]["repository"][alias].clone()
}

/// The recorded node of change `no` of acme/widget, 21 or 22.
fn number_node(no: u64) -> serde_json::Value {
    numbers_node("code-host/widget/numbers-21-22.json", &format!("n{no}"))
}

/// An answer of the changes by number in the document's own alias
/// shape: `viewer` where given, the repository's id and each slot
/// `sK` given, every other alias left out as the site leaves out an
/// alias not asked, and `errors` where given.
fn by_number_answer(
    viewer: Option<serde_json::Value>,
    slots: &[(usize, serde_json::Value)],
    errors: Option<serde_json::Value>,
) -> Vec<u8> {
    let mut repository = serde_json::Map::new();
    repository.insert("databaseId".to_string(), 7001.into());
    for (k, node) in slots {
        repository.insert(format!("s{k}"), node.clone());
    }
    let mut data = serde_json::Map::new();
    if let Some(viewer) = viewer {
        data.insert("viewer".to_string(), viewer);
    }
    data.insert("repository".to_string(), repository.into());
    let mut answer = serde_json::json!({ "data": data });
    if let Some(errors) = errors {
        answer["errors"] = errors;
    }
    serde_json::to_vec(&answer).expect("the answer is JSON")
}

/// The changes of `numbers` (of the handle's own author where `me`)
/// answered by `body`: what the handle answered beside the one
/// operation it asked.
fn by_number_read(
    numbers: &[&str],
    me: bool,
    body: &[u8],
) -> (
    Result<wit_site::WholeChangeDigest, wit_site::Outcome>,
    String,
) {
    let filter = wit_site::ChangeFilter {
        numbers: numbers.iter().map(|n| n.to_string()).collect(),
        author: me.then_some(world::Author::Me),
        ..change_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(vec![answered(200, &[], body)], || {
        CodeHost::default().changes(filter, 100)
    });
    assert_eq!(asked.len(), 1, "{numbers:?}");
    (got, operation_of(&asked[0]))
}

/// The changes by number read their answer whole, each slot held to
/// the number asked in it (`PullsByNumber`, `PullsByNumberViewer`).
/// The request is the host's fill, as the factory's host fills it:
/// alias k the k-th number beside `usek` true, every alias past them
/// `0` beside false; the answer, in the document's alias shape, leaves
/// out each alias not asked. The factory's host checks the request it
/// sends and never the numbers an answer holds, so this law is the
/// one check of them: a slot naming another number than the one asked
/// is `Unread(Inconsistent)`, a slot of a number not asked is
/// `Unread(Malformed)`, and an author of the handle's own with no
/// account id answered is `Unread(Malformed)`. A number the site
/// holds not, a null its NOT_FOUND error scoped to that alias vouches
/// for, is no change taken, in an alias the call asked or one it never
/// asked; any other error fails the read.
#[test]
fn the_changes_by_number_hold_each_slot_to_the_number_asked() {
    let filled = super::recorded_transport::host_body(
        "acme",
        "widget",
        "PullsByNumber",
        &by_number_words(&["21", "22"]),
    );
    let mut want = serde_json::json!({ "owner": "acme", "name": "widget" });
    for k in 0..ALIASES {
        let (n, used) = [(21, true), (22, true)]
            .get(k)
            .copied()
            .unwrap_or((0, false));
        want[format!("n{k}")] = n.into();
        want[format!("use{k}")] = used.into();
    }
    assert_eq!(filled["variables"], want);
    let both = by_number_answer(None, &[(0, number_node(21)), (1, number_node(22))], None);
    let (got, operation) = by_number_read(&["21", "22"], false, &both);
    assert_eq!(operation, "PullsByNumber");
    assert_eq!(numbers_of(&got.expect("the changes")), ["21", "22"]);
    let one = by_number_answer(None, &[(0, number_node(21))], None);
    let (got, _) = by_number_read(&["021"], false, &one);
    assert_eq!(numbers_of(&got.expect("the change")), ["21"]);
    let other = by_number_answer(None, &[(0, number_node(22))], None);
    let (got, _) = by_number_read(&["21"], false, &other);
    let got = got.expect_err("a node of another number");
    assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
    let (got, _) = by_number_read(&["21"], false, &both);
    let got = got.expect_err("a slot of a number not asked");
    assert!(unread_as(&got, Unread::Malformed), "{got:?}");
    let viewer = |id: serde_json::Value| Some(serde_json::json!({ "databaseId": id }));
    let mine = by_number_answer(
        viewer(900.into()),
        &[(0, number_node(21)), (1, number_node(22))],
        None,
    );
    let (got, operation) = by_number_read(&["21", "22"], true, &mine);
    assert_eq!(operation, "PullsByNumberViewer");
    assert_eq!(numbers_of(&got.expect("the handle's own")), ["21"]);
    for unnamed in [
        by_number_answer(None, &[(0, number_node(21))], None),
        by_number_answer(
            viewer(serde_json::Value::Null),
            &[(0, number_node(21))],
            None,
        ),
    ] {
        let (got, _) = by_number_read(&["21"], true, &unnamed);
        let got = got.expect_err("no account asking");
        assert!(unread_as(&got, Unread::Malformed), "{got:?}");
    }
    let recorded: serde_json::Value =
        serde_json::from_slice(&recording("code-host/widget/numbers-21-99.answer.json"))
            .expect("the recording is JSON");
    let mut vouched = recorded["errors"].clone();
    vouched[0]["path"] = serde_json::json!(["repository", "s1"]);
    assert_eq!(vouched[0]["type"], "NOT_FOUND");
    let gone = [(0, number_node(21)), (1, serde_json::Value::Null)];
    let missing = by_number_answer(None, &gone, Some(vouched.clone()));
    let (got, _) = by_number_read(&["21", "99"], false, &missing);
    assert_eq!(numbers_of(&got.expect("no change for 99")), ["21"]);
    let missing = by_number_answer(viewer(900.into()), &gone, Some(vouched.clone()));
    let (got, _) = by_number_read(&["21", "99"], true, &missing);
    assert_eq!(numbers_of(&got.expect("no change for 99")), ["21"]);
    let mut other = vouched.clone();
    other[0]["type"] = "FORBIDDEN".into();
    let present = [(0, number_node(21)), (1, number_node(22))];
    for unvouched in [
        by_number_answer(None, &gone, Some(other)),
        by_number_answer(None, &present, Some(vouched)),
    ] {
        let (got, _) = by_number_read(&["21", "22"], false, &unvouched);
        let got = got.expect_err("an error no null of its path vouches for");
        assert!(unread_as(&got, Unread::Malformed), "{got:?}");
    }
    // A vouched null in an alias that was never asked is no change
    // taken and no failure either: the asked number stands answered.
    let beyond = serde_json::json!([
        {"type": "NOT_FOUND", "path": ["repository", "s2"], "message": "Could not resolve"}
    ]);
    let unasked = by_number_answer(
        None,
        &[(0, number_node(21)), (2, serde_json::Value::Null)],
        Some(beyond),
    );
    let (got, _) = by_number_read(&["21"], false, &unasked);
    assert_eq!(
        numbers_of(&got.expect("the vouched null of an alias never asked")),
        ["21"]
    );
}

/// A recording's answer as JSON, to compose an answer from.
fn recorded_json(name: &str) -> serde_json::Value {
    serde_json::from_slice(&recording(name)).expect("the recording is JSON")
}

/// The board's open changes of three-open with change 21 closed: a
/// node of another state than the open changes asked.
fn three_open_one_closed() -> Vec<u8> {
    let mut answer = recorded_json("board/three-open/pulls-first.json");
    let node = &mut answer["data"]["repository"]["pullRequests"]["nodes"][0];
    assert_eq!(node["number"], 21);
    node["state"] = "CLOSED".into();
    node["closedAt"] = "2026-01-10T09:00:00Z".into();
    serde_json::to_vec(&answer).expect("the answer is JSON")
}

/// The reads that hand back a list of changes as the site gave it
/// hold each change to what was asked: GitHub was asked those states
/// and that head, so an answer naming a change of another state or
/// another head is `Unread(Inconsistent)`, never a change answered as
/// one asked. Each path: the changes read the site filters
/// (`PullsList`), the board's open changes (`BoardPulls`), with their
/// files (`BoardPullsFiles`) and with their siblings (`BoardPulls`
/// read whole). Siblings are read beside every open change alone, so
/// no head is asked there; its case is a change of another state.
#[test]
fn a_change_of_another_state_or_head_than_asked_is_inconsistent() {
    let elsewhere = || Some("no-such-branch".to_string());
    let open = || change_filter(world::ChangeStates::Open);
    let closed = || change_filter(world::ChangeStates::Closed);
    let inconsistent = |got: Result<Vec<String>, wit_site::Outcome>, asked: usize, what: &str| {
        assert_eq!(asked, 1, "{what}");
        let got = got.expect_err(what);
        assert!(unread_as(&got, Unread::Inconsistent), "{what}: {got:?}");
    };
    let widget = recording("code-host/widget/changes-OPEN.json");
    for (what, filter) in [
        ("changes of another state", closed()),
        (
            "changes of another head",
            wit_site::ChangeFilter {
                head: elsewhere(),
                ..open()
            },
        ),
    ] {
        let (got, asked) = through(vec![answered(200, &[], &widget)], || {
            CodeHost::default().changes(filter, 100)
        });
        let got = got.map(|c| numbers_of(&c).iter().map(|n| n.to_string()).collect());
        inconsistent(got, asked.len(), what);
    }
    let three = recording("board/three-open/pulls-first.json");
    for (files, path) in [
        (None, "open changes"),
        (Some(10), "open changes with files"),
    ] {
        for (what, filter) in [
            ("of another state", closed()),
            (
                "of another head",
                wit_site::ChangeFilter {
                    head: elsewhere(),
                    ..open()
                },
            ),
        ] {
            let ask = wit_site::ChangeAsk {
                filter,
                ..changes_ask(files, None)
            };
            let (got, asked) = through(vec![answered(200, &[], &three)], || {
                Board::default().open_changes(ask, 50)
            });
            let got = got.map(|items| items.into_iter().map(|i| i.change.no).collect());
            inconsistent(got, asked.len(), &format!("{path} {what}"));
        }
    }
    let closed_one = three_open_one_closed();
    let (got, asked) = through(vec![answered(200, &[], &closed_one)], || {
        Board::default().open_changes(changes_ask(None, Some(5)), 50)
    });
    let got = got.map(|items| items.into_iter().map(|i| i.change.no).collect());
    inconsistent(
        got,
        asked.len(),
        "open changes with siblings of another state",
    );
}

/// A recorded answer with the repository's id taken out, or null.
fn without_project_id(name: &str, null: bool) -> Vec<u8> {
    let mut answer = recorded_json(name);
    drop_project_id(&mut answer, null);
    serde_json::to_vec(&answer).expect("the answer is JSON")
}

/// Takes the repository's id out of an answer, or sets it null.
fn drop_project_id(answer: &mut serde_json::Value, null: bool) {
    let repository = answer["data"]["repository"]
        .as_object_mut()
        .expect("a repository");
    assert!(repository.contains_key("databaseId"));
    if null {
        repository.insert("databaseId".to_string(), serde_json::Value::Null);
    } else {
        repository.remove("databaseId");
    }
}

/// Every document of the changes and the board's open changes selects
/// the repository's id, and a change reads which project each
/// blueprint it closes is of by it: an answer without it, or with it
/// null, cannot say which closing references are of this project, so
/// it does not parse as its document, `Unread(Malformed)`, never a
/// list that reads every closing reference as elsewhere. Each path:
/// the closing blueprints filtered here (`PullsList`), the board's
/// siblings (`BoardPulls`), the changes by number (`PullsByNumber`),
/// and the lists the site filters (`PullsList`, `BoardPulls`,
/// `BoardPullsFiles`).
#[test]
fn a_changes_answer_without_its_project_id_is_malformed() {
    let widget = "code-host/widget/changes-OPEN_CLOSED_MERGED.json";
    let three = "board/three-open/pulls-first.json";
    let all = || change_filter(world::ChangeStates::All);
    for null in [false, true] {
        let mut got: Vec<(&str, Result<usize, wit_site::Outcome>, usize)> = Vec::new();
        let closing = wit_site::ChangeFilter {
            closing: vec!["7".to_string()],
            ..all()
        };
        let (read, asked) = through(
            vec![answered(200, &[], &without_project_id(widget, null))],
            || CodeHost::default().changes(closing, 100),
        );
        got.push(("closing", read.map(|c| c.len()), asked.len()));
        let (read, asked) = through(
            vec![answered(200, &[], &without_project_id(widget, null))],
            || CodeHost::default().changes(all(), 100),
        );
        got.push(("changes", read.map(|c| c.len()), asked.len()));
        for (files, siblings, what) in [
            (None, Some(5), "siblings"),
            (Some(10), None, "files"),
            (None, None, "open changes"),
        ] {
            let (read, asked) = through(
                vec![answered(200, &[], &without_project_id(three, null))],
                || Board::default().open_changes(changes_ask(files, siblings), 50),
            );
            got.push((what, read.map(|c| c.len()), asked.len()));
        }
        let mut answer: serde_json::Value =
            serde_json::from_slice(&by_number_answer(None, &[(0, number_node(21))], None))
                .expect("the answer is JSON");
        drop_project_id(&mut answer, null);
        let body = serde_json::to_vec(&answer).expect("the answer is JSON");
        let (read, _) = by_number_read(&["21"], false, &body);
        got.push(("numbers", read.map(|c| c.len()), 1));
        for (what, read, asked) in got {
            assert_eq!(asked, 1, "{what}");
            let read = read.expect_err(what);
            assert!(
                unread_as(&read, Unread::Malformed),
                "{what}, null {null}: {read:?}"
            );
        }
    }
}

/// The operation a composed question names and the words of its body:
/// the bytes the adapter hands the `http` import, exactly
/// `{"operation": <name>, "variables": {<words>}}`.
fn question_of(request: &Outbound) -> (String, serde_json::Map<String, serde_json::Value>) {
    assert_eq!(
        request.path, "/graphql",
        "the files question and the activity question are graphql posts"
    );
    let given: serde_json::Value = serde_json::from_slice(
        request
            .body
            .as_deref()
            .expect("a composed question has a body"),
    )
    .expect("the adapter's body is JSON");
    assert_eq!(
        given
            .as_object()
            .map(|words| words.keys().map(String::as_str).collect::<Vec<_>>()),
        Some(vec!["operation", "variables"]),
        "the adapter's body is not the one the gate takes"
    );
    (
        given["operation"]
            .as_str()
            .expect("an operation")
            .to_string(),
        given["variables"].as_object().expect("variables").clone(),
    )
}

/// The words of a question, as the gate takes them.
fn words(pairs: &[(&str, &str)]) -> serde_json::Map<String, serde_json::Value> {
    pairs
        .iter()
        .map(|(name, word)| (name.to_string(), serde_json::Value::from(*word)))
        .collect()
}

/// The files of a change: the request carries exactly the number it
/// was given, the document (`BoardMoreFiles`) asking its change by a
/// word of this component. Its answer selects no number of its change,
/// so the request carrying the call's number alone is the hold there
/// is: no word of the answer can disagree with the number asked, and
/// none can answer for another change.
#[test]
fn changed_files_asks_the_number_it_was_given_and_no_other_word() {
    let body = serde_json::json!({
        "data": {"repository": {"pullRequest": {"files": {
            "totalCount": 1,
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [{"path": "src/a.rs", "additions": 1, "deletions": 0}]
        }}}}
    })
    .to_string();
    let (got, asked) = through(vec![answered(200, &[], body.as_bytes())], || {
        CodeHost::default().changed_files("40".to_string(), 10)
    });
    assert_eq!(got.expect("the files of a change").len(), 1);
    assert_eq!(asked.len(), 1, "the one question of a whole page");
    let (operation, given) = question_of(&asked[0]);
    assert_eq!(operation, "BoardMoreFiles");
    assert_eq!(given, words(&[("number", "40")]));
}

/// A page of the files document: the count, the mark of the next page
/// where one follows, and the files of these numbers.
fn files_page(total: usize, next: Option<&str>, files: std::ops::Range<usize>) -> Vec<u8> {
    let nodes: Vec<serde_json::Value> = files
        .map(
            |n| serde_json::json!({"path": format!("src/f{n}.rs"), "additions": 1, "deletions": 0}),
        )
        .collect();
    serde_json::json!({
        "data": {"repository": {"pullRequest": {"files": {
            "totalCount": total,
            "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next},
            "nodes": nodes
        }}}}
    })
    .to_string()
    .into_bytes()
}

/// The changed files read of change 40 under `bound`, answered by these
/// pages, beside the words of each question it asked.
fn changed_files_of(
    pages: Vec<Result<Answer, Error>>,
    bound: u32,
) -> (
    Result<wit_site::WholeChangedFile, wit_site::Outcome>,
    Vec<serde_json::Map<String, serde_json::Value>>,
) {
    let (got, asked) = through(pages, || {
        CodeHost::default().changed_files("40".to_string(), bound)
    });
    (got, asked.iter().map(|q| question_of(q).1).collect())
}

/// The files of a change are read to their last page
/// (tehas-app/tehas-plugin-github#316): a hundred files are one
/// question, a hundred and one are two, the second carrying the mark the
/// first page gave beside the number.
#[test]
fn changed_files_walks_every_page_under_the_mark_of_the_page_before() {
    let first = words(&[("number", "40")]);
    let (got, asked) = changed_files_of(
        vec![answered(200, &[], &files_page(100, None, 0..100))],
        1000,
    );
    assert_eq!(got.expect("a hundred files").len(), 100);
    assert_eq!(asked, std::slice::from_ref(&first));
    let (got, asked) = changed_files_of(
        vec![
            answered(200, &[], &files_page(101, Some("F1"), 0..100)),
            answered(200, &[], &files_page(101, None, 100..101)),
        ],
        1000,
    );
    let files = got.expect("a hundred and one files");
    assert_eq!(files.len(), 101);
    assert_eq!(files[100].path, "src/f100.rs");
    assert_eq!(asked, [first, words(&[("number", "40"), ("files", "F1")])]);
}

/// More files than the caller's bound, or as many as GitHub lists at
/// most, are the cut on the page that says the count: no page follows.
#[test]
fn changed_files_past_a_bound_are_cut_and_no_page_follows() {
    for (total, bound) in [(101, 100), (3000, 5000), (3001, 5000)] {
        let (got, asked) = changed_files_of(
            vec![answered(200, &[], &files_page(total, Some("F1"), 0..100))],
            bound,
        );
        assert!(unread_of(&got, Unread::Cut), "{total} of {bound}: {got:?}");
        assert_eq!(asked.len(), 1, "{total} of {bound}");
    }
}

/// A page that fails in the middle fails the read with its own word, and
/// pages that disagree are no list: another count, a file or a mark
/// given twice, or fewer files than the count. No part is handed over.
#[test]
fn changed_files_that_fail_or_disagree_in_the_middle_are_not_answered() {
    let first = || answered(200, &[], &files_page(250, Some("F1"), 0..100));
    let (got, asked) = changed_files_of(vec![first(), answered(502, &[], b"")], 1000);
    assert!(
        matches!(got, Err(wit_site::Outcome::Unavailable(_))),
        "{got:?}"
    );
    assert_eq!(asked.len(), 2, "no page after the one that failed");
    for (what, second) in [
        ("another count", files_page(251, Some("F2"), 100..200)),
        ("a file twice", files_page(250, Some("F2"), 99..199)),
        ("a mark twice", files_page(250, Some("F1"), 100..200)),
        ("too few files", files_page(250, None, 100..200)),
    ] {
        let (got, asked) = changed_files_of(vec![first(), answered(200, &[], &second)], 1000);
        assert!(unread_of(&got, Unread::Inconsistent), "{what}: {got:?}");
        assert_eq!(asked.len(), 2, "{what}");
    }
}

/// The activity of a change, both windows: the request of either
/// document carries exactly the number of the change and nothing else,
/// and the forward answer — which names its change — is held to that
/// number besides: a pull request of another number is no answer to
/// this call, `Unread(Inconsistent)`.
#[test]
fn the_activity_requests_carry_the_number_and_hold_the_answer_to_it() {
    let forward = |number: u64| {
        serde_json::json!({
            "data": {"repository": {"pullRequest": {"number": number, "events": {
                "pageInfo": {"hasNextPage": false, "endCursor": null},
                "nodes": [{"__typename": "IssueComment", "createdAt": "2026-01-06T00:00:00Z"}]
            }}}}
        })
        .to_string()
    };
    let whole = forward(40);
    let (got, asked) = through(vec![answered(200, &[], whole.as_bytes())], || {
        CodeHost::default().activity("40".to_string(), wit_site::Window::Whole(2))
    });
    assert_eq!(got.expect("the whole window").items.len(), 1);
    let (operation, given) = question_of(&asked[0]);
    assert_eq!(operation, "PullEvents");
    assert_eq!(given, words(&[("number", "40")]));
    let other = forward(41);
    let (got, _) = through(vec![answered(200, &[], other.as_bytes())], || {
        CodeHost::default().activity("40".to_string(), wit_site::Window::Whole(2))
    });
    assert!(
        unread_of(&got, Unread::Inconsistent),
        "a pull request of another number: {got:?}"
    );
    let back = serde_json::json!({
        "data": {"repository": {"pullRequest": {"number": 40u64, "events": {
            "pageInfo": {"hasPreviousPage": false, "startCursor": null},
            "nodes": [{"__typename": "IssueComment", "createdAt": "2026-01-06T00:00:00Z"}]
        }}}}
    })
    .to_string();
    let (got, asked) = through(vec![answered(200, &[], back.as_bytes())], || {
        CodeHost::default().activity("40".to_string(), wit_site::Window::Last(5))
    });
    assert_eq!(got.expect("the last window").items.len(), 1);
    let (operation, given) = question_of(&asked[0]);
    assert_eq!(operation, "PullEventsLast");
    assert_eq!(given, words(&[("number", "40")]));
}

/// The head the check laws ask of.
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// One check suite of `app`, holding one finished run of the name asked
/// where `run` gives its end and the hour it began; a suite of GitHub
/// Actions is a run of `workflow` on a push.
fn suite(id: u64, app: &str, workflow: u64, run: Option<(&str, u64)>) -> serde_json::Value {
    let runs: Vec<_> = run
        .iter()
        .map(|(end, hour)| {
            serde_json::json!({"databaseId": 1_000_000 + id, "name": "verify",
                "status": "COMPLETED", "conclusion": end,
                "startedAt": format!("2026-11-26T{hour:02}:00:00Z")})
        })
        .collect();
    let ran = (app == "github-actions")
        .then(|| serde_json::json!({"event": "push", "workflow": {"databaseId": workflow}}));
    serde_json::json!({"databaseId": id,
        "app": {"databaseId": app.len(), "slug": app}, "workflowRun": ran,
        "checkRuns": {"totalCount": runs.len(), "nodes": runs}})
}

/// A suite of another App with no run of the name asked.
fn other(id: u64) -> serde_json::Value {
    suite(id, "other-app", 0, None)
}

/// The answer of one page of `all` as the site gives it to a question of
/// the checks. It is the site's own way with a filter that this law keeps:
/// where the document filters the check suites by a check's name, no suite
/// of GitHub Actions is listed.
fn suites_page(all: &[serde_json::Value], head: &str, request: &Outbound) -> serde_json::Value {
    let (operation, words) = question(request);
    let document = crate::corpus::document(&operation).expect("a persisted document");
    let args = document
        .text
        .split("checkSuites(")
        .nth(1)
        .expect("the suites are asked");
    // The suites' own words end where their fields begin.
    let args = args.split(") { totalCount").next().unwrap_or_default();
    let all: Vec<_> = all
        .iter()
        .filter(|suite| !args.contains("checkName") || suite["app"]["slug"] != "github-actions")
        .cloned()
        .collect();
    let (nodes, more, next) = part(&all, &words, "after", 100);
    let mut suites = serde_json::json!({"totalCount": all.len(), "nodes": nodes});
    if args.contains("$after") {
        suites["pageInfo"] = serde_json::json!({"hasNextPage": more, "endCursor": next});
    }
    serde_json::json!({"data": {"repository": {"ref": {"name": "main",
        "prefix": "refs/heads/", "target": {"__typename": "Commit", "oid": head,
            "checkSuites": suites,
            "status": {"contexts": [{"context": "verify", "state": "SUCCESS"}]}}}}}})
}

/// The checks of `main` read through the whole read, over `site`, with the
/// requests it made and the rows it left on the tally.
fn checks_over(
    site: impl FnMut(&Outbound) -> Result<Answer, Error> + 'static,
) -> (
    Result<(String, wit_site::Checks), wit_site::Outcome>,
    usize,
    usize,
) {
    let handle = CodeHost::default();
    let (got, asked) = answering("code-host.branch_checks", site, || {
        handle.branch_checks("main".to_string(), Some("verify".to_string()))
    });
    let got = got.map(|checks| checks.expect("the branch stands"));
    (got, asked.len(), CodeHost::take_reports(&handle).len())
}

/// The site of one standing head with these suites.
fn head_of(all: Vec<serde_json::Value>) -> impl FnMut(&Outbound) -> Result<Answer, Error> {
    move |request| sent(suites_page(&all, HEAD, request).to_string().into_bytes())
}

fn overall_of(got: Result<(String, wit_site::Checks), wit_site::Outcome>) -> world::Overall {
    got.expect("the checks read").1.overall
}

/// A red run that stands behind a hundred other suites is a fail, and so
/// is a red one on the second page beside a green one of its name on the
/// first; the status contexts, which every page repeats, stand once.
#[test]
fn a_red_check_past_the_first_hundred_suites_is_a_fail() {
    let red = suite(500, "github-actions", 7, Some(("FAILURE", 10)));
    let mut all: Vec<_> = (1..=100).map(other).collect();
    all.push(red.clone());
    let (got, asked, _) = checks_over(head_of(all.clone()));
    let (head, checks) = got.expect("all the suites");
    assert_eq!(head, HEAD);
    assert!(matches!(checks.overall, world::Overall::Fail));
    assert_eq!(checks.runs.len(), 2, "the red run and the one status");
    assert_eq!(asked, 3, "the first question, and the two pages");
    all[3] = suite(4, "third-app", 0, Some(("SUCCESS", 11)));
    let (got, _, _) = checks_over(head_of(all));
    assert!(matches!(overall_of(got), world::Overall::Fail));
}

/// A red check of GitHub Actions reads as red through the whole read, on
/// one page and past it, on a site that lists no suite of GitHub Actions
/// where the suites are filtered by a check's name.
#[test]
fn a_red_check_of_github_actions_reads_red_through_the_whole_read() {
    for (before, after) in [(0, 0), (20, 20), (150, 0), (150, 80)] {
        let all = (1..=before)
            .map(other)
            .chain([suite(500, "github-actions", 7, Some(("FAILURE", 10)))])
            .chain((501..501 + after).map(other))
            .collect();
        let (got, _, _) = checks_over(head_of(all));
        assert!(
            matches!(overall_of(got), world::Overall::Fail),
            "{before} suites before it and {after} after"
        );
    }
}

/// The runs of all the pages are folded together: the newest run of one
/// workflow and event counts, on whichever page its suite stands.
#[test]
fn the_runs_of_all_the_suites_pages_fold_as_one_list() {
    for (first, last, green) in [("FAILURE", "SUCCESS", true), ("SUCCESS", "FAILURE", false)] {
        // The older run on the first page and the newer on the second, and
        // the other way about.
        for (early, late) in [(10, 11), (11, 10)] {
            let ends = if early < late {
                (first, last)
            } else {
                (last, first)
            };
            let all = [suite(1, "github-actions", 7, Some((ends.0, early)))]
                .into_iter()
                .chain((2..=120).map(other))
                .chain([suite(500, "github-actions", 7, Some((ends.1, late)))])
                .collect();
            let (got, _, _) = checks_over(head_of(all));
            let (_, checks) = got.expect("all the suites");
            assert_eq!(checks.runs.len(), 2, "one run and the one status");
            assert_eq!(matches!(checks.overall, world::Overall::Pass), green);
        }
    }
}

/// What the checks of a head cost: one request for up to a hundred
/// suites, and past them the pages the count needs after it. More than a
/// thousand are cut from the first answer's count.
#[test]
fn the_checks_of_a_branch_ask_the_pages_the_count_needs() {
    for (count, requests) in [(0, 1), (1, 1), (100, 1), (101, 3), (300, 4), (1000, 11)] {
        let (got, asked, rows) = checks_over(head_of((1..=count).map(other).collect()));
        assert!(matches!(overall_of(got), world::Overall::Pass), "{count}");
        assert_eq!((asked, rows), (requests, 0), "{count} suites");
    }
    let (got, asked, rows) = checks_over(head_of((1..=1001).map(other).collect()));
    assert!(matches!(&got, Err(why) if unread_as(why, Unread::Cut)));
    assert_eq!((asked, rows), (1, 1), "cut with nothing more asked");
}

/// A head that moves between two pages stops the walk, and
/// the read is made once more from its first page; one that moves again is
/// `Unread(Inconsistent)`, recorded once.
#[test]
fn a_head_that_moves_between_two_pages_is_read_once_more() {
    let moved = "fedcba9876543210fedcba9876543210fedcba98";
    let red = || suite(500, "github-actions", 7, Some(("FAILURE", 10)));
    let all: Vec<_> = (1..=150).map(other).chain([red()]).collect();
    // The head moves for good at the third question, the second page.
    let pages = all.clone();
    let mut turn = 0;
    let (got, asked, rows) = checks_over(move |request| {
        turn += 1;
        let head = if turn < 3 { HEAD } else { moved };
        sent(suites_page(&pages, head, request).to_string().into_bytes())
    });
    let (head, checks) = got.expect("the second walk stands");
    assert_eq!(head, moved);
    assert!(matches!(checks.overall, world::Overall::Fail));
    assert_eq!((asked, rows), (5, 0));
    // The head moves at every question.
    let pages = all.clone();
    let mut turn = 0;
    let (got, asked, rows) = checks_over(move |request| {
        turn += 1;
        let head = format!("{turn:040x}");
        sent(suites_page(&pages, &head, request).to_string().into_bytes())
    });
    assert!(matches!(&got, Err(why) if unread_as(why, Unread::Inconsistent)));
    assert_eq!((asked, rows), (5, 1));
    // The branch is another one's, or a suite stands on two pages.
    for fault in ["other", "twice"] {
        let pages = all.clone();
        let (got, _, rows) = checks_over(move |request| {
            let mut page = suites_page(&pages, HEAD, request);
            let at = &mut page["data"]["repository"]["ref"];
            if question(request).1["after"].is_string() {
                match fault {
                    "other" => at["name"] = "trunk".into(),
                    _ => at["target"]["checkSuites"]["nodes"][0] = pages[0].clone(),
                }
            }
            sent(page.to_string().into_bytes())
        });
        assert!(
            matches!(&got, Err(why) if unread_as(why, Unread::Inconsistent)),
            "{fault}"
        );
        assert_eq!(rows, 1);
    }
}

/// A list still saying more after ten pages is cut, never a verdict from
/// the suites read so far.
#[test]
fn a_suites_list_that_never_ends_is_cut() {
    let mut turn = 0u64;
    let (got, asked, rows) = checks_over(move |request| {
        turn += 1;
        let nodes: Vec<_> = (0..100u64).map(|n| other(turn * 100 + n)).collect();
        let short: Vec<_> = nodes.iter().take(20).cloned().collect();
        let mut page = suites_page(&nodes, HEAD, request);
        let paged = question(request).0 == "BranchChecksPage";
        page["data"]["repository"]["ref"]["target"]["checkSuites"] = serde_json::json!({
            "totalCount": 900, "nodes": if paged { short } else { nodes },
            "pageInfo": {"hasNextPage": true, "endCursor": format!("c{turn}")}});
        sent(page.to_string().into_bytes())
    });
    assert!(matches!(&got, Err(why) if unread_as(why, Unread::Cut)));
    assert_eq!((asked, rows), (11, 1), "the first question and ten pages");
}

/// An answer with errors beside its data, as the site gives one whose
/// question outgrew its limits, is no answer, on the first question and on
/// a later page: never a pass, never a head with no checks.
#[test]
fn checks_beside_errors_are_never_read_as_whole() {
    for (count, at) in [(3, 1), (150, 1), (150, 2), (150, 3)] {
        let all: Vec<_> = (1..=count).map(other).collect();
        let mut turn = 0;
        let (got, asked, rows) = checks_over(move |request| {
            turn += 1;
            let mut page = suites_page(&all, HEAD, request);
            if turn == at {
                page["errors"] = serde_json::json!([{
                    "message": "Resource limits for this query exceeded."}]);
            }
            sent(page.to_string().into_bytes())
        });
        assert!(
            matches!(&got, Err(why) if unread_as(why, Unread::Malformed)),
            "{count} suites, question {at}: {:?}",
            got.map(|(_, checks)| checks.runs.len())
        );
        assert_eq!((asked, rows), (at, 1));
    }
}

/// Check suites that come while the pages are read stand behind the ones
/// read, so the walk reads on to the end of the longer list, a red one of
/// them too. A count that falls, or suites out of their order beside a
/// count that grows, is a list that moved: read once more, and then
/// inconsistent.
#[test]
fn suites_that_come_while_the_pages_are_read_are_read_too() {
    let green = || suite(1, "github-actions", 7, Some(("SUCCESS", 9)));
    let red = || suite(500, "github-actions", 7, Some(("FAILURE", 10)));
    type Grown = fn(u64) -> usize;
    let site = |grown: Grown, disorder: bool| {
        let mut all: Vec<_> = [green()].into_iter().chain((2..=250).map(other)).collect();
        all.push(red());
        if disorder {
            all.swap(3, 240);
        }
        let mut turn = 0;
        move |request: &Outbound| {
            turn += 1;
            let now = &all[..grown(turn)];
            sent(suites_page(now, HEAD, request).to_string().into_bytes())
        }
    };
    // The first question, then three pages: the last holds the red run.
    let (got, asked, rows) =
        checks_over(site(|turn| [248, 249, 250, 251][turn as usize - 1], false));
    assert!(matches!(overall_of(got), world::Overall::Fail));
    assert_eq!((asked, rows), (4, 0), "one walk");
    let moved: [(Grown, bool); 2] = [
        (|turn| 251 - turn as usize, false),
        (|turn| 240 + turn as usize, true),
    ];
    for (grown, disorder) in moved {
        let (got, _, rows) = checks_over(site(grown, disorder));
        assert!(matches!(&got, Err(why) if unread_as(why, Unread::Inconsistent)));
        assert_eq!(rows, 1);
    }
    // More than a read takes is the cut, though the first page counted less.
    let (got, _, _) = checks_over(|request: &Outbound| {
        let all: Vec<_> = (1..=1001).map(other).collect();
        let first = question(request).1["after"].is_null();
        let now = if first { &all[..999] } else { &all[..] };
        sent(suites_page(now, HEAD, request).to_string().into_bytes())
    });
    assert!(matches!(&got, Err(why) if unread_as(why, Unread::Cut)));
}

/// The changes read by their numbers are cut with one of fifty one links.
#[test]
fn the_changes_by_number_are_cut_with_one_of_many_links() {
    let node = |n: u64| {
        let mut node = change_by(number_node(21), if n == 2 { OTHER } else { OWN });
        node["number"] = n.into();
        node["url"] = format!("https://github.com/acme/widget/pull/{n}").into();
        node
    };
    let body = by_number_answer(
        None,
        &[(0, node(1)), (1, many_links(node(2), 7001)), (2, node(3))],
        None,
    );
    let filter = wit_site::ChangeFilter {
        numbers: vec!["1".to_string(), "2".to_string(), "3".to_string()],
        ..change_filter(world::ChangeStates::All)
    };
    let site = move |request: &Outbound| match question(request).0.as_str() {
        "PullsByNumber" => answered(200, &[], &body),
        _ => Err(Error::Refused(Rule::Route)),
    };
    let (got, _) = answering("code-host.changes", site, || {
        CodeHost::default().changes(filter, 100)
    });
    assert!(matches!(
        got,
        Err(wit_site::Outcome::Unread(world::Unread::Cut))
    ));
}

/// The changes read by their numbers are cut with one of a hundred and one labels.
#[test]
fn the_changes_by_number_are_cut_with_one_of_many_labels() {
    let node = |n: u64| {
        let mut node = change_by(number_node(21), if n == 2 { OTHER } else { OWN });
        node["number"] = n.into();
        node["url"] = format!("https://github.com/acme/widget/pull/{n}").into();
        node
    };
    let body = by_number_answer(
        None,
        &[(0, node(1)), (1, many_labels(node(2), 7001)), (2, node(3))],
        None,
    );
    let filter = wit_site::ChangeFilter {
        numbers: vec!["1".to_string(), "2".to_string(), "3".to_string()],
        ..change_filter(world::ChangeStates::All)
    };
    let site = move |request: &Outbound| match question(request).0.as_str() {
        "PullsByNumber" => answered(200, &[], &body),
        _ => Err(Error::Refused(Rule::Route)),
    };
    let (got, _) = answering("code-host.changes", site, || {
        CodeHost::default().changes(filter, 100)
    });
    assert!(matches!(
        got,
        Err(wit_site::Outcome::Unread(world::Unread::Cut))
    ));
}
