### Changes

- On a read-only instance `gh api` reads a project, a branch, a check or a search of any name. A name with the letters "mutation" in it, as in a branch `fix-mutation`, made the guard take the read for a write, and the read was not run
