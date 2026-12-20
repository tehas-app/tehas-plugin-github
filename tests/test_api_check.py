"""The API conformance check (tehas-app/tehas-plugin-github#312, #314):
the tool that holds every rest route of src/routes.json against GitHub's
published REST description and every document of src/operations.json
against GitHub's public GraphQL schema.

The three faults the check exists for are each held red here on a
description of one's own making, no network: the notes on the files of
a pull request asked at a path GitHub does not have, totalCount of a
search (a SearchResultItemConnection has issueCount), and `state` of an
Issue and of a PullRequest under one response name, which GraphQL's
rule of fields that merge refuses. The pinned sums are held too: a
cached file that does not match its sum is refused, never refetched in
silence, and a fetch that brings other bytes than the pinned ones fails
the same way.

The real descriptions are large and fetched on demand by the tool, not
by these tests: the last two classes read the cache under the current
pinned names, when a previous run filled it, and skip otherwise; a copy
under an older pin's name never stands for the current one.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from graphql import GraphQLSchema, build_schema

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from tools import api_check  # noqa: E402

# A description of one's own, small and exact about the fields the
# faults turn on: the comments path under the pull request, and the
# search connection with issueCount and no totalCount.
DESCRIPTION: dict[str, object] = {
    "paths": {
        "/repos/{owner}/{repo}/pulls/{pull_number}/comments": {"get": {}, "post": {}},
        "/repos/{owner}/{repo}/pulls/{pull_number}": {"get": {}},
        "/repos/{owner}/{repo}/issues": {"post": {}},
        "/repos/{owner}/{repo}": {"get": {}, "patch": {}},
        "/app/installations/{installation_id}/access_tokens": {"post": {}},
        "/repos/{owner}/{repo}/git/ref/{ref}": {"get": {}},
        "/repos/{owner}/{repo}/git/refs/{ref}": {"delete": {}, "patch": {}},
        "/repos/{owner}/{repo}/issues/{issue_number}": {"get": {}, "patch": {}},
        "/repos/{owner}/{repo}/issues/comments": {"get": {}},
        "/repos/{owner}/{repo}/releases/{release_id}": {"get": {}},
        "/repos/{owner}/{repo}/releases/latest": {"get": {}},
    }
}

# The real routes the attacker of the first head moved, each to a path
# the loose matcher let through: (operation, method, the false path).
FALSE_PASSES: list[tuple[str, str, str]] = [
    ("deltas.comments", "GET", "/repos/{owner}/{repo}/issues/comment"),
    ("pulls.reviews", "GET", "/repos/{owner}/{repo}/pulls/review-comments"),
    ("code_host.latest_release", "GET", "/repos/{owner}/{repo}/releases/newest"),
    ("pulls.get", "GET", "/repos/{owner}/{repo}/pulls/{number}?x=1"),
]

# The ref route as the plugin carries it, and two ways of getting it wrong.
GET_REF: tuple[str, str, str, str] = ("git.get_ref", "rest", "GET", "/repos/{owner}/{repo}/git/ref/tags/{name}")

# The published schema's shape that matters, in miniature: the search
# connection without totalCount, and Issue and PullRequest whose state
# enums differ, under a union.
SCHEMA_SDL = """
type Query {
  search(type: SearchType!, query: String!, first: Int): SearchResultItemConnection
  issueOrPullRequest(number: Int): IssueOrPullRequest
}
enum SearchType { ISSUE REPOSITORY }
type SearchResultItemConnection { issueCount: Int nodes: [SearchResultItem] }
union SearchResultItem = Issue | PullRequest
union IssueOrPullRequest = Issue | PullRequest
type Issue { number: Int state: IssueState }
type PullRequest { number: Int state: PullRequestState }
enum IssueState { OPEN CLOSED }
enum PullRequestState { OPEN CLOSED MERGED }
"""


def route(
    operation: str, kind: str, method: str, path: str, origin: str = "api"
) -> dict[str, str]:
    """One route as src/routes.json holds it, as far as the check reads."""
    return {
        "operation": operation,
        "kind": kind,
        "method": method,
        "path": path,
        "origin": origin,
    }


class RestRoutes(unittest.TestCase):
    """Method and path of every rest route, against the description."""

    def test_a_route_at_a_path_the_description_holds_passes(self) -> None:
        routes = [
            route(
                "pulls.review_comments",
                "rest",
                "GET",
                "/repos/{owner}/{repo}/pulls/{number}/comments",
            )
        ]
        self.assertEqual(api_check.check_rest(routes, DESCRIPTION), [])

    def test_the_old_review_comments_path_is_found(self) -> None:
        routes = [
            route(
                "pulls.review_comments",
                "rest",
                "GET",
                "/repos/{owner}/{repo}/pulls/{number}/review-comments",
            )
        ]
        findings = api_check.check_rest(routes, DESCRIPTION)
        self.assertEqual(len(findings), 1)
        self.assertEqual(findings[0].name, "pulls.review_comments")
        self.assertIn("is no path of the description", findings[0].message)

    def test_a_parameter_never_swallows_a_whole_extra_segment(self) -> None:
        # The fault's shape against a greedier matcher: /pulls/{number}
        # must not match /pulls/{number}/review-comments by absorbing
        # the last segment into the parameter.
        description: dict[str, object] = {
            "paths": {"/repos/{owner}/{repo}/pulls/{pull_number}": {"get": {}}}
        }
        routes = [
            route(
                "pulls.review_comments",
                "rest",
                "GET",
                "/repos/{owner}/{repo}/pulls/{number}/review-comments",
            )
        ]
        findings = api_check.check_rest(routes, description)
        self.assertEqual(len(findings), 1)
        self.assertIn("is no path of the description", findings[0].message)

    def test_a_method_the_path_does_not_answer_is_found(self) -> None:
        routes = [
            route(
                "pulls.review_comments",
                "rest",
                "PUT",
                "/repos/{owner}/{repo}/pulls/{number}/comments",
            )
        ]
        findings = api_check.check_rest(routes, DESCRIPTION)
        self.assertEqual(len(findings), 1)
        self.assertIn("is no PUT of the description", findings[0].message)

    def test_a_write_at_its_path_holds(self) -> None:
        routes = [route("issues.create", "rest", "POST", "/repos/{owner}/{repo}/issues")]
        self.assertEqual(api_check.check_rest(routes, DESCRIPTION), [])

    def test_a_route_under_a_path_is_not_matched_by_the_shorter_one(self) -> None:
        # /repos/{owner}/{repo} stands in the description; it must not
        # stand for /repos/{owner}/{repo}/issues.
        routes = [route("issues.create", "rest", "DELETE", "/repos/{owner}/{repo}/issues")]
        findings = api_check.check_rest(routes, DESCRIPTION)
        self.assertEqual(len(findings), 1)

    def test_a_route_on_an_origin_outside_the_description_passes_unchecked(self) -> None:
        routes = [
            route(
                "credentials.exchange",
                "rest",
                "POST",
                "/login/oauth/access_token",
                origin="web",
            )
        ]
        self.assertEqual(api_check.check_rest(routes, DESCRIPTION), [])

    def test_each_false_pass_of_the_loose_matcher_is_found(self) -> None:
        # A description {parameter} stands only for a route {parameter}:
        # issues/comment is not issues/{issue_number}, pulls/review-comments
        # not pulls/{pull_number}, releases/newest not releases/{release_id},
        # and a {number}?x=1 is no parameter segment at all.
        for name, method, path in FALSE_PASSES:
            with self.subTest(name=name, path=path):
                findings = api_check.check_rest([route(name, "rest", method, path)], DESCRIPTION)
                self.assertEqual(len(findings), 1)
                self.assertIn("is no path of the description", findings[0].message)

    def test_a_route_parameter_does_not_stand_for_a_description_word(self) -> None:
        # Literals only against literals, the other way round too.
        routes = [route("odd.one", "rest", "GET", "/repos/{owner}/{repo}/issues/{comments}")]
        description: dict[str, object] = {
            "paths": {"/repos/{owner}/{repo}/issues/comments": {"get": {}}}
        }
        self.assertEqual(len(api_check.check_rest(routes, description)), 1)

    def test_every_matching_path_is_looked_at_before_the_method(self) -> None:
        # Two description paths stand for the route; only the second
        # answers PATCH. The route holds.
        description: dict[str, object] = {
            "paths": {
                "/repos/{owner}/{repo}/things/{a}": {"get": {}},
                "/repos/{owner}/{repo}/things/{b}": {"patch": {}},
            }
        }
        routes = [route("things.edit", "rest", "PATCH", "/repos/{owner}/{repo}/things/{id}")]
        self.assertEqual(api_check.check_rest(routes, description), [])
        routes = [route("things.drop", "rest", "DELETE", "/repos/{owner}/{repo}/things/{id}")]
        self.assertEqual(len(api_check.check_rest(routes, description)), 1)

    def test_a_method_in_lower_case_is_found(self) -> None:
        routes = [route("pulls.get", "rest", "get", "/repos/{owner}/{repo}/pulls/{number}")]
        findings = api_check.check_rest(routes, DESCRIPTION)
        self.assertEqual(len(findings), 1)
        self.assertIn("not upper case", findings[0].message)

    def test_the_unchecked_routes_are_named(self) -> None:
        routes = [
            route("credentials.exchange", "rest", "POST", "/login/oauth/access_token", origin="web"),
            route("pulls.get", "rest", "GET", "/repos/{owner}/{repo}/pulls/{number}", origin="web"),
            route("issues.create", "rest", "POST", "/repos/{owner}/{repo}/issues"),
        ]
        self.assertEqual(
            api_check.unchecked_routes(routes), ["credentials.exchange", "pulls.get"]
        )

    def test_a_rest_route_on_an_origin_no_description_speaks_for_is_found(self) -> None:
        routes = [route("odd.one", "rest", "GET", "/whatever", origin="objects")]
        findings = api_check.check_rest(routes, DESCRIPTION)
        self.assertEqual(len(findings), 1)
        self.assertIn("no published REST description", findings[0].message)


class GraphqlRoutes(unittest.TestCase):
    """The graphql routes are the one POST to /graphql, each naming a
    document of the corpus."""

    def test_a_graphql_route_at_the_one_endpoint_holds(self) -> None:
        routes = [route("SearchCount", "graphql", "POST", "/graphql")]
        self.assertEqual(api_check.check_graphql_routes(routes, {"SearchCount": "..."}), [])

    def test_a_graphql_route_asking_another_path_is_found(self) -> None:
        routes = [route("SearchCount", "graphql", "POST", "/graphql-v2")]
        findings = api_check.check_graphql_routes(routes, {"SearchCount": "..."})
        self.assertEqual(len(findings), 1)
        self.assertIn("POST of /graphql", findings[0].message)

    def test_a_graphql_route_naming_no_document_of_the_corpus_is_found(self) -> None:
        routes = [route("SearchCount", "graphql", "POST", "/graphql")]
        findings = api_check.check_graphql_routes(routes, {})
        self.assertEqual(len(findings), 1)
        self.assertIn("no document of the corpus", findings[0].message)


class Sinks(unittest.TestCase):
    def test_a_sink_on_the_api_origin_is_held_to_the_description(self) -> None:
        description: dict[str, object] = {
            "paths": {
                "/repos/{owner}/{repo}/releases/assets/{asset_id}": {"get": {}},
                "/repos/{owner}/{repo}/tarball/{ref}": {"get": {}},
            }
        }
        holds = [
            route("code_host.release_file", "sink", "GET", "/repos/{owner}/{repo}/releases/assets/{asset}"),
            route("code_host.source_archive", "sink", "GET", "/repos/{owner}/{repo}/tarball/{ref}"),
        ]
        self.assertEqual(api_check.check_rest(holds, description), [])
        for misspelt in ("/repos/{owner}/{repo}/relases/assets/{asset}", "/repos/{owner}/{repo}/tarbal/{ref}"):
            with self.subTest(path=misspelt):
                routes = [route("code_host.release_file", "sink", "GET", misspelt)]
                self.assertEqual(len(api_check.check_rest(routes, description)), 1)

    def test_a_sink_on_another_origin_is_a_download_no_description_names(self) -> None:
        routes = [route("blueprints.image", "sink", "GET", "/{uid}/{file}", origin="images")]
        self.assertEqual(api_check.check_rest(routes, DESCRIPTION), [])

    def test_a_route_of_a_kind_the_check_does_not_read_is_found(self) -> None:
        routes = [route("x.y", "Rest", "GET", "/repos/{owner}/{repo}")]
        self.assertEqual(len(api_check.check_kinds(routes)), 1)
        self.assertEqual(api_check.check_kinds([route("x.y", "rest", "GET", "/r")]), [])

    def test_a_sink_on_a_listed_origin_holds(self) -> None:
        origins = [{"id": "objects"}]
        routes = [route("asset.download", "sink", "GET", "/a/b", origin="objects")]
        self.assertEqual(api_check.check_sinks(routes, origins), [])

    def test_a_sink_on_no_listed_origin_is_found(self) -> None:
        origins = [{"id": "objects"}]
        routes = [route("asset.download", "sink", "GET", "/a/b", origin="nowhere")]
        findings = api_check.check_sinks(routes, origins)
        self.assertEqual(len(findings), 1)
        self.assertEqual(findings[0].kind, "sink")


class Documents(unittest.TestCase):
    """The three faults, each red on a schema of one's own."""

    schema: GraphQLSchema

    @classmethod
    def setUpClass(cls) -> None:
        cls.schema = build_schema(SCHEMA_SDL)

    def check(self, text: str) -> list[api_check.Finding]:
        return api_check.check_documents(self.schema, {"One": text})

    def test_a_document_that_holds_passes(self) -> None:
        findings = self.check(
            "query C($q: String!) { search(type: ISSUE, query: $q, first: 0) { issueCount } }"
        )
        self.assertEqual(findings, [])

    def test_total_count_of_a_search_is_found(self) -> None:
        # The fault of the recent-issues search: a
        # SearchResultItemConnection has issueCount, and GitHub refuses
        # the whole query that asks totalCount of it.
        findings = self.check(
            "query C($q: String!) { search(type: ISSUE, query: $q, first: 0) { totalCount } }"
        )
        self.assertEqual(len(findings), 1)
        self.assertEqual(findings[0].kind, "graphql")
        self.assertIn("totalCount", findings[0].message)

    def test_state_of_both_under_one_name_is_found(self) -> None:
        # The fault of the blockers read: GraphQL's rule of fields
        # that merge refuses `state` of an Issue and of a PullRequest
        # under one response name.
        findings = self.check(
            "query C { issueOrPullRequest(number: 1) { ... on Issue { state }"
            " ... on PullRequest { state } } }"
        )
        self.assertEqual(len(findings), 1)
        self.assertIn("conflict", findings[0].message)

    def test_the_aliased_state_of_the_two_holds(self) -> None:
        # The cure the plugin carries: one of the two is aliased.
        findings = self.check(
            "query C { issueOrPullRequest(number: 1) { ... on Issue { state }"
            " ... on PullRequest { pullState: state } } }"
        )
        self.assertEqual(findings, [])

    def test_a_field_of_no_name_in_the_schema_is_found(self) -> None:
        findings = self.check(
            "query C($q: String!) { search(type: ISSUE, query: $q) { nonsenseCount } }"
        )
        self.assertEqual(len(findings), 1)
        self.assertIn("nonsenseCount", findings[0].message)

    def test_text_that_does_not_parse_is_a_finding(self) -> None:
        findings = self.check("query {{{")
        self.assertEqual(len(findings), 1)

    def test_a_named_fragment_is_refused_as_outside_the_check(self) -> None:
        # The tool runs the specification's rules over inline work
        # only; a named fragment would need the nesting rule it does
        # not wire, and is named rather than passed in silence.
        findings = self.check(
            "fragment F on Issue { number }"
            " query C { issueOrPullRequest(number: 1) { ...F } }"
        )
        self.assertEqual(len(findings), 1)
        self.assertIn("named fragments", findings[0].message)


