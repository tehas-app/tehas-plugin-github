#!/usr/bin/env python3
"""Load this plugin's route table through the real tehas host's own code
(added after v2.0.2's first try).

    python3 -I tools/host_check.py [--plugin DIR] [--factory DIR [--stage-only]]
    python3 -I tools/host_check.py --copies-only [--plugin DIR]

The plugin's laws drive a fake host, so a route the real host refuses
passes them: v2.0.2's first try added a route whose adapter variable the
host's table refuses (every route then fails to load) and query keys on
a credential row the host plans with no query. This check runs the
host's own loading and planning code on this repository's files, at the
factory revision the plugin's copies come from, and passes only when the
host takes them.

It first asks the factory for its own branches, main and each vX.Y, and
stops unless the commit crates/PROVENANCE names is on one of them: a
commit can be fetched by its id though nobody merged it. This holds in
every mode, --factory's too.

It then makes a new folder under TMPDIR, clones tehas-app/tehas-factory at
the commit crates/PROVENANCE names into it (or into --factory), shallow,
over https, and holds the clone to that commit. It then holds the
plugin's copies of the factory's files, in wit/, crates/ and schema/, to
the clone's, byte for byte: one that differs, is missing or is more than
the factory has stops the check, each named, and so does a link on
either side. --copies-only ends there and compiles nothing. In that
throwaway clone alone it copies the plugin's tehas-plugin.json,
src/routes.json and src/operations.json, through no link, beside the
adapter host, and adds one test module to the host (HOST_TEST below). The test reads the manifest with the factory's manifest reader,
makes the vetted entry's words of it as the vetting tool copies them
(the reach byte for byte, the origins, each document by the sha256 of
its text), and loads the table with the host's `Table::load`, which
refuses a table its load checks refuse. It then compares the query keys
of each credential row with the host's plan of that row,
`Table::credential_call`, which builds credential routes with an empty
query: a key the row lists and the plan lacks fails the check. That
test does not run the request gate of http.rs; it holds the rows to the
plan only.

Two tests more hold a change's diff, whose row shares its origin, method
and path with the change's own read (`pulls.get`). The host's
`Table::download` finds the diff's row for `code-host.diff` alone, and
its `Data` refuses a parsed request of the diff's call and a stream of
every other call that reads a change, and neither the other way round.
Then the host's request gate, over a scripted wire and a made-up token,
streams a 200 whole and writes nothing of a 406, and the token goes to
the api origin alone: a redirect to any other place is refused, never
followed.

One test more holds the seconds a call of a delta lasts at most, a constant
of src/reads_delta.rs, to the host's cap of a served call: a read whose
pages do not say when they were sent counts on it.

Then it runs `cargo test --locked -p tehas-adapter --lib
host::plugin_host_check` in the clone's console/ workspace, with cargo's
build folder (CARGO_TARGET_DIR) in the new folder, and its exit code is
the check's. When it ends, on a pass, a fail or an error, it removes the
new folder and the clone with it, the build folder too.

--factory names the clone's folder. The folder must not stand yet: the
check refuses one that does, since it removes what it makes and nothing
else, and a folder that stands may hold an older clone or other work.
--stage-only, with --factory alone, stops after the staging and prints
the folder, so the cargo step can run elsewhere; the clone is then the
caller's, and so is the build folder of that run, to remove (or, on an
error, the check removes the clone itself). The check reaches the
network for the branches, the clone and the crates cargo fetches; it is
no step of bin/verify, which reaches only the two pinned descriptions.

Exit status: 0 when the host loads the table, plans its credential rows
and holds the diff, with --stage-only when the files are staged, and with
--copies-only when the copies are the factory's; cargo's status when a
test fails; 2 when the flags do not go together, --factory stands, the
commit is on no branch of the factory's own, or the clone, its commit,
the copies, the staging or the start of cargo fails.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from tools import factory_copies  # noqa: E402

# The factory the plugin is built for, at the commit its copies come from:
# crates/PROVENANCE owns it. No release holds the grant cycle-lend yet, and
# an older host refuses a manifest that names it.
FACTORY = "https://github.com/tehas-app/tehas-factory"

# Where the plugin's files go in the clone, beside the adapter host, and
# the host test module the check adds.
STAGED = Path("console/adapter/tests/plugin-host-check")
MODULE = Path("console/adapter/src/host/plugin_host_check.rs")
HOST = Path("console/adapter/src/host.rs")
MOUNT = "\n#[cfg(test)]\nmod plugin_host_check;\n"
FILES = {
    "tehas-plugin.json": Path("tehas-plugin.json"),
    "routes.json": Path("src/routes.json"),
    "operations.json": Path("src/operations.json"),
}
# The seconds a call of a delta lasts at most, as the plugin counts on it.
LASTS = (Path("src/reads_delta.rs"), re.compile(r"^const CALL_LASTS: i64 = ([0-9]+);$", re.M))
CARGO = [
    "cargo",
    "test",
    "--locked",
    "-p",
    "tehas-adapter",
    "--lib",
    "host::plugin_host_check",
    "--",
    "--nocapture",
]

HOST_TEST = r"""//! Added by tehas-plugin-github's tools/host_check.py, in a throwaway
//! clone alone: the plugin's route table, loaded through this host's own
//! `Table::load` against the entry's words the vetting tool copies from
//! the plugin's manifest, and each credential row's query keys compared
//! with the host's own plan of that row, `Table::credential_call`, which
//! builds credential routes with an empty query. Then a change's diff,
//! a download on the path of the change's own read: through the host's
//! table and data, and through its request gate over a scripted wire.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tehas_adapter_api::bindings::tehas::adapter::http as wh;
use tehas_adapter_api::http::grant::{Credential, Grant};
use tehas_adapter_api::http::wire::{Fault, Incoming, Keys, Outgoing, Wire};
use tehas_adapter_api::http::Gate;
use tehas_adapter_api::shim::Sinks;
use tehas_core::plugin::{manifest, vetted};
use tehas_ports::{At, Secret, Token};

