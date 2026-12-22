### Changes

- A check suite whose GitHub App no longer exists (GitHub answers `"app": null`) no longer makes a branch's checks unreadable. Its runs are kept, apart from the runs of every App that still stands, and the other suites, runs and statuses of the branch are read as before (tehas-app/tehas-plugin-github#314).
