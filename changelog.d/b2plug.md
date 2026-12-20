### Changes

- On a read-only instance `gh api` reads a project, a branch, a check or a search of any name, when the name stands in the path or is given as a field. A name with the letters "mutation" in it, as in a branch `fix-mutation`, made the guard take the read for a write, and the read was not run. A graphql query that is no mutation and has the word in its own text is not run and ends with exit 64 and a line that says why: give such a name as a field, `-F name=...`
- On a read-only instance a graphql query that is no mutation runs with `-X POST` too, which is what `gh` sends for it anyway
