//! The credential calls in the manifest: the registry declares the
//! five credential methods before their exports are written, and the
//! manifest's reach carries the rows they send, the grant table the
//! mint reads, the links and the form of the entry. The laws hold those
//! rows to the shape the host's edge reads them in: the closed set of
//! words a row may take out of an answer, the account taken as an id
//! and a login together, the show that keeps every secret from the
//! component, the levels that keep a reading scope reading, `full`
//! holding every other scope, `needs` naming the writes the mint
//! cannot do without, the row that takes the grant sent before the row
//! that takes the token, the holder's client secret kept in the body
//! of a write alone, and the pages of the entry holding only their
//! five variables and naming no secret. Everything here is names and
//! shapes: no value of any credential, real or invented, stands in a
//! row, a law or a word of this file.

use std::collections::BTreeSet;
use std::path::Path;

use github_adapter::routes::{self, Call, Mapping};
use serde_json::Value;

/// The words a row may take out of an answer, and no other.
const TAKEN_WORDS: [&str; 16] = [
    "grant",
    "granted",
    "token",
    "until",
    "lasts",
    "project",
    "project-id",
    "permissions",
    "key",
    "client-id",
    "client-secret",
    "app",
    "login",
    "account-id",
    "account-login",
    "level",
];

/// The taken words whose value is a secret.
const SECRET_WORDS: [&str; 3] = ["token", "key", "client-secret"];

/// The scope words a grant table may name.
const SCOPES: [&str; 8] = [
    "full",
    "cycle",
    "cycle-merge",
    "cycle-lend",
    "session",
    "read",
    "files",
    "agent",
];

/// The variables a page may hold, and no other.
const PAGE_VARS: [&str; 5] = ["{owner}", "{login}", "{client-id}", "{back}", "{state}"];

/// The fields a row of the reach may hold, the whole shape the host's
/// reader keeps: a field beside these is refused at the load.
const ROW_FIELDS: [&str; 16] = [
    "origin",
    "method",
    "path",
    "vars",
    "keys",
    "body",
    "credential",
    "search",
    "methods",
    "at",
    "answer",
    "app",
    "grants",
    "needs",
    "pages",
    "form",
];

/// The five credential methods, declared before they are written.
const CREDENTIAL_METHODS: [&str; 5] = [
    "credentials.mint",
    "credentials.app",
    "credentials.is_group",
    "credentials.signed_in",
    "credentials.app_made",
];

fn manifest() -> Value {
    serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON")
}

/// The exact rows of the manifest's reach, in the order the host sends
/// them by.
fn rows() -> Vec<Value> {
    manifest()["adapter"]["reach"]["exact"]
        .as_array()
        .expect("the reach holds exact rows")
        .clone()
}

/// The row of that method and that path template, or a failing word.
fn row(method: &str, path: &str) -> Value {
    rows()
        .into_iter()
        .find(|r| r["method"] == method && r["path"] == path)
        .unwrap_or_else(|| panic!("no row {method} {path}"))
}

/// The index a row stands at in the reach: the order the host sends
/// rows of one call by.
fn row_at(method: &str, path: &str) -> usize {
    rows()
        .iter()
        .position(|r| r["method"] == method && r["path"] == path)
        .unwrap_or_else(|| panic!("no row {method} {path}"))
}

/// The take paths of a row, or none when the row takes nothing.
fn take_of(r: &Value) -> Option<serde_json::Map<String, Value>> {
    r.get("answer")
        .and_then(|a| a.get("take"))
        .and_then(Value::as_object)
        .cloned()
}

/// Whether a word is a word of the reach: a letter or an underscore,
/// then letters, digits, underscores and hyphens.
fn is_word(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && s.len() <= 64
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The brace words a page string holds, each checked for its closing
/// brace.
fn braces(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(a) = rest.find('{') {
        let end = rest[a + 1..]
            .find('}')
            .unwrap_or_else(|| panic!("a page holds a brace it does not close: {s}"));
        out.push(&rest[a + 1..a + 1 + end]);
        rest = &rest[a + 1 + end + 1..];
    }
    assert!(
        !rest.contains('}'),
        "a page closes a brace it never opened: {s}"
    );
    out
}

/// The rank of a level among the App's words, none for a word it
/// does not hold.
fn level_rank(levels: &[String], word: &str) -> Option<usize> {
    levels.iter().position(|l| l == word)
}

/// Whether the row is one of the credential rows: of credential `app`
/// or `taken`, holding a holder or taken variable, or reading an
/// answer.
fn is_credential_row(r: &Value) -> bool {
    let credential = r["credential"].as_str().expect("a credential word");
    let holder_or_taken = r["vars"]
        .as_object()
        .expect("a row names its variables")
        .values()
        .any(|v| matches!(v["source"].as_str(), Some("holder") | Some("taken")));
    matches!(credential, "app" | "taken") || holder_or_taken || r.get("answer").is_some()
}

/// The origins the manifest declares, by their hosts.
fn origin_hosts() -> BTreeSet<String> {
    manifest()["origins"]
        .as_object()
        .expect("the manifest names its origins")
        .values()
        .map(|o| {
            o["url"]
                .as_str()
                .expect("an origin names its url")
                .trim_start_matches("https://")
                .split('/')
                .next()
                .unwrap_or("")
                .to_lowercase()
        })
        .collect()
}

#[test]
fn the_registry_loads_the_five_credential_methods() {
    for name in CREDENTIAL_METHODS {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/registry/methods")
            .join(format!("{name}.json"));
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let spec: Value = serde_json::from_str(&text).expect("the method file is JSON");
        let keys: BTreeSet<&str> = spec
            .as_object()
            .expect("an object")
            .keys()
            .map(|k| k.as_str())
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from(["name", "order"]),
            "{name}: a declared method carries its name and its order and nothing else"
        );
        assert_eq!(
            spec["name"], name,
            "{name}: the file is named for its method"
        );
        assert!(
            spec["order"].is_i64(),
            "{name}: the order is a whole number"
        );
    }
}

