//! The standing rows of tehas-app/tehas-plugin-github#238: the carve-out
//! of the standing entry, the group read of the taken credential and the
//! collaborator permission read of the account the taken credential
//! belongs to. These are the unit's own named laws. The entry's pair with
//! the rows cannot be held by the manifest's pairing law while the
//! vendored standing-row law stands: it admits `identity.standing` into
//! a row of itself alone, and this reach opens no such row, so the
//! account read rides the factory row's route and the permission read
//! stands under the root. The probe below reads the vendored rule itself,
//! so a re-vendor that lifts the cause breaks the law and forces a
//! revisit. Everything here is names and shapes: no value of any
//! credential, real or invented, stands in a row, a law or a fixture of
//! this file.

use std::collections::BTreeSet;
use std::fs;

use github_adapter::bindings::exports::tehas::adapter::site as wit_site;
use github_adapter::routes::{self, Call};
use serde_json::Value;

/// The path of the frozen collaborator permission route, whole: the
/// code host's arbitrary-account read, byte-identical through this unit.
const FROZEN_PATH: &str = "/repos/{owner}/{repo}/collaborators/{login}/permission";

/// The path of the standing permission route: the same read of the very
/// account whose credential is taken, its login the host's word. The
/// repository segment carries the instance word `name`, as the row of
/// the installation does: the search scope word may not stand in a
/// row's lists.
const STANDING_PATH: &str = "/repos/{owner}/{name}/collaborators/{account-login}/permission";

/// The pinned bytes of the frozen route file, so the file itself cannot
/// drift while the unit stands beside it (BC3 of the security record).
const FROZEN_ROUTE_SHA256: &str =
    "dbfbc433271c868fa761b762a4957b7a019ebbff6066e1d00f017b3cac17fe97";

fn manifest() -> Value {
    serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON")
}

fn rows() -> Vec<Value> {
    manifest()["adapter"]["reach"]["exact"]
        .as_array()
        .expect("the reach holds exact rows")
        .clone()
}

fn table() -> Value {
    serde_json::from_str(include_str!("../src/routes.json")).expect("the table is JSON")
}

fn mapping() -> routes::Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping loads")
}

/// The operations the table's entry `name` sends.
fn entry_operations(name: &str) -> Vec<String> {
    table()["methods"][name]["operations"]
        .as_array()
        .unwrap_or_else(|| panic!("the table names no entry {name}"))
        .iter()
        .map(|v| v.as_str().expect("an operation word").to_string())
        .collect()
}

fn route(operation: &str) -> Value {
    table()["routes"]
        .as_array()
        .expect("the routes")
        .iter()
        .find(|r| r["operation"] == operation)
        .cloned()
        .unwrap_or_else(|| panic!("the table holds no route {operation}"))
}

/// The variables of a route or a row, as (name, kind, source) triples,
/// sorted: the shape the row-equality laws compare.
fn words(value: &Value) -> BTreeSet<(String, String, String)> {
    let mut out = BTreeSet::new();
    if let Some(vars) = value["variables"].as_array() {
        for v in vars {
            out.insert((
                v["name"].as_str().expect("a name").to_string(),
                v["ty"].as_str().expect("a kind").to_string(),
                v["source"].as_str().expect("a source").to_string(),
            ));
        }
    } else if let Some(obj) = value["vars"].as_object() {
        for (name, v) in obj {
            out.insert((
                name.clone(),
                v["ty"].as_str().expect("a kind").to_string(),
                v["source"].as_str().expect("a source").to_string(),
            ));
        }
    }
    out
}

/// (Row one.) No row of this reach lists the standing method: the
/// vendored standing-row law admits `identity.standing` into a row of
/// itself alone, and the reach opens no such row. Every row that does
/// list it (there are none today) is a route the standing entry sends,
/// and the entry's two reads classify as proved below. The temporary
/// branch this law replaces lived in `tests/test_manifest.py`.
#[test]
fn no_row_of_the_reach_lists_the_standing_method() {
    let sent: BTreeSet<(String, String, String)> = entry_operations("identity.standing")
        .iter()
        .filter_map(|op| {
            let r = route(op);
            (r["kind"] == "rest").then(|| {
                (
                    r["origin"].as_str().expect("an origin").to_string(),
                    r["method"].as_str().unwrap_or("GET").to_string(),
                    r["path"].as_str().expect("a path").to_string(),
                )
            })
        })
        .collect();
    let mut listed = 0;
    for row in rows() {
        let names: Vec<String> = row["methods"]
            .as_array()
            .expect("a row answers ports")
            .iter()
            .map(|m| m.as_str().expect("a port word").to_string())
            .collect();
        if names.iter().any(|m| m == "identity.standing") {
            listed += 1;
            let at = (
                row["origin"].as_str().expect("an origin").to_string(),
                row["method"].as_str().expect("a method").to_string(),
                row["path"].as_str().expect("a path").to_string(),
            );
            assert!(
                sent.contains(&at),
                "a row lists the standing entry for {at:?}, which the entry does not send"
            );
        }
    }
    assert_eq!(listed, 0, "a row lists the standing method: the vendored law of crates/tehas-ports/src/reach.rs (H15) admits it into a row of itself alone; revisit the pairing law of tests/test_manifest.py");
}

