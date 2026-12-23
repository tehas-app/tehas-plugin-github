//! The laws of the attachment fetch's link walk (`src/reads_fetch.rs`):
//! the five shapes the fetch answers, each its own read and its own
//! words, and everything else refused whole. The refusals walk the bad
//! links of the factory's own tests (its `console/attach/src/link.rs`):
//! where the factory's rule cuts a link before a part that would leave
//! the folder, this walk knows no truncated link, the part that would
//! leave the folder refuses the whole address. A value is one segment:
//! no slash, no whole-dot part, no escaped slash, backslash or dot,
//! every escape a whole one; a link of more segments than its shape, a
//! folder of another project, a folder that is none of the store's, and
//! a host that is none of the stores answer nothing. The query of the
//! link is not sent. The project words of a repository link are held to
//! the words the host named, and no word of the credential stands in
//! any answer.

use github_adapter::reads_fetch;

/// The project the host named: the words every repository link is held
/// to, and the name the images walk never asks of them.
const OWNER: &str = "acme";
const REPO: &str = "widget";

/// The walk over the named project.
fn plan(link: &str) -> Option<reads_fetch::Plan> {
    reads_fetch::plan(link, OWNER, REPO)
}

/// The caller's words of an answered plan, as pairs.
fn arguments(link: &str) -> Vec<(String, String)> {
    plan(link).map(|p| p.arguments).unwrap_or_default()
}

/// The five shapes answer their own read with the caller's words of
/// their route alone: the project words of a repository link are the
/// host's and never an argument, and no word of the credential or a
/// header stands in any answer.
#[test]
fn the_five_shapes_answer_their_reads_with_their_words() {
    let got =
        plan("https://github.com/user-attachments/assets/11111111-2222-3333-4444-555555555555")
            .expect("an asset of the site's own store");
    assert_eq!(got.method, "fetch-assets");
    assert_eq!(
        got.arguments,
        [(
            "id".to_string(),
            "11111111-2222-3333-4444-555555555555".to_string()
        )]
    );

    let got = plan("https://github.com/user-attachments/files/21/proto.html")
        .expect("a file of the site's own store");
    assert_eq!(got.method, "fetch-files");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "21".to_string()),
            ("file".to_string(), "proto.html".to_string()),
        ]
    );

    let got = plan("https://github.com/acme/widget/assets/7/deadbeef")
        .expect("an asset of the named project");
    assert_eq!(got.method, "fetch-repo-assets");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "7".to_string()),
            ("id".to_string(), "deadbeef".to_string()),
        ],
        "the project words are the host's, not an argument"
    );

    let got = plan("https://github.com/acme/widget/files/3/log.txt")
        .expect("a file of the named project");
    assert_eq!(got.method, "fetch-repo-files");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "3".to_string()),
            ("file".to_string(), "log.txt".to_string()),
        ]
    );

    let got = plan("https://user-images.githubusercontent.com/12345/x.png")
        .expect("an image of the pasted store");
    assert_eq!(got.method, "fetch-images");
    assert_eq!(
        got.arguments,
        [
            ("uid".to_string(), "12345".to_string()),
            ("file".to_string(), "x.png".to_string()),
        ]
    );

    // A name of two parts may hold dots, hyphens and underscores, the
    // factory's own case, held to the naming of that project.
    let got = reads_fetch::plan(
        "https://github.com/ac-me.my_org/w-id.get/files/7/x.js",
        "ac-me.my_org",
        "w-id.get",
    )
    .expect("the factory's two-part name");
    assert_eq!(got.method, "fetch-repo-files");
}

/// The query of the link is not sent: it stands outside every word,
/// and a fragment is no part of the address at all.
#[test]
fn the_query_of_a_link_is_not_sent() {
    let got = plan("https://github.com/user-attachments/files/1/a.png?foo=bar&x=1")
        .expect("a file link with a query");
    assert_eq!(got.method, "fetch-files");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "1".to_string()),
            ("file".to_string(), "a.png".to_string()),
        ],
        "the query is no word of the read"
    );
    let got = plan("https://user-images.githubusercontent.com/7/x.png?sig=a%2Fb")
        .expect("an image link with a query");
    assert_eq!(got.method, "fetch-images");
    assert_eq!(
        got.arguments,
        [
            ("uid".to_string(), "7".to_string()),
            ("file".to_string(), "x.png".to_string()),
        ]
    );
    // A fragment is no part of the address: the whole answer is refused,
    // the factory's rule holds no fragment either.
    assert!(plan("https://github.com/acme/widget/files/2/c.js#frag").is_none());
}