#[test]
fn the_manifest_carries_the_credential_rows() {
    for (method, path, origin, credential) in [
        ("GET", "/repos/{owner}/{name}/installation", "api", "app"),
        (
            "POST",
            "/app/installations/{grant}/access_tokens",
            "api",
            "app",
        ),
        ("GET", "/app", "api", "app"),
        ("GET", "/users/{bot}", "api", "none"),
        ("GET", "/app/installations", "api", "app"),
        ("POST", "/login/oauth/access_token", "web", "none"),
        ("GET", "/user", "api", "taken"),
        ("POST", "/app-manifests/{code}/conversions", "api", "none"),
    ] {
        let r = row(method, path);
        assert_eq!(r["origin"], origin, "{method} {path}: its origin");
        assert_eq!(
            r["credential"], credential,
            "{method} {path}: its credential"
        );
        assert_eq!(
            r["keys"],
            Value::Object(Default::default()),
            "{method} {path}: no row of the credential calls takes a query key"
        );
    }
    for name in [
        "credentials.mint",
        "credentials.app",
        "credentials.signed_in",
        "credentials.app_made",
    ] {
        let sends = rows()
            .iter()
            .filter(|r| {
                r["methods"]
                    .as_array()
                    .expect("a row names its methods")
                    .iter()
                    .any(|m| m == name)
            })
            .count();
        assert!(sends > 0, "no row answers {name}");
    }
}

/// The two rows of GET /user, the table's first pair of rows of one
/// place under two credentials (tehas-app/tehas-plugin-github#296):
/// the pairing joins the credential beside the place, so it holds with
/// the two rows written in either order. The order of the place alone
/// changes which row stands first, and that order decides nothing.
#[test]
fn the_two_rows_of_the_account_place_pair_by_credential_in_either_order() {
    let pair: Vec<Value> = rows()
        .into_iter()
        .filter(|r| r["origin"] == "api" && r["method"] == "GET" && r["path"] == "/user")
        .collect();
    assert_eq!(pair.len(), 2, "the account place holds exactly its pair");
    let taken = pair
        .iter()
        .find(|r| r["credential"] == "taken")
        .expect("the taken row of the exchange");
    let person = pair
        .iter()
        .find(|r| r["credential"] == "person")
        .expect("the person row of the own account read");
    let names = |r: &Value, name: &str| {
        r["methods"]
            .as_array()
            .expect("a row names its methods")
            .iter()
            .any(|m| m == name)
    };
    assert!(
        names(taken, "credentials.signed_in"),
        "the taken row answers the token's read"
    );
    assert!(
        names(person, "identity.me"),
        "the person row answers the own read"
    );
    for first_taken in [true, false] {
        let ordered: Vec<&Value> = if first_taken {
            vec![taken, person]
        } else {
            vec![person, taken]
        };
        assert_eq!(
            ordered[0]["credential"],
            if first_taken { "taken" } else { "person" },
            "the pair truly stands in the other order"
        );
        for asked in &ordered {
            let paired = ordered.iter().copied().find(|x| {
                x["origin"] == asked["origin"]
                    && x["method"] == asked["method"]
                    && x["path"] == asked["path"]
                    && x["credential"] == asked["credential"]
            });
            assert_eq!(
                paired,
                Some(*asked),
                "the call of a credential answers the row of its credential, whoever of the pair stands first"
            );
            let stranger = ordered.iter().copied().find(|x| {
                x["origin"] == asked["origin"]
                    && x["method"] == asked["method"]
                    && x["path"] == asked["path"]
                    && x["credential"] == "factory"
            });
            assert_eq!(
                stranger, None,
                "no row of the place rides a credential that holds none there, in either order"
            );
        }
    }
}

#[test]
fn every_row_holds_only_the_fields_the_host_reads() {
    let all = ROW_FIELDS.iter().copied().collect::<BTreeSet<_>>();
    for r in rows() {
        let keys: BTreeSet<&str> = r
            .as_object()
            .expect("a row is an object")
            .keys()
            .map(|k| k.as_str())
            .collect();
        assert!(
            all.is_superset(&keys),
            "a row holds a field the host has none of: {keys:?}"
        );
    }
    // The reach keeps its rows apart the way the ports' law now holds
    // them: rows of one place stand side by side when their methods are
    // apart, so each place may name no method twice, and one row written
    // whole twice is still the one row refused twice told.
    let mut rides: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut seen: BTreeSet<(String, String, Vec<String>)> = BTreeSet::new();
    for r in rows() {
        let method = r["method"].as_str().expect("a method").to_string();
        let path = r["path"].as_str().expect("a path").to_string();
        let listing: Vec<String> = r["methods"]
            .as_array()
            .expect("methods")
            .iter()
            .map(|m| m.as_str().expect("a port name").to_string())
            .collect();
        for m in &listing {
            assert!(
                rides.insert((method.clone(), path.clone(), m.clone())),
                "one method rides two rows of one place: {m} {path}"
            );
        }
        assert!(
            seen.insert((method, path, listing)),
            "two rows are one route"
        );
    }
    assert!(rows().len() <= 32, "the reach holds too many rows");
}

#[test]
fn the_grant_is_read_before_the_token_is_minted() {
    let installation = row("GET", "/repos/{owner}/{name}/installation");
    let token = row("POST", "/app/installations/{grant}/access_tokens");
    let minting = rows()
        .iter()
        .filter(|r| {
            r["methods"]
                .as_array()
                .expect("methods")
                .iter()
                .any(|m| m == "credentials.mint")
        })
        .count();
    assert_eq!(minting, 2, "the mint sends its two rows");
    let granted: Vec<usize> = rows()
        .iter()
        .enumerate()
        .filter(|(_, r)| take_of(r).is_some_and(|t| t.contains_key("granted")))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(granted.len(), 1, "the mint has one row that takes granted");
    assert_eq!(
        granted[0],
        row_at("GET", "/repos/{owner}/{name}/installation"),
        "the row that takes granted is the row that reads the installation"
    );
    assert!(
        granted[0] < row_at("POST", "/app/installations/{grant}/access_tokens"),
        "the grant is read before the token row is sent"
    );
    let take = take_of(&installation).expect("the installation row reads its answer");
    assert_eq!(
        take["grant"],
        serde_json::json!(["id"]),
        "the grant is the installation's id"
    );
    assert_eq!(
        take["granted"],
        serde_json::json!(["permissions"]),
        "the grant is the installation's permissions"
    );
    assert_eq!(
        take.len(),
        2,
        "the installation row takes the grant and the grant's permissions alone: the account words of the owner write over the account of the bot in the call app"
    );
    assert!(
        installation["answer"].get("equal").is_none(),
        "the grant row proves nothing of its own: the selection of the one repository is proved at the token"
    );
    let path_vars = installation["vars"].as_object().expect("vars");
    for name in ["owner", "name"] {
        assert_eq!(
            path_vars[name]["source"], "instance",
            "the grant row names the instance with {name}"
        );
    }
    let take = take_of(&token).expect("the token row reads its answer");
    for word in ["token", "until", "project", "project-id", "permissions"] {
        assert!(
            take.contains_key(word),
            "the token row takes a token and not {word}"
        );
    }
    assert_eq!(take["token"], serde_json::json!(["token"]));
    assert_eq!(take["until"], serde_json::json!(["expires_at"]));
    assert_eq!(
        take["project"],
        serde_json::json!(["repositories", 0, "full_name"]),
        "the token row names its project through the one element of the list it sent"
    );
    assert_eq!(
        take["project-id"],
        serde_json::json!(["repositories", 0, "id"]),
        "the token row proves the project's number through that same element"
    );
    assert_eq!(
        token["answer"]["equal"]["repository_selection"], "selected",
        "a token of every repository is no token of one"
    );
    assert_eq!(
        token["answer"]["show"],
        serde_json::json!(["expires_at"]),
        "the component of the mint sees the token's end and nothing else of it"
    );
}

