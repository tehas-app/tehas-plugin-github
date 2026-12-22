#!/usr/bin/env python3
"""Load this plugin's route table through the real tehas host's own code
(the release desk's ask after v2.0.2's first try; PM msg 4926).

    python3 -I tools/host_check.py [--plugin DIR] [--factory DIR] [--stage-only]

The plugin's laws drive a fake host, so a route the real host refuses
passes them: v2.0.2's first try added a route whose adapter variable the
host's table refuses (every route then fails to load) and a query on a
credential row the host's gate refuses (every read of the App's facts
then fails). This check runs the host's own loading code on this
repository's files, at the factory release the plugin is pinned
against, and passes only when the host takes them.

It clones tehas-app/tehas-factory at FACTORY_TAG, shallow, over https,
into a new folder under TMPDIR (or into --factory, when that folder does
not stand yet), and holds the clone to FACTORY_COMMIT. In that throwaway
clone alone it copies the plugin's tehas-plugin.json, src/routes.json and
src/operations.json beside the adapter host, and adds one test module to
the host (HOST_TEST below). The test reads the manifest with the
factory's manifest reader, makes the vetted entry's words of it as the
vetting tool copies them (the reach byte for byte, the origins, each
document by the sha256 of its text), and loads the table with the host's
`Table::load`, which runs every route check of the host and its gate at
load. It then holds every credential row the table lists keys on to the
host's own plan of that row (`Table::credential_call`): the host plans a
credential row with no query, and its gate refuses any query on a
credential call, so a key listed there is a call the host refuses.

Then it runs `cargo test --locked -p tehas-adapter --lib
host::plugin_host_check` in the clone's console/ workspace, and its exit
code is the check's. --stage-only stops after the staging and prints the
folder, so the cargo step can run elsewhere. The check reaches the
network for the clone and for the crates cargo fetches; it is no step
of bin/verify, which reaches only the two pinned descriptions.

Exit status: 0 when the host loads the table; cargo's status when the
test fails; 2 when the clone, its commit or the staging fails.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# The factory release the plugin is pinned against: the newest published
# release of tehas v2.2.0 (no final tag stands yet), and the commit the
# tag names, which the clone is held to.
FACTORY = "https://github.com/tehas-app/tehas-factory"
FACTORY_TAG = "v2.2.0-rc.2"
FACTORY_COMMIT = "d28f1d650ccf83f86aeb7eec57c4ea4874c7da62"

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
//! the plugin's manifest, and each credential row's keys held to the
//! host's own plan of that row.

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
                                "{operation}: {call}: the host's gate refuses the query key {k} on a credential call"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        refused.is_empty(),
        "host-check: the host refuses: {}",
        refused.join("; ")
    );
    println!("host-check: the host loads the route table");
}
"""


def clone(into: Path) -> None:
    """The factory at FACTORY_TAG, shallow."""
    subprocess.run(
        [
            "git",
            "clone",
            "--quiet",
            "--depth",
            "1",
            "--branch",
            FACTORY_TAG,
            "-c",
            "advice.detachedHead=false",
            FACTORY,
            str(into),
        ],
        check=True,
    )


def held(factory: Path) -> None:
    """The clone stands at FACTORY_COMMIT, or the check stops."""
    head = subprocess.run(
        ["git", "-C", str(factory), "rev-parse", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    if head != FACTORY_COMMIT:
        raise ValueError(f"{FACTORY_TAG} names {head}, not {FACTORY_COMMIT}")


def stage(factory: Path, plugin: Path) -> None:
    """The plugin's three files and the host test module, in the clone."""
    folder = factory / STAGED
    folder.mkdir(parents=True, exist_ok=True)
    for name, source in FILES.items():
        shutil.copyfile(plugin / source, folder / name)
    (factory / MODULE).write_text(HOST_TEST, encoding="utf-8")
    host = factory / HOST
    text = host.read_text(encoding="utf-8")
    if MOUNT not in text:
        host.write_text(text + MOUNT, encoding="utf-8")


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--plugin", type=Path, default=ROOT, help="the plugin's tree")
    ap.add_argument("--factory", type=Path, help="the clone's folder, made when it does not stand")
    ap.add_argument("--stage-only", action="store_true", help="stage and print the folder")
    args = ap.parse_args(argv)
    factory: Path = args.factory or Path(tempfile.mkdtemp(prefix="host-check-")) / "factory"
    try:
        if not factory.exists():
            clone(factory)
        held(factory)
        stage(factory, args.plugin.resolve())
    except (OSError, ValueError, subprocess.CalledProcessError) as why:
        print(f"host_check: {why}", file=sys.stderr)
        return 2
    print(f"host_check: {FACTORY_TAG} ({FACTORY_COMMIT}) staged at {factory}")
    if args.stage_only:
        print(f"host_check: run in {factory / 'console'}: {' '.join(CARGO)}")
        return 0
    rc = subprocess.run(CARGO, cwd=factory / "console", env=dict(os.environ)).returncode
    print(f"host_check: {'ok' if rc == 0 else 'refused'} rc={rc}")
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
