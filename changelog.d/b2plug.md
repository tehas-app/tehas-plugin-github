### Changes

- On a read-only instance `gh api` reads a project, a branch, a check or a search of any name, when the name stands in the path or is given as a field. A name with the letters "mutation" in it, as in a branch `fix-mutation`, made the guard take the read for a write, and the read was not run. A graphql query that is no mutation and has the word in its own text is not run and ends with exit 64 and a line that says why: give such a name as a field, `-F name=...`. So do a graphql query sent with `-X GET`, the bare word `mutation` as the whole endpoint, and, when `operationName` is given, a document that holds a mutation and does not begin with it
- On a read-only instance a graphql query that is no mutation runs with `-X POST` too, which is what `gh` sends for it anyway