use super::table_tests::given;
use super::{limits, now_secs, Data, FromEntry, Table};

const MANIFEST: &[u8] = include_bytes!("../../tests/plugin-host-check/tehas-plugin.json");
const ROUTES: &[u8] = include_bytes!("../../tests/plugin-host-check/routes.json");
const OPERATIONS: &[u8] = include_bytes!("../../tests/plugin-host-check/operations.json");

/// Any repository the instance names: the host fills the instance's words.
const REPOSITORY: &str = "acme/widget";

/// The plugin's table, loaded by the host against the words of the
/// plugin's own manifest, and the reach it was loaded with.
fn loaded() -> (Table, tehas_ports::Reach) {
    let m = manifest::read(MANIFEST, "github")
        .unwrap_or_else(|why| panic!("host-check: the manifest is refused: {}", why.join("; ")));
    let reach = m
        .adapter
        .as_ref()
        .and_then(|a| a.reach.clone())
        .expect("host-check: the manifest names the adapter's reach");
    let origins: Vec<vetted::Origin> = m
        .origins
        .iter()
        .map(|o| vetted::Origin {
            id: o.id.clone(),
            host: o.url.trim_start_matches("https://").trim_end_matches('/').to_string(),
            credential: o.credential,
        })
        .collect();
    let ops: serde_json::Value =
        serde_json::from_slice(OPERATIONS).expect("host-check: operations.json is JSON");
    let documents: BTreeMap<String, String> = ops["operations"]
        .as_array()
        .expect("host-check: operations.json lists operations")
        .iter()
        .map(|o| {
            let name = o["name"].as_str().expect("an operation's name").to_string();
            let text = o["text"].as_str().expect("an operation's text");
            (name, tehas_core::sum::sha256_hex(text.as_bytes()))
        })
        .collect();
    let entry = FromEntry {
        documents: &documents,
        origins: &origins,
        reach: &reach,
    };
    let table = Table::load(ROUTES, Some(OPERATIONS), &entry, Some(REPOSITORY))
        .unwrap_or_else(|why| panic!("host-check: the host refuses the route table: {why}"));
    (table, reach)
}

