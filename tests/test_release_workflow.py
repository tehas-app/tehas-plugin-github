"""The form of the release workflow, `.github/workflows/release.yml`: what a
release goes through, which job may write, and how the package goes from the
job that builds it to the job that attests and publishes it. Read as text, by
the spaces before a line, as the file is written: a file written another way
fails here. The steps that hand the package over are run too, on packages
that are not the built one.

A change of the workflows changes this file with it, and a test that fails
names the table and gives a new sum whole: a step, an action's commit or a
job of release.yml in STEPS, USES and KEYS, what a step of kind, build or
release holds in SCRIPTS, the proofs in PROOFS, a job of check.yml in GATE, the
programs behind the release's notes in NOTES, an event that starts a workflow
in EVENTS, and a job on a runner of the org in OURS. The sums are taken
over the whole text, so a comment that moves changes them too.

    python3 -I -m unittest discover -s tests
"""

import hashlib
import json
import re
import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Callable, Optional

ROOT = Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"

HOSTED = "ubuntu-24.04"
OF_OURS = (
    "github.event_name == 'push' || "
    "github.event.pull_request.head.repo.full_name == github.repository"
)
CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"
UPLOAD = "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9"
DOWNLOAD = "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333"
ATTEST = "actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8"

PLACE = (
    "the tag is a commit on main, or an alpha, a beta or a patch of an older minor on its "
    "minor's branch, pushed by an admin of the repository"
)
THE_RUNS = "the commit is the one the run is of"
STANDS = "no release of this tag exists yet"
TAKEN = "the package, from the job that built it"
SUM = "the sum of the package"
TAKE = "the package is the one the build gave the sum of"
NAMES = "the tag names the commit of this run, before anything is public"
PUBLISH = "the release, with its one asset"
TAG_NAME = "${{ github.ref_name }}"
PATH = "${{ runner.temp }}/package/github-" + TAG_NAME + ".plugin.tgz"