class PinnedSums(unittest.TestCase):
    """The cache: a file only after its sum, a fetch held to its sum.
    The network is never touched: the fetch itself is stood in for."""

    def setUp(self) -> None:
        self.folder = Path(tempfile.mkdtemp())

    def pinned(self, name: str, sha: str, offline: bool = False) -> Path:
        return api_check.pinned_file(
            name, "https://example.invalid/description", sha, self.folder, offline
        )

    def test_a_cached_file_of_the_pinned_sum_is_read(self) -> None:
        body = b'{"paths": {}}'
        sha = hashlib.sha256(body).hexdigest()
        (self.folder / "rest.json").write_bytes(body)
        found = self.pinned("rest.json", sha, offline=True)
        self.assertEqual(found.read_bytes(), body)

    def test_a_cached_file_of_another_sum_is_refused(self) -> None:
        (self.folder / "rest.json").write_bytes(b'{"paths": {}}')
        with self.assertRaises(api_check.CheckError):
            self.pinned("rest.json", "0" * 64, offline=True)

    def test_offline_without_a_cached_file_refuses(self) -> None:
        with self.assertRaises(api_check.CheckError):
            self.pinned("rest.json", "0" * 64, offline=True)

    def test_a_fetch_that_brought_other_bytes_than_the_pin_refuses(self) -> None:
        # What is held here is that bytes other than the pinned ones
        # never land in the cache.
        def bring_wrong_bytes(url: str, dest: Path) -> None:
            dest.write_bytes(b'{"paths": {"a": {}}}')

        with mock.patch.object(api_check, "download", bring_wrong_bytes):
            with self.assertRaises(api_check.CheckError):
                self.pinned("rest.json", "0" * 64)
        self.assertEqual(list(self.folder.glob("rest.json")), [])

    def test_a_fetch_held_to_its_sum_lands_in_the_cache(self) -> None:
        body = b"# schema\n"
        sha = hashlib.sha256(body).hexdigest()

        def bring_pinned_bytes(url: str, dest: Path) -> None:
            dest.write_bytes(body)

        with mock.patch.object(api_check, "download", bring_pinned_bytes):
            found = self.pinned("schema.graphql", sha)
        self.assertEqual(found.read_bytes(), body)