#[test]
fn a_mint_row_holds_its_grants_its_needs_and_the_app() {
    for r in rows() {
        let mints = r["methods"]
            .as_array()
            .expect("methods")
            .iter()
            .any(|m| m == "credentials.mint");
        if !mints {
            continue;
        }
        assert!(
            r.get("grants").is_some(),
            "a mint with no grants is unsupported"
        );
        assert!(
            r.get("needs").is_some(),
            "a mint with no needs says nothing"
        );
        let app = r.get("app").expect("a mint names the app it asserts with");
        assert_eq!(
            app["assertion"], "jwt-rs256",
            "the holder signs one assertion"
        );
        assert_eq!(app["levels"][0], "read", "the first word of levels is read");
    }
}

#[test]
fn the_full_scope_holds_statuses_at_read_and_every_other_scope() {
    let installation = row("GET", "/repos/{owner}/{name}/installation");
    let grants = installation["grants"]
        .as_object()
        .expect("the mint holds grants");
    assert_eq!(
        grants["full"]["statuses"], "read",
        "full holds the statuses at read: nothing left writes one"
    );
    for scope in grants.keys() {
        assert!(
            SCOPES.contains(&scope.as_str()),
            "grants name no scope of the port: {scope}"
        );
    }
    let full = grants["full"].as_object().expect("full");
    let levels: Vec<String> = installation["app"]["levels"]
        .as_array()
        .expect("levels")
        .iter()
        .map(|l| l.as_str().expect("a level word").to_string())
        .collect();
    let second = if levels.len() >= 2 { 1 } else { 0 };
    for (scope, perms) in grants {
        let cap = match scope.as_str() {
            "read" | "files" => Some(0),
            "session" | "agent" | "cycle-lend" => Some(second),
            _ => None,
        };
        for (name, level) in perms.as_object().expect("permissions") {
            let rank = level_rank(&levels, level.as_str().expect("a level word"));
            if let Some(cap) = cap {
                assert!(
                    rank.is_some_and(|r| r <= cap),
                    "scope {scope} writes with {name} at {level}"
                );
            }
            if scope == "full" {
                continue;
            }
            let held = full
                .get(name)
                .and_then(|l| level_rank(&levels, l.as_str().expect("a level word")));
            assert!(
                matches!((rank, held), (Some(a), Some(h)) if a <= h),
                "scope {scope} holds {name} at {level}, which full does not"
            );
        }
    }
}

/// The grant `cycle-lend`, for the host's own calls for a cycle: exactly
/// six permissions, the same on both credential rows and on no other row,
/// each one held by `full` at that level or higher, so an App set up as
/// docs/app-setup.md says already holds it
/// (tehas-app/tehas-plugin-github#371).
#[test]
fn the_lend_grant_is_exactly_six_permissions_within_full() {
    let wanted = serde_json::json!({
        "contents": "write",
        "pull_requests": "write",
        "actions": "read",
        "checks": "read",
        "issues": "read",
        "statuses": "read",
    });
    let holding: Vec<Value> = rows()
        .into_iter()
        .filter(|r| r["grants"].get("cycle-lend").is_some())
        .collect();
    let paths: Vec<&str> = holding
        .iter()
        .map(|r| r["path"].as_str().expect("a path"))
        .collect();
    assert_eq!(
        paths,
        [
            "/repos/{owner}/{name}/installation",
            "/app/installations/{grant}/access_tokens",
        ],
        "the two credential rows that hold grants name the lend, and no other"
    );
    for r in &holding {
        let path = &r["path"];
        assert_eq!(r["grants"]["cycle-lend"], wanted, "{path}");
        let levels: Vec<String> = r["app"]["levels"]
            .as_array()
            .expect("levels")
            .iter()
            .map(|l| l.as_str().expect("a level word").to_string())
            .collect();
        for (name, level) in wanted.as_object().expect("permissions") {
            let asked = level_rank(&levels, level.as_str().expect("a level word"));
            let held = r["grants"]["full"][name]
                .as_str()
                .and_then(|l| level_rank(&levels, l));
            assert!(
                matches!((asked, held), (Some(a), Some(h)) if a <= h),
                "{path}: full does not hold {name} at {level}"
            );
        }
    }
}

