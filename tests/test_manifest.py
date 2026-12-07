"""The manifest, `tehas-plugin.json`, read against the host's schema and the
plugin standard's rules for an adapter plugin (tehas-standard v3,
plugins.md sections 2a and 13).

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import copy
import hashlib
import json
import re
import tomllib
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "tehas-plugin.json"
SCHEMA_DIR = ROOT / "schema"
SCHEMA = SCHEMA_DIR / "plugin-manifest.schema.json"
PINS = SCHEMA_DIR / "factory.sha256"

# The adapter world's major follows the manifest's "plugin" number, as the
# host API's does (plugins.md section 14, a versioned interface).
WORLD = "tehas:adapter@2."

# The values the plugin specification's part 10.1 writes for this adapter,
# at the revision its status line names. Each is pinned whole: a changed,
# added or removed value fails here, not first at the host's vetting.
SPEC = "2.0.0-r13"
REALMS = ["code-host", "issues", "tickets"]
PORTS = [
    "tickets",
    "ticket-writes",
    "blueprints",
    "blueprint-writes",
    "code-host",
    "code-host-writes",
    "identity",
    "board",
]
# The four origins the built-in adapter reaches today; the host's
# credential goes to the API origin and to no other.
ORIGINS: dict[str, object] = {
    "api": {
        "url": "https://api.github.com",
        "credential": True,
        "methods": ["GET", "POST", "PATCH", "PUT", "DELETE"],
        "body": "bounded(8388608)",
    },
    "web": {
        "url": "https://github.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    "assets": {
        "url": "https://release-assets.githubusercontent.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    "objects": {
        "url": "https://objects.githubusercontent.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
}
CREDENTIALED = ["api"]

# The port mapping the host's gate reads (spec 10.1): the factory's own
# generator writes these bytes (tehas-factory xtask routes --out), and
# this repository carries them unchanged. The sha256 is the factory's
# rendered mapping pinned whole: a changed, added or removed route fails
# here, not first at the host's vetting.
ROUTES = ROOT / "dist" / "routes.json"
ROUTES_SHA256 = "17b5ada8119686307bd73e77b018b1fa2335688706e17838a9add82dcc3597fb"


def read_object(path: Path) -> dict[str, object]:
    """A JSON object from `path`, or the test fails naming the file."""
    if not path.is_file():
        raise AssertionError(f"{path.relative_to(ROOT)}: missing")
    value: object = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise AssertionError(f"{path.relative_to(ROOT)}: not a JSON object")
    return value


def schema_errors(manifest: dict[str, object]) -> list[str]:
    """Each place `manifest` breaks the host's schema, as text."""
    validator = Draft202012Validator(read_object(SCHEMA))
    return [
        f"{'/'.join(str(p) for p in e.absolute_path) or '(root)'}: {e.message}"
        for e in validator.iter_errors(manifest)
    ]


def adapter_section(manifest: dict[str, object]) -> dict[str, object]:
    section = manifest.get("adapter")
    if not isinstance(section, dict):
        raise AssertionError("tehas-plugin.json: no adapter object")
    return section


class SchemaCopy(unittest.TestCase):
    def test_the_copy_is_the_one_pinned(self) -> None:
        lines = PINS.read_text(encoding="utf-8").splitlines()
        self.assertTrue(lines, "schema/factory.sha256 pins nothing")
        for line in lines:
            digest, name = line.split(maxsplit=1)
            data = (SCHEMA_DIR / name).read_bytes()
            self.assertEqual(hashlib.sha256(data).hexdigest(), digest, f"schema/{name} differs from its pin")

    def test_the_schema_is_enforced_not_skipped(self) -> None:
        # A validator that passes everything would pass the manifest too.
        manifest = read_object(MANIFEST)
        unknown = copy.deepcopy(manifest)
        unknown["licence"] = "Apache-2.0"
        self.assertTrue(schema_errors(unknown), "an unknown field is not refused")
        ordinary = copy.deepcopy(manifest)
        ordinary["kind"] = "plugin"
        self.assertTrue(schema_errors(ordinary), "an ordinary plugin with http and an adapter object is not refused")