/// The bad links refuse whole, the walk of the factory's own tests:
/// every address the factory cuts before a part that would leave the
/// folder, and every near shape, answers nothing. Where the factory's
/// rule truncates, this walk refuses, never answers the truncated link.
#[test]
fn bad_links_refuse_whole() {
    for link in [
        // The factory's list of no link at all.
        "https://github.com/",
        "https://github.com/a/b/other/1/x.html",
        "https://github.com/a/b/files/x/y.html",
        "https://github.com/a/b",
        "https://githubuser-attachments/assets/1",
        "https://example.com/assets/1",
        "https://github.com/a/b/files/1a/x.html",
        // The twelve the factory cuts before a part that would leave
        // the folder: no truncation is answered, the whole is refused.
        "https://github.com/o/r/files/1/../../raw/main/a.json",
        "https://github.com/o/r/files/1/./a.json",
        "https://github.com/o/r/files/1/%2e%2e/raw/a.json",
        "https://github.com/o/r/files/1/.%2E/raw/a.json",
        "https://github.com/o/r/files/1/..?x=1",
        "https://github.com/o/../files/1/a.json",
        "https://github.com/user-attachments/files/../../o/r/raw/a.json",
        "https://user-images.githubusercontent.com/../x.png",
        "https://github.com/user-attachments/files/1/../../o/r/raw/a.json",
        "https://github.com/o/r/files/1/a/../../../raw/a.json",
        "https://github.com/o/r/files/1/a%2f..%2fb.json",
        "https://github.com/o/r/files/1/a%5C..%5cb.json",
        // The same parts inside the named project: the walk refuses the
        // value, the naming alone is no cure.
        "https://github.com/acme/widget/files/1/../../raw/a.json",
        "https://github.com/acme/widget/files/1/a%2f..%2fb.json",
        "https://github.com/acme/widget/files/1/a%5C..%5cb.json",
        "https://github.com/acme/widget/files/./a.json",
        "https://github.com/acme/widget/assets/../7/x",
        // Escapes that are no escapes, and values that leave their
        // segment.
        "https://github.com/acme/widget/files/1/a%2",
        "https://github.com/acme/widget/files/1/a%zz",
        "https://github.com/acme/widget/files/1/a%2fb.json",
        "https://github.com/acme/widget/files/1/a%5cb.json",
        "https://github.com/acme/widget/files/1/a b.json",
        "https://github.com/acme/widget/files/1/..",
        "https://github.com/acme/widget/files/1/...",
        "https://github.com/acme/widget/files/1/a\\b.json",
        // More segments than the shape, or fewer.
        "https://github.com/user-attachments/assets/1/extra",
        "https://github.com/user-attachments/assets/",
        "https://github.com/user-attachments/files/1/",
        "https://github.com/user-attachments/files/1",
        "https://github.com/user-attachments/files/21/proto.html/extra",
        "https://github.com/acme/widget/assets/7/deadbeef/x",
        "https://github.com/acme/widget/files/3",
        "https://user-images.githubusercontent.com/12345",
        "https://user-images.githubusercontent.com/12345/x.png/extra",
        // A folder that is none of the store's.
        "https://github.com/acme/widget/tree/1/x",
        "https://github.com/user-attachments/blobs/1",
        // A folder of another project: the naming holds the two words.
        "https://github.com/other/widget/files/3/log.txt",
        "https://github.com/acme/other/assets/7/deadbeef",
        // A host that is none of the stores.
        "https://github.com.evil.example/user-attachments/assets/1",
        "https://GitHub.com/user-attachments/assets/1",
        "http://user-images.githubusercontent.com/1/x.png",
        // The images store holds digits alone, under ten of them.
        "https://user-images.githubusercontent.com/acme/x.png",
        "https://user-images.githubusercontent.com/1234567890/x.png",
        // The upload number of the files form is digits alone.
        "https://github.com/user-attachments/files/x/proto.html",
    ] {
        assert!(plan(link).is_none(), "{link} answers nothing");
    }
}

/// No word of the credential, no header word and no project word
/// leaves the walk: the answer of every shape holds the caller's words
/// of its route alone.
#[test]
fn the_walk_answers_the_callers_words_alone() {
    let allowed = ["id", "no", "file", "uid"];
    for link in [
        "https://github.com/user-attachments/assets/1",
        "https://github.com/user-attachments/files/2/proto.html",
        "https://github.com/acme/widget/assets/7/deadbeef",
        "https://github.com/acme/widget/files/3/log.txt",
        "https://user-images.githubusercontent.com/12345/x.png",
    ] {
        for (name, _) in arguments(link) {
            assert!(allowed.contains(&name.as_str()), "{link}: {name}");
        }
    }
}

// ------------------------------------------- the fetch answers (the handles)
//
// The fetch of a file the text linked to, a sink like the release file
// and the source archive: the component answers the request that
// fetches the bytes and never holds them, asked by nothing, the limit
// and the link checked before any request. The gate holds the
// credential and follows the site's redirect; the component sends no
// token and follows no hop. These laws drive the handles as the host
// calls them, the same public openings the open laws use.

use github_adapter::adapter_export::{Blueprints, Site};
use github_adapter::bindings::exports::tehas::adapter::site::{self as wit_site, GuestBlueprints};
use github_adapter::bindings::tehas::adapter::outcome::Refusal;

