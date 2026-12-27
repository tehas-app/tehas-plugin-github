# schema/

A byte copy of tehas's manifest schema, `api/plugin-manifest.schema.json`
from tehas-factory, as it landed with its pull request
tehas-app/tehas-factory#5419 and refreshed for this plugin's issue
tehas-app/tehas-plugin-github#131, and again for
tehas-app/tehas-plugin-github#295 when the contract's list of variable
kinds gained the file name, for tehas-app/tehas-factory#5239 when a
token's shape gained the mark of a person, for
tehas-app/tehas-plugin-github#312 when the kinds of a row gained the
commit, for tehas-app/tehas-plugin-github#371 when the grants of a
row gained `cycle-lend`, for tehas-app/tehas-factory#5841 when its
descriptions named the manifest reader's new place, and for
tehas-app/tehas-factory#5844 when an adapter's part gained
`settle_seconds`. The manifest test
(`tests/test_manifest.py`) reads the manifest against it, as coding
standard std4 R14 asks of a plugin's own tests.

`factory.sha256` records the file's sha256, and the test checks it. Do
not edit the copy. To take a newer one, copy the file again from
tehas-factory, run `(cd schema && sha256sum plugin-manifest.schema.json >
factory.sha256)`, and name the issue that changed it here.

This folder goes once `tehas plugin check` (tehas-factory#3301) reads the
manifest in the `plugin` job.