#[test]
fn needs_names_the_three_writes_and_is_there_with_full_alone() {
    for r in rows() {
        let full = r
            .get("grants")
            .and_then(|g| g.as_object())
            .is_some_and(|g| g.contains_key("full"));
        assert_eq!(
            r.get("needs").is_some(),
            full,
            "a row has needs exactly when full is there"
        );
    }
    let installation = row("GET", "/repos/{owner}/{name}/installation");
    let needs = installation["needs"]
        .as_object()
        .expect("the mint holds needs");
    let names: BTreeSet<&str> = needs.keys().map(|k| k.as_str()).collect();
    assert_eq!(
        names,
        BTreeSet::from(["contents", "issues", "pull_requests"]),
        "needs names the three writes"
    );
    for (name, level) in needs {
        assert_eq!(level, "write", "needs holds {name} at write");
        let full = &installation["grants"]["full"];
        assert_eq!(full[name], "write", "full holds what needs asks");
    }
    let grants = installation["grants"].as_object().expect("grants");
    let levels: Vec<String> = installation["app"]["levels"]
        .as_array()
        .expect("levels")
        .iter()
        .map(|l| l.as_str().expect("a level word").to_string())
        .collect();
    let beside = installation["app"]["beside"]
        .as_object()
        .expect("beside")
        .clone();
    for (scope, perms) in grants {
        // The ports let the lend read what needs does not name; its own
        // law below holds it to its six permissions.
        if scope == "full" || scope == "cycle-lend" {
            continue;
        }
        for (name, level) in perms.as_object().expect("permissions") {
            let rank = level_rank(&levels, level.as_str().expect("a level word"));
            let in_needs = needs
                .get(name)
                .and_then(|l| level_rank(&levels, l.as_str().expect("a level word")))
                .is_some_and(|h| rank.is_some_and(|x| x <= h));
            let in_beside = beside
                .get(name)
                .and_then(|l| level_rank(&levels, l.as_str().expect("a level word")))
                .is_some_and(|h| rank.is_some_and(|x| x <= h));
            assert!(
                in_needs || in_beside,
                "scope {scope} asks {name} at {level}, beyond needs and beside"
            );
        }
    }
}

#[test]
fn the_app_row_reads_the_app_and_the_bot_row_its_account() {
    let app = row("GET", "/app");
    assert_eq!(
        app["credential"], "app",
        "the App reads itself with its own credential"
    );
    let take = take_of(&app).expect("the App row reads its answer");
    assert_eq!(
        take["login"],
        serde_json::json!(["slug"]),
        "the App is named by its slug"
    );
    assert_eq!(
        take.len(),
        1,
        "the App row takes its login alone: the pair of account words is the bot row's, and the App itself is no account"
    );
    let installations = row("GET", "/app/installations");
    assert!(
        installations.get("answer").is_none(),
        "the list of installations shows itself whole"
    );
    let bot = row("GET", "/users/{bot}");
    assert_eq!(
        bot["credential"], "none",
        "the bot account asks for no credential"
    );
    let vars = bot["vars"].as_object().expect("vars");
    assert_eq!(vars.len(), 1, "the path holds the one word the row fills");
    assert_eq!(
        vars["bot"]["ty"], "login",
        "the word the path holds reads a login"
    );
    assert_eq!(
        vars["bot"]["source"], "taken",
        "the bot is the App's login, taken from its own reading"
    );
    assert_eq!(
        vars["bot"]["after"], "[bot]",
        "the bot account is the App's login with the bot's suffix"
    );
    let take = take_of(&bot).expect("the bot row reads its answer");
    assert_eq!(
        take.len(),
        2,
        "the account is read whole by the bot row alone"
    );
    assert_eq!(take["account-id"], serde_json::json!(["id"]));
    assert_eq!(take["account-login"], serde_json::json!(["login"]));
    assert_eq!(
        bot["methods"].as_array().expect("methods").len(),
        1,
        "the bot account answers the App alone"
    );
    assert_eq!(bot["methods"][0], "credentials.app");
}

/// The manifest read whole through the reader of the vendored ports:
/// an entry that reader holds at load stops a host before any call is
/// sent, so the shipped reach must pass its own check here, at the
/// table, and not first at a host start (tehas-app/tehas-factory#5533).
#[test]
fn the_whole_reach_passes_the_ports_reader() {
    let reach: tehas_ports::Reach = serde_json::from_value(manifest()["adapter"]["reach"].clone())
        .expect("the reach reads as the ports read it");
    reach.check().expect("the reach keeps the ports' laws");
}