/// The naming every fetch law stands on.
fn name_the_project() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
}

/// One shape of the stores: the link as a text carries it, the answer
/// it must open, and the caller's words of that route.
struct SinkCase {
    link: &'static str,
    origin: &'static str,
    method: &'static str,
    path: &'static str,
    args: &'static [(&'static str, &'static str)],
}

/// The fetch answers each whole shape of the site's own stores with its
/// route's request, asked by nothing: the link's words fill the
/// template and nothing else, the project words of a repository link
/// are the host's, no header carries a credential, and no request of
/// its own stands before the answer.
#[test]
fn the_fetch_answers_the_request_of_the_named_file() {
    name_the_project();
    let cases = [
        SinkCase {
            link: "https://github.com/user-attachments/assets/11111111-2222-3333-4444-555555555555",
            origin: "web",
            method: "GET",
            path: "/user-attachments/assets/{id}",
            args: &[("id", "11111111-2222-3333-4444-555555555555")],
        },
        SinkCase {
            link: "https://github.com/user-attachments/files/21/proto.html",
            origin: "web",
            method: "GET",
            path: "/user-attachments/files/{no}/{file}",
            args: &[("no", "21"), ("file", "proto.html")],
        },
        SinkCase {
            link: "https://github.com/acme/widget/assets/7/deadbeef",
            origin: "web",
            method: "GET",
            path: "/{owner}/{name}/assets/{no}/{id}",
            args: &[("no", "7"), ("id", "deadbeef")],
        },
        SinkCase {
            link: "https://github.com/acme/widget/files/3/log.txt",
            origin: "web",
            method: "GET",
            path: "/{owner}/{name}/files/{no}/{file}",
            args: &[("no", "3"), ("file", "log.txt")],
        },
        SinkCase {
            link: "https://user-images.githubusercontent.com/12345/x.png",
            origin: "images",
            method: "GET",
            path: "/{uid}/{file}",
            args: &[("uid", "12345"), ("file", "x.png")],
        },
    ];
    for case in cases {
        let got = Blueprints::default()
            .fetch(case.link.to_string(), "1048576".to_string())
            .unwrap_or_else(|outcome| panic!("{}: {outcome:?}", case.link));
        assert_eq!(got.origin, case.origin, "{}", case.link);
        assert_eq!(got.method, case.method, "{}", case.link);
        assert_eq!(got.path, case.path, "{}", case.link);
        assert_eq!(
            got.args,
            case.args
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vec<_>>(),
            "{}: the caller's words of the route alone",
            case.link
        );
        assert!(
            got.headers.is_empty(),
            "{}: no token on the road, the credential is the gate's",
            case.link
        );
        assert!(
            <Site as wit_site::Guest>::meter().is_empty(),
            "{}: the component asks nothing for the sink",
            case.link
        );
    }
}

/// While the host has named no project the fetch answers unwired,
/// recorded, before any request: whose files a link stands on is a
/// word of the named project.
#[test]
fn the_fetch_answers_unwired_until_the_instance_is_named() {
    let handle = Blueprints::default();
    let got = handle.fetch(
        "https://github.com/acme/widget/files/3/log.txt".to_string(),
        "1048576".to_string(),
    );
    assert!(
        matches!(got, Err(wit_site::Outcome::Refused(Refusal::Unsupported))),
        "no naming, no answer"
    );
    let rows = Blueprints::take_reports(&handle);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].calls, 1);
    assert!(
        <Site as wit_site::Guest>::meter().is_empty(),
        "the unwired answer asks nothing"
    );
}

/// What the walk refuses, the fetch refuses in the ports' invalid
/// word, recorded, before any request: a link of no shape, of more
/// segments than its shape, of a part that would leave the folder, and
/// of a folder of another project than the one the host named. The
/// caller's limit must be a size within the route's own cap, checked
/// the same way before any request.
#[test]
fn the_fetch_refuses_in_plain_words_before_any_request() {
    name_the_project();
    for link in [
        "",
        "https://github.com/",
        "https://github.com/a/b",
        "https://github.com/a/b/files/x/y.html",
        "https://github.com/user-attachments/files/1/../../o/r/raw/a.json",
        "https://github.com/acme/widget/files/1/a%2f..%2fb.json",
        "https://github.com/acme/widget/files/1/..",
        "https://github.com/other/widget/files/3/log.txt",
        "https://github.com/acme/other/assets/7/deadbeef",
        "https://github.com/acme/widget/tree/1/x",
        "https://example.com/acme/widget/files/3/log.txt",
        "https://user-images.githubusercontent.com/acme/x.png",
    ] {
        let handle = Blueprints::default();
        let got = handle.fetch(link.to_string(), "1048576".to_string());
        assert!(
            matches!(got, Err(wit_site::Outcome::Refused(Refusal::Invalid))),
            "{link} is no whole link of the stores"
        );
        assert_eq!(
            Blueprints::take_reports(&handle).len(),
            1,
            "{link}: recorded"
        );
    }
    for limit in ["", "0", "abc", "1073741825", "10737418240", &"9".repeat(19)] {
        let got = Blueprints::default().fetch(
            "https://github.com/user-attachments/files/3/log.txt".to_string(),
            limit.to_string(),
        );
        assert!(
            matches!(got, Err(wit_site::Outcome::Refused(Refusal::Invalid))),
            "{limit:?} is no size"
        );
    }
    Blueprints::default()
        .fetch(
            "https://github.com/user-attachments/files/3/log.txt".to_string(),
            "1073741824".to_string(),
        )
        .expect("the request at the route's own cap");
    assert!(
        <Site as wit_site::Guest>::meter().is_empty(),
        "a fetch that asks the site"
    );
}

