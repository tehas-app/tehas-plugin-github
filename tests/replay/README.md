# The replayed exchanges

`exchanges.json` lists every request the recordings under
`tests/recorded` answer, each beside the recording that answers it. The
plugin's own suite replays them through the recorded transport
(`tests/recorded_transport/mod.rs`); a request no exchange holds is
never answered, and the suite fails. Beside it:

- The factory host's replay law (tehas-app/tehas-factory#4569) checks
  the body of each graphql exchange against what its gate sends for the
  port call the plugin's replay names. It holds the requests alone,
  never what an answer holds.
- The factory's port laws (tehas-app/tehas-factory#3326) are to answer
  the component's `http` import from this list once their replay sits
  behind the gate, keying each graphql exchange by its body as the key
  below says, and answering a request no exchange holds as the site not
  reached. They do not read it yet.

## The key

A request is matched on exactly this key, and on nothing else.

A rest exchange: the origin id, the method, the path as the host fills
it (`{owner}` and `{repo}` from the instance, every other variable from
the call's words) and the query pairs joined in order, as `sent` names
them. The host encodes each value as it does on the road: a path value
as one segment, every byte but the unreserved ones in its percent form
(a mark's `tehas:ready` is `tehas%3Aready`), the last text segment of a
file's path or a ref in its folders; and the query in the form encoding
(`head=acme%3Aleft-1`).

A write is a rest exchange keyed by its body besides: the payload the
host sends, compared as JSON, which the exchange names as `body`. Two
writes of one path are two exchanges when their bodies differ. A write's
recording is of the http form, named by its method, its path and query
and the first twelve hex digits of the sha256 of its body as JSON.

The http form holds the status the site answered: a write's 201, and a
refusal such as a 404 or a 422 with GitHub's message, for a read and a
write alike. The body form is a 200 and nothing else.

A graphql exchange is keyed by its body: the body the host sends after
it fills the persisted operation's variables, compared as JSON:

    {"operationName": <name>, "variables": {<every variable of the route>}}

- The adapter hands the `http` import exactly
  `{"operation": <name>, "variables": {}}`; the key is never that body,
  always the host's filled one.
- `variables` holds every variable the operation's route in
  `src/routes.json` names, no more: `owner` and `name` from the
  instance, and every other from the typed arguments of the port call in
  flight, which the exchange names as `filled`.
- A variable the port call does not fill is `null`, a cursor of a first
  page among them.
- Each value is filled from the type its route names, as the host
  fills it: a JSON number for `number`, a JSON boolean for `bool`, an
  array for `list(..)`, a string for every other word. The filled value
  must then be of the JSON kind the document declares (a number for an
  `Int`, a boolean for a `Boolean`, an array for a list, a string for
  every other); a route whose type disagrees with its document fails
  the replay.
- The document's text (`query`) is the host's, sent beside the key and
  no part of it; `query_sha256` names the sha256 the text must have.

A graphql exchange also carries the rest exchange's fields (`outbound`,
`sent`, `form`), and they are the same for every graphql exchange: the
origin id `api`, `POST`, `/graphql` and no query. A reader that keys
on the rest fields alone gets one key for all of them, and would
answer every graphql request with one recording; it must not read a
graphql exchange so. No two exchanges share a key unless both are
graphql, or both writes, and their bodies differ.

## Rows for the factory's laws

A graphql exchange booked for the factory's port laws alone, from the
recordings of the seeded repository (tehas-app/tehas-plugin-github#324),
carries `"laws": "factory"`. No unit law of the component asks it, and
`every_graphql_exchange_is_asked_by_a_replayed_law` holds that so; every
other graphql exchange is asked by a unit law. The replay law replays
every exchange, marked or not, and the key is the same for both.

## Not served

`NOT_SERVED.md` names every port method, filter, ask, sample and request
the component does not serve at this release, each with its reason and
its issue, the cursor pages among them: a page past the first is never
an exchange, since the host fills no cursor. A graphql request one of
the plugin's own laws asks that no recording of the document's shape
answers is a row of its own section, named by its instance and the body
the host sends; the recorded transport answers it as the site not
reached, and fails the law on any other request no exchange holds.

## The redirects

Three downloads end at a store: the site answers their first request
with a redirect to a signed address, and the host follows that hop on
the rule of tehas-app/tehas-factory#5526.
Each chain of the `redirects` array of `exchanges.json` names the call
(`name`), the port method that makes it (`method`), and two exchange
rows: `first`, the request the component builds, whose recording is the
302 as taken, and `follow`, the store request the hop rebuilds into,
whose recording is the 200 of the stored bytes. Both rows keep the
exchange's fields whole; the chain rows stand outside the `exchanges`
list and the laws of the replay key.

The follow mirror holds the host's rule pair for pair: the hop goes to
an origin of the grant that carries no credential, over `https`, with no
user and no port; its path keeps the rules of 10.3; a `GET` route the
calling method lists fits it (literal segments equal, instance segments
the words of the instance, adapter segments of their type); and its
query stands whole on the route's listed keys or, alone on a sink route
of credential none, is carried as the store signed it: each key once, no
value with a control character, the whole at most 8 KiB, never on the
first request. The values are made up; the addresses, the paths and the
key names are the measured ones.

One chain is no download: the moved issue (`moved issue`,
tehas-app/tehas-plugin-github#354). The site answers the read of an
issue that moved to another repository with `301 Moved Permanently`
and a `location` of `/repositories/{repository_id}/issues/{issue_number}`,
as GitHub's REST description documents for "Get an issue" and its best
practices say of a redirect. Its `first` is that read, its recording the
301 as the description shapes it (GitHub's basic error, with the `url`
beside the `location`); its `follow` is the hop onto the route of the
moved issue, which every method that reads an issue lists, its
recording the issue at its new place. Both are written for the laws
from the documented shape, not taken from the site: no live moved issue
was recorded. The id, the number and the other repository are made up.
