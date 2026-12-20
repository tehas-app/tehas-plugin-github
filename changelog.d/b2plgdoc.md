### Changes

- The setup guide of the GitHub App names the settings, the files and the commands as tehas 2.2 has them: `TEHAS_ADAPTER_APP_ID`, `adapter-app.pem` and `tehas adapter check`. A host of 2.1 may keep its older names until 2.3, and the guide lists them

### Known issues

- The whole history of one issue, asked by itself, is refused as cut when it has more than 100 events. The newest events of it are read, and so is the open work of the board (tehas-app/tehas-plugin-github#301).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000 (tehas-app/tehas-plugin-github#316).
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#312).
- One odd entry can make a whole list unreadable: an issue closed by a project board, an App installation of an enterprise, a check whose App no longer exists. A comment last edited by a deleted account is read, but the list of who edited the comments of that issue is not (tehas-app/tehas-plugin-github#314).
- When a wait is added or taken away, what the issue waits for already is read to the first 30. The list of the projects an App is installed for is read to the first 30 too (tehas-app/tehas-plugin-github#314).
- A search for the issues of a milestone asks with the number of the milestone, and GitHub's search takes its title, so it can miss them (tehas-app/tehas-plugin-github#314).
- An issue that was moved to another project, and a request that GitHub refuses for its content, are told as an answer that cannot be read (tehas-app/tehas-plugin-github#314).
- A sub-issue, or an issue that another one waits for, that lies in another repository is compared by its number alone, so it can be taken for the issue of the same number in this one (tehas-app/tehas-plugin-github#314).
- A label that was archived counts as one that can be used (tehas-app/tehas-plugin-github#314).
- An account name with an underscore, as a company's managed accounts have, is refused (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- The pull request of a cycle is still opened by `gh` in its container, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5181).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