// What the segment's type refuses, the walk refuses whole, before any
// request: one law for each refusal, each with its plain word.

/// The host keeps files whose name begins with a dot: the file segment
/// holds to the host's rule for a file, not to the git tag rule, so
/// the dot-front name is planned whole at each of the three stores
/// (tehas-app/tehas-plugin-github#295).
#[test]
fn a_file_may_begin_with_a_dot() {
    let got = reads_fetch::plan(
        "https://github.com/user-attachments/files/3/.hidden",
        "acme",
        "widget",
    )
    .expect("a dot-front file of the site's own store");
    assert_eq!(got.method, "fetch-files");
    assert_eq!(
        got.arguments[1],
        ("file".to_string(), ".hidden".to_string())
    );
    let got = reads_fetch::plan(
        "https://github.com/acme/widget/files/3/.hidden",
        "acme",
        "widget",
    )
    .expect("a dot-front file of the named project");
    assert_eq!(got.method, "fetch-repo-files");
    let got = reads_fetch::plan(
        "https://user-images.githubusercontent.com/123/.x.png",
        "acme",
        "widget",
    )
    .expect("a dot-front file of the images store");
    assert_eq!(got.method, "fetch-images");
}

/// A file name that ends with a dot is a name of the stores: only the
/// lone dot and its double are none, a trailing dot alone stands.
#[test]
fn a_file_may_end_with_a_dot() {
    for (link, method) in [
        (
            "https://github.com/user-attachments/files/3/report.",
            "fetch-files",
        ),
        (
            "https://github.com/acme/widget/files/3/x.",
            "fetch-repo-files",
        ),
    ] {
        let got = reads_fetch::plan(link, "acme", "widget")
            .unwrap_or_else(|| panic!("{link} ends a name with a dot and stands"));
        assert_eq!(got.method, method, "{link}");
    }
}

/// The lock word serves a file and refuses no fetch: a name ending in
/// the lock word is a file of the stores, while an asset id is a value
/// of the tag type and stays refused whole (tehas-app/tehas-plugin-github#295).
#[test]
fn the_lock_word_serves_a_file_and_not_an_asset_id() {
    let got = reads_fetch::plan(
        "https://github.com/user-attachments/files/3/build.lock",
        "acme",
        "widget",
    )
    .expect("a lock-named file of the site's own store");
    assert_eq!(got.method, "fetch-files");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "3".to_string()),
            ("file".to_string(), "build.lock".to_string()),
        ]
    );
    assert!(
        reads_fetch::plan(
            "https://github.com/acme/widget/assets/7/build.lock",
            "acme",
            "widget"
        )
        .is_none(),
        "an asset id holds to the tag rule, which refuses the lock word"
    );
}

/// The changelog's claim at the one opening the host calls: files of
/// the stores whose names the tag rule once refused are fetched by
/// their real names, the plan, the request and the path sent alike
/// (tehas-app/tehas-plugin-github#295).
#[test]
fn the_stores_files_are_fetched_by_their_real_names() {
    name_the_project();
    let cases = [
        SinkCase {
            link: "https://github.com/user-attachments/files/3/Cargo.lock",
            origin: "web",
            method: "GET",
            path: "/user-attachments/files/{no}/{file}",
            args: &[("no", "3"), ("file", "Cargo.lock")],
        },
        SinkCase {
            link: "https://github.com/acme/widget/files/4/report..txt",
            origin: "web",
            method: "GET",
            path: "/{owner}/{name}/files/{no}/{file}",
            args: &[("no", "4"), ("file", "report..txt")],
        },
        SinkCase {
            link: "https://user-images.githubusercontent.com/12345/photo.png",
            origin: "images",
            method: "GET",
            path: "/{uid}/{file}",
            args: &[("uid", "12345"), ("file", "photo.png")],
        },
    ];
    for case in cases {
        let got = Blueprints::default()
            .fetch(case.link.to_string(), "1048576".to_string())
            .unwrap_or_else(|outcome| panic!("{}: {outcome:?}", case.link));
        assert_eq!(got.origin, case.origin, "{}", case.link);
        assert_eq!(got.method, case.method, "{}", case.link);
        assert_eq!(got.path, case.path, "{}", case.link);
        assert_eq!(
            got.args,
            case.args
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vec<_>>(),
            "{}: the caller's words of the route alone",
            case.link
        );
        assert!(
            got.headers.is_empty(),
            "{}: no token on the road, the credential is the gate's",
            case.link
        );
        assert!(
            <Site as wit_site::Guest>::meter().is_empty(),
            "{}: the component asks nothing for the sink",
            case.link
        );
    }
}