#[test]
fn the_plugin_route_table_loads_through_the_host() {
    let (table, reach) = loaded();
    let routes: serde_json::Value =
        serde_json::from_slice(ROUTES).expect("host-check: routes.json is JSON");
    let mut refused = Vec::new();
    for r in routes["routes"].as_array().expect("host-check: routes.json lists routes") {
        let operation = r["operation"].as_str().unwrap_or_default();
        let credential = r["credential"].as_str().unwrap_or_default();
        if !(operation.starts_with("credentials.") || credential == "app" || credential == "taken") {
            continue;
        }
        let keys: Vec<&str> = r["keys"]
            .as_array()
            .map(|k| k.iter().filter_map(|p| p[0].as_str()).collect())
            .unwrap_or_default();
        if keys.is_empty() {
            continue;
        }
        let (origin, method, path) = (
            r["origin"].as_str().unwrap_or_default(),
            r["method"].as_str().unwrap_or_default(),
            r["path"].as_str().unwrap_or_default(),
        );
        let calls: Vec<&String> = reach
            .exact
            .iter()
            .filter(|x| x.origin == origin && x.method == method && x.path == path)
            .flat_map(|x| x.methods.iter())
            .filter(|n| n.starts_with("credentials."))
            .collect();
        if calls.is_empty() {
            refused.push(format!("{operation}: no credential row of the reach plans it"));
        }
        for call in calls {
            let planned = table.credential_call(call);
            let held = planned.as_ref().and_then(|c| {
                c.routes
                    .iter()
                    .find(|p| p.origin == origin && p.method == method && p.path == path)
            });
            match held {
                None => refused.push(format!("{operation}: {call} does not plan the row")),
                Some(p) => {
                    for k in &keys {
                        if !p.query.iter().any(|(q, _)| q == k) {
                            refused.push(format!(
                                "{operation}: {call}: the host's plan of the row has no query key {k}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        refused.is_empty(),
        "host-check: the host refuses or does not plan: {}",
        refused.join("; ")
    );
    println!("host-check: the host loads the route table and plans its credential rows' query keys");
}

/// The path a change's read and its diff share.
const PULL: &str = "/repos/{owner}/{repo}/pulls/{number}";

/// The media type GitHub answers a diff to.
const DIFF: &str = "application/vnd.github.diff";

/// The made-up token the gate is lent.
const TOKEN: &str = "host-check-token";

/// The request the component builds for change 7, its read's and its
/// diff's alike.
fn change_seven() -> wh::Outbound {
    wh::Outbound {
        origin: "api".to_string(),
        method: "GET".to_string(),
        path: PULL.to_string(),
        args: vec![("number".to_string(), "7".to_string())],
        query: Vec::new(),
        headers: Vec::new(),
        body: None,
    }
}

/// One request a scripted wire was handed: its address, its accepts, its
/// token and the class it went under.
type Saw = (String, Vec<String>, Option<String>, Credential);

/// A wire that answers from a script and keeps what it was handed.
struct Scripted {
    answers: Mutex<VecDeque<(u16, Vec<(String, String)>, Vec<u8>)>>,
    seen: Mutex<Vec<Saw>>,
}

struct Shared(Arc<Scripted>);

impl Wire for Shared {
    fn send(&mut self, out: &Outgoing<'_>) -> Result<Incoming, Fault> {
        self.0.seen.lock().expect("one lock").push((
            out.url.to_string(),
            out.headers
                .iter()
                .filter(|(k, _)| k.eq_ignore_ascii_case("accept"))
                .map(|(_, v)| v.clone())
                .collect(),
            out.credential.map(|t| t.secret.expose().to_string()),
            out.class,
        ));
        let (status, headers, body) = self
            .0
            .answers
            .lock()
            .expect("one lock")
            .pop_front()
            .expect("host-check: a request past the script");
        Ok(Incoming { status, headers, body, peer: None })
    }
    fn upstream(&self) -> bool {
        false
    }
}

struct Lent;

impl Keys for Lent {
    fn factory(&mut self, _: &str, _: Instant) -> Option<Token> {
        Some(Token::new(Secret::new(TOKEN), At::new(now_secs() + 3600)))
    }
    fn secret_in(&self, bytes: &[u8]) -> bool {
        bytes.windows(TOKEN.len()).any(|w| w == TOKEN.as_bytes())
    }
    fn longest_secret(&self) -> usize {
        TOKEN.len()
    }
}

#[test]
fn the_diffs_row_makes_no_other_read_of_a_change_a_download() {
    let (table, _) = loaded();
    let routes: serde_json::Value =
        serde_json::from_slice(ROUTES).expect("host-check: routes.json is JSON");
    let methods = routes["methods"].as_object().expect("host-check: a methods map");
    let mut reading = Vec::new();
    for (name, entry) in methods {
        let row = table.download(name, "api", "GET", PULL);
        if name == "code-host.diff" {
            assert_eq!(row.expect("host-check: the diff is a download").0, DIFF);
        } else {
            assert!(row.is_none(), "host-check: {name} takes the diff's row");
        }
        let operations = entry["operations"].as_array().expect("host-check: operations");
        if operations.iter().any(|o| o == "pulls.get") {
            reading.push(name.clone());
        }
    }
    assert!(reading.iter().any(|n| n == "code-host.change"), "{reading:?}");

    let table = Arc::new(table);
    let wire = Arc::new(Scripted {
        answers: Mutex::new(VecDeque::new()),
        seen: Mutex::new(Vec::new()),
    });
    let route = |answer: &Result<wh::Answer, wh::Error>| {
        matches!(answer, Err(wh::Error::Refused(wh::Rule::Route)))
    };
    // The data of no holder has no token, so a request its call's routes
    // take is held before the wire, and one they do not is refused as
    // off them.
    for name in reading.iter().map(String::as_str).chain(["code-host.diff"]) {
        let mut data = Data::with_wire(
            "p",
            "i",
            Vec::new(),
            Some(table.clone()),
            Box::new(Shared(wire.clone())),
            &[],
            tehas_adapter_api::lend::Desk::new(limits().renew),
        )
        .expect("host-check: the data starts");
        let args = given(&[("number", &["7"]), ("no", &["7"]), ("limit", &["1048576"])]);
        data.enter(Some((name, &args)), At::new(now_secs() + 30));
        let parsed = wh::Host::request(&mut data, change_seven());
        let mut into = Vec::new();
        let streamed = Sinks::request_sink(&mut data, change_seven(), 4096, &mut into);
        let diff = name == "code-host.diff";
        assert_eq!(route(&parsed), diff, "host-check: {name} parsed: {parsed:?}");
        assert_eq!(route(&streamed), !diff, "host-check: {name} streamed: {streamed:?}");
        assert!(into.is_empty());
    }
    assert!(wire.seen.lock().expect("one lock").is_empty());
}

/// The diff of change 7 asked through the host's gate, the wire
/// answering `answers`: the gate's answer, what reached the caller's
/// writer, and what the wire was handed.
fn diffed(
    limit: u64,
    answers: Vec<(u16, Vec<(String, String)>, Vec<u8>)>,
) -> (Result<wh::Answer, wh::Error>, Vec<u8>, Vec<Saw>) {
    let (table, reach) = loaded();
    let wire = Arc::new(Scripted {
        answers: Mutex::new(answers.into()),
        seen: Mutex::new(Vec::new()),
    });
    let grant = Grant::with_reach(table.origins.clone(), &[], &[], reach)
        .expect("host-check: the grant is made");
    let mut gate = Gate::new(
        "p",
        "i",
        Some(REPOSITORY),
        grant,
        limits(),
        Shared(wire.clone()),
        Lent,
    );
    let args = given(&[("no", &["7"]), ("limit", &["1048576"])]);
    let call = table
        .call("code-host.diff", &args)
        .expect("host-check: the diff is routed");
    gate.begin(call, Instant::now() + Duration::from_secs(30), None)
        .expect("host-check: the call begins");
    let mut request = change_seven();
    let (accept, size) = table
        .download("code-host.diff", "api", "GET", PULL)
        .expect("host-check: the diff is a download");
    request.headers.push(("accept".to_string(), accept));
    let mut into = Vec::new();
    let got = gate.request_sink(request, limit.min(size), &mut into);
    let seen = wire.seen.lock().expect("one lock").clone();
    (got, into, seen)
}

#[test]
fn the_diff_streams_and_its_token_follows_no_redirect() {
    let bytes = b"diff --git a/a b/a\n".to_vec();
    let first: Saw = (
        "https://api.github.com/repos/acme/widget/pulls/7".to_string(),
        vec![DIFF.to_string()],
        Some(TOKEN.to_string()),
        Credential::Factory,
    );

    let (got, into, seen) = diffed(u64::MAX, vec![(200, Vec::new(), bytes.clone())]);
    assert_eq!(got.expect("host-check: the diff streams").status, 200);
    assert_eq!(into, bytes);
    assert_eq!(seen, [first.clone()]);

    let (got, into, _) = diffed(4, vec![(200, Vec::new(), bytes.clone())]);
    assert!(matches!(got, Err(wh::Error::TooLarge)), "host-check: {got:?}");
    assert!(into.len() <= 4);

    // GitHub's refusal of a diff past its own bounds: no byte of it is
    // the caller's, and the shim reads the status as no answer.
    let (got, into, seen) = diffed(u64::MAX, vec![(406, Vec::new(), b"{}".to_vec())]);
    assert_eq!(got.expect("host-check: the status comes back").status, 406);
    assert!(into.is_empty());
    assert_eq!(seen.len(), 1);

    for to in [
        "https://patch-diff.githubusercontent.com/raw/acme/widget/pull/7.diff",
        "https://codeload.github.com/repos/acme/widget/pulls/7",
        "https://api.github.com/repositories/7001/pulls/7",
        "https://api.github.com/repos/acme/gadget/pulls/7",
        "https://example.invalid/repos/acme/widget/pulls/7",
    ] {
        let hop = vec![("location".to_string(), to.to_string())];
        let (got, into, seen) = diffed(
            u64::MAX,
            vec![(302, hop, Vec::new()), (200, Vec::new(), bytes.clone())],
        );
        assert!(
            matches!(got, Err(wh::Error::RefusedAfterSend(wh::Rule::Redirect))),
            "host-check: {to}: {got:?}"
        );
        assert!(into.is_empty());
        assert_eq!(seen, [first.clone()], "host-check: {to} was followed");
    }
    println!("host-check: the diff streams, and its token goes to the api origin alone");
}

#[test]
fn a_call_lasts_no_longer_than_the_plugin_counts_on() {
    let cap = tehas_adapter_api::caller::SERVED_CALL_CAP;
    assert!(
        cap <= Duration::from_secs(CALL_LASTS),
        "host-check: the host lets a call last {cap:?}, the plugin counts on {CALL_LASTS} s"
    );
    println!("host-check: a call lasts {cap:?} at most, as the plugin counts on");
}
"""


def merged(into: Path, commit: str) -> str:
    """The branch of the factory's own that holds `commit`, main or a
    vX.Y, or the check stops. `into` takes the branches' commits alone."""
    asked = subprocess.run(
        ["git", "ls-remote", "--heads", FACTORY], check=True, capture_output=True, text=True
    ).stdout
    # Each by its full name, so that no tag stands in for a branch.
    refs = re.findall(r"^\S+\t(refs/heads/(?:main|v[0-9]+\.[0-9]+))$", asked, re.MULTILINE)
    if refs:
        subprocess.run(["git", "init", "--quiet", "--bare", str(into)], check=True)
        git = ["git", "-C", str(into)]
        fetch = ["fetch", "--quiet", "--no-tags", "--filter=tree:0", FACTORY]
        subprocess.run([*git, *fetch, *(f"+{ref}:{ref}" for ref in refs)], check=True)
        # A commit of no branch is not here, and is not to be fetched now.
        env = dict(os.environ, GIT_NO_LAZY_FETCH="1")
        for ref in refs:
            ask = [*git, "merge-base", "--is-ancestor", commit, ref]
            if subprocess.run(ask, env=env, stderr=subprocess.DEVNULL).returncode == 0:
                return str(ref).removeprefix("refs/heads/")
    raise ValueError(f"{commit} is on no branch of the factory's own, main or vX.Y")


def clone(into: Path, commit: str) -> None:
    """The factory at `commit`, shallow."""
    subprocess.run(["git", "init", "--quiet", str(into)], check=True)
    git = ["git", "-C", str(into)]
    subprocess.run([*git, "fetch", "--quiet", "--depth", "1", FACTORY, commit], check=True)
    subprocess.run([*git, "checkout", "--quiet", "--detach", commit], check=True)


def held(factory: Path, commit: str) -> None:
    """The clone stands at `commit`, or the check stops."""
    head = subprocess.run(
        ["git", "-C", str(factory), "rev-parse", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    if head != commit:
        raise ValueError(f"the clone stands at {head}, not {commit}")


def copied(factory: Path, plugin: Path) -> None:
    """The plugin's copies are the clone's files, or the check stops."""
    wrong = factory_copies.apart(plugin, factory)
    if wrong:
        raise ValueError(f"the copies are not the factory's: {'; '.join(wrong)}")


def lasts(plugin: Path) -> int:
    """The seconds the plugin counts on for one call, or the check stops."""
    source, line = LASTS
    found = line.findall((plugin / source).read_text(encoding="utf-8"))
    if len(found) != 1:
        raise ValueError(f"{source} names the seconds of a call {len(found)} times, not once")
    return int(found[0])


def stage(factory: Path, plugin: Path) -> None:
    """The plugin's three files and the host test module, in the clone."""
    module = f"{HOST_TEST}\nconst CALL_LASTS: u64 = {lasts(plugin)};\n"
    for path in (HOST, MODULE, *(STAGED / name for name in FILES)):
        linked = factory_copies.link(factory, path.as_posix())
        if linked is not None:
            raise ValueError(f"the factory's {linked}: a link, nothing is staged")
    folder = factory / STAGED
    folder.mkdir(parents=True, exist_ok=True)
    for name, source in FILES.items():
        shutil.copyfile(plugin / source, folder / name)
    (factory / MODULE).write_text(module, encoding="utf-8")
    host = factory / HOST
    text = host.read_text(encoding="utf-8")
    if MOUNT not in text:
        host.write_text(text + MOUNT, encoding="utf-8")


def workspace() -> Path:
    """A new folder under TMPDIR, for the clone and cargo's build folder."""
    return Path(tempfile.mkdtemp(prefix="host-check-"))


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--plugin", type=Path, default=ROOT, help="the plugin's tree")
    ap.add_argument("--factory", type=Path, help="the clone's folder, which must not stand yet")
    ap.add_argument(
        "--stage-only", action="store_true", help="stage into --factory, print it and keep it"
    )
    ap.add_argument(
        "--copies-only", action="store_true", help="compare the copies with the factory's files, and no more"
    )
    args = ap.parse_args(argv)
    if args.copies_only and args.stage_only:
        print("host_check: --copies-only stages nothing, so it goes without --stage-only", file=sys.stderr)
        return 2
    if args.stage_only and args.factory is None:
        print(
            "host_check: --stage-only keeps the clone, so name its folder with --factory",
            file=sys.stderr,
        )
        return 2
    if args.factory is not None and (args.factory.exists() or args.factory.is_symlink()):
        print(
            f"host_check: {args.factory} stands already; name a folder that does not,"
            " the check makes it and removes it",
            file=sys.stderr,
        )
        return 2
    work = workspace()
    factory: Path = args.factory or work / "factory"
    kept = False
    try:
        try:
            plugin = args.plugin.resolve()
            commit = factory_copies.commit(plugin)
            branch = merged(work / "branches", commit)
            clone(factory, commit)
            held(factory, commit)
            copied(factory, plugin)
            if args.copies_only:
                print(f"host_check: the copies are the factory's at {commit}, on its branch {branch}")
                return 0
            stage(factory, plugin)
        except (OSError, ValueError, subprocess.CalledProcessError) as why:
            print(f"host_check: {why}", file=sys.stderr)
            return 2
        print(f"host_check: {commit} staged at {factory}")
        if args.stage_only:
            kept = True
            print(f"host_check: run in {factory / 'console'}: {' '.join(CARGO)}")
            print(f"host_check: {factory} and that run's build folder are yours to remove")
            return 0
        env = dict(os.environ, CARGO_TARGET_DIR=str(work / "target"))
        try:
            rc = subprocess.run(CARGO, cwd=factory / "console", env=env).returncode
        except OSError as why:
            print(f"host_check: {why}", file=sys.stderr)
            return 2
        print(f"host_check: {'ok' if rc == 0 else 'refused'} rc={rc}")
        return rc
    finally:
        if not kept:
            shutil.rmtree(factory, ignore_errors=True)
        shutil.rmtree(work, ignore_errors=True)

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