/// A call sends the rows of its methods in order and one taken word
/// stands once. Two rows of one method that take the same word write
/// one over the other in silence today, and under the standing rule of
/// the taken words (the same word twice with another value is refused)
/// such a call would fall whole. No two rows of one method may take the
/// same word (tehas-app/tehas-factory#5533).
#[test]
fn no_two_rows_of_one_method_take_the_same_word() {
    use std::collections::BTreeMap;
    let mut first: BTreeMap<(String, String), String> = BTreeMap::new();
    for r in rows() {
        let asked = format!(
            "{} {}",
            r["method"].as_str().expect("the verb of the row"),
            r["path"].as_str().expect("the path of the row")
        );
        let methods = r["methods"].as_array().expect("the methods of the row");
        assert!(
            !methods.is_empty(),
            "{asked}: a row of no method takes words nobody reads"
        );
        for m in methods {
            let m = m.as_str().expect("the name of the method");
            if m == "identity.standing" {
                // Its two rows answer one account; the ports' standing
                // law spells their shared words.
                continue;
            }
            if let Some(take) = take_of(&r) {
                for word in take.keys() {
                    if let Some(seen) = first.insert((m.to_string(), word.clone()), asked.clone()) {
                        assert_eq!(
                            seen, asked,
                            "{m}: the word {word} is taken by {seen} and by {asked}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_sign_in_exchanges_then_reads_the_person() {
    let exchange = row("POST", "/login/oauth/access_token");
    assert_eq!(
        exchange["origin"], "web",
        "the exchange goes to the site's own address"
    );
    assert_eq!(
        exchange["credential"], "none",
        "the exchange carries no credential of its own"
    );
    let vars = exchange["vars"].as_object().expect("vars");
    assert_eq!(
        vars["client-id"]["source"], "holder",
        "the holder gives the client id"
    );
    assert_eq!(
        vars["client-secret"]["source"], "holder",
        "the holder gives the client secret"
    );
    assert_eq!(
        vars["code"]["source"], "taken",
        "the host fills the code it took at the sign-in page"
    );
    assert_eq!(
        vars["back"]["source"], "taken",
        "the host fills the callback it gave the sign-in page"
    );
    assert_eq!(
        vars["client-id"]["ty"], "client",
        "a client value is a client"
    );
    assert_eq!(
        vars["code"]["ty"], "code",
        "a code is a code before anything dials"
    );
    assert_eq!(vars["back"]["ty"], "link", "the callback is an https link");
    let body = exchange["body"]
        .as_object()
        .expect("the exchange holds a body");
    assert_eq!(body["client_id"], "{client-id}");
    assert_eq!(
        body["client_secret"], "{client-secret}",
        "the secret goes into the body of this write alone"
    );
    assert_eq!(body["code"], "{code}");
    assert_eq!(body["redirect_uri"], "{back}");
    let take = take_of(&exchange).expect("the exchange reads its answer");
    assert_eq!(take["token"], serde_json::json!(["access_token"]));
    assert_eq!(
        take["lasts"],
        serde_json::json!(["expires_in"]),
        "a person's token with no end is none"
    );
    assert_eq!(
        exchange["answer"]["show"],
        serde_json::json!(["error"]),
        "the component of the exchange sees the error word alone"
    );
    let person = row("GET", "/user");
    assert_eq!(
        person["credential"], "taken",
        "the person's row rides the token the call exchanged"
    );
    let take = take_of(&person).expect("the person's row reads its answer");
    assert_eq!(take["account-id"], serde_json::json!(["id"]));
    assert_eq!(take["account-login"], serde_json::json!(["login"]));
    assert!(
        person["answer"].get("show").is_none(),
        "the person's answer is shown whole"
    );
}

#[test]
fn a_holder_secret_goes_into_the_body_of_a_write_alone() {
    for r in rows() {
        let method = r["method"].as_str().expect("a method");
        let is_write = matches!(method, "POST" | "PATCH" | "PUT" | "DELETE");
        for (name, v) in r["vars"].as_object().expect("vars") {
            if v["source"] != "holder" {
                continue;
            }
            assert!(is_write, "the holder secret {name} rides no read");
            let body = r.get("body").and_then(Value::as_object);
            let holds = body.is_some_and(|b| {
                b.values()
                    .any(|x| x.as_str() == Some(&format!("{{{name}}}")))
            });
            assert!(holds, "the row holds no {name} in its body");
        }
    }
}

#[test]
fn the_conversion_row_shows_nothing_and_keeps_no_answer_member() {
    let made = row("POST", "/app-manifests/{code}/conversions");
    assert_eq!(
        made["credential"], "none",
        "the conversion asks with no credential"
    );
    assert_eq!(
        made["methods"][0], "credentials.app_made",
        "only the making of an App converts a code"
    );
    let vars = made["vars"].as_object().expect("vars");
    assert_eq!(
        vars["code"]["source"], "taken",
        "the host fills the setup code it took at the new-app page"
    );
    assert_eq!(
        vars["code"]["ty"], "code",
        "a setup code is a code before it is sent"
    );
    assert!(made.get("body").is_none(), "the conversion carries no body");
    let take = take_of(&made).expect("the conversion reads its answer");
    assert_eq!(take["key"], serde_json::json!(["pem"]));
    assert_eq!(take["client-id"], serde_json::json!(["client_id"]));
    assert_eq!(take["client-secret"], serde_json::json!(["client_secret"]));
    assert_eq!(take["app"], serde_json::json!(["id"]));
    assert_eq!(take["login"], serde_json::json!(["slug"]));
    assert_eq!(
        made["answer"]["show"],
        serde_json::json!([]),
        "the component of the making sees nothing of the answer: the key and the client never enter it"
    );
}

#[test]
fn a_credential_row_answers_the_credential_ports_alone() {
    let mapping =
        routes::load(include_str!("../src/routes.json")).expect("the committed mapping loads");
    for r in rows() {
        let methods: Vec<&str> = r["methods"]
            .as_array()
            .expect("methods")
            .iter()
            .map(|m| m.as_str().expect("a port name"))
            .collect();
        let answers_a_credential = methods.iter().any(|m| m.starts_with("credentials."));
        if answers_a_credential {
            // The row's credential follows its route: the group read asks
            // with none in its route, so its row may hold none either.
            // Every other credential row holds a credential of its own.
            let route_asks_none = methods.iter().all(|m| {
                mapping
                    .routes
                    .iter()
                    .any(|x| x.operation == **m && x.credential == "none")
            });
            assert!(
                is_credential_row(&r) || route_asks_none,
                "a row answers a credential port with no credential of its own: {}",
                r["path"]
            );
            for m in &methods {
                assert!(
                    m.starts_with("credentials."),
                    "a credential row answers no other port: {m}"
                );
            }
            for (name, v) in r["vars"].as_object().expect("vars") {
                assert_ne!(
                    v["source"], "adapter",
                    "a credential row holds no variable of the adapter's word: {name}"
                );
            }
        } else {
            for m in &methods {
                assert!(
                    !m.starts_with("credentials."),
                    "a plain row answers {m} with no credential of its own"
                );
            }
        }
    }
}

#[test]
fn answers_take_named_words_and_the_account_whole() {
    let words = TAKEN_WORDS.iter().copied().collect::<BTreeSet<_>>();
    for r in rows() {
        let Some(answer) = r.get("answer") else {
            continue;
        };
        let take = take_of(&r).expect("an answer takes at least one word");
        assert!(
            !take.is_empty(),
            "an answer with nothing to take is refused: {}",
            r["path"]
        );
        let mut took_a_secret = false;
        for (word, path) in &take {
            assert!(
                words.contains(word.as_str()),
                "a row takes no named word: {word}"
            );
            let path = path.as_array().expect("a take path");
            assert!(
                !path.is_empty() && path.len() <= 4,
                "a row takes {word} by no path of one to four"
            );
            for member in path {
                match member {
                    Value::String(w) => assert!(is_word(w), "a row takes {word} by no word: {w}"),
                    Value::Number(z) => {
                        assert_eq!(z.as_u64(), Some(0), "a zero member is only ever a zero");
                        assert_ne!(
                            path.first(),
                            Some(member),
                            "a row takes {word} with a 0 that opens no member"
                        );
                    }
                    other => panic!("a take member that is no word and no zero: {other}"),
                }
            }
            if SECRET_WORDS.contains(&word.as_str()) {
                took_a_secret = true;
            }
        }
        let has_id = take.contains_key("account-id");
        let has_login = take.contains_key("account-login");
        assert_eq!(
            has_id, has_login,
            "a row takes half an account: {}",
            r["path"]
        );
        let show = answer.get("show");
        if took_a_secret {
            let show = show.and_then(Value::as_array).unwrap_or_else(|| {
                panic!("a row that takes a secret names no show: {}", r["path"])
            });
            let firsts: Vec<&str> = take
                .iter()
                .filter(|(w, _)| SECRET_WORDS.contains(&w.as_str()))
                .filter_map(|(_, p)| p.as_array().and_then(|p| p.first()).and_then(Value::as_str))
                .collect();
            for shown in show {
                let shown = shown.as_str().expect("a shown word");
                assert!(is_word(shown), "a row shows no word: {shown}");
                assert!(
                    !firsts.contains(&shown),
                    "a row shows the first member of a taken secret: {shown}"
                );
            }
        } else {
            assert!(
                show.is_none(),
                "only a row that takes a secret names a show: {}",
                r["path"]
            );
        }
    }
}

#[test]
fn the_entry_holds_its_pages_and_its_form_once() {
    let all = rows();
    let with_pages: Vec<&Value> = all.iter().filter(|r| r.get("pages").is_some()).collect();
    let with_form: Vec<&Value> = all.iter().filter(|r| r.get("form").is_some()).collect();
    assert_eq!(with_pages.len(), 1, "the entry holds its pages once");
    assert_eq!(with_form.len(), 1, "the entry holds its form once");
    assert!(
        take_of(with_pages[0]).is_some_and(|t| t.contains_key("granted")),
        "the pages ride the row that reads the grant"
    );
    let hosts = origin_hosts();
    let pages = with_pages[0]["pages"].as_object().expect("pages");
    for name in [
        "sign-in",
        "new-app",
        "new-app-group",
        "install",
        "app",
        "app-group",
        "home",
    ] {
        let page = &pages[name];
        let origin = page["origin"].as_str().expect("a page names its host");
        assert!(
            hosts.contains(&origin.to_lowercase()),
            "the page {name} names no origin of the manifest: {origin}"
        );
        let mut words: Vec<&str> = braces(page["path"].as_str().expect("a page path"));
        for value in page["query"]
            .as_object()
            .map(|q| q.values())
            .into_iter()
            .flatten()
        {
            words.extend(braces(value.as_str().expect("a query value")));
        }
        for w in words {
            let whole = format!("{{{w}}}");
            assert!(
                PAGE_VARS.contains(&whole.as_str()),
                "the page {name} holds no page variable: {w}"
            );
            assert_ne!(w, "client-secret", "a page names the client secret");
        }
        for k in page["query"]
            .as_object()
            .map(|q| q.keys())
            .into_iter()
            .flatten()
        {
            assert!(
                !k.contains('{') && !k.contains('}'),
                "a variable binds no query key: {k}"
            );
        }
    }
    let form = with_form[0]["form"].as_object().expect("the form");
    assert!(is_word(form["field"].as_str().expect("a field word")));
    assert!(is_word(form["state"].as_str().expect("a state word")));
    let body = form["body"].as_object().expect("a body of names");
    for value in body.values() {
        assert_ne!(
            value.as_str(),
            Some("{client-secret}"),
            "the wizard's form names the client secret"
        );
    }
    assert_eq!(
        body["default_permissions"], "{scope}",
        "the App asks exactly what the mint will need"
    );
}

/// The four whole paths decision 1055 rules for the attachment fetch
/// (tehas-app/tehas-plugin-github#144): the site's own store and the
/// named project's folder, the assets and the files each. These alone
/// may speak the factory word on an origin the manifest keeps the
/// credential from; the host's gate of tehas-app/tehas-factory#5515
/// attaches the token by these rows, the first hop alone.
const FETCHED: [(&str, &str); 4] = [
    ("GET", "/user-attachments/assets/{id}"),
    ("GET", "/user-attachments/files/{no}/{file}"),
    ("GET", "/{owner}/{name}/assets/{no}/{id}"),
    ("GET", "/{owner}/{name}/files/{no}/{file}"),
];

#[test]
fn the_web_origin_stays_without_a_credential() {
    let web = &manifest()["origins"]["web"];
    assert_eq!(web["credential"], false, "web stays without a credential");
    let mut ruled = 0;
    for r in rows() {
        if r["origin"] != "web" {
            continue;
        }
        let named = FETCHED
            .iter()
            .any(|(method, path)| r["method"] == *method && r["path"] == *path);
        if named {
            assert_eq!(
                r["credential"], "factory",
                "a row of the ruled four must carry the factory credential: {}",
                r["path"]
            );
            assert_eq!(
                r["methods"],
                Value::Array(vec![Value::String("blueprints.fetch".to_string())]),
                "a row of the ruled four answers blueprints.fetch alone: {}",
                r["path"]
            );
            ruled += 1;
        } else {
            assert_eq!(
                r["credential"], "none",
                "an origin without a credential takes a row of none alone: {}",
                r["path"]
            );
        }
    }
    assert_eq!(
        ruled, 4,
        "the ruled four stand whole: no fifth, none missing"
    );
}

#[test]
fn a_variable_holds_only_the_sources_and_the_literals_the_host_knows() {
    let sources = [
        "instance", "argument", "intent", "adapter", "holder", "taken",
    ];
    for r in rows() {
        for (name, v) in r["vars"].as_object().expect("vars") {
            let source = v["source"].as_str().expect("a source");
            assert!(
                sources.contains(&source),
                "a variable names no source: {source}"
            );
            let ty = v["ty"].as_str().expect("a kind");
            assert!(
                !ty.is_empty() && ty.len() <= 32,
                "a variable gives {name} no kind of the contract"
            );
            if let Some(after) = v.get("after") {
                let after = after.as_str().expect("a literal");
                assert!(
                    !after.is_empty()
                        && after.len() <= 8
                        && after.bytes().all(|b| (0x21..=0x7e).contains(&b)),
                    "no literal of eight behind {name}"
                );
            }
        }
    }
}

/// The committed mapping, as the component loads it: the load laws run
/// on these bytes before any of them answers.
/// The operations each entry of the table's methods map names, so a
/// row pairs with the route its own methods name: the standing rows
/// bind to their own routes and every other row to its own (the ruling
/// of 2026-12-19 on tehas-app/tehas-factory#5243).
fn entry_operations() -> Vec<(String, Vec<String>)> {
    serde_json::from_str::<Value>(include_str!("../src/routes.json")).expect("the table is JSON")
        ["methods"]
        .as_object()
        .expect("the methods map")
        .iter()
        .map(|(name, entry)| {
            (
                name.clone(),
                entry["operations"]
                    .as_array()
                    .map(|ops| {
                        ops.iter()
                            .map(|o| o.as_str().expect("an operation word").to_string())
                            .collect()
                    })
                    .unwrap_or_default(),
            )
        })
        .collect()
}

fn mapping() -> Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping loads")
}

/// The call of the caller's words alone.
fn call(arguments: &[(&str, &str)]) -> Call {
    Call {
        arguments: arguments
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The words the host fills on the credential routes are never the
/// caller's: the figure and the login a call took from its own earlier
/// answer, the codes and the callback the host took at its own pages,
/// the holder's client pair, and the instance word `name` the mint
/// rows spell. A caller value for one builds nothing, the refusal
/// naming the word; and no route of the committed table ever words one
/// of them `argument` or `intent`, so no caller is ever asked for one.
#[test]
fn a_caller_value_for_a_credential_host_word_is_refused() {
    let m = mapping();
    for (operation, name) in [
        ("credentials.installation", "owner"),
        ("credentials.installation", "name"),
        ("credentials.token", "grant"),
        ("credentials.token", "name"),
        ("credentials.bot", "bot"),
        ("credentials.exchange", "client-id"),
        ("credentials.exchange", "client-secret"),
        ("credentials.exchange", "code"),
        ("credentials.exchange", "back"),
        ("credentials.manifest", "code"),
    ] {
        let err = routes::request(&m, operation, &call(&[(name, "x")])).expect_err(&format!(
            "{operation}: a caller value for {name} built a request"
        ));
        assert!(err.contains(name), "{err} does not name {name}");
        assert!(err.contains(operation), "{err} does not name {operation}");
    }
    let host_words = [
        "grant",
        "granted",
        "account-login",
        "client-id",
        "client-secret",
        "code",
        "back",
        "name",
        "owner",
        "repo",
    ];
    for route in &m.routes {
        for v in &route.variables {
            if host_words.contains(&v.name.as_str()) {
                assert_ne!(
                    v.source, "argument",
                    "{}: {} is a word of the caller",
                    route.operation, v.name
                );
                assert_ne!(
                    v.source, "intent",
                    "{}: {} is a word of the intent",
                    route.operation, v.name
                );
            }
        }
    }
}

/// Fail closed, at load: the loader admits the taken word, the holder
/// word and the name instance word only as the credential rows spell
/// them, each word on its route alone with its type and its position.
/// The loader's list counts word entries and the reach counts the
/// paired credential rows: two counts, and one row may spell more
/// than one word. A table that puts one elsewhere, of another type,
/// or as another source refuses the whole mapping, and every
/// operation then answers as not named.
#[test]
fn a_credential_word_outside_its_row_refuses_the_load() {
    let admitted = |operation: &str, name: &str, ty: &str, source: &str| -> bool {
        let mut text: Value =
            serde_json::from_str(include_str!("../src/routes.json")).expect("the mapping is JSON");
        let given = text["routes"].as_array_mut().expect("the routes");
        let route = given
            .iter_mut()
            .find(|r| r["operation"] == operation)
            .unwrap_or_else(|| panic!("no route {operation}"));
        route["variables"]
            .as_array_mut()
            .expect("the variables")
            .push(serde_json::json!({"name": name, "ty": ty, "source": source}));
        routes::load(&text.to_string()).is_ok()
    };
    assert!(
        admitted("credentials.bot", "bot", "login", "taken"),
        "the row's own word refuses the load"
    );
    assert!(
        !admitted("AccountById", "name", "word", "instance"),
        "an instance name beside the mint rows loads"
    );
    assert!(
        !admitted("credentials.person", "name", "word", "instance"),
        "an instance name off the mint rows loads"
    );
    assert!(
        !admitted("AccountById", "grant", "number", "taken"),
        "a taken word outside the rows loads"
    );
    assert!(
        !admitted("tickets.notes", "grant", "number", "taken"),
        "a taken word on a read loads"
    );
    assert!(
        !admitted("AccountById", "client-id", "client", "holder"),
        "a holder word outside the rows loads"
    );
    assert!(
        !admitted("credentials.installation", "name", "text(8)", "instance"),
        "a name of another type loads"
    );
    assert!(
        !admitted("credentials.token", "grant", "number", "holder"),
        "the grant as a holder word loads"
    );
    assert!(
        !admitted("credentials.exchange", "client-secret", "client", "taken"),
        "the client secret as a taken word loads"
    );
    assert!(
        routes::load(include_str!("../src/routes.json")).is_ok(),
        "the committed mapping does not load"
    );
}

/// Each credential row of the reach has its route in the committed
/// table, equal variable for variable and in the credential it
/// carries: the pairing of the table and the reach, the credentials
/// named, beside the whole-table equality law of `src/routes.rs`. The
/// assertion counts the paired rows, a different count from any word
/// list, which counts words.
#[test]
fn each_credential_route_equals_its_row() {
    let m = mapping();
    let mut paired = 0;
    for r in rows() {
        if !is_credential_row(&r) {
            continue;
        }
        let origin = r["origin"].as_str().expect("an origin");
        let method = r["method"].as_str().expect("a method");
        let path = r["path"].as_str().expect("a path");
        // The row's route is the one its own methods name, where the
        // table's entries name one; a row whose path no entry names
        // keeps the table's route of that path (5243). The credential
        // joins the place: the ports' side-by-side law lets two rows
        // stand on one origin, method and path under different
        // credentials (the two rows of `/user` of
        // tehas-app/tehas-plugin-github#296), and the fallback of that
        // path alone would pair a row with the other credential's route.
        let entries = entry_operations();
        let credential = r["credential"].as_str().expect("a credential");
        let fits = |x: &routes::Route| {
            x.origin == origin
                && x.method.as_deref() == Some(method)
                && x.path.as_deref() == Some(path)
                && x.credential == credential
        };
        let named = |operation: &str| -> bool {
            r["methods"]
                .as_array()
                .expect("a row answers ports")
                .iter()
                .any(|m| {
                    entries
                        .iter()
                        .find(|(name, _)| name == m.as_str().expect("a port word"))
                        .is_some_and(|(_, ops)| ops.iter().any(|o| o == operation))
                })
        };
        let route = m
            .routes
            .iter()
            .find(|x| fits(x) && named(&x.operation))
            .or_else(|| m.routes.iter().find(|x| fits(x)));
        assert!(
            route.is_some(),
            "{method} {path}: the table holds no route of the row"
        );
        let route = route.expect("the row has its route");
        let mut table: Vec<(&str, &str, &str)> = route
            .variables
            .iter()
            .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
            .collect();
        table.sort();
        let mut row: Vec<(&str, &str, &str)> = r["vars"]
            .as_object()
            .expect("vars")
            .iter()
            .map(|(n, v)| {
                (
                    n.as_str(),
                    v["ty"].as_str().expect("a kind"),
                    v["source"].as_str().expect("a source"),
                )
            })
            .collect();
        row.sort();
        assert_eq!(
            table, row,
            "{method} {path}: the route is not its row variable for variable"
        );
        assert_eq!(
            route.credential,
            r["credential"].as_str().expect("a credential"),
            "{method} {path}: not the row's credential"
        );
        paired += 1;
    }
    assert_eq!(paired, 10, "the ten credential rows pair with ten routes");
}

/// (G-254.) The exchange takes its words from the host: the sign-in's
/// code is a word the host took at its own sign-in page and fills into
/// the vetted row at the last trusted hop, never a word of the export's
/// caller. So the export of `credentials.signed_in` answers on an empty
/// call: the request builds whole, the template going unfiled, with no
/// argument, no query word, no variable and no body asked of the
/// caller; and a caller value for the code builds nothing, the refusal
/// naming the word.
#[test]
fn the_exchanged_code_is_the_hosts_alone() {
    let m = mapping();
    let route = m
        .route("credentials.exchange")
        .expect("the exchange route stands in the table");
    let words: Vec<(&str, &str, &str)> = route
        .variables
        .iter()
        .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
        .collect();
    assert_eq!(
        words,
        vec![
            ("client-id", "client", "holder"),
            ("client-secret", "client", "holder"),
            ("code", "code", "taken"),
            ("back", "link", "taken"),
        ],
        "the route is its four host words and nothing else"
    );
    assert_eq!(
        route.credential, "none",
        "the exchange asks with no credential of its own"
    );
    let built = routes::request(&m, "credentials.exchange", &call(&[]))
        .expect("the empty call builds the row whole");
    assert!(built.args.is_empty(), "no argument is asked of the caller");
    assert!(
        built.query.is_empty(),
        "no query word is asked of the caller"
    );
    assert!(built.body.is_none(), "no body is asked of the caller");
    assert_eq!(built.method, "POST", "the exchange goes as its row");
    assert_eq!(
        built.path, "/login/oauth/access_token",
        "the template goes to the host whole, unfiled"
    );
    // The code is no word of the caller, under any of the four shapes.
    let why = routes::request(&m, "credentials.exchange", &call(&[("code", "x")]))
        .expect_err("a caller value for the code builds nothing");
    assert!(why.contains("code"), "{why}");
    assert!(why.contains("credentials.exchange"), "{why}");
    let mut c = call(&[]);
    c.query = vec![("code".to_string(), "x".to_string())];
    routes::request(&m, "credentials.exchange", &c)
        .expect_err("no query key stands on the exchange row");
    let mut c = call(&[]);
    c.variables = vec![("code".to_string(), "x".to_string())];
    routes::request(&m, "credentials.exchange", &c)
        .expect("a rest call asks no variable of the caller");
}

/// (G-254.) The callback of the sign-in is the host's word beside its
/// code: the export of `credentials.signed_in` answers on an empty
/// call, the row's `back` filled by the host from the address it gave
/// the sign-in page. From the empty call the request builds whole and
/// asks nothing of the caller; a caller value for the callback builds
/// nothing, the refusal naming the word.
#[test]
fn the_exchanged_back_is_the_hosts_alone() {
    let m = mapping();
    let route = m
        .route("credentials.exchange")
        .expect("the exchange route stands in the table");
    let words: Vec<(&str, &str, &str)> = route
        .variables
        .iter()
        .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
        .collect();
    assert!(
        words.contains(&("back", "link", "taken")),
        "the callback is a taken word, filled by the host: {words:?}"
    );
    let built = routes::request(&m, "credentials.exchange", &call(&[]))
        .expect("the empty call builds the row whole");
    assert!(built.args.is_empty(), "no argument is asked of the caller");
    assert!(built.body.is_none(), "no body is asked of the caller");
    let why = routes::request(&m, "credentials.exchange", &call(&[("back", "https://x")]))
        .expect_err("a caller value for the callback builds nothing");
    assert!(why.contains("back"), "{why}");
    assert!(why.contains("credentials.exchange"), "{why}");
}

/// (G-254.) The making of a new App takes its code from the host: the
/// setup code is a word the host took at its own new-app page and
/// fills into the vetted conversion row at the last trusted hop, never
/// a word of the export's caller. So the export of
/// `credentials.app_made` answers on an empty call: the request builds
/// whole, the template's one word going unfiled for the host, with no
/// argument, no query word, no variable and no body asked of the
/// caller; and a caller value for the code builds nothing, the refusal
/// naming the word.
#[test]
fn the_converted_code_is_the_hosts_alone() {
    let m = mapping();
    let route = m
        .route("credentials.manifest")
        .expect("the conversion route stands in the table");
    let words: Vec<(&str, &str, &str)> = route
        .variables
        .iter()
        .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
        .collect();
    assert_eq!(
        words,
        vec![("code", "code", "taken")],
        "the route is its one host word and nothing else"
    );
    assert_eq!(
        route.credential, "none",
        "the conversion asks with no credential of its own"
    );
    let built = routes::request(&m, "credentials.manifest", &call(&[]))
        .expect("the empty call builds the row whole");
    assert!(
        built.args.is_empty(),
        "no argument is asked of the caller: the code segment goes to the host unfiled"
    );
    assert!(
        built.query.is_empty(),
        "no query word is asked of the caller"
    );
    assert!(built.body.is_none(), "no body is asked of the caller");
    assert_eq!(built.method, "POST", "the conversion goes as its row");
    assert_eq!(
        built.path, "/app-manifests/{code}/conversions",
        "the template goes to the host whole, unfiled"
    );
    let why = routes::request(&m, "credentials.manifest", &call(&[("code", "x")]))
        .expect_err("a caller value for the code builds nothing");
    assert!(why.contains("code"), "{why}");
    assert!(why.contains("credentials.manifest"), "{why}");
    let mut c = call(&[]);
    c.query = vec![("code".to_string(), "x".to_string())];
    routes::request(&m, "credentials.manifest", &c)
        .expect_err("no query key stands on the conversion row");
    let mut c = call(&[]);
    c.variables = vec![("code".to_string(), "x".to_string())];
    routes::request(&m, "credentials.manifest", &c)
        .expect("a rest call asks no variable of the caller");
}