/// (Row one.) The entry's two reads classify as proved: the account read
/// answers at the factory row's route `/user/{id}`, held by the ports as
/// an exact row of credential factory, and the permission read stands
/// under the root, no row of the reach owning its path.
#[test]
fn the_standing_entry_reads_the_factory_row_and_the_root() {
    let reach: tehas_ports::Reach = serde_json::from_value(manifest()["adapter"]["reach"].clone())
        .expect("the reach reads as the ports read it");
    reach.check().expect("the reach keeps the ports' laws");
    let account = reach
        .template("api", "GET", "/user/{id}")
        .expect("the account read fits the reach");
    let tehas_ports::Fit::Exact(row) = account else {
        panic!("the account read is no exact row");
    };
    assert_eq!(
        row.credential,
        tehas_ports::Class::Factory,
        "the account read rides the factory row"
    );
    // The permission read stands under the root: no exact row of the
    // reach holds its path under the factory credential. The only row
    // of that shape is the unit's own, of the taken credential, and it
    // answers the taken account's own read alone.
    let shape_of = |p: &str| -> Vec<String> {
        p.split('/')
            .map(|s| {
                if s.starts_with('{') {
                    "{}".to_string()
                } else {
                    s.to_lowercase()
                }
            })
            .collect()
    };
    let frozen_shape = shape_of(FROZEN_PATH);
    let holders: Vec<String> = reach
        .exact
        .iter()
        .filter(|row| shape_of(&row.path) == frozen_shape)
        .map(|row| {
            serde_json::to_string(&row.credential)
                .expect("a credential word")
                .trim_matches('"')
                .to_string()
        })
        .collect();
    assert!(
        !holders.iter().any(|c| c == "factory"),
        "a row of the factory credential holds the permission path: {holders:?}"
    );
    assert_eq!(
        holders,
        vec!["taken".to_string()],
        "the permission path stands under the root, its one row the unit's taken read"
    );
    let operations = entry_operations("identity.standing");
    assert!(
        operations.contains(&"identity.user_by_id".to_string())
            && operations.contains(&"identity.permission".to_string()),
        "the standing entry sends its two reads"
    );
}

/// (Row one.) The probe of the vendored cause: a row that lists the
/// standing method beside another entry's methods, of the factory
/// credential and with its answer whole as the design's row spells it,
/// is refused by `Reach::check` alone. Should a re-vendor lift the
/// standing-row law, the probe loads and this law fails loudly, forcing
/// the revisit the carve-out waits for.
#[test]
fn a_shared_row_for_the_standing_method_is_refused_by_the_vendored_law() {
    // The shared shape needs no answer to meet its cause: the law of
    // the standing row refuses it for naming the method beside another
    // entry's, before any question of the answer. The call's own word
    // for the probed account keeps the row out of the credential
    // branch, so only the standing naming can refuse it.
    let probe = |methods: Vec<&str>| -> Value {
        serde_json::json!({
            "origin": "api",
            "method": "GET",
            "path": "/probe/{who}",
            "vars": { "who": { "ty": "login", "source": "argument" } },
            "keys": {},
            "credential": "factory",
            "methods": methods
        })
    };
    // The positive control: the same row, whole of shape and naming no
    // standing method, passes the ports' own laws.
    let mut reach = manifest()["adapter"]["reach"].clone();
    reach["exact"]
        .as_array_mut()
        .expect("the reach holds exact rows")
        .push(probe(vec!["identity.account"]));
    let reach: tehas_ports::Reach =
        serde_json::from_value(reach).expect("the reach reads with the control row");
    reach
        .check()
        .expect("a row naming no standing method passes");
    // The shared row: the standing method beside another entry's, as
    // the design asks and the vendored law refuses.
    let mut reach = manifest()["adapter"]["reach"].clone();
    reach["exact"]
        .as_array_mut()
        .expect("the reach holds exact rows")
        .push(probe(vec!["identity.account", "identity.standing"]));
    let reach: tehas_ports::Reach =
        serde_json::from_value(reach).expect("the reach reads with the shared row");
    let why = reach
        .check()
        .expect_err("the vendored standing-row law refuses the shared row");
    assert!(
        why.contains("identity.standing") && why.contains("alone"),
        "the refusal must name the standing-row law, not an unrelated rule: {why}"
    );
}