class FailedFetch(unittest.TestCase):
    def test_a_fetch_that_fails_is_nothing_to_check_against(self) -> None:
        with tempfile.TemporaryDirectory() as cache:
            def fails(url: str, dest: Path) -> None:
                raise OSError("the network is down")

            with mock.patch.object(api_check, "download", fails):
                with self.assertRaises(api_check.CheckError):
                    api_check.pinned_file("x.json", "https://example.org/x", "0" * 64, Path(cache), False)


class KnownExceptions(unittest.TestCase):
    """The named list: a listed route, by its exact name, method and
    path, is checked against the description path the entry names; any
    other route of that name is checked as every route and fails."""

    def test_the_route_at_the_ref_path_is_known_and_the_run_holds(self) -> None:
        routes = [route(*GET_REF)]
        self.assertEqual(api_check.check_rest(routes, DESCRIPTION), [])
        known = api_check.known_routes(routes)
        self.assertEqual(len(known), 1)
        self.assertIn(api_check.KNOWN_ISSUE, known[0].message)
        self.assertIn("/repos/{owner}/{repo}/git/ref/{ref}", known[0].message)

    def test_another_finding_of_a_known_name_still_fails(self) -> None:
        # The list opens one route, not the whole name: a wrong method
        # on the same path is no known thing. DELETE is answered at
        # /git/refs/{ref}, never at /git/ref/{ref}.
        for method in ("DELETE", "PATCH", "POST"):
            with self.subTest(method=method):
                routes = [route("git.get_ref", "rest", method, GET_REF[3])]
                self.assertEqual(len(api_check.check_rest(routes, DESCRIPTION)), 1)
                self.assertEqual(api_check.known_routes(routes), [])

    def test_a_misspelt_path_of_a_known_name_fails(self) -> None:
        for path in (
            "/repos/{owner}/{repo}/git/reff/tags/{name}",
            "/repos/{owner}/{repo}/git/ref/tag/{name}",
            "/repos/{owner}/{repo}/git/ref/tags/{name}/x",
        ):
            with self.subTest(path=path):
                routes = [route("git.get_ref", "rest", "GET", path)]
                findings = api_check.check_rest(routes, DESCRIPTION)
                self.assertEqual(len(findings), 1)
                self.assertIn("is no path of the description", findings[0].message)

    def test_the_known_route_fails_when_its_stand_in_is_gone(self) -> None:
        # The entry is checked, not waved through: with no /git/ref/{ref}
        # in the description, the route fails.
        description: dict[str, object] = {"paths": {"/repos/{owner}/{repo}/git/refs/{ref}": {"get": {}}}}
        self.assertEqual(len(api_check.check_rest([route(*GET_REF)], description)), 1)

    def test_an_unlisted_route_fails(self) -> None:
        routes = [route("anything", "rest", "GET", "/no/such/{place}")]
        self.assertEqual(len(api_check.check_rest(routes, DESCRIPTION)), 1)
        self.assertEqual(api_check.known_routes(routes), [])


