# tests/routes_schema/

A byte copy of the host's route table schema,
`api/adapter-routes.schema.json` from tehas-factory, taken whole: the
host's file as it stands, with no words of our own ahead of it, taken
for tehas-app/tehas-plugin-github#230 by the words-rows work,
tehas-app/tehas-factory#5432, and taken again for
tehas-app/tehas-plugin-github#97 when the host's words for a variable's
type no longer named `id`. `tests/test_methods.py` reads
`src/routes.json` against the copy, so the table and its `methods` map
are held to the host's own words here, not first at the host's
vetting. The manifest's `adapter.reach` says which routes may stand at
all, and `tests/test_methods.py` reads the table's paths against it.

The test pins the copy's sha256. Do not edit the copy. To take a newer
one, copy the host's file again from tehas-factory, move the pin in
`tests/test_methods.py`, and name the issue that changed it.
