#!/usr/bin/env bash
# Print the release notes of a tag from CHANGELOG.md: the text of the page
# GitHub shows for the release. The release workflow calls this for the body
# of a release, and a failure here publishes nothing. The work stands in
# tools/release_notes.py, where the types job checks it with the pinned
# strict python type checker; its header holds the contract and the exits.
set -u
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd) || exit 1
exec python3 -I "$here/tools/release_notes.py" "$@"
