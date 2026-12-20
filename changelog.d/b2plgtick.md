### Changes

- `tickets.delta` gives each issue its sub-issues, with their titles and links. There, and in `tickets.recent` and `tickets.search`, a parent in the same repository is named as one of this project; before, it was named as one of another project. The other reads that give sub-issues give their titles and links too
- The whole history of an issue and the whole activity of a pull request are read past 100 events, page by page, up to the number asked for. Before, such a read was refused as cut. More events than asked for, or more than one call can read, are still refused as cut
- A search takes titles with accented letters, apostrophes and square or curly brackets, and a title too long for GitHub's search is looked for by its first words. Both were refused before. Round brackets were taken before and still are. A search by fewer words can find more than the one title
- `tickets.list` reads up to 5000 issues where it filters by any of several labels; it stopped at 1000
- `tickets.recent` with many labels works in a repository with a long name. It asks GitHub in several searches and answers with one list
- A delta of pull requests or of issues never says that more waits when it holds nothing
- `tickets.marks` says when each label was made
- When GitHub asks for a pause while calls are left, the limit will end with that pause and not with the hour's budget, but only once a tehas-factory passes the plugin the `date` of an answer. No released tehas-factory does: they pass the `retry-after` but neither the `date` nor GitHub's rate headers, so for now such a limit is read as a server error that passes