/// A project whose name begins with a dot or ends in `.lock` has its
/// own folder fetched: the project word of the own-folder forms is held
/// to the rule the route types it with, the filename rule of
/// [`github_adapter::routes::check_value`], as the host holds it, and
/// no longer to the tag rule. The asset and the file forms both plan
/// their read with the caller's words alone, and the fetch of a project
/// the host named `.github` builds the request of its own folder
/// (tehas-app/tehas-plugin-github#351).
#[test]
fn the_dot_project_fetches_its_own_folder() {
    for repo in [".github", "x.lock", ".dotfiles.lock"] {
        let files = format!("https://github.com/acme/{repo}/files/3/log.txt");
        let got = reads_fetch::plan(&files, "acme", repo)
            .unwrap_or_else(|| panic!("{files}: the own folder of {repo} is fetched"));
        assert_eq!(got.method, "fetch-repo-files", "{files}");
        assert_eq!(
            got.arguments,
            [
                ("no".to_string(), "3".to_string()),
                ("file".to_string(), "log.txt".to_string()),
            ],
            "{files}: the caller's words alone"
        );
        let assets = format!("https://github.com/acme/{repo}/assets/7/deadbeef");
        let got = reads_fetch::plan(&assets, "acme", repo)
            .unwrap_or_else(|| panic!("{assets}: the own folder of {repo} is fetched"));
        assert_eq!(got.method, "fetch-repo-assets", "{assets}");
        assert_eq!(
            got.arguments,
            [
                ("no".to_string(), "7".to_string()),
                ("id".to_string(), "deadbeef".to_string()),
            ],
            "{assets}: the caller's words alone"
        );
    }
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: ".github".to_string(),
    });
    let got = Blueprints::default()
        .fetch(
            "https://github.com/acme/.github/files/3/log.txt".to_string(),
            "1048576".to_string(),
        )
        .expect("the own folder of .github builds its request");
    assert_eq!(got.path, "/{owner}/{name}/files/{no}/{file}");
    assert_eq!(
        got.args,
        [
            ("no".to_string(), "3".to_string()),
            ("file".to_string(), "log.txt".to_string()),
        ]
    );
}

/// The project words the filename rule refuses stay refused: the lone
/// dot, its double, a word with a slash and a word with a percent
/// answer nothing, whether the host named them or not, in the asset
/// and the file forms both.
#[test]
fn the_own_folder_of_a_project_no_filename_names_is_refused() {
    for (link, repo) in [
        ("https://github.com/acme/./files/3/log.txt", "."),
        ("https://github.com/acme/./assets/7/deadbeef", "."),
        ("https://github.com/acme/../files/3/log.txt", ".."),
        ("https://github.com/acme/../assets/7/deadbeef", ".."),
        ("https://github.com/acme/a/b/files/3/log.txt", "a/b"),
        ("https://github.com/acme/a%2Fb/files/3/log.txt", "a/b"),
        ("https://github.com/acme/a%2Fb/files/3/log.txt", "a%2Fb"),
        ("https://github.com/acme/a%2Fb/assets/7/deadbeef", "a%2Fb"),
        // A whole escape of a plain letter passes the walk's own text
        // check, so this row is refused by the filename rule alone: a
        // percent is no part of a filename.
        ("https://github.com/acme/a%41b/files/3/log.txt", "a%41b"),
    ] {
        assert!(
            reads_fetch::plan(link, "acme", repo).is_none(),
            "{link} names no project of the filename rule"
        );
    }
}

/// The folder word of the own-project rows is the host's alone: a row
/// that would have the component fill `name` is refused by the ports'
/// own law before any host reads it, while the same row of the
/// instance word stands whole (tehas-app/tehas-plugin-github#144).
#[test]
fn a_folder_word_the_component_would_fill_is_refused_by_the_vendored_law() {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON");
    let probe = |source: &str| -> Result<(), String> {
        let mut reach = manifest["adapter"]["reach"].clone();
        let rows = reach["exact"]
            .as_array_mut()
            .expect("the reach holds exact rows");
        let row = rows
            .iter_mut()
            .find(|r| r["path"] == "/{owner}/{name}/assets/{no}/{id}")
            .expect("the own-project asset row stands");
        row["vars"]["name"]["source"] = serde_json::Value::String(source.to_string());
        let reach: tehas_ports::Reach =
            serde_json::from_value(reach).expect("the reach reads with the probed row");
        reach.check()
    };
    probe("instance").expect("the host fills the folder word whole");
    let why = probe("adapter").expect_err("the component names no project folder");
    assert!(
        why.contains("name"),
        "the refusal must name the word: {why}"
    );
}

