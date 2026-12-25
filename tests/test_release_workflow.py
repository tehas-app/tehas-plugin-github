"""The form of the release workflow, `.github/workflows/release.yml`: what a
release goes through, which job may write, and how the package goes from the
job that builds it to the job that attests and publishes it. Read as text, by
the spaces before a line, as the file is written: a file written another way
fails here. The steps that hand the package over are run too, on packages
that are not the built one.

A change of the workflows changes this file with it, and a test that fails
names the table and gives a new sum whole: a step, an action's commit or a
job of release.yml in STEPS, USES and KEYS, what a step of kind, build or
release runs in SCRIPTS, the proofs in PROOFS, a job of check.yml in GATE, the
programs behind the release's notes in NOTES, an event that starts a workflow
in EVENTS, and a job on a runner of the org in OURS.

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
        TAKEN,
        TAKE,
        "the release notes, from the changelog",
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
# The sha256 of each step of STEPS that runs something, its env with it, and
# of each job of check.yml that a release runs, both without comments.
SCRIPTS = {
    "kind": {
        "the tag's kind, by a strict pattern": (
            "c99348fd2646f64fcdf9c96954026530b960f15d147eb3ed4c33de74e3295419"
        ),
        ON_ITS_BRANCH: "e1b688a91a73430d190a5a95af60000a9e23c881d3d2acf43ffc08dd660f3d85",
    },
    "build": {
        THE_RUNS: "17a1b3404b2b37457b3700d6db0e540f9bf42cd804c5fc494f2473a3b2b68606",
        "the pinned toolchain": (
            "c5a68d7a4f46333fa85f026a483b74496e850b248b7f931e59be8a57348adb24"
        ),
        "the locked crates, fetched before the offline build": (
            "94afd9cdc80f2cafa55b97d4920014004c1b64413064a344e28b1947413d5b45"
        ),
        "build and pack": "5c6727bd5da80954a87ec82d8dda89b9bbe53c17726b873252970f59e1004493",
        SUM: "417fe6acfe4c3f0802305b3c6b1740629ac381d194ba2cfc5cf9ce7882369a8a",
    },
    "release": {
        THE_RUNS: "17a1b3404b2b37457b3700d6db0e540f9bf42cd804c5fc494f2473a3b2b68606",
        ON_ITS_BRANCH: "98e23c669477e882e8314e9a672e4efbeb0b4673fcfa7ca28085cf459185d283",
        STANDS: "51a5f90ed77e4cd6b36c735d1ccf100a087e6e5aece5f89c4a052c6af4ef4d72",
        TAKE: "505043d9d6db4fbb9fdd5527da2855563cd4594df8383910ccb7bc918fc23ce3",
        "the release notes, from the changelog": (
            "89f6409517e4c444fa4cb36ce29697922bb3e65be9cf89b6aba27c868d229292"
        ),
        PUBLISH: "a36c027372c86520baa756379a4cd840e8259f9ab43f8f892654da0928cd75f0",
    },
}
GATE = {
    "architecture": "6376f300d4494fd7ff82a02a23528cdcb240d1837de90a17866f58589e9909aa",
    "types": "7caf869cde8b67e563b6efe7ea34f10088bfea0bd861fe54004ba94f4a4810ea",
    "plugin": "185ea3a3e2da330106749543b8f38111b335159776e9bc2f9ef43f647bcd4183",
    "package": "550953c918b95c55b3f8dc9d99b388e894af5612cd9c34543a0325b8282e0ea3",
}
# The sha256 of the job `proofs` of release.yml, without comments.
PROOFS = {"proofs": "5407c11669a658dc88419b06b818fc6f8cdeff301f71a7dcf6e2e920893a7fe4"}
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


def jobs(file: str) -> dict[str, list[str]]:
    """Each job of a workflow with its lines."""
    lines = code((WORKFLOWS / file).read_text(encoding="utf-8"))
    found: dict[str, list[str]] = {}
    for line in lines[lines.index("jobs:") + 1 :]:
        if re.match(r"  \S", line):
            name = re.fullmatch(r"  ([a-z0-9_-]+):", line)
            assert name is not None, f"{file}: no job's name: {line}"
            found[name[1]] = []
        else:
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
        first = re.match(r"      - (?:name|uses): (.*)$", line)
        if first is not None:
            found[first[1]] = []
        else:
            assert line.startswith("        "), f"a step has a name or an action: {line}"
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

    def test_each_step_that_runs_something_is_the_one_kept_here(self) -> None:
        for name in STEPS:
            found = {
                step: digest(lines)
                for step, lines in steps(self.jobs[name]).items()
                if any(line.startswith("        run: ") for line in lines)
            }
            self.kept(f"SCRIPTS, {name},", found, SCRIPTS[name])

    def test_the_proofs_and_the_programs_of_the_notes_are_the_ones_kept_here(self) -> None:
        self.kept("PROOFS", {"proofs": digest(self.jobs["proofs"])}, PROOFS)
        found = {path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest() for path in NOTES}
        self.kept("NOTES", found, NOTES)

    def test_the_gate_of_a_release_is_the_one_kept_here(self) -> None:
        self.assertFalse([line for line in head("check.yml") if re.match("env|defaults", line)])
        found = {name: digest(job) for name, job in jobs("check.yml").items()}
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
