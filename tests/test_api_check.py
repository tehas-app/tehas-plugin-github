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
by these tests: the last test runs the whole tool over the cache, when
a previous run filled one, and skips otherwise.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import hashlib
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
    }
}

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


class KnownExceptions(unittest.TestCase):
    """The named list: a listed finding is known, the rest still fail."""

    def test_the_route_at_the_ref_path_is_known_and_the_run_holds(self) -> None:
        findings = [
            api_check.Finding(
                "rest",
                "git.get_ref",
                "/repos/{owner}/{repo}/git/ref/tags/{name} is no path of the description",
            )
        ]
        failed, known = api_check.drop_known(findings)
        self.assertEqual(failed, [])
        self.assertEqual(len(known), 1)
        self.assertIn(api_check.KNOWN_ISSUE, known[0].message)

    def test_another_finding_of_a_known_name_still_fails(self) -> None:
        # The list opens one finding, not the whole name: a wrong
        # method on the same route is no known thing.
        findings = [
            api_check.Finding("rest", "git.get_ref", "PATCH /x is no PATCH of the description")
        ]
        failed, known = api_check.drop_known(findings)
        self.assertEqual(len(failed), 1)
        self.assertEqual(known, [])

    def test_an_unlisted_finding_fails(self) -> None:
        findings = [api_check.Finding("graphql", "Anything", "no such field")]
        failed, known = api_check.drop_known(findings)
        self.assertEqual(len(failed), 1)
        self.assertEqual(known, [])


class TheWholeTool(unittest.TestCase):
    """The tool over the real table and corpus and the cache they are
    held against: run when a previous run filled the cache, skipped
    otherwise (these tests fetch nothing)."""

    def test_the_committed_table_and_corpus_hold(self) -> None:
        folder = api_check.cache_dir(None)
        cached = list(folder.glob("rest-api-description-*.json")) + list(
            folder.glob("schema.docs.graphql-*.graphql")
        )
        if len(cached) != 2:
            self.skipTest("the pinned descriptions are not cached; the gate step fetches them")
        self.assertEqual(api_check.main(["--offline", "--cache-dir", str(folder)]), 0)


if __name__ == "__main__":
    unittest.main()
