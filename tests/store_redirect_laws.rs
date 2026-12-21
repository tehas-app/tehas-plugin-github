//! The stores of the table stand where the site really redirects to:
//! every route of no credential that rides one of them is listed by the
//! method whose call reaches it and holds no key of the signed query,
//! and the three downloads the site hands on to a store replay their
//! recorded redirect through the host's rule of
//! tehas-app/tehas-factory#5526.

#[path = "recorded_transport/mod.rs"]
mod recorded_transport;

use github_adapter::adapter_export::{Blueprints, Site};
use github_adapter::bindings::exports::tehas::adapter::site::{self as wit_site, GuestBlueprints};
use github_adapter::routes;
use github_adapter::transport::Transport;
use recorded_transport::{
    answer_of, exchanges, follow, mapping, method_entries, redirect_chains, Form, Recorded,
};
use serde_json::Value;

/// The stores of the table, each with the route that names it and the
/// method whose call reaches that route. An image is asked directly of
/// its origin (a plain anonymous ask answers 200 there), and it stays:
/// the site once redirected there and a table that lost the row would
/// strand the old links; the reason stands beside the origin.
const STORES: [(&str, &str, &str); 5] = [
    ("assets", "code_host.release_download", "code-host.download"),
    ("codeload", "code_host.commit_archive", "code-host.archive"),
    ("objects", "blueprints.file_objects", "blueprints.fetch"),
    ("user-asset", "blueprints.user_asset_s3", "blueprints.fetch"),
    ("images", "blueprints.image", "blueprints.fetch"),
];

/// Whether `origin` is one of the stores.
fn is_store(origin: &str) -> bool {
    matches!(
        origin,
        "assets" | "codeload" | "objects" | "user-asset" | "images"
    )
}

/// Nothing of the table may ride a store without a call naming it, and
/// the five routes of the stores are exactly the five listed: each is
/// held by one method, and none lists a key of the signed query, in the
/// table or in the manifest rows, as the host of
/// tehas-app/tehas-factory#5526 carries such keys on the download hop
/// alone. A route kept out of every list is a door open for no one.
#[test]
fn every_store_route_is_listed_by_a_call_and_holds_no_signed_key() {
    let m = mapping();
    let entries = method_entries();
    let mut reached: Vec<(String, String, String)> = Vec::new();
    for r in m
        .routes
        .iter()
        .filter(|r| r.credential == "none" && is_store(&r.origin))
    {
        let listing: Vec<&String> = entries
            .iter()
            .filter(|(_, ops)| ops.contains(&r.operation))
            .map(|(name, _)| name)
            .collect();
        assert_eq!(
            listing.len(),
            1,
            "{}: a route of no credential on the store {} stands in {} method lists, not one call",
            r.operation,
            r.origin,
            listing.len()
        );
        assert!(
            r.keys.is_empty(),
            "{}: a store route lists a query key the download hop carries on its own",
            r.operation
        );
        reached.push((r.origin.clone(), r.operation.clone(), listing[0].clone()));
    }
    reached.sort();
    let mut want: Vec<(String, String, String)> = STORES
        .iter()
        .map(|(origin, operation, method)| {
            (
                origin.to_string(),
                operation.to_string(),
                method.to_string(),
            )
        })
        .collect();
    want.sort();
    assert_eq!(
        reached, want,
        "the stores of the table are these five routes"
    );

    // The manifest rows that name the stores hold no key either, and
    // carry no credential: the hop onto a store asks nothing.
    let manifest: Value =
        serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest reads");
    let rows = manifest["adapter"]["reach"]["exact"]
        .as_array()
        .expect("the reach rows");
    let named: Vec<String> = rows
        .iter()
        .filter(|r| is_store(r["origin"].as_str().unwrap_or_default()))
        .map(|r| {
            r["origin"]
                .as_str()
                .expect("a row names its origin")
                .to_string()
        })
        .collect();
    for row in rows
        .iter()
        .filter(|r| is_store(r["origin"].as_str().unwrap_or_default()))
    {
        let keys = row["keys"].as_object().expect("a row holds its keys");
        assert!(
            keys.is_empty(),
            "{}: a store row lists a query key",
            row["origin"].as_str().expect("an origin")
        );
        assert_eq!(
            row["credential"]
                .as_str()
                .expect("a row names its credential"),
            "none",
            "{}: a credential rides the store",
            row["origin"].as_str().expect("an origin")
        );
    }
    assert_eq!(
        {
            let mut named = named;
            named.sort();
            named
        },
        vec!["assets", "codeload", "images", "objects", "user-asset"],
        "the rows of the manifest name exactly the stores whose paths the calls follow"
    );
}

/// The attachment replay: the fetch answers the link's own request, the
/// recorded host turns it aside with the redirect GitHub really answers
/// for that file, and the host's rule for a download hop rebuilds the
/// store request, signed query, bytes and all. The address is the
/// measured one; its values are made up.
#[test]
fn the_attachment_redirect_replays_to_its_store() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
    let chain = redirect_chains()
        .into_iter()
        .find(|c| c.name == "attachment")
        .expect("the attachment chain");
    let got = Blueprints::default()
        .fetch(
            "https://github.com/user-attachments/files/18366443/bunfig-preload.tar.gz".to_string(),
            "1048576".to_string(),
        )
        .expect("the fetch answers the file request");
    let want = &chain.first.outbound;
    assert_eq!(got.origin, want.origin, "origin");
    assert_eq!(got.method, want.method, "method");
    assert_eq!(got.path, want.path, "template");
    assert_eq!(got.args, want.args, "the link's words alone");
    assert!(got.query.is_empty() && got.headers.is_empty() && got.body.is_none());
    assert!(
        <Site as wit_site::Guest>::meter().is_empty(),
        "the component asks nothing for the sink"
    );

    let mut all = exchanges();
    all.push(chain.first.clone());
    all.push(chain.follow.clone());
    let mut host = Recorded::new("acme", "widget", &all);
    let first = routes::request(&mapping(), &chain.first.operation, &chain.first.call())
        .expect("the first request builds");
    let answer = host.request(&first).expect("the redirect stands recorded");
    assert_eq!(answer.status, 302, "the site turns the file aside");
    let hop = follow(
        &mapping(),
        &method_entries(),
        "blueprints.fetch",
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
