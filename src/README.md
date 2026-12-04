# src/

The adapter's source, the code people read. It is empty until the
GitHub adapter moves here from tehas-factory's `console/github` in one
step (tehas-factory#3326): a pure core, and one shell module that makes
the `http.request` calls, built as one WebAssembly component against the
`tehas:adapter` world. Its build recipe and the toolchain pin come with
it, so the component rebuilds from this folder to the same bytes.

`dist/` holds what the host vets and runs, built from here and committed.
It arrives with the code.
