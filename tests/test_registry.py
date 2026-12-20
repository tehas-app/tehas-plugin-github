"""The route table and the served reads are what src/registry makes.

src/routes.json and the SERVED_READS block of src/adapter_export.rs are
written by tools/registry.py from one file per route and one per method
in src/registry/; this holds them to it, so a hand edit of either fails
here and names the command that writes them.
"""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class Registry(unittest.TestCase):
    def test_the_table_and_the_served_reads_are_the_specs(self) -> None:
        run = subprocess.run(
            [sys.executable, "-I", str(ROOT / "tools" / "registry.py"), "check"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)

    def _stage(self, page_as_variable: bool) -> Path:
        """A tree of one rest route of the milestones shape, its page a
        key or a variable of the component, beside the tool."""
        tree = Path(tempfile.mkdtemp(prefix="registry-page-"))
        self.addCleanup(shutil.rmtree, tree, True)
        tools = tree / "tools"
        tools.mkdir()
        shutil.copy(ROOT / "tools" / "registry.py", tools / "registry.py")
        registry = tree / "src" / "registry"
        (registry / "routes").mkdir(parents=True)
        (registry / "methods").mkdir()
        head = json.loads((ROOT / "src" / "registry" / "table.json").read_text(encoding="utf-8"))
        (registry / "table.json").write_text(json.dumps(head), encoding="utf-8")
        keys: list[list[str]] = [["per_page", "number"]]
        variables: list[dict[str, str]] = [
            {"name": "owner", "ty": "text(100)", "source": "instance"},
            {"name": "repo", "ty": "text(100)", "source": "instance"},
        ]
        if page_as_variable:
            variables.append({"name": "page", "ty": "number", "source": "adapter"})
        else:
            keys.append(["page", "number"])
        route = {
            "operation": "milestones.probe",
            "kind": "rest",
            "method": "GET",
            "path": "/repos/{owner}/{repo}/milestones",
            "origin": "api",
            "keys": keys,
            "pools": ["calls"],
            "credential": "factory",
            "variables": variables,
            "order": 10,
        }
        (registry / "routes" / "milestones.probe.json").write_text(
            json.dumps(route), encoding="utf-8"
        )
        begin = "    // @registry:begin served-reads: tools/registry.py writes it from src/registry/methods\n"
        end = "    // @registry:end served-reads\n"
        (tree / "src" / "adapter_export.rs").write_text(begin + end, encoding="utf-8")
        (tree / "src" / "routes.json").write_text("{}\n", encoding="utf-8")
        # The write makes the table the check then holds; a spec the tool
        # refuses makes no table, and the check refuses it the same way.
        subprocess.run(
            [sys.executable, "-I", str(tree / "tools" / "registry.py"), "write"],
            capture_output=True,
            text=True,
            check=False,
        )
        return tree

    def _check(self, tree: Path) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, "-I", str(tree / "tools" / "registry.py"), "check"],
            capture_output=True,
            text=True,
            check=False,
        )

    def test_a_query_word_of_a_rest_route_is_no_variable_of_the_component(self) -> None:
        """The host refuses a table whose query word is a variable at the
        load (a source of no variable); the check says the same, naming
        the route, so no table of that shape ever reaches a release."""
        run = self._check(self._stage(page_as_variable=True))
        self.assertNotEqual(run.returncode, 0, run.stdout + run.stderr)
        self.assertIn("milestones.probe", run.stderr)
        self.assertIn("page", run.stderr)
        self.assertIn("a source of no variable", run.stderr)

    def test_a_query_word_the_route_keys_is_no_finding(self) -> None:
        """The proven shape, the twin of the releases route, stands: the
        page rides the keys the component fills per request."""
        run = self._check(self._stage(page_as_variable=False))
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)


if __name__ == "__main__":
    unittest.main()
