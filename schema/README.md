# schema/

A byte copy of tehas's manifest schema, `api/plugin-manifest.schema.json`
from tehas-factory at the interface pass A revision `608934e48f5c04c567750baf2e4bfd227f2c2f97`. The
manifest test (`tests/test_manifest.py`) reads the manifest against it,
as coding standard std4 R14 asks of a plugin's own tests.

`factory.sha256` records the file's sha256, and the test checks it. Do
not edit the copy. To take a newer one, copy the file again from
tehas-factory, run `(cd schema && sha256sum plugin-manifest.schema.json >
factory.sha256)`, and name the issue that changed it here.

This folder goes once `tehas plugin check` (tehas-factory#3301) reads the
manifest in the `plugin` job.