/// (Rows two and three, and BC1 and BC2 on the row side.) The standing
/// permission row exists, names its route alone, is of the taken
/// credential, holds no answer, no show and no page, and its account
/// word is the host's: the operation it reads is named by no entry of
/// the table and stands in no served read, its method names no other
/// row. The group row is of the taken credential too, its group the
/// call's own word outside the locator list.
#[test]
fn the_standing_permission_row_is_the_hosts_alone() {
    let standing: Vec<Value> = rows()
        .into_iter()
        .filter(|r| r["path"] == STANDING_PATH)
        .collect();
    assert_eq!(standing.len(), 1, "one row reads the standing permission");
    let row = &standing[0];
    assert_eq!(
        row["credential"], "taken",
        "the row is of the taken credential, never the factory's"
    );
    assert_eq!(
        row["methods"],
        serde_json::json!(["credentials.standing_permission"]),
        "the row answers the standing read's own credential port alone"
    );
    for field in ["answer", "show", "pages", "form", "grants", "app", "at"] {
        assert!(
            row.get(field).is_none(),
            "the standing permission row carries a {field} of its own"
        );
    }
    assert_eq!(
        row["keys"],
        serde_json::json!({}),
        "the row takes no query key"
    );
    assert_eq!(
        words(row),
        words(&route("identity.standing_permission")),
        "the row is its route variable for variable"
    );
    // The operation the row reads is named nowhere else: no entry of
    // the table, no method file, no served read of the export.
    for (_name, entry) in table()["methods"].as_object().expect("the methods map") {
        if let Some(operations) = entry["operations"].as_array() {
            assert!(
                !operations
                    .iter()
                    .any(|o| o == "identity.standing_permission"),
                "the table names the standing permission operation"
            );
        }
    }
    for p in fs::read_dir("src/registry/methods").expect("the method files") {
        let p = p.expect("a method file").path();
        let text = fs::read_to_string(&p).expect("a method file reads");
        assert!(
            !text.contains("identity.standing_permission"),
            "{}: names the standing permission operation, which its row alone owns",
            p.display()
        );
    }
    let export = fs::read_to_string("src/adapter_export.rs").expect("the export reads");
    let body = export
        .split("const SERVED_READS")
        .nth(1)
        .unwrap_or("const SERVED_READS");
    let body = body.split("];").next().unwrap_or("");
    assert!(
        !body.contains("identity.standing_permission"),
        "a served read names the standing permission operation before its reader stands"
    );
    // No other row answers the standing read's method.
    for row in rows() {
        if row["path"] == STANDING_PATH {
            continue;
        }
        assert_ne!(
            row["methods"],
            serde_json::json!(["credentials.standing_permission"]),
            "another row answers the standing read's port"
        );
    }
    // (Row two.) The group read of the taken credential, its group the
    // call's own word: a word outside the locator list, as the accepted
    // issue words rule it, filled as an argument word on a read.
    let group: Vec<Value> = rows()
        .into_iter()
        .filter(|r| r["path"] == "/users/{group}")
        .collect();
    assert_eq!(group.len(), 1, "one row reads the group");
    assert_eq!(
        group[0]["credential"], "taken",
        "the group read asks under the taken credential"
    );
    assert_eq!(
        words(&group[0]),
        words(&route("credentials.is_group")),
        "the group row is its route variable for variable"
    );
    assert_eq!(
        words(&group[0]),
        BTreeSet::from([(
            "group".to_string(),
            "login".to_string(),
            "argument".to_string()
        )]),
        "the group is the call's own word, no locator's name"
    );
}