class Manifest(unittest.TestCase):
    def setUp(self) -> None:
        self.manifest = read_object(MANIFEST)

    def test_it_passes_the_hosts_schema(self) -> None:
        self.assertEqual(schema_errors(self.manifest), [])

    def test_it_is_a_version_2_manifest(self) -> None:
        self.assertEqual(self.manifest.get("plugin"), 2)

    def test_it_is_an_adapter(self) -> None:
        self.assertEqual(self.manifest.get("kind"), "adapter")

    def test_it_asks_http_and_nothing_else(self) -> None:
        # Section 13: an adapter asks http and nothing a view, schedule,
        # hook, tool or gate needs.
        self.assertEqual(self.manifest.get("asks"), ["http"])

    def test_it_is_one_component(self) -> None:
        self.assertEqual(self.manifest.get("runtime"), "component")

    def test_it_implements_the_adapter_world(self) -> None:
        world = adapter_section(self.manifest).get("world")
        self.assertIsInstance(world, str)
        assert isinstance(world, str)
        self.assertTrue(world.startswith(WORLD), f"world {world!r} is not {WORLD}x.y")

    def test_it_names_the_spec_revision(self) -> None:
        self.assertEqual(self.manifest.get("spec"), SPEC)

    def test_the_credential_goes_to_the_api_origin_alone(self) -> None:
        origins = self.manifest.get("origins")
        self.assertIsInstance(origins, dict, "no origins object")
        assert isinstance(origins, dict)
        credentialed = sorted(
            name for name, origin in origins.items() if not isinstance(origin, dict) or origin.get("credential") is not False
        )
        self.assertEqual(credentialed, CREDENTIALED)

    def test_it_reaches_the_four_origins_and_no_other(self) -> None:
        self.assertEqual(self.manifest.get("origins"), ORIGINS)

    def test_it_serves_the_realms_of_part_10_1(self) -> None:
        self.assertEqual(adapter_section(self.manifest).get("realms"), REALMS)

    def test_it_maps_the_ports_of_part_10_1(self) -> None:
        self.assertEqual(adapter_section(self.manifest).get("ports"), PORTS)


class Dist(unittest.TestCase):
    """What the host vets and runs, built from `src/` and committed."""

    def test_the_mapping_is_the_factories_generated_bytes(self) -> None:
        data = ROUTES.read_bytes()
        self.assertEqual(
            hashlib.sha256(data).hexdigest(),
            ROUTES_SHA256,
            "dist/routes.json is not the generated bytes the factory renders",
        )

    def test_the_mapping_is_mapping_one_with_origins_and_routes(self) -> None:
        value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.assertIsInstance(value, dict, "dist/routes.json is not an object")
        assert isinstance(value, dict)
        self.assertEqual(value.get("mapping"), 1)
        self.assertIsInstance(value.get("origins"), list)
        routes = value.get("routes")
        self.assertIsInstance(routes, list, "the mapping holds no routes")
        assert isinstance(routes, list)
        self.assertTrue(routes, "the mapping holds no routes")
        origins = value.get("origins")
        assert isinstance(origins, list)
        named = {str(o.get("id")) for o in origins if isinstance(o, dict)}
        declared = read_object(MANIFEST)["origins"]
        self.assertIsInstance(declared, dict, "no origins object")
        assert isinstance(declared, dict)
        manifest_origins = {str(name) for name in declared}
        self.assertEqual(
            named,
            manifest_origins,
            "the mapping and the manifest name different origins",
        )

    def test_the_hashes_file_holds_the_dist(self) -> None:
        # The host re-hashes dist/ against its own HASHES (spec 10.10's
        # swap law); every committed file of dist/ is named there.
        hashes = ROOT / "dist" / "HASHES"
        self.assertTrue(hashes.is_file(), "dist/HASHES: missing")
        rows = {}
        for line in hashes.read_text(encoding="utf-8").splitlines():
            digest, name = line.split(maxsplit=1)
            rows[name] = digest
        for path in sorted(ROOT.joinpath("dist").rglob("*")):
            if path.is_file() and path.name != "HASHES":
                rel = str(path.relative_to(ROOT / "dist"))
                self.assertIn(rel, rows, f"{rel} is not held by HASHES")
                self.assertEqual(
                    hashlib.sha256(path.read_bytes()).hexdigest(),
                    rows[rel],
                    f"{rel} is not its held hash",
                )