# Each job's steps, by name, or by action where a step has no name.
STEPS = {
    "kind": ["the tag's kind, by a strict pattern", CHECKOUT, PLACE, THE_RUNS],
    "build": [
        CHECKOUT,
        THE_RUNS,
        "the pinned toolchain",
        "the locked crates, fetched before the offline build",
        "build and pack",
        "the package goes to the job that releases it",
        SUM,
    ],
    "release": [
        CHECKOUT,
        THE_RUNS,
        PLACE,
        STANDS,
        "the release notes, from the changelog",
        TAKEN,
        TAKE,
        NAMES,
        ATTEST,
        PUBLISH,
    ],
}
USES = {
    "kind": [CHECKOUT],
    "proofs": [CHECKOUT],
    "gate": ["./.github/workflows/check.yml"],
    "build": [CHECKOUT, UPLOAD],
    "release": [CHECKOUT, DOWNLOAD, ATTEST],
}
# The keys of each job.
KEYS = {
    "kind": "runs-on timeout-minutes permissions outputs steps",
    "proofs": "needs if runs-on timeout-minutes permissions strategy env steps",
    "gate": "needs uses permissions",
    "build": "needs runs-on timeout-minutes permissions outputs steps",
    "release": "needs if runs-on timeout-minutes environment permissions env steps",
}
# What a checkout is given; the look at the branches needs their history.
CHECKOUTS = {
    "kind": ["persist-credentials: false", "fetch-depth: 0"],
    "build": ["persist-credentials: false"],
    "release": ["persist-credentials: false", "fetch-depth: 0"],
}
# What may start a workflow here.
EVENTS = {"pull_request", "push", "workflow_call"}
A_TAG = ["push:", 'tags: ["v*", "!v*-alpha.0.*"]']
ONE_AT_A_TIME = ["group: release-${{ github.ref_name }}", "cancel-in-progress: false"]
# The sha256 of each step of STEPS, its env and what it gives an action with it,
# and of each job of check.yml that a release runs.
SCRIPTS = {
    "kind": {
        "the tag's kind, by a strict pattern": (
            "c99348fd2646f64fcdf9c96954026530b960f15d147eb3ed4c33de74e3295419"
        ),
        CHECKOUT: "a81570013f4ad8b62969f3ace87dff340cfb324e84d27d52e8c4891df9398352",
        PLACE: "a6cf2d4ee76ab60a46b91b57687dc8c2be2edcced4f73d476548f9395fce028f",
        THE_RUNS: "14c7946a68891a874f26d33604b4c342e449b07a559a4701c9a9c0468661cd8f",
    },
    "build": {
        CHECKOUT: "727dc1a93f3b902f5a423811da5bb7941e8556f3031888eaa0f304ec3344448f",
        THE_RUNS: "1a1ebce0c0136f27ac2c92e050e4965e2a03883cc87d771a83b1d0e90aff4b26",
        "the pinned toolchain": "8963be62ac92d2033bf1a1bbaf4601cd26810d8bd142e989c82f234d59a10f26",
        "the locked crates, fetched before the offline build": (
            "934cb29e78cab9767d680598be2c049e7af9f895c6ee49ba732aadadb5666de8"
        ),
        "build and pack": "5c6727bd5da80954a87ec82d8dda89b9bbe53c17726b873252970f59e1004493",
        "the package goes to the job that releases it": (
            "a296f0dc184726fc0a5199417da4fc79acafb316b50b781614eaf6a0571b3278"
        ),
        SUM: "192e0525d50d6aee71be16128fe2e2bf376ea9253f24a159b087ac7b7cbd39eb",
    },
    "release": {
        CHECKOUT: "a81570013f4ad8b62969f3ace87dff340cfb324e84d27d52e8c4891df9398352",
        THE_RUNS: "1a1ebce0c0136f27ac2c92e050e4965e2a03883cc87d771a83b1d0e90aff4b26",
        PLACE: "a6cf2d4ee76ab60a46b91b57687dc8c2be2edcced4f73d476548f9395fce028f",
        STANDS: "0abfe7d44ec77ae712cc516da4ff7ebc8d5baa3e70695405e0ea693fe75817a9",
        "the release notes, from the changelog": (
            "49f3799e3203244803463b9beb7e86fc8ddff74abe6c279353ff6e1c60fdfa59"
        ),
        TAKEN: "16016b6bcb110fd1b939988cb66de5e314046f82f5a5af9489e7a8805b896a5e",
        TAKE: "d08c00e7cba0e82af69b551945e2979e67f4e6d990cc14041141e32a19f9c4bb",
        NAMES: "d5fafdbd1f9e07e1b21e488dca598728bf10a5fb554e70a9f313ffc568a85e1f",
        ATTEST: "22d3e6c4d841666096cb070c688ef6b0668b75d82719d8dc2249219c973d0e26",
        PUBLISH: "613c029b1b27016bf5e410c32785aef58a4b8013d7c9a50af3789bdf39620b8b",
    },
}
GATE = {
    "architecture": "e45139c70e64056da3354f3c1dbeee40f1418c07c8c24ec10d2312b62cc4f1b6",
    "types": "b31492f910e020787f672b3c2f7c1068ec436ec95e78aca934da65fbdb644fe0",
    "plugin": "8687aa431ebd33505c7436ca3bb3a117c4a5179475cd794296d2489eec0812b7",
    "package": "3c72a6e34a7c5458ff6793898be8dd108b6f81813021165cfb8fcaff3b5c6d6f",
}
# The sha256 of the job `proofs` of release.yml.
PROOFS = {"proofs": "0d985e9f39e668903af80f28cdc5e71dd037489fc6c03f734823b71e0ec4bd53"}
# The sha256 of the programs of the repository that `release` runs.
NOTES = {
    "scripts/release-notes.sh": (
        "92a650508bc3e16acf4b2f383b9a4114cb1c7afd831d9d5f1a00e888fcbb6f98"
    ),
    "tools/release_notes.py": "5817b30d26ae5ebb57ae0717775e3e24f069316398375c2923ba6a798d69ff48",
}
READS = ["contents: read"]
RIGHTS = {
    "kind": READS,
    "proofs": READS,
    "gate": READS,
    "build": READS,
    "release": ["contents: write", "id-token: write", "attestations: write"],
}
# What the job that releases reads of the run; its `if:` is held whole.
VALUES = {
    "github.actor",
    "github.ref_name",
    "github.repository",
    "github.token",
    "needs.build.outputs.sum",
    "needs.kind.outputs.skip-proofs",
    "runner.temp",
}
RELEASE_IF = (
    ">- ${{ !cancelled() && needs.kind.result == 'success' && "
    "needs.gate.result == 'success' && needs.build.result == 'success' && "
    "(needs.proofs.result == 'success' || (needs.proofs.result == 'skipped' && "
    "needs.kind.outputs.skip-proofs == 'true')) }}"
)
A_PUSH = "github.event_name == 'push' && github.ref_type == 'branch'"
# The jobs on a runner of the org in a workflow that a pull request starts,
# with their `if:`.
OURS = [("architecture.yml", "architecture", OF_OURS), ("check.yml", "proofs", A_PUSH)]
# Words by which a step would build, or run a program of the repository.
PROGRAMS = ("bin/", "cargo", "rustup", "python", "bash", "source ", "eval", "chmod", "tar ")


def code(text: str) -> list[str]:
    """Its lines without the comments and the empty ones."""
    lines = (re.sub(r"\s+# .*$", "", line) for line in text.splitlines())
    return [line for line in lines if line.strip() and not line.lstrip().startswith("#")]


def under(lines: list[str], key: str) -> list[str]:
    """The key's own value, if any, and the lines that stand further in."""
    found: list[str] = []
    left: Optional[int] = None
    for line in lines:
        at = len(line) - len(line.lstrip())
        if left is not None and at <= left:
            break
        if left is not None:
            found.append(line.strip())
        elif line == key or line.startswith(key + " "):
            left = at
            found += [line[len(key) :].strip()] if line != key else []
    return found


def jobs(file: str, read: Callable[[str], list[str]] = code) -> dict[str, list[str]]:
    """Each job of a workflow with its lines, `str.splitlines` for all of them."""
    lines = read((WORKFLOWS / file).read_text(encoding="utf-8"))
    found: dict[str, list[str]] = {}
    for line in lines[lines.index("jobs:") + 1 :]:
        if re.match(r"  [^\s#]", line):
            name = re.fullmatch(r"  ([a-z0-9_-]+):", line)
            assert name is not None, f"{file}: no job's name: {line}"
            found[name[1]] = []
        elif found:
            found[list(found)[-1]].append(line)
    return found


def head(file: str) -> list[str]:
    """What stands before the jobs of a workflow."""
    lines = code((WORKFLOWS / file).read_text(encoding="utf-8"))
    return lines[: lines.index("jobs:")]


def files() -> list[str]:
    return sorted(path.name for path in WORKFLOWS.iterdir())