// The name goes to the host decoded, as tehas-app/tehas-plugin-github#278
// settled, and the walk refuses a word only where its DECODED value
// is none of the type: a slash, a space, a control byte, a dot in
// front, and since tehas-app/tehas-plugin-github#97 also a question
// mark, a hash or a percent, each in plain words: the host refuses
// those three in a part of a path, so a decoded name is held to the
// same refusal as the slash is. The escapes of the factory's walk
// stand as they were read (tehas-app/tehas-plugin-github#144): only
// whole escapes, and none of a slash, a backslash or a dot.

/// A whole escape of a harmless byte names the file plainly, and the
/// plan hands the host the decoded word, no percent of the link left
/// in it: the host encodes it itself.
#[test]
fn the_walk_hands_the_host_the_decoded_name() {
    let got = arguments("https://github.com/acme/widget/files/7/report%5Fname.md");
    assert_eq!(
        got,
        vec![
            ("no".to_string(), "7".to_string()),
            ("file".to_string(), "report_name.md".to_string()),
        ],
        "the escaped underscore names the plain file"
    );
    let got = arguments("https://user-images.githubusercontent.com/123/photo%2D1.png");
    assert_eq!(
        got[1].1, "photo-1.png",
        "the escaped dash names the plain file"
    );
}

/// A name whose decoded value holds a space is none of the type and
/// refuses whole, in plain words: the same refusal for the file, the
/// asset and the image forms.
#[test]
fn a_decoded_space_refuses_whole() {
    for link in [
        "https://github.com/user-attachments/files/7/my%20photo.png",
        "https://github.com/acme/widget/files/7/a%20b.txt",
        "https://user-images.githubusercontent.com/123/a%20b.png",
    ] {
        assert!(
            reads_fetch::plan(link, OWNER, REPO).is_none(),
            "{link} decodes to a name with a space"
        );
    }
}

/// A name whose decoded value holds a control byte is none of the
/// type and refuses whole.
#[test]
fn a_decoded_control_byte_refuses_whole() {
    for link in [
        "https://github.com/acme/widget/files/7/a%01b.txt",
        "https://github.com/acme/widget/files/7/a%0Ab.txt",
    ] {
        assert!(
            reads_fetch::plan(link, OWNER, REPO).is_none(),
            "{link} decodes to a name with a control byte"
        );
    }
}

/// A name whose decoded value holds a percent is none of the type and
/// refuses whole: the host refuses a percent in a part of a path, so
/// the walk answers it before any request
/// (tehas-app/tehas-plugin-github#97).
#[test]
fn a_decoded_percent_refuses_whole() {
    for link in [
        "https://github.com/acme/widget/files/7/100%25.md",
        "https://github.com/user-attachments/files/7/a%25b.png",
    ] {
        assert!(
            reads_fetch::plan(link, OWNER, REPO).is_none(),
            "{link} decodes to a name with a percent"
        );
    }
}

/// A name whose decoded value holds a question mark is none of the
/// type and refuses whole: the host refuses a question mark in a part
/// of a path.
#[test]
fn a_decoded_question_refuses_whole() {
    for link in [
        "https://github.com/acme/widget/files/7/a%3Fb.txt",
        "https://user-images.githubusercontent.com/123/a%3Fb.png",
    ] {
        assert!(
            reads_fetch::plan(link, OWNER, REPO).is_none(),
            "{link} decodes to a name with a question mark"
        );
    }
}

/// A name whose decoded value holds a hash is none of the type and
/// refuses whole: the host refuses a hash in a part of a path.
#[test]
fn a_decoded_hash_refuses_whole() {
    for link in [
        "https://github.com/acme/widget/files/7/a%23b.txt",
        "https://github.com/user-attachments/files/7/a%23b.png",
    ] {
        assert!(
            reads_fetch::plan(link, OWNER, REPO).is_none(),
            "{link} decodes to a name with a hash"
        );
    }
}

/// The word the plan hands the host is the decoded one: whatever
/// escapes the link wrote, the answer holds the name plain, and no
/// escape leaves an address byte standing behind it (a harmless
/// escape names the plain file; the separators are refused whole).
#[test]
fn every_answered_name_is_handed_on_decoded() {
    let cases = [
        (
            "https://github.com/user-attachments/assets/dead%2Dbeef",
            "dead-beef",
        ),
        (
            "https://github.com/acme/widget/assets/7/dead%5Fbeef",
            "dead_beef",
        ),
        (
            "https://user-images.githubusercontent.com/123/photo%2D1.png",
            "photo-1.png",
        ),
        (
            "https://github.com/acme/widget/files/7/report%5Fname.md",
            "report_name.md",
        ),
    ];
    for (link, plain) in cases {
        let got = arguments(link);
        assert_eq!(
            got.last().map(|(_, v)| v.as_str()),
            Some(plain),
            "{link} must hand the host the plain name"
        );
    }
}