/// (BC3.) One operation per path per source: no two rest routes share a
/// path and the same host-filled account word, the pair the standing
/// permission route could fall into beside the frozen one. The frozen
/// route keeps its adapter login for the code host's arbitrary-account
/// read; the standing route carries the host's taken login; a second
/// route taking an account word of the same name and source on the same
/// path would hand one read's credential shape to two operations, and is
/// refused here.
#[test]
fn one_operation_per_path_per_source() {
    let m = mapping();
    let shape = |p: &str| -> String {
        p.split('/')
            .map(|s| {
                if s.starts_with('{') {
                    "{}".to_string()
                } else {
                    s.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("/")
    };
    let account_words = |r: &routes::Route| -> BTreeSet<(String, String, String)> {
        r.variables
            .iter()
            .filter(|v| v.ty == "login" && matches!(v.source.as_str(), "taken" | "holder"))
            .map(|v| (v.name.clone(), v.ty.clone(), v.source.clone()))
            .collect()
    };
    let rest: Vec<&routes::Route> = m
        .routes
        .iter()
        .filter(|r| r.kind == routes::Kind::Rest && r.method.as_deref().unwrap_or("GET") == "GET")
        .collect();
    for (a, x) in rest.iter().enumerate() {
        for y in rest.iter().skip(a + 1) {
            if x.origin != y.origin
                || shape(x.path.as_deref().unwrap_or("")) != shape(y.path.as_deref().unwrap_or(""))
            {
                continue;
            }
            let (mine, theirs) = (account_words(x), account_words(y));
            let shared: Vec<&(String, String, String)> = mine.intersection(&theirs).collect();
            assert!(
                shared.is_empty(),
                "{} and {} share the path of {} and one host account word {shared:?}",
                x.operation,
                y.operation,
                x.path.as_deref().unwrap_or(""),
            );
        }
    }
    // The pair this unit wrote stands apart as designed: the frozen
    // route names its login to the adapter, the standing route holds
    // its account word to the host.
    assert_eq!(
        route("identity.permission")["variables"][2]["source"],
        "adapter"
    );
    assert_eq!(
        route("identity.standing_permission")["variables"][2]["source"],
        "taken"
    );
}

/// (BC3.) The frozen route stands whole: its file byte-identical, the
/// code host's `may_write` entry still naming its operation, and the
/// standing entry still sending it — the standing read's own account
/// question is untouched code, and its row of the export keeps serving
/// it; what the unit adds beside it is the taken-credential read above.
#[test]
fn the_frozen_permission_route_stands_whole() {
    let bytes =
        fs::read("src/registry/routes/identity.permission.json").expect("the frozen route file");
    assert_eq!(
        tehas_core::sum::sha256_hex(&bytes),
        FROZEN_ROUTE_SHA256,
        "the frozen route file moved"
    );
    assert_eq!(
        route("identity.permission")["credential"],
        "factory",
        "the frozen route is the factory's"
    );
    assert_eq!(
        route("identity.permission")["path"],
        FROZEN_PATH,
        "the frozen route's path moved"
    );
    let may_write = entry_operations("code-host.may_write");
    assert!(
        may_write.contains(&"identity.permission".to_string()),
        "the code host's may_write no longer names the permission read"
    );
    let standing = entry_operations("identity.standing");
    assert!(
        standing.contains(&"identity.permission".to_string())
            && standing.contains(&"identity.user_by_id".to_string()),
        "the standing entry still sends the two reads its untouched code asks"
    );
}

/// (BC4.) The no-show refusal, a new law: the collaborator permission
/// answer is read into the ports' typed standing value, held to the id
/// asked, and no account word of the body ever rides the answer. The
/// standing permission row shows nothing of its own, and the reader of
/// the permission answer answers `Inconsistent` for a body that names
/// another id and `Malformed` for one that names none: the login the
/// body carries never surfaces.
#[test]
fn the_permission_answer_shows_no_account_word() {
    let body: &[u8] =
        br#"{"user":{"id":7,"login":"someone-42"},"permission":"write","role_name":"write"}"#;
    let got = github_adapter::reads_identity::read_permission(body, 7)
        .expect("the grant of the asked id is read");
    assert_eq!(
        got,
        wit_site::Standing::Write,
        "the grant, by word and role alike"
    );
    let said = format!("{got:?}").to_lowercase();
    assert!(
        !said.contains("someone-42") && !said.contains("login"),
        "the typed answer shows the body's account word: {said}"
    );
    let other = github_adapter::reads_identity::read_permission(body, 8)
        .expect_err("a body naming another id is no answer for this one");
    assert!(
        format!("{other:?}").contains("Inconsistent"),
        "the answer is not held to the id asked"
    );
    let nameless: &[u8] = br#"{"permission":"write","role_name":"write"}"#;
    let malformed = github_adapter::reads_identity::read_permission(nameless, 7)
        .expect_err("a body naming no id is no answer at all");
    assert!(
        format!("{malformed:?}").contains("Malformed"),
        "the answer is not failed closed"
    );
    // And the row of the standing permission read shows nothing: it is
    // the row above, held here to its silence.
    let row = rows()
        .into_iter()
        .find(|r| r["path"] == STANDING_PATH)
        .expect("the standing permission row stands");
    assert!(
        row.get("answer").is_none() && row.get("show").is_none(),
        "the standing permission row shows a word of its own"
    );
}

/// The request builder keeps the standing permission call empty of the
/// caller's words: the unit's caller-control law beside the loader's,
/// written over the world's own call shape.
#[test]
fn the_standing_permission_call_gives_the_caller_no_word() {
    let m = mapping();
    let built = routes::request(
        &m,
        "identity.standing_permission",
        &Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        },
    )
    .expect("the host fills every word");
    assert!(
        built.args.is_empty(),
        "a caller word stands in the standing permission call"
    );
    assert_eq!(
        built.path, STANDING_PATH,
        "the template goes to the host whole"
    );
}