def steps(job: list[str]) -> dict[str, list[str]]:
    """Each step of a job with its lines, by its name or its action."""
    found: dict[str, list[str]] = {}
    for line in job[job.index("    steps:") + 1 :]:
        first = re.match(r"      - (?:name|uses): (.*?)(?:\s+# .*)?$", line)
        if first is not None:
            assert first[1] not in found, f"two steps of one name: {first[1]}"
            found[first[1]] = []
        else:
            assert line[:8].strip() in ("", "#"), f"a step has a name or an action: {line}"
            found[list(found)[-1]].append(line)
    return found


def script(job: list[str], step: str) -> str:
    """What the runner gives to bash for a step."""
    return "".join(f"{line}\n" for line in under(steps(job)[step], "        run: |"))


def digest(lines: list[str]) -> str:
    return hashlib.sha256("\n".join(lines).encode()).hexdigest()


class TheFormOfARelease(unittest.TestCase):
    maxDiff = None

    def setUp(self) -> None:
        self.jobs = jobs("release.yml")

    def kept(self, table: str, found: dict[str, str], held: dict[str, str]) -> None:
        """Whether a table of sums holds what is found, told row by row."""
        rows = [
            f"  {name!r}: {found.get(name, 'is gone, take its row out')!r}"
            for name in {**held, **found}
            if found.get(name) != held.get(name)
        ]
        self.assertFalse(
            rows,
            f"not what {table} in tests/test_release_workflow.py holds. "
            f"Is the change meant, write there:\n" + "\n".join(rows),
        )

    def test_only_the_job_that_releases_may_write_and_it_runs_hosted(self) -> None:
        top = head("release.yml")
        self.assertIn("permissions: {}", top)
        self.assertFalse([line for line in top if re.match("env|defaults", line)])
        self.assertEqual(under(top, "on:"), A_TAG, "A_TAG: what starts a release")
        self.assertEqual(under(top, "concurrency:"), ONE_AT_A_TIME, "ONE_AT_A_TIME")
        self.assertEqual(list(self.jobs), ["kind", "proofs", "gate", "build", "release"])
        for name, job in self.jobs.items():
            self.assertEqual(under(job, "    permissions:"), RIGHTS[name], f"RIGHTS, {name}")
            held = [line for line in job if re.search(r"secrets|environment|github.token", line)]
            if name != "release":
                look = under(steps(job)[PLACE], "        env:") if name == "kind" else []
                asks = [line for line in look if line.startswith("GH_TOKEN: ")]
                self.assertEqual([line.strip() for line in held], asks, name)
        self.assertEqual(under(self.jobs["release"], "    environment:"), ["release"])
        for name in ("kind", "build", "release"):
            self.assertEqual(under(self.jobs[name], "    runs-on:"), [HOSTED], name)
        for file in files():
            rights = under(head(file), "permissions:")
            self.assertIn(rights, [["{}"], READS], f"{file}: what its jobs may do")
            for name, job in jobs(file).items():
                if (file, name) != ("release.yml", "release"):
                    wrong = [line for line in job if re.search(r": write|environment:", line)]
                    self.assertEqual(wrong, [], f"{file}, {name}")

    def test_the_release_waits_for_every_job_by_name(self) -> None:
        release = self.jobs["release"]
        self.assertEqual(under(release, "    needs:"), ["[kind, gate, build, proofs]"])
        self.assertEqual(" ".join(under(release, "    if:")), RELEASE_IF)
        for name in ("gate", "build"):
            self.assertEqual(under(self.jobs[name], "    needs:"), ["kind"])
            self.assertEqual(under(self.jobs[name], "    if:"), [])
        self.assertEqual(under(self.jobs["proofs"], "    needs:"), ["[kind, gate, build]"])
        self.assertEqual(
            under(self.jobs["proofs"], "    if:"),
            ["${{ needs.kind.outputs.skip-proofs != 'true' }}"],
        )

    def test_the_tags_pattern_decides_whether_the_proofs_are_passed_over(self) -> None:
        kind = self.jobs["kind"]
        self.assertEqual(
            under(kind, "    outputs:"), ["skip-proofs: ${{ steps.kind.outputs.skip-proofs }}"]
        )
        self.assertEqual(steps(kind)[STEPS["kind"][0]][0], "        id: kind")

    def test_each_job_has_its_steps_and_each_step_runs(self) -> None:
        for name, job in self.jobs.items():
            used = [line.split("uses: ")[1] for line in job if "uses: " in line]
            self.assertEqual(used, USES[name], f"USES, {name}")
            keys = [m[1] for line in job if (m := re.match(r"    ([^\s:]+):", line))]
            self.assertEqual(" ".join(keys), KEYS[name], f"KEYS, {name}")
            for line in job:
                self.assertNotRegex(line, r"continue-on-error|^        (if|shell):|BASH_ENV")
            if name in STEPS:
                self.assertEqual(list(steps(job)), STEPS[name], f"STEPS, {name}")
                given = under(steps(job)[CHECKOUT], "        with:")
                self.assertEqual(given, CHECKOUTS[name], f"CHECKOUTS, {name}")

    def test_two_steps_of_one_name_are_refused(self) -> None:
        for one in ("name: a step", f"uses: {CHECKOUT} # v1"):
            with self.assertRaisesRegex(AssertionError, "two steps of one name"):
                steps(["    steps:", f"      - {one}", "        run: x", f"      - {one}"])

    def test_each_step_is_the_one_kept_here(self) -> None:
        release = jobs("release.yml", str.splitlines)
        for name in STEPS:
            found = {step: digest(lines) for step, lines in steps(release[name]).items()}
            self.kept(f"SCRIPTS, {name},", found, SCRIPTS[name])

    def test_the_proofs_and_the_programs_of_the_notes_are_the_ones_kept_here(self) -> None:
        self.kept("PROOFS", {"proofs": digest(jobs("release.yml", str.splitlines)["proofs"])}, PROOFS)
        found = {path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest() for path in NOTES}
        self.kept("NOTES", found, NOTES)

    def test_the_gate_of_a_release_is_the_one_kept_here(self) -> None:
        self.assertFalse([line for line in head("check.yml") if re.match("env|defaults", line)])
        found = {name: digest(job) for name, job in jobs("check.yml", str.splitlines).items()}
        found.pop("proofs")  # a release runs its own
        self.kept("GATE", found, GATE)

    def test_the_tag_is_looked_at_first_and_again_before_the_release(self) -> None:
        kind, release = (steps(self.jobs[name])[PLACE] for name in ("kind", "release"))
        self.assertEqual(kind, release, "both jobs look at the tag in the same way")

    def test_each_job_of_a_release_works_on_the_tagged_commit(self) -> None:
        gate = {name: job for name, job in jobs("check.yml").items() if name != "proofs"}
        self.assertEqual(sorted(gate), sorted(GATE), "the jobs a release calls")
        for name, job in {**self.jobs, **gate}.items():
            if name == "gate":
                continue
            with self.subTest(name):
                before = list(steps(job))[: list(steps(job)).index(THE_RUNS)]
                known = {"kind": STEPS["kind"][:3]}.get(name, [CHECKOUT])
                self.assertEqual(before, known, f"{name}: what stands before the look")
                self.assertEqual(steps(job)[THE_RUNS][:-1], ["        run: |"])
                given = under(steps(job)[CHECKOUT], "        with:")
                self.assertFalse([line for line in given if line.startswith("ref:")], name)

    def test_the_package_goes_over_by_its_name_and_its_sum(self) -> None:
        manifest = json.loads((ROOT / "tehas-plugin.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["name"], "github", "the name in the workflow")
        build, release = self.jobs["build"], self.jobs["release"]
        self.assertEqual(under(build, "    outputs:"), ["sum: ${{ steps.sum.outputs.sum }}"])
        self.assertEqual(steps(build)[SUM][0], "        id: sum")
        self.assertEqual(
            under(steps(build)[STEPS["build"][5]], "        with:"),
            [
                "name: package",
                f"path: {PATH}",
                "if-no-files-found: error",
                "compression-level: 0",
                "overwrite: true",
                "retention-days: 7",
            ],
        )
        self.assertEqual(
            under(release, "    env:"),
            [
                f"PACKAGE: github-{TAG_NAME}.plugin.tgz",
                "SUM: ${{ needs.build.outputs.sum }}",
            ],
        )
        self.assertEqual(
            under(steps(release)[TAKEN], "        with:"),
            ["name: package", "path: ${{ runner.temp }}/taken"],
        )
        self.assertEqual(
            under(steps(release)[ATTEST], "        with:"), [f"subject-path: {PATH}"]
        )

    def test_each_curl_goes_where_it_says(self) -> None:
        for file in ("release.yml", "check.yml"):
            for name, job in jobs(file).items():
                for line in "\n".join(job).replace("\\\n", " ").splitlines():
                    at = f"{file}, {name}: {line}"
                    self.assertNotRegex(line.lower(), r"prox|curlrc|curl_home|--insecure", at)
                    for words in re.findall(r"\bcurl (.*)", line):
                        self.assertTrue(words.startswith("-q -"), at)
                        self.assertNotRegex(words, r" -[a-zA-Z]*[kx]", at)
                    if "$GH_TOKEN" in line:
                        self.assertEqual(
                            line.strip(),
                            "printf 'header = \"Authorization: Bearer %s\"\\n' \"$GH_TOKEN\" | "
                            'curl -q -sS -K - "$@"',
                        )
                    if "https://api.github.com" in line:
                        self.assertRegex(line, r"\$\(github -f .*--max-time 60 ", at)

    def test_the_job_that_releases_builds_nothing(self) -> None:
        release = self.jobs["release"]
        ran = []
        for name, step in steps(release).items():
            for line in step:
                for value in re.findall(r"\$\{\{\s*(.*?)\s*\}\}", line):
                    self.assertIn(value, VALUES, name)
                if "GITHUB_ENV" in line or "GITHUB_PATH" in line:
                    self.fail(f"{name} leaves something for a later step: {line}")
                if "run: " in line or line.startswith("          "):
                    self.assertFalse([w for w in PROGRAMS if w in line], line)
                    self.assertNotRegex(line, r"(^|[;&|(]) *(\. |\./|sh )", name)
                if "scripts/" in line:
                    ran.append(line.strip())
        self.assertEqual(ran, ['notes=$(scripts/release-notes.sh "$TAG") || {'])


class TheHandOver(unittest.TestCase):
    """The steps on either side of the hand over, and the one that reads the
    tag's kind, run as the runner does."""

    TAG = "v9.9.9-rc.1"
    NAME = f"github-{TAG}.plugin.tgz"

    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.at = Path(folder.name)
        self.jobs = jobs("release.yml")
        built = self.at / "package"
        built.mkdir()
        (built / self.NAME).write_bytes(b"the package")
        ran = self.bash(script(self.jobs["build"], SUM), "")
        self.assertEqual(ran.returncode, 0, ran.stderr)
        self.sum = (self.at / "output").read_text().strip().removeprefix("sum=")
        built.rename(self.at / "taken")

    def bash(self, text: str, given: str) -> "subprocess.CompletedProcess[str]":
        return subprocess.run(
            ["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c", text],
            env={
                "PATH": "/usr/bin:/bin",
                "RUNNER_TEMP": str(self.at),
                "GITHUB_OUTPUT": str(self.at / "output"),
                "GITHUB_REPOSITORY": "o/r",
                "TAG": self.TAG,
                "PACKAGE": self.NAME,
                "SUM": given,
            },
            capture_output=True,
            text=True,
            check=False,
        )

    def refused(self, words: str, given: Optional[str] = None) -> None:
        ran = self.bash(script(self.jobs["release"], TAKE), self.sum if given is None else given)
        self.assertNotEqual(ran.returncode, 0)
        self.assertIn(words, ran.stdout + ran.stderr)

    def test_the_built_package_is_taken(self) -> None:
        ran = self.bash(script(self.jobs["release"], TAKE), self.sum)
        self.assertEqual(ran.returncode, 0, ran.stderr)
        self.assertEqual((self.at / "package" / self.NAME).read_bytes(), b"the package")

    def test_a_package_that_is_missing_has_no_sum(self) -> None:
        self.assertNotEqual(self.bash(script(self.jobs["build"], SUM), "").returncode, 0)

    def test_an_alpha_and_a_beta_alone_go_without_the_proofs(self) -> None:
        kind = script(self.jobs["kind"], STEPS["kind"][0])
        for tag, skips in (
            ("v2.1.0-alpha.1", "true"),
            ("v2.1.0-beta.12", "true"),
            ("v2.1.0-rc.1", "false"),
            ("v2.1.0", "false"),
            ("v2.1.0-alpha.1-rc.1", "false"),
            ("v2.1.0-alpha", "false"),
        ):
            ran = self.bash(kind.replace("$TAG", tag), "")
            self.assertEqual(ran.returncode, 0, ran.stderr)
            said = (self.at / "output").read_text().splitlines()[-1]
            self.assertEqual(said, f"skip-proofs={skips}", tag)

    def test_every_other_package_is_refused(self) -> None:
        taken = self.at / "taken"
        package = taken / self.NAME
        aside = self.at / "aside"

        def link() -> None:
            package.rename(aside)
            package.symlink_to(aside)

        faults: list[tuple[str, Callable[[], object], str]] = [
            ("changed", lambda: package.write_bytes(b"another"), "FAILED"),
            ("one too many", lambda: (taken / "more").touch(), "alone"),
            ("a hidden one too many", lambda: (taken / ".more").touch(), "alone"),
            ("another name", lambda: package.rename(taken / "more"), "alone"),
            ("missing", package.unlink, "alone"),
            ("a link", link, "alone"),
        ]
        for what, fault, words in faults:
            with self.subTest(what):
                fault()
                self.refused(words)
                for path in taken.iterdir():
                    path.unlink()
                subprocess.run(["rm", "-rf", str(self.at / "package")], check=True)
                package.write_bytes(b"the package")

    def test_a_sum_that_is_not_one_whole_sum_is_refused(self) -> None:
        for given in ("", self.sum[1:], f"{self.sum}\n{self.sum}", f"{self.sum}  more\n"):
            with self.subTest(given):
                self.refused("the build gave no sum", given)

    def test_a_release_or_a_draft_that_stands_stops_it(self) -> None:
        look = script(self.jobs["release"], STANDS)
        for there, said, goes_on in (
            (0, "", False),
            (1, "release not found", True),
            (1, "HTTP 403", False),
            (4, "", False),
        ):
            gh = f'gh() {{ echo "{said}" >&2; return {there}; }}\n'
            ran = self.bash(gh + look, "")
            self.assertEqual(ran.returncode == 0, goes_on, f"{there} {said}: {ran.stderr}")

    def test_the_package_is_weighed_again_before_it_is_published(self) -> None:
        (self.at / "taken").rename(self.at / "package")
        (self.at / "package" / self.NAME).write_bytes(b"another")
        ran = self.bash(script(self.jobs["release"], PUBLISH), self.sum)
        self.assertNotEqual(ran.returncode, 0)
        self.assertIn("FAILED", ran.stdout)


ONE, TWO = "1" * 40, "2" * 40
TOKEN = "made-up-token"
# curl as the steps ask GitHub by it: the token comes in on standard input and
# is no argument.
CURL = r"""[[ $* != *made-up-token* ]] || { echo "the token is an argument" >&2; exit 90; }
[ "$(cat)" = 'header = "Authorization: Bearer made-up-token"' ] || { echo "no token" >&2; exit 91; }
echo "asked $*" >>"$LOG"
case "$*" in
  *"/$REPO/collaborators/$ACTOR/permission") [ "$ROLE" != none ] || exit 22; printf '{"permission": "%s"}' "$ROLE" ;;
  *"/$REPO/releases?per_page=100&page=1") [ "$FINALS" != none ] || exit 22; printf '%s' "$FINALS" ;;
  *"/$REPO/releases?per_page=100&page=2") echo '[]' ;;
  *"application/vnd.github.sha"*"/$REPO/commits/refs/tags/$TAG") [ "$ANSWER" != none ] || exit 22; printf '%s' "$ANSWER" ;;
  *) exit 22 ;;
esac
"""


def listed(finals: str) -> str:
    """The answer to the question for the releases, by their tags."""
    if finals in ("none", "{}"):
        return finals
    rows = []
    for tag, _, kind in (name.partition("=") for name in finals.split()):
        pre = "-" in tag or kind == "prerelease"
        rows.append({"tag_name": tag, "draft": kind == "draft", "prerelease": pre})
    return json.dumps(rows)


class WhereATagStands(unittest.TestCase):
    """The look at the tag's place, run in a repository of the test's own, with
    a stand-in for what GitHub answers."""

    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.at = Path(folder.name)
        (self.at / "bin").mkdir()
        self.stand_in("curl", CURL)
        self.clone = self.at / "clone"
        self.git(
            """git init -q . && git init -q --bare ../origin && git remote add origin ../origin
            new() { git commit -q --allow-empty -m "$1"; git update-ref "refs/at/$1" HEAD; [ $# = 1 ] || git tag -a -m x "$2"; }
            on() { git checkout -q --detach "refs/at/$1"; }
            new base; new first v2.0.0; new seed v2.1.0-alpha.0.1; new early v2.1.0-alpha.1
            new second v2.1.0; new tenth v2.10.0
            on first; new patch v2.0.1; new next v2.0.2; on first; new again
            on second; new minor v2.1.1; on base; new other"""
        )
        self.look = script(jobs("release.yml")["release"], PLACE)

    def stand_in(self, name: str, text: str) -> None:
        path = self.at / "bin" / name
        path.write_text("#!/bin/bash\n" + text, encoding="utf-8")
        path.chmod(0o755)

    def git(self, text: str) -> None:
        self.clone.mkdir(exist_ok=True)
        ran = self.bash(text, {})
        self.assertEqual(ran.returncode, 0, ran.stderr)

    def bash(self, text: str, given: dict[str, str]) -> "subprocess.CompletedProcess[str]":
        mail = {"NAME": "a", "EMAIL": "a@example.com"}
        who = {f"GIT_{r}_{k}": v for r in ("AUTHOR", "COMMITTER") for k, v in mail.items()}
        return subprocess.run(
            ["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c", text],
            cwd=self.clone,
            env={
                "PATH": f"{self.at}/bin:/usr/bin:/bin",
                "HOME": str(self.at),
                "GIT_CONFIG_NOSYSTEM": "1",
                "LOG": str(self.at / "log"),
                "GH_TOKEN": TOKEN,
                "REPO": "o/r",
                "ACTOR": "person-1",
                "ROLE": "admin",
                **who,
                **given,
            },
            capture_output=True,
            text=True,
            check=False,
        )

    def stands(
        self, tag: str, commit: str, main: str, branch: str, finals: str = "none", **given: str
    ) -> "subprocess.CompletedProcess[str]":
        """Whether a tag of a commit goes on: main and a branch stand where
        they are put, in the origin the step fetches from. The tag itself is
        there, as the tag that starts a run is."""
        line, tip = branch.split()
        self.git(
            f"""git -C ../origin for-each-ref --format='delete %(refname)' refs/heads | git -C ../origin update-ref --stdin
            git push -q -f origin refs/at/{main}:refs/heads/main refs/at/{tip}:refs/heads/{line}
            git checkout -q --detach refs/at/{commit}
            git rev-parse -q --verify "refs/tags/{tag}" >was || echo none >was
            git tag -f -a -m x "{tag}" HEAD >/dev/null 2>&1"""
        )
        was = (self.clone / "was").read_text().strip()
        ran = self.bash(self.look, {"TAG": tag, "FINALS": listed(finals), **given})
        self.git(f"git tag -d {tag} >/dev/null")
        if was != "none":
            self.git(f"git update-ref refs/tags/{tag} {was}")
        return ran

    def test_a_tag_stands_on_main_or_on_its_minors_branch(self) -> None:
        own = "v22_riphub next"
        for tag, commit, main, branch, finals, goes_on in (
            ("v2.0.0", "first", "first", own, "none", True),
            ("v2.1.0-rc.1", "second", "tenth", own, "none", True),
            ("v2.10.1", "tenth", "tenth", own, "none", True),
            ("v2.0.3-alpha.1", "next", "first", own, "none", True),
            ("v2.0.3-beta.2", "next", "first", own, "none", True),
            ("v2.1.0-alpha.2", "early", "first", "v2.1 early", "none", True),
            ("v2.1.0-alpha.2", "next", "first", own, "none", False),
            ("v2.0.3-alpha.1", "other", "tenth", own, "none", False),
            # The branch of 2.0 has a name of its own.
            ("v2.0.3-alpha.1", "next", "first", "v2.0 next", "none", False),
            # A patch, once main holds a tag of a higher minor.
            ("v2.0.3", "next", "first", own, "v2.0.0 v2.0.2", False),
            ("v2.0.3", "next", "seed", own, "v2.0.0 v2.0.2", True),
            ("v2.0.3-rc.1", "next", "early", own, "v2.0.0 v2.0.2", True),
            ("v2.0.3", "next", "second", own, "v2.0.0 v2.0.2 v2.1.0", True),
            ("v2.1.2", "minor", "second", "v2.1 minor", "v2.1.0 v2.1.1", False),
            ("v2.1.2", "minor", "tenth", "v2.1 minor", "v2.1.0 v2.1.1", True),
            # The first final of a minor stands on main alone.
            ("v2.0.0", "patch", "second", own, "v2.0.0", False),
            ("v2.0.0-rc.1", "patch", "second", own, "v2.0.0", False),
            # It holds the last published final of its minor.
            ("v2.0.3", "again", "second", "v22_riphub again", "v2.0.0 v2.0.2", False),
            ("v2.0.3", "again", "second", "v22_riphub again", "v2.0.0", True),
            ("v2.0.3", "next", "second", own, "v2.1.0", False),
            ("v2.0.3", "next", "second", own, "v2.0.0-rc.1", False),
            ("v2.0.3", "again", "second", "v22_riphub again", "v2.0.0 v2.0.2=draft", True),
            ("v2.0.3", "again", "second", "v22_riphub again", "v2.0.0 v2.0.2=prerelease", True),
            ("v2.0.3", "next", "second", own, "v2.0.0=draft", False),
            # What cannot be read stops it.
            ("v2.0.3", "next", "second", own, "", False),
            ("v2.0.3", "next", "second", own, "none", False),
            ("v2.0.3", "next", "second", own, "{}", False),
            # A commit that holds a tag of a higher minor has none of a lower one.
            ("v2.0.3", "early", "second", own, "v2.0.0", False),
            ("v2.0.3-alpha.1", "seed", "second", own, "none", False),
            ("v2.0.3", "early", "first", "v22_riphub early", "v2.0.0", False),
            ("v2.9.1", "tenth", "tenth", own, "none", False),
            # A tag of another shape stands nowhere.
            ("v2.10.1-other.1", "tenth", "tenth", own, "none", False),
            ("v2.10", "tenth", "tenth", own, "none", False),
            ("v2.10.01", "tenth", "tenth", own, "none", False),
        ):
            with self.subTest(f"{tag} at {commit}, main at {main}, {branch}, {finals}"):
                ran = self.stands(tag, commit, main, branch, finals)
                self.assertEqual(ran.returncode == 0, goes_on, ran.stderr)

    def test_who_pushed_the_tag_is_an_admin(self) -> None:
        for actor, role in (("person-1", "write"), ("person-1", "none"), ("", "admin"), ("a[bot]", "admin")):
            with self.subTest(f"{actor}, {role}"):
                ran = self.stands("v2.0.0", "first", "first", "v2.1 early", ACTOR=actor, ROLE=role)
                self.assertNotEqual(ran.returncode, 0)
                self.assertIn("pushed by", ran.stderr)

    def test_the_words_say_what_to_do(self) -> None:
        ran = self.stands("v2.0.3", "again", "second", "v22_riphub again", "v2.0.0 v2.0.1")
        self.assertIn("merge the tag v2.0.1 into v22_riphub, not main", ran.stderr)
        self.assertIn("v2.0.2 is not published", ran.stderr)
        ran = self.stands("v2.0.3", "early", "second", "v22_riphub next", "v2.0.0")
        self.assertIn("v2.0.3 is of an older minor than v2.1.0-alpha", ran.stderr)

    def test_the_look_asks_for_the_branch_itself(self) -> None:
        named = "refs/remotes/origin/v22_riphub"
        self.git(f"git tag {named} refs/at/next")
        for tag, finals in (("v2.0.3-alpha.1", "none"), ("v2.0.3", "v2.0.2")):
            ran = self.stands(tag, "next", "second", "v9.9 base", finals)
            self.assertNotEqual(ran.returncode, 0, tag)
            self.git(f"git merge-base --is-ancestor HEAD {named} 2>/dev/null")

    def test_the_look_asks_for_the_tag_of_the_last_final_itself(self) -> None:
        place = ("v2.0.3", "next", "second", "v22_riphub next", "v2.0.0 v2.0.2")
        ran = self.stands(*place)
        self.assertEqual(ran.returncode, 0, ran.stderr)
        self.git("git tag -d v2.0.2 && git tag refs/tags/v2.0.2 refs/at/next")
        ran = self.stands(*place)
        self.assertNotEqual(ran.returncode, 0)
        self.assertIn("does not hold the last published final of v2.0 (v2.0.2)", ran.stderr)
        self.git("git merge-base --is-ancestor 'refs/tags/v2.0.2^{commit}' HEAD 2>/dev/null")

    def test_the_look_goes_by_the_commits_as_they_were_made(self) -> None:
        for forge, back in (
            ("git replace --graft refs/at/second refs/at/other", "git replace -d $(git rev-parse refs/at/second)"),
            ("echo $(git rev-parse refs/at/second refs/at/other) >.git/info/grafts", "rm .git/info/grafts"),
        ):
            with self.subTest(forge):
                self.git(forge)
                self.git("git merge-base --is-ancestor refs/at/other refs/at/second 2>/dev/null")
                ran = self.stands("v9.0.0", "other", "second", "v22_riphub next")
                self.git(back)
                self.assertNotEqual(ran.returncode, 0)
        self.assertRegex(self.look, r"git --no-replace-objects -c core\.commitGraph=false")
        self.assertNotRegex(self.look, r"git (merge-base|tag|show-ref)")

    def test_tags_that_cannot_be_read_stop_it(self) -> None:
        there = 'for a; do [ "$a" != --merged ] || exit 1; done; exec /usr/bin/git "$@"\n'
        self.stand_in("git", there)
        ran = self.stands("v2.0.0", "first", "first", "v22_riphub next")
        self.assertNotEqual(ran.returncode, 0)
        self.assertIn("cannot read the tags", ran.stderr)

    def test_each_job_stops_for_another_commit(self) -> None:
        of_release = jobs("release.yml")
        of_release.pop("gate")
        of_check = {name: job for name, job in jobs("check.yml").items() if name in GATE}
        self.stand_in("git", '[ "$*" = "rev-parse HEAD" ] && echo "$HERE"\n')
        for name, job in [*of_release.items(), *of_check.items()]:
            for here, goes_on in ((ONE, True), (TWO, False), ("", False)):
                ran = self.bash(script(job, THE_RUNS), {"GITHUB_SHA": ONE, "HERE": here})
                self.assertEqual(ran.returncode == 0, goes_on, f"{name}: {here}: {ran.stderr}")

    def published(self, tag: str, finals: str, answer: str) -> tuple[bool, str, str]:
        """Runs the step that publishes: how it ended, what it said and what
        gh was asked to do."""
        package = f"github-{tag}.plugin.tgz"
        (self.at / "package").mkdir(exist_ok=True)
        (self.at / "package" / package).write_bytes(b"the package")
        self.stand_in("gh", 'echo "gh $*" >>"$LOG"\n')
        (self.at / "log").write_text("")
        ran = self.bash(
            script(jobs("release.yml")["release"], PUBLISH),
            {
                "TAG": tag,
                "FINALS": listed(finals),
                "ANSWER": answer,
                "GITHUB_SHA": ONE,
                "GITHUB_REPOSITORY": "o/r",
                "RUNNER_TEMP": str(self.at),
                "PACKAGE": package,
                "SUM": hashlib.sha256(b"the package").hexdigest(),
            },
        )
        log = (self.at / "log").read_text().splitlines()
        sent = [line for line in log if line.startswith("gh ")]
        if sent:
            self.assertIn(f"/commits/refs/tags/{tag}", log[-2], "the look stands right before it")
        return ran.returncode == 0, ran.stderr, "\n".join(sent)

    def test_a_release_is_made_only_while_its_tag_names_the_commit_of_the_run(self) -> None:
        for answer in (TWO, "none", "", "1111111", ONE + "1", "no commit"):
            with self.subTest(answer):
                ended, said, sent = self.published("v2.10.0", "", answer)
                self.assertEqual((ended, sent), (False, ""))
                named = TWO if answer == TWO else "unknown"
                self.assertIn(f"the commit of v2.10.0 is {named}, the run is of {ONE}; ", said)
                self.assertIn("the package is attested and no release was made", said)

    def test_nothing_is_attested_unless_the_tag_names_the_commit_of_the_run(self) -> None:
        release = jobs("release.yml")["release"]
        for answer in (ONE, TWO, "none", "", "1111111", ONE + "1", "no commit"):
            with self.subTest(answer):
                given = {"TAG": "v2.10.0", "ANSWER": answer, "GITHUB_SHA": ONE}
                ran = self.bash(script(release, NAMES), given)
                self.assertEqual(ran.returncode == 0, answer == ONE, ran.stderr)
                if answer != ONE:
                    named = TWO if answer == TWO else "unknown"
                    self.assertIn(f"the commit of v2.10.0 is {named}, the run is of {ONE}; ", ran.stderr)
                    self.assertIn("nothing was attested or published", ran.stderr)
        order = list(steps(release))
        self.assertEqual(order.index(NAMES) + 1, order.index(ATTEST), "the look stands right before it")

    def test_the_latest_release_is_the_final_of_the_highest_version(self) -> None:
        for tag, finals, given in (
            ("v2.10.0", "", "--latest=true"),
            ("v2.10.0", "v2.9.9 v2.0.3", "--latest=true"),
            ("v2.10.0", "v2.11.0", "--latest=false"),
            ("v2.0.4", "v2.0.3 v2.1.0", "--latest=false"),
            ("v2.0.4", "v2.0.3 v2.1.0-rc.1", "--latest=true"),
            ("v2.0.4", "v2.0.3 v2.1.0=draft v2.2.0=prerelease", "--latest=true"),
            ("v2.10.0-rc.1", "none", "--prerelease"),
        ):
            with self.subTest(f"{tag}, {finals}"):
                ended, said, sent = self.published(tag, finals, ONE)
                self.assertTrue(ended, said)
                self.assertEqual(sent.count("gh release create"), 1, sent)
                self.assertIn(f" --verify-tag --title {tag} ", sent)
                self.assertTrue(sent.endswith(f" {given} github-{tag}.plugin.tgz"), sent)
                self.assertNotIn("--target", sent)
        for finals in ("none", "{}"):
            ended, said, sent = self.published("v2.10.0", finals, ONE)
            self.assertEqual((ended, sent), (False, ""))
            self.assertIn("cannot read the published releases", said)


class WhatAPullRequestStarts(unittest.TestCase):
    def test_a_runner_of_the_org_takes_only_this_repositorys_own(self) -> None:
        held = []
        for file in files():
            top = head(file)
            self.assertIn("on:", top, f"{file}: its events stand under `on:`, a line each")
            events = set()
            for line in top[top.index("on:") + 1 :]:
                if not line.startswith(" "):
                    break
                if re.match(r"  \S", line):
                    events.add(line.strip().split(":")[0])
            self.assertLessEqual(events, EVENTS, f"EVENTS, {file}")
            if "pull_request" not in events:
                continue
            for name, job in jobs(file).items():
                if under(job, "    runs-on:") != [HOSTED]:
                    held.append((file, name, *under(job, "    if:")))
        self.assertEqual(held, OURS, "OURS: the jobs on a runner of the org")


if __name__ == "__main__":
    unittest.main()