class Component(unittest.TestCase):
    """The component's bytes, and the HASHES rows that hold them (spec
    10.2: the world's component; 10.10: rebuilt here, re-hashed by the
    host against `dist/HASHES`)."""

    WASM = "wasm/adapter.wasm"

    def test_the_component_bytes_are_committed(self) -> None:
        wasm = ROOT / "dist" / self.WASM
        self.assertTrue(wasm.is_file(), f"dist/{self.WASM}: missing; BUILD.md holds the recipe")
        self.assertGreater(wasm.stat().st_size, 0, f"dist/{self.WASM} is empty")

    def test_the_hashes_name_the_component(self) -> None:
        names = {
            line.split("  ", 1)[1]
            for line in (ROOT / "dist" / "HASHES").read_text(encoding="utf-8").splitlines()
        }
        self.assertIn(self.WASM, names, "HASHES names no row for the component")

    def test_the_hashes_are_rows_of_sha256sum_sorted_and_two_spaced(self) -> None:
        # The format the recipe writes: 64 lower-case hex, two spaces, the
        # path relative to dist/, the rows sorted, one per file.
        hashes = ROOT / "dist" / "HASHES"
        self.assertTrue(hashes.is_file(), "dist/HASHES: missing")
        lines = hashes.read_text(encoding="utf-8").splitlines()
        self.assertTrue(lines, "dist/HASHES names nothing")
        rows: list[tuple[str, str]] = []
        for line in lines:
            parts = line.split("  ")
            self.assertEqual(len(parts), 2, f"{line!r}: not hash, two spaces, name")
            digest, name = parts
            self.assertRegex(digest, r"\A[0-9a-f]{64}\Z", f"{line!r}: the hash is not 64 lower-case hex")
            self.assertNotIn(" ", name, f"{line!r}: the name holds a space")
            path = ROOT / "dist" / name
            self.assertTrue(path.is_file(), f"{name}: named by HASHES, not under dist/")
            self.assertEqual(
                hashlib.sha256(path.read_bytes()).hexdigest(),
                digest,
                f"{name}: the bytes are not what the row says",
            )
            rows.append((name, digest))
        names = [name for name, _ in rows]
        self.assertEqual(names, sorted(names), "the rows of HASHES are not sorted")

    def test_every_file_under_dist_has_a_hashes_row(self) -> None:
        # The host re-hashes dist/ whole (10.10), and the factory's check
        # walks it the same way: a file with no row is a swapped file.
        listed = {
            line.split("  ", 1)[1]
            for line in (ROOT / "dist" / "HASHES").read_text(encoding="utf-8").splitlines()
        }
        present = {
            str(p.relative_to(ROOT / "dist"))
            for p in (ROOT / "dist").rglob("*")
            if p.is_file() and p.relative_to(ROOT / "dist") != Path("HASHES")
        }
        self.assertEqual(present, listed, "dist/ and HASHES name different files")

    def test_the_provenance_file_names_the_vendored_crates(self) -> None:
        # The vendored copies say, in data beside HASHES and not in prose,
        # where each crate under crates/ was copied from and at which
        # exact revision (the PM's ruling of 2026-12-06: no commit hash
        # in BUILD.md; BUILD.md names this file).
        provenance = ROOT / "dist" / "PROVENANCE"
        self.assertTrue(provenance.is_file(), "dist/PROVENANCE: missing")
        fields: dict[str, str] = {}
        for line in provenance.read_text(encoding="utf-8").splitlines():
            if not line or line.startswith("#"):
                continue
            key, sep, value = line.partition(" = ")
            self.assertTrue(sep, f"{line!r}: not a key = value row")
            self.assertNotIn("=", value, f"{line!r}: the value holds a second =")
            self.assertNotIn(key, fields, f"{key}: named twice")
            fields[key] = value
        for crate in ("tehas-ports", "tehas-core"):
            source = fields.get(f"{crate}.source", "")
            self.assertTrue(source.startswith("tehas-factory "), f"{crate}: the source is not the factory")
            self.assertRegex(fields.get(f"{crate}.rev", ""), r"\A[0-9a-f]{40}\Z", f"{crate}: the rev is not 40 lower-case hex")

    def test_build_md_holds_no_hex_run(self) -> None:
        # Prose stays hash-free (the ruling the vendoring rev moved under
        # this law): digests and revisions live in the data files, and
        # BUILD.md only names them.
        text = (ROOT / "BUILD.md").read_text(encoding="utf-8")
        hit = re.search(r"\b[0-9a-f]{7,40}\b", text)
        self.assertIsNone(hit, f"BUILD.md carries a hex run: {hit.group(0) if hit else ''}")

    def test_the_crate_has_no_native_feature(self) -> None:
        # The crate has one shape, the component: no feature names a
        # second one, and no line of src/ is compiled only under it. The
        # built-in adapter's effect paths went with that shape.
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        features = manifest.get("features", {})
        self.assertIsInstance(features, dict, "Cargo.toml: features is not a table")
        self.assertNotIn("native", features, "Cargo.toml names a native feature")
        hits = [
            str(path.relative_to(ROOT))
            for path in sorted((ROOT / "src").rglob("*.rs"))
            if 'feature = "native"' in path.read_text(encoding="utf-8")
        ]
        self.assertEqual(hits, [], "src/ compiles code under a native feature")

    def test_the_export_names_the_realms_in_the_manifest_order(self) -> None:
        # The realm words are the manifest's, in the manifest's order: the
        # host meets the supplier's realms by name, so the two lists are
        # one list written twice.
        wanted = {
            "code-host": "CodeHost",
            "issues": "Issues",
            "tickets": "Tickets",
        }
        source = (ROOT / "src" / "adapter_export.rs").read_text(encoding="utf-8")
        _, _, body = source.partition("fn realms()")
        self.assertTrue(body, "the export of the world names no realms")
        places = []
        for realm in REALMS:
            word = wanted[realm]
            self.assertIn(f"Realm::{word}", body, f"the export answers no {realm} realm")
            places.append(body.index(f"Realm::{word}"))
        self.assertEqual(places, sorted(places), "the export's realms depart from the manifest's order")


if __name__ == "__main__":
    unittest.main()