/// A name written with an escape of the plus is a name with a plus:
/// the rule is held to the DECODED name, which is what the host
/// sends. The plan names the file with the plus, the request builds,
/// and the path sent carries the plus plain, the host encoding it
/// again on the road (tehas-app/tehas-plugin-github#295).
#[test]
fn a_name_written_with_an_escape_of_the_plus_goes_out_with_a_plus() {
    name_the_project();
    let link = "https://github.com/user-attachments/files/7/c%2Bplus.md";
    let got = arguments(link);
    assert_eq!(
        got,
        vec![
            ("no".to_string(), "7".to_string()),
            ("file".to_string(), "c+plus.md".to_string()),
        ],
        "the escaped plus names the file with a plus"
    );
    let got = Blueprints::default()
        .fetch(link.to_string(), "1048576".to_string())
        .expect("the plus-named file builds its request");
    assert_eq!(got.path, "/user-attachments/files/{no}/{file}");
    assert!(
        got.args
            .iter()
            .any(|(k, v)| k == "file" && v == "c+plus.md"),
        "the path sent carries the plus: {:?}",
        got.args
    );
}

/// A plus-named file is planned under its decoded name at each of the
/// three stores, and the name of the plan is one the filename rule
/// takes (tehas-app/tehas-plugin-github#295).
#[test]
fn a_plus_named_file_is_planned_under_its_decoded_name_at_each_store() {
    for (link, method, plain) in [
        (
            "https://github.com/user-attachments/files/7/c%2Bplus.md",
            "fetch-files",
            "c+plus.md",
        ),
        (
            "https://github.com/acme/widget/files/7/Dism%2B%2B.log",
            "fetch-repo-files",
            "Dism++.log",
        ),
        (
            "https://user-images.githubusercontent.com/123/C%2B%2B.log",
            "fetch-images",
            "C++.log",
        ),
    ] {
        let got = plan(link).unwrap_or_else(|| panic!("{link}: a plus-named file"));
        assert_eq!(got.method, method, "{link}");
        assert_eq!(
            got.arguments.last().map(|(_, v)| v.as_str()),
            Some(plain),
            "{link}: the decoded name"
        );
        assert!(
            github_adapter::routes::check_value("filename", plain).is_ok(),
            "{plain} is a name of the filename rule"
        );
    }
}

/// A name the filename rule refuses is refused by that rule: a
/// percent, a space, a question mark, a hash, a backslash and a letter
/// outside plain ASCII each fail [`github_adapter::routes::check_value`]
/// in its own words, as a name that is not a filename, and the link
/// that decodes to that name is refused whole at each of the three
/// stores (tehas-app/tehas-plugin-github#295).
#[test]
fn a_name_the_filename_rule_refuses_is_refused_by_that_rule() {
    for (plain, written) in [
        ("100%.md", "100%25.md"),
        ("a b.md", "a%20b.md"),
        ("a?b.md", "a%3Fb.md"),
        ("a#b.md", "a%23b.md"),
        ("a\\b.md", "a%5Cb.md"),
        ("gr\u{fc}n.md", "gr%C3%BCn.md"),
    ] {
        let why = github_adapter::routes::check_value("filename", plain)
            .expect_err("the filename rule refuses the name");
        assert!(
            why.contains("is not a filename"),
            "{plain:?}: the refusal names the rule: {why}"
        );
        for link in [
            format!("https://github.com/user-attachments/files/7/{written}"),
            format!("https://github.com/acme/widget/files/7/{written}"),
            format!("https://user-images.githubusercontent.com/123/{written}"),
        ] {
            assert!(plan(&link).is_none(), "{link} decodes to {plain:?}");
        }
    }
}

/// A name that decodes to a slash, a percent, a space or a byte
/// outside visible ASCII is no file of the stores: the rule of the
/// host is held to the DECODED name, so an escape hiding such a byte
/// refuses the whole link before any request, at each of the three
/// stores (tehas-app/tehas-plugin-github#295).
#[test]
fn a_name_that_decodes_to_an_address_byte_is_refused() {
    for link in [
        "https://github.com/acme/widget/files/7/a%2Fb.txt",
        "https://github.com/user-attachments/files/7/a%25b.png",
        "https://github.com/user-attachments/files/7/a%20b.png",
        "https://github.com/acme/widget/files/7/a%00b.txt",
        "https://github.com/acme/widget/files/7/gr%C3%BCn.md",
        "https://user-images.githubusercontent.com/123/a%7Fb.png",
    ] {
        assert!(
            reads_fetch::plan(link, OWNER, REPO).is_none(),
            "{link} decodes to a byte the host never sends in a name"
        );
    }
}

