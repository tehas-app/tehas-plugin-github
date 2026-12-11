# tests/routes_schema/

A byte copy of the host's route table schema,
`api/adapter-routes.schema.json` from tehas-factory, as
tehas-factory#4432 left it. `tests/test_methods.py` reads
`src/routes.json` against it, so the table and its `methods` map are
held to the host's own words here, not first at the host's vetting.

The test pins the copy's sha256. Do not edit the copy. To take a newer
one, copy the file again from tehas-factory, move the pin in
`tests/test_methods.py`, and name the issue that changed it.
