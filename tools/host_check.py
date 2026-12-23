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
src/routes.json and src/operations.json, through no link, beside the adapter host, and adds one test module to the host (HOST_TEST
below). The test reads the manifest with the factory's manifest reader,
makes the vetted entry's words of it as the vetting tool copies them
(the reach byte for byte, the origins, each document by the sha256 of
its text), and loads the table with the host's `Table::load`, which
refuses a table its load checks refuse. It then compares the query keys
of each credential row with the host's plan of that row,
`Table::credential_call`, which builds credential routes with an empty
query: a key the row lists and the plan lacks fails the check. It does
not run the request gate of http.rs; it holds the rows to the plan only.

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
network for the branches, the clone and for the crates cargo fetches; it is no step
of bin/verify, which reaches only the two pinned descriptions.

Exit status: 0 when the host loads the table and plans its credential
rows, with --stage-only when the files are staged, and with --copies-only
when the copies are the factory's; cargo's status when the test fails; 2 when the
flags do not go together, --factory stands, the commit is on no branch of
the factory's own, or the clone, its commit, the copies, the staging or
the start of cargo fails.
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
//! builds credential routes with an empty query. The request gate of
//! http.rs is not run here.

use std::collections::BTreeMap;

use tehas_core::plugin::{manifest, vetted};

use super::{FromEntry, Table};

const MANIFEST: &[u8] = include_bytes!("../../tests/plugin-host-check/tehas-plugin.json");
const ROUTES: &[u8] = include_bytes!("../../tests/plugin-host-check/routes.json");
const OPERATIONS: &[u8] = include_bytes!("../../tests/plugin-host-check/operations.json");

/// Any repository the instance names: the host fills the instance's words.
const REPOSITORY: &str = "acme/widget";

#[test]
fn the_plugin_route_table_loads_through_the_host() {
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


def stage(factory: Path, plugin: Path) -> None:
    """The plugin's three files and the host test module, in the clone."""
    for path in (HOST, MODULE, *(STAGED / name for name in FILES)):
        linked = factory_copies.link(factory, path.as_posix())
        if linked is not None:
            raise ValueError(f"the factory's {linked}: a link, nothing is staged")
    folder = factory / STAGED
    folder.mkdir(parents=True, exist_ok=True)
    for name, source in FILES.items():
        shutil.copyfile(plugin / source, folder / name)
    (factory / MODULE).write_text(HOST_TEST, encoding="utf-8")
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