/// The bound of the image store's account figure, alone: nine digits
/// pass, ten are refused, a word that is not digits alone is refused
/// (tehas-app/tehas-plugin-github#307).
#[test]
fn the_image_store_refuses_an_account_number_of_ten_digits() {
    let got = plan("https://user-images.githubusercontent.com/123456789/x.png")
        .expect("an account of nine digits is the store's own");
    assert_eq!(
        got.arguments[0],
        ("uid".to_string(), "123456789".to_string())
    );
    assert!(
        plan("https://user-images.githubusercontent.com/1234567890/x.png").is_none(),
        "ten digits is no account figure of the store"
    );
    assert!(
        plan("https://user-images.githubusercontent.com/1234x6789/x.png").is_none(),
        "a word that is not digits alone is refused"
    );
}

/// The all of dots part: dots as a whole image name refuse the address,
/// two, three and four of them, while a name with dots inside loads;
/// the filename rule behind refuses the lone dot and its double too,
/// so for two dots this wall is not alone (tehas-app/tehas-plugin-github#307).
#[test]
fn the_all_of_dots_part_refuses_the_image_name_alone() {
    for dots in ["..", "...", "...."] {
        assert!(
            plan(&format!(
                "https://user-images.githubusercontent.com/7/{dots}"
            ))
            .is_none(),
            "{dots} is no name of the store"
        );
    }
    assert!(
        plan("https://user-images.githubusercontent.com/7/a...a.png").is_some(),
        "dots inside a name are no refusal"
    );
}

/// The bound of the upload figure, alone: twenty digits pass and twenty
/// one are refused (tehas-app/tehas-plugin-github#307).
#[test]
fn the_upload_figure_passes_twenty_digits_and_refuses_twenty_one() {
    let twenty = "1".repeat(20);
    let base = "https://github.com/user-attachments/files";
    let got = plan(&format!("{base}/{twenty}/a.png")).expect("the figure's own twenty digits");
    assert_eq!(got.method, "fetch-files");
    assert!(
        plan(&format!("{base}/{twenty}1/a.png")).is_none(),
        "the twenty first digit was let into the figure"
    );
}

/// The underscore is a plain byte of the walk: the own folder of a
/// project named like `my_repo` is planned in its asset and file forms
/// with the caller's words alone, and a file named like `my_log.txt` is
/// handed on as it is written at each of the three stores. GitHub
/// writes the underscore unescaped, and the filename rule of
/// [`github_adapter::routes::check_value`] takes it
/// (tehas-app/tehas-plugin-github#361).
#[test]
fn the_underscore_names_a_project_and_a_file() {
    let files = "https://github.com/acme/my_repo/files/3/log.txt";
    let got = reads_fetch::plan(files, "acme", "my_repo")
        .unwrap_or_else(|| panic!("{files}: the own folder of my_repo is fetched"));
    assert_eq!(got.method, "fetch-repo-files", "{files}");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "3".to_string()),
            ("file".to_string(), "log.txt".to_string()),
        ],
        "{files}: the caller's words alone"
    );
    let assets = "https://github.com/acme/my_repo/assets/7/deadbeef";
    let got = reads_fetch::plan(assets, "acme", "my_repo")
        .unwrap_or_else(|| panic!("{assets}: the own folder of my_repo is fetched"));
    assert_eq!(got.method, "fetch-repo-assets", "{assets}");
    assert_eq!(
        got.arguments,
        [
            ("no".to_string(), "7".to_string()),
            ("id".to_string(), "deadbeef".to_string()),
        ],
        "{assets}: the caller's words alone"
    );
    for (link, method) in [
        (
            "https://github.com/user-attachments/files/21/my_log.txt",
            "fetch-files",
        ),
        (
            "https://github.com/acme/widget/files/3/my_log.txt",
            "fetch-repo-files",
        ),
        (
            "https://github.com/acme/my_repo/files/3/my_log.txt",
            "fetch-repo-files",
        ),
        (
            "https://user-images.githubusercontent.com/123/my_log.txt",
            "fetch-images",
        ),
    ] {
        let repo = if link.contains("/my_repo/") {
            "my_repo"
        } else {
            REPO
        };
        let got = reads_fetch::plan(link, OWNER, repo)
            .unwrap_or_else(|| panic!("{link}: a file named with an underscore"));
        assert_eq!(got.method, method, "{link}");
        assert_eq!(
            got.arguments.last().map(|(_, v)| v.as_str()),
            Some("my_log.txt"),
            "{link}: the name as it is written"
        );
    }
    assert!(
        github_adapter::routes::check_value("filename", "my_log.txt").is_ok(),
        "my_log.txt is a name of the filename rule"
    );
    assert!(
        github_adapter::routes::check_value("filename", "my_repo").is_ok(),
        "my_repo is a name of the filename rule"
    );
}
