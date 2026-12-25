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

ON_ITS_BRANCH = (
    "the tag names this commit, on main, or an alpha or a beta on its minor's branch"
)
THE_RUNS = "the commit is the one the run is of"
STANDS = "no release of this tag exists yet"
TAKEN = "the package, from the job that built it"
SUM = "the sum of the package"
TAKE = "the package is the one the build gave the sum of"
PUBLISH = "the release, with its one asset"
TAG_NAME = "${{ github.ref_name }}"
PATH = "${{ runner.temp }}/package/github-" + TAG_NAME + ".plugin.tgz"

# Each job's steps, by name, or by action where a step has no name.
STEPS = {
    "kind": ["the tag's kind, by a strict pattern", CHECKOUT, ON_ITS_BRANCH],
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
        ON_ITS_BRANCH,
        STANDS,
        "the release notes, from the changelog",
        TAKEN,
        TAKE,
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
        CHECKOUT: "d9590bfdde0eebaf905a4f9f157dbd11f90e8fd0803dd8f814e4de2f0c5cab33",
        ON_ITS_BRANCH: "801f52831e971e9a8fe312670e9d9e4534a5fdfb520898319459c89d6d5d7f69",
    },
    "build": {
        CHECKOUT: "727dc1a93f3b902f5a423811da5bb7941e8556f3031888eaa0f304ec3344448f",
        THE_RUNS: "17a1b3404b2b37457b3700d6db0e540f9bf42cd804c5fc494f2473a3b2b68606",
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
        CHECKOUT: "d9590bfdde0eebaf905a4f9f157dbd11f90e8fd0803dd8f814e4de2f0c5cab33",
        THE_RUNS: "17a1b3404b2b37457b3700d6db0e540f9bf42cd804c5fc494f2473a3b2b68606",
        ON_ITS_BRANCH: "a8c4532547b69da27df43ec33b2272f6305a612feaf71facc4bb105aa1808fe1",
        STANDS: "0abfe7d44ec77ae712cc516da4ff7ebc8d5baa3e70695405e0ea693fe75817a9",
        "the release notes, from the changelog": (
            "49f3799e3203244803463b9beb7e86fc8ddff74abe6c279353ff6e1c60fdfa59"
        ),
        TAKEN: "16016b6bcb110fd1b939988cb66de5e314046f82f5a5af9489e7a8805b896a5e",
        TAKE: "d08c00e7cba0e82af69b551945e2979e67f4e6d990cc14041141e32a19f9c4bb",
        ATTEST: "22d3e6c4d841666096cb070c688ef6b0668b75d82719d8dc2249219c973d0e26",
        PUBLISH: "23b3862d69fcf34aa0aadd8fefab62b5c7be3ff9ec832f7fa6d71b9d64a27d8a",
    },
}
GATE = {
    "architecture": "d905364184d00a34b4a6a3ec932937661e5460990e21d2736f11d5a6ea340ebd",
    "types": "3ed1060b90e00348ead1885378303effda7cd884286cc7f7b09d17d26f7242a7",
    "plugin": "6e77a03b6cd5feeeab1fcd4b55eb2ccd7c3a794dd3d3cf52bd25a3a7e2da9fbd",
    "package": "8e04ec8f3f1214153e9b3b99c341b74752d6ee79fb6826867e2929ccaeb337a5",
}
# The sha256 of the job `proofs` of release.yml.
PROOFS = {"proofs": "fb437ebc9c0c754b89cfb602cacd9734d85b196796c7b6b6db83368ab5412a35"}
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
    "github.ref_name",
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
            held = [line for line in job if re.search(r"secrets|environment|token", line)]
            if name != "release":
                self.assertEqual(held, [], name)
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
        look = script(self.jobs["kind"], ON_ITS_BRANCH)
        self.assertIn('git merge-base --is-ancestor HEAD "refs/remotes/origin/$line"', look)
        self.assertEqual(look, script(self.jobs["release"], ON_ITS_BRANCH))
        for name, before in (("kind", "steps"), ("release", "needs")):
            self.assertEqual(
                under(steps(self.jobs[name])[ON_ITS_BRANCH], "        env:"),
                [f"TAG: {TAG_NAME}", f"PRE: ${{{{ {before}.kind.outputs.skip-proofs }}}}"],
            )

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