def cached(name: str) -> Path | None:
    """The cached copy of one description under its current pinned name."""
    path = api_check.cache_dir(None) / name
    return path if path.is_file() else None


class TheRealDescription(unittest.TestCase):
    """The committed routes and the false passes against the real pinned
    REST description, when a previous run cached it."""

    description: dict[str, object]
    routes: list[dict[str, object]]

    @classmethod
    def setUpClass(cls) -> None:
        path = cached(api_check.REST_NAME)
        if path is None:
            raise unittest.SkipTest("the pinned REST description is not cached; the gate step fetches it")
        if api_check.digest(path) != api_check.REST_SHA256:
            raise AssertionError(f"{path} does not match its pinned sum")
        cls.description = json.loads(path.read_text(encoding="utf-8"))
        table = json.loads(api_check.ROUTES.read_text(encoding="utf-8"))
        cls.routes = table["routes"]

    def test_the_committed_routes_hold(self) -> None:
        self.assertEqual(api_check.check_rest(self.routes, self.description), [])

    def test_each_false_pass_fails_on_the_real_description(self) -> None:
        by_name = {str(r["operation"]): r for r in self.routes}
        for name, method, path in FALSE_PASSES:
            with self.subTest(name=name, path=path):
                self.assertIn(name, by_name)
                moved = dict(by_name[name], method=method, path=path)
                findings = api_check.check_rest([moved], self.description)
                self.assertEqual(len(findings), 1)

    def test_the_ref_route_wrong_fails_on_the_real_description(self) -> None:
        for method, path in (
            ("DELETE", GET_REF[3]),
            ("GET", "/repos/{owner}/{repo}/git/reff/tags/{name}"),
        ):
            with self.subTest(method=method, path=path):
                routes = [route("git.get_ref", "rest", method, path)]
                self.assertEqual(len(api_check.check_rest(routes, self.description)), 1)


class TheWholeTool(unittest.TestCase):
    """The tool over the real table and corpus and the cache they are
    held against: run when a previous run filled the cache under the
    current pinned names, skipped otherwise (these tests fetch nothing)."""

    def test_the_committed_table_and_corpus_hold(self) -> None:
        names = (api_check.REST_NAME, api_check.SCHEMA_NAME)
        if any(cached(name) is None for name in names):
            self.skipTest("the pinned descriptions are not cached; the gate step fetches them")
        folder = api_check.cache_dir(None)
        self.assertEqual(api_check.main(["--offline", "--cache-dir", str(folder)]), 0)


if __name__ == "__main__":
    unittest.main()
