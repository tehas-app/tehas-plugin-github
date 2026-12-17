#!/bin/sh
# Tests for kit/bin/gh: the gh of the plugin's container kit, which reads the
# adapter's token, asks the host for a cycle's issue writes through the pinned
# tehas-ask, and tries a rate-limited call once more. The real gh is a stub
# named by TEHAS_GH_BIN, and TEHAS_GH_RETRY_WAIT=0 keeps a case from waiting.
# The stub keeps no state but a counter file: a case writes the answer of each
# of its calls to a file of its own, and the stub runs the file of its own call
# number, which prints what the case gave and ends with that status.
#
# This file moved with the shim from the factory's test/gh_shim_test.sh, and
# carries the helpers that file read from test/lib.sh here, so it stands
# alone. It runs under any POSIX sh, from anywhere, and reads the repository
# beside it. t_run folds the stdout and the stderr of a run together from the
# command it is given, so a case cannot read the two streams of the shim apart
# from it. It runs the shim with its stdout and its stderr sent to files of
# their own, so one reading answers what gh gave and the other what the shim
# itself said, and t_run still gives the status.
# shellcheck disable=SC2016,SC2086,SC2089,SC2090,SC1007  # the case data runs
# in the stub and the read-only loops, not here, and CDPATH= guards the cd idiom

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
shim="$ROOT/kit/bin/gh"
fixture="$ROOT/tests/fixtures/tehas-ask"
# The tehas-ask the shim execs for a cycle's issue writes, pinned whole: the
# relay law runs this copy, and drift fails the file closed.
TEHAS_ASK_SHA256=fee4f520233f2e2d2f43707f35d094307c182fa815b24adf55e46994f734c3f1
token=/run/tehas/adapter/token

T=$(mktemp -d) || exit 1
export T
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/bin" "$T/calls" "$T/answers"
t_cases=0
t_fails=0
t_skips=0
t_last=''
T_ENV=''

t_case() { # <name>
  t_cases=$((t_cases + 1))
  t_last=$1
  printf '== %s\n' "$1"
}
t_fail() { # <got> <want>
  t_fails=$((t_fails + 1))
  printf 'FAIL in %s: got [%s] want [%s]\n' "$t_last" "$1" "$2"
}
t_eq() { # <got> <want>
  [ "$1" = "$2" ] || t_fail "$1" "$2"
}
t_contains() { # <hay> <needle>
  case $1 in
  *"$2"*) : ;;
  *) t_fail "$1" "*$2*" ;;
  esac
}
t_lacks() { # <hay> <needle>
  case $1 in
  *"$2"*) t_fail "$1" "not *$2*" ;;
  *) : ;;
  esac
}
t_skip() { # <reason>
  t_skips=$((t_skips + 1))
  printf 'skip in %s: %s\n' "$t_last" "$1"
}
# One run: the command, its env prefix in T_ENV, its stdout, status and the
# shim's own words kept apart.
t_run() { # <command>
  # shellcheck disable=SC2086  # T_ENV is words of env assignments, spread on purpose
  t_out=$(env $T_ENV sh -c "$1" 2>"$T/t.err")
  t_rc=$?
}
t_done() {
  printf '%s cases, %s failures, %s skips\n' "$t_cases" "$t_fails" "$t_skips"
  [ "$t_fails" = 0 ] || exit 1
}

# The answer of the nth call, as data the stub reads: what gh printed on
# stdout, what it printed on stderr, and the status it ended with. The text of
# an answer is written whole, so \n of an answer stands for the newline that
# puts a 403's rate limit on a line of its own, as GitHub does, and a $ of a
# value is left as it stands until the case that wants it filled in says so.
answer() { # <call> <out> <err> <rc>
  printf %s "$2" >"$T/answers/$1.out"
  printf %s "$3" >"$T/answers/$1.err"
  printf %s "$4" >"$T/answers/$1.rc"
}
# A case starts here: no answer of the case before, and the counter at nought.
stub_reset() {
  rm -rf "$T"/calls/* "$T/answers" "$T/n" "$T/shim.out" "$T/shim.err"
  mkdir -p "$T/answers"
  : >"$T/n"
  cat >"$T/bin/gh" <<'S'
#!/usr/bin/env bash
n=$(($(cat "$T/n") + 1)); echo "$n" >"$T/n"
for a in "$@"; do printf "%s " "$a" >>"$T/calls/gh"; done
printf "\n" >>"$T/calls/gh"
# The answer of the case: a script of its own, when it wrote one, so an answer
# may print itself with a command that fills a $ of a value in; else the plain
# out, err and status the case wrote.
if [ -f "$T/answers/$n.sh" ]; then
  . "$T/answers/$n.sh"
else
  [ -f "$T/answers/$n.out" ] && cat "$T/answers/$n.out"
  [ -f "$T/answers/$n.err" ] && cat "$T/answers/$n.err" >&2
  exit "$(cat "$T/answers/$n.rc" 2>/dev/null || echo 1)"
fi
S
  chmod +x "$T/bin/gh"
}
# How many times the stub was called: its own count, which no answer moves.
calls() { cat "$T/n" 2>/dev/null || echo 0; }
# What the stub was called with, one call per line.
seen() { cat "$T/calls/gh" 2>/dev/null || true; }
# The shim, run with its two streams sent to files of their own.
run_shim() { # <args...>
  T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0"
  t_run "$shim $* >'$T/shim.out' 2>'$T/shim.err'"
  T_ENV=''
}
retry="gh-shim: rate limited, trying once more in 0 s"

t_case "a call that succeeds is made once, and its output and status come back"
stub_reset
answer 1 "the issue" "" 0
run_shim "pr view 7"
t_eq "$t_rc" 0
t_eq "$(cat "$T/shim.out")" "the issue"
t_eq "$(cat "$T/shim.err")" ""
t_eq "$(calls)" 1

t_case "HTTP 429 then success is called twice and answers the second call"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "the issue" "" 0
run_shim "pr comment 7 --body hi"
t_eq "$t_rc" 0
t_eq "$(cat "$T/shim.out")" "the issue"
t_eq "$(cat "$T/shim.err")" "$retry"
t_eq "$(calls)" 2
# The record holds each call's words joined by a space, one call per line,
# the space of the last word kept.
t_eq "$(seen)" "$(printf 'pr comment 7 --body hi \npr comment 7 --body hi \n')"

t_case "HTTP 429 every time is called twice and answers the second call's status"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "" "HTTP 429: Too Many Requests" 1
run_shim "pr view 7"
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.out")" ""
t_eq "$(cat "$T/shim.err")" "$retry
HTTP 429: Too Many Requests"
t_eq "$(calls)" 2

t_case "a 403 whose rate limit sits on the next line is retried"
stub_reset
answer 1 "" "HTTP 403: Forbidden\nAPI rate limit exceeded for 203.0.113.5." 1
answer 2 "the issue" "" 0
run_shim "api repos/acme/widget"
t_eq "$t_rc" 0
t_contains "$(cat "$T/shim.err")" "$retry"
t_eq "$(calls)" 2

t_case "a failure that is no rate limit is made once and answered as it was"
stub_reset
answer 1 "" "HTTP 404: Not Found" 1
run_shim "pr view 7"
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.out")" ""
t_eq "$(cat "$T/shim.err")" "HTTP 404: Not Found"
t_eq "$(calls)" 1

t_case "the words of the rate limit are read across lines and in any case"
stub_reset
answer 1 "" "HTTP 429 RATE limit\nexceeded" 1
answer 2 "the issue" "" 0
run_shim "pr view 7"
t_eq "$t_rc" 0
t_eq "$(calls)" 2

t_case "a call that reads standard input is not retried"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "the issue" "" 0
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0"
t_run "printf hi | $shim pr comment 7 --body-file - >'$T/shim.out' 2>'$T/shim.err'"
T_ENV=''
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.out")" ""
t_eq "$(cat "$T/shim.err")" "HTTP 429: Too Many Requests"
t_eq "$(calls)" 1
t_lacks "$(cat "$T/shim.err")" "trying once more"

t_case "a call whose argument ends in =- is not retried"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "the issue" "" 0
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0"
t_run "printf hi | $shim pr comment 7 --body-file=- >'$T/shim.out' 2>'$T/shim.err'"
T_ENV=''
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.out")" ""
t_eq "$(cat "$T/shim.err")" "HTTP 429: Too Many Requests"
t_eq "$(calls)" 1
t_lacks "$(cat "$T/shim.err")" "trying once more"

t_case "an argument ending in =- that is no stdin read is still retried"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "the issue" "" 0
run_shim "pr comment 7 --body=hi"
t_eq "$t_rc" 0
t_eq "$(cat "$T/shim.out")" "the issue"
t_eq "$(cat "$T/shim.err")" "$retry"
t_eq "$(calls)" 2

t_case "an argument ending in @- is not retried"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "the issue" "" 0
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0"
t_run "printf hi | $shim api repos/acme/widget/issues/7/comments -F body=@- >'$T/shim.out' 2>'$T/shim.err'"
T_ENV=''
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.out")" ""
t_eq "$(cat "$T/shim.err")" "HTTP 429: Too Many Requests"
t_eq "$(calls)" 1
t_lacks "$(cat "$T/shim.err")" "trying once more"

# In a TMPDIR of the case's own: the $T/tmp that t_run gives holds what the
# file's other runs left there.
t_case "the shim leaves no temporary file of its own"
stub_reset
answer 1 "" "HTTP 429: Too Many Requests" 1
answer 2 "the issue" "" 0
mkdir -p "$T/shim-tmp"
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0 TMPDIR=$T/shim-tmp"
t_run "$shim pr view 7 >/dev/null 2>&1; echo rc=\$?"
T_ENV=''
t_eq "$t_out" "rc=0"
t_eq "$(calls)" 2
t_eq "$(ls -A "$T/shim-tmp")" ""

t_case "gh is called with the token the container holds"
if [ ! -r "$token" ]; then
  t_skip "no token readable at $token: the container's case cannot be made here"
else
  stub_reset
  # The one answer whose text is named as a $ of a value rather than written
  # out: the printf of the stub fills it in, so gh is seen with the token of
  # the container, which is what a real gh holds.
  printf '%s\n' 'printf %s "token=[$GH_TOKEN]"' >"$T/answers/1.sh"
  printf '%s\n' 'printf %s "" >&2' >>"$T/answers/1.sh"
  printf '%s\n' 'exit 0' >>"$T/answers/1.sh"
  run_shim "pr view 7"
  t_eq "$(cat "$T/shim.out")" "token=[$(cat "$token")]"
fi

t_case "gh's own status comes back from a call that is not a rate limit"
stub_reset
answer 1 "" "a refusal" 7
run_shim "pr view 7"
t_eq "$t_rc" 7

t_case "shellcheck -s sh reads the shim"
# The repository's gate lints its shell with shellcheck -x, which takes the
# shell from the shebang. Here the shell is named by hand: the shim is written
# in sh, and a bash-only construct is what -s sh says something about.
t_run "shellcheck -s sh '$shim'"
t_eq "$t_rc" 0
t_eq "$t_out" ""

# A read-only instance (#608): the shim of a container given TEHAS_READ_ONLY=1.
ro_shim() { # <args...>
  T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0 TEHAS_READ_ONLY=1 PI_ENSEMBLE_WORKSPACE_ROOT=$T/ws"
  t_run "$shim $* >'$T/shim.out' 2>'$T/shim.err'"
  T_ENV=''
}
# The hold of a refused call: the words go to the shim, no call reaches the
# recording fake, and the caller is answered 0 with the words it would have been.
refused() { # <words...>
  stub_reset
  ro_shim "$@"
  t_eq "$t_rc" 0
  t_eq "$(seen)" ""
  t_eq "$(cat "$T/shim.err")" "read-only: would gh $1 $2"
}

t_case "read-only: the reads a cycle makes still reach gh"
for call in "issue view 7 --json body" "pr list --head feature/issue-7" "pr view 12" "api repos/acme/widget/issues/7/comments" \
  "api -X GET repos/acme/widget/pulls -f state=open" "api graphql -f query='query { viewer { login } }'" "auth git-credential" \
  "repo clone acme/widget" "auth setup-git"; do
  stub_reset
  answer 1 "the answer" "" 0
  ro_shim "$call"
  t_eq "$t_rc" 0
  t_eq "$(cat "$T/shim.out")" "the answer"
  t_eq "$(calls)" 1
done

t_case "read-only: a call that may write is not run, and the shim says what it would have done"
for call in "issue comment 7 --body hi" "issue edit 7 --add-label x" "pr create --title t --body b" "pr merge 12" "label create x" \
  "api -X POST repos/acme/widget/issues/7/labels" "api repos/acme/widget/issues/7/comments -f body=hi" \
  "api --method=PATCH repos/acme/widget/issues/7" "api graphql -f query='mutation { addComment }'" "release upload v1 a.tgz" "repo edit"; do
  stub_reset
  ro_shim "$call"
  t_eq "$t_rc" 0
  t_eq "$(seen)" ""
  t_eq "$(cat "$T/shim.out")" ""
  set -- $call
  t_eq "$(cat "$T/shim.err")" "read-only: would gh $1 $2"
done

t_case "read-only: a write that reads standard input is refused before it reads it"
stub_reset
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_READ_ONLY=1"
t_run "printf hi | $shim issue comment 7 --body-file - 2>'$T/shim.err'"
T_ENV=''
t_eq "$t_rc" 0
t_eq "$(seen)" ""
t_eq "$(cat "$T/shim.err")" "read-only: would gh issue comment"

t_case "read-only: a refused pr create leaves the pull request's text in the workspace's git directory"
stub_reset
rm -rf "$T/ws"
git init -q "$T/ws"
printf 'The body.\nTwo lines.\n' >"$T/body.md"
ro_shim "pr create --title 'Fix the thing' --head feature/issue-7 --body-file '$T/body.md'"
t_eq "$t_rc" 0
t_eq "$(seen)" ""
t_eq "$(cat "$T/ws/.git/tehas-read-only-pr.md")" "# Fix the thing

Branch: feature/issue-7

The body.
Two lines."
t_eq "$(git -C "$T/ws" status --porcelain)" ""

# A field or a method written joined to its flag is still a field or a method:
# each case below runs the shim under the read-only environment against a fake
# gh that records its calls, and a refused call must leave the record empty.
t_case "read-only: an api ask with a field joined to --field= is refused"
refused api --field=body=hi repos/acme/widget/issues

t_case "read-only: an api ask with a field joined to --raw-field= is refused"
refused api --raw-field=body=hi repos/acme/widget/issues

t_case "read-only: an api ask with an input joined to --input= is refused"
printf 'body=hi\n' >"$T/parts.json"
refused api --input=@"$T"/parts.json repos/acme/widget/issues

t_case "read-only: an api ask with a field joined to -f is refused"
refused api -fbody=hi repos/acme/widget/issues

t_case "read-only: an api ask with a field joined to -F is refused"
refused api -Fkey=value repos/acme/widget/issues

t_case "read-only: an api ask with a field joined to -f inside a short cluster is refused"
refused api -ifbody=hi repos/acme/widget/issues

t_case "read-only: an api ask with a field joined to -F inside a short cluster is refused"
refused api -iFkey=value repos/acme/widget/issues

t_case "read-only: an api ask with a method joined inside a short cluster is refused"
refused api -iXPOST repos/acme/widget/issues

# The method of a word stands at its flag position and nowhere else, and a GET
# beside a graphql ask or a mutation word is held back as a write.

t_case "read-only: an api ask with a cluster of a field flag and X gives no method to the next word"
refused api -fX GET repos/acme/widget/issues

t_case "read-only: an api ask whose field value ends in X gives no method to the next word"
refused api -Fname=X GET repos/acme/widget/issues

t_case "read-only: an api ask with a field first in a cluster ending in X gives no method to the next word"
refused api -fiX GET repos/acme/widget/issues

t_case "read-only: a graphql ask carries a mutation beside a plain GET"
refused api graphql -X GET -f a mutation query

t_case "read-only: an api ask with a method joined after a field flag is still a field"
refused api -fX=GET repos/acme/widget/issues

t_case "read-only: an api ask whose field value holds an X is no method word"
refused api -Fbody=XGET repos/acme/widget/issues

t_case "read-only: an api ask with a long field whose value holds an X is no method word"
refused api --field=aX=GET repos/acme/widget/issues

t_case "read-only: an api ask whose input name holds an X is no method word"
refused api --input=bodyXGET repos/acme/widget/issues
refused api --input=@bodyXGET repos/acme/widget/issues

t_case "read-only: a graphql ask carries a mutation beside a joined GET"
refused api graphql -XGET -f 'query=mutation{x}'

# A long flag the rule cannot read is invisible to it: a call that carries one
# decides as if the flag were absent and is answered. It must be held back as a
# write. The read safe list of long words a read may carry is the host rule's
# list: six words, three of them taking any attached value and three taking a
# boolean. A header word reaches no call site of the api command, so it stays
# unknown, so a write.

t_case "read-only: a long flag the rule cannot read is held back as a write"
refused api --frobnicate=x repos/acme/widget/issues
refused api --frobnicate repos/acme/widget/issues
refused api --meth=POST repos/acme/widget/issues
refused api --inp=file repos/acme/widget/issues
refused api --raw-fi=field=a repos/acme/widget/issues

t_case "read-only: the long flags a read may carry keep answering"
for call in "api --jq repos/acme/widget/issues" "api --template repos/acme/widget/issues" \
  "api --cache repos/acme/widget/issues" "api --paginate repos/acme/widget/issues" \
  "api --include repos/acme/widget/issues" "api --silent repos/acme/widget/issues" \
  "api --jq .id repos/acme/widget/issues" "api --cache 30 repos/acme/widget/issues" \
  "api --jq=.id repos/acme/widget/issues" "api --template=t repos/acme/widget/issues" \
  "api --cache=@30 repos/acme/widget/issues" "api -i repos/acme/widget/issues" \
  "api --paginate -X GET repos/acme/widget/issues"; do
  stub_reset
  answer 1 "the answer" "" 0
  ro_shim "$call"
  t_eq "$t_rc" 0
  t_eq "$(cat "$T/shim.out")" "the answer"
  t_eq "$(calls)" 1
done
for flag in --paginate --include --silent; do
  for word in 1 0 t f T F true false TRUE FALSE True False; do
    stub_reset
    answer 1 "the answer" "" 0
    ro_shim "api $flag=$word repos/acme/widget/issues"
    t_eq "$t_rc" 0
    t_eq "$(cat "$T/shim.out")" "the answer"
    t_eq "$(calls)" 1
  done
done

t_case "read-only: a boolean flag with a word no boolean parser takes is held back as a write"
refused api --paginate=@- repos/acme/widget/issues
refused api --include=x repos/acme/widget/issues
refused api --silent=yes repos/acme/widget/issues

t_case "read-only: a value flag with any value attached still reads"
for call in "api --jq=@-.id repos/acme/widget/issues" "api --cache=@30 repos/acme/widget/issues"; do
  stub_reset
  answer 1 "the answer" "" 0
  ro_shim "$call"
  t_eq "$t_rc" 0
  t_eq "$(cat "$T/shim.out")" "the answer"
  t_eq "$(calls)" 1
done

t_case "read-only: a header word beside a plain endpoint read is held back as a write"
refused api -H Accept:x repos/acme/widget/issues
refused api --header=Accept:x repos/acme/widget/issues

t_case "read-only: a field cluster beside a new read flag is still a write"
refused api --paginate -f body=hi repos/acme/widget/issues

t_case "read-only: a graphql word a flag carries as its value says nothing of its own"
# The word after a flag that takes its value from the next word is that
# flag's value: a filter, a template or an age asked for the word graphql
# is a shaped read, not a graphql ask. It wakes no graphql rule, and the
# field and method words around it decide the call.
refused api --jq graphql -f body=x repos/acme/widget/issues
refused api --template graphql -f body=x repos/acme/widget/issues
refused api --cache graphql -f body=x repos/acme/widget/issues
refused api -q graphql -f body=x repos/acme/widget/issues
refused api -t graphql -f body=x repos/acme/widget/issues
refused api -iq graphql -f body=x repos/acme/widget/issues
refused api --jq graphql --method POST repos/acme/widget/issues

t_case "read-only: a graphql word that is a flag's value keeps the read a read"
for call in "api --jq graphql repos/acme/widget/issues" "api --template graphql repos/acme/widget/issues" \
  "api --cache graphql repos/acme/widget/issues" "api -q graphql repos/acme/widget/issues" \
  "api --jq graphql -X GET repos/acme/widget/issues" "api -q graphql -X GET repos/acme/widget/issues"; do
  stub_reset
  answer 1 "the answer" "" 0
  ro_shim "$call"
  t_eq "$t_rc" 0
  t_eq "$(cat "$T/shim.out")" "the answer"
  t_eq "$(calls)" 1
done

t_case "read-only: a graphql query from a file or standard input is a write"
# The query text decides a graphql ask only where the check can read it. An
# input flag, or a field carrying the at-file form or a bare dash, carries
# the query where the check cannot see it, so such an ask is held back as
# the write it may be; a GET does not speak for a query the check cannot
# read, and a plain query beside an input flag does not make the file speak.
refused api graphql --input q.json
refused api graphql --input=q.json
refused api graphql --input -
refused api graphql -f query=@evil.graphql
refused api graphql -F query=@evil.graphql
refused api graphql --field query=@evil.graphql
refused api graphql --field=query=@evil.graphql
refused api graphql --raw-field query=@-
refused api graphql -f query=-
refused api graphql -if query=@evil.graphql
refused api graphql --input q.json -f 'query=query { viewer { login } }'
refused api graphql -f query=@evil.graphql -X GET repos/acme/widget
# The variable flag carries no query: what stands after it names a variable,
# so the ask holds no document the check can read and stays a write.
refused api graphql -F 'query=query { viewer { login } }'
refused api graphql -Fquery='query=query { viewer { login } }'
# The last assignment is what gh sends: a query the check can read that a
# later assignment takes the at sign or the bare dash in is a write, in
# every form a field arrives, the variable flag included.
refused api graphql -f 'query=query { viewer { login } }' -f query=@evil.graphql
refused api graphql -f 'query=query { viewer { login } }' -f query=-
refused api graphql -f 'query=query { viewer { login } }' --field=query=@evil.graphql
refused api graphql -f 'query=query { viewer { login } }' -F query=@evil.graphql
refused api graphql -f 'query=query { viewer { login } }' -Fquery=@evil.graphql
# A long word the check cannot read blocks the read grant as well: no call
# carries a word the check cannot account for, GET or graphql.
refused api -X GET repos/acme/widget --hostname=evil.example
refused api graphql -f 'query=query { viewer { login } }' --fi=query=@evil.graphql

t_case "read-only: a graphql query given plain still answers as a read"
for call in "api graphql -f query=query { viewer { login } }" \
  "api graphql --field query=query { viewer { login } }" \
  "api graphql --raw-field=query=query { viewer { login } }" \
  "api graphql -f query=query { viewer { login } } --paginate" \
  "api graphql -f query=@evil.graphql -f query=query { viewer { login } }"; do
  stub_reset
  answer 1 "the answer" "" 0
  ro_shim "$call"
  t_eq "$t_rc" 0
  t_eq "$(cat "$T/shim.out")" "the answer"
  t_eq "$(calls)" 1
done

t_case "without read-only a write goes to gh as before"
stub_reset
answer 1 "done" "" 0
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_READ_ONLY=0 TEHAS_RELAY_DIR=$T/no-relay"
t_run "$shim issue comment 7 --body hi"
T_ENV=''
t_eq "$(calls)" 1

# The relay (kit/bin/gh and the pinned tehas-ask): a cycle's issue writes go
# through the host. The shim reads the gh arguments and execs tehas-ask, the
# neutral client, which leaves the request as one named file per field in the
# relay directory, ready made last. A fake host in the background answers the
# first request it finds, as the host's relay does: every field it was asked
# with goes to a file of its own under $T, and its answer is "posted" with the
# status given. Before these cases the fixture joins the PATH, so the shim
# execs the copy the pin holds.

t_case "the tehas-ask on the path is the pinned bytes"
cp -- "$fixture" "$T/bin/tehas-ask"
chmod 755 "$T/bin/tehas-ask"
t_got=$(sha256sum "$T/bin/tehas-ask")
if [ "${t_got%% *}" != "$TEHAS_ASK_SHA256" ]; then
  printf 'FAIL in %s: the tehas-ask fixture drifted: %s\n' "$t_last" "$t_got" >&2
  printf 'the relay cases cannot run against bytes that are not the pinned ones\n' >&2
  exit 1
fi
PATH="$T/bin:$PATH"

relay=$T/relay
fake_host() { # <rc>
  (
    n=0
    while [ "$n" -lt 100 ]; do
      for r in "$relay"/req.*/ready; do
        [ -e "$r" ] || continue
        d=${r%/ready}
        pid=${d##*/req.}
        for f in op no title body project; do
          if [ -f "$d/$f" ]; then cp -- "$d/$f" "$T/asked.$f"; fi
        done
        rm -rf "$d"
        mkdir "$relay/res.$pid"
        echo posted >"$relay/res.$pid/out"
        echo said >"$relay/res.$pid/err"
        echo "$1" >"$relay/res.$pid/rc"
        : >"$relay/res.$pid/done"
        exit 0
      done
      n=$((n + 1))
      sleep 0.1
    done
  ) &
}
relay_reset() {
  stub_reset
  rm -rf "$relay" "$T"/asked.*
  mkdir -p "$relay"
}
relay_shim() { # <args...>
  T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_GH_RETRY_WAIT=0 TEHAS_RELAY_DIR=$relay TEHAS_RELAY_WAIT=${wait:-5}"
  t_run "$shim $* >'$T/shim.out' 2>'$T/shim.err'"
  T_ENV=''
}

t_case "relay: an issue comment goes to the host, which answers for gh"
relay_reset
fake_host 0
relay_shim "issue comment 3 --body hi"
wait
t_eq "$t_rc" 0
t_eq "$(cat "$T/shim.out")" "posted"
t_eq "$(cat "$T/shim.err")" "said"
t_eq "$(cat "$T/asked.op")" "comment"
t_eq "$(cat "$T/asked.no")" "3"
t_eq "$(cat "$T/asked.body")" "hi"
t_eq "$([ -e "$T/asked.title" ] && echo yes || echo no)" "no"
t_eq "$([ -e "$T/asked.project" ] && echo yes || echo no)" "no"
t_eq "$(seen)" ""
t_eq "$(ls -A "$relay")" ""

t_case "relay: the host's status comes back"
relay_reset
fake_host 1
relay_shim "issue edit 3 --title T"
wait
t_eq "$t_rc" 1
t_eq "$(cat "$T/asked.op")" "edit"
t_eq "$(cat "$T/asked.no")" "3"
t_eq "$(cat "$T/asked.title")" "T"
t_eq "$(seen)" ""

t_case "relay: a body file, a title and a project reach the host as named fields"
relay_reset
printf 'The body.\nTwo lines.\n' >"$T/body.md"
fake_host 0
relay_shim "issue create --title T --body-file '$T/body.md' --repo acme/widget"
wait
t_eq "$t_rc" 0
t_eq "$(cat "$T/asked.op")" "open"
t_eq "$(cat "$T/asked.title")" "T"
t_eq "$(cat "$T/asked.body")" "The body.
Two lines."
t_eq "$(cat "$T/asked.project")" "acme/widget"
t_eq "$([ -e "$T/asked.no" ] && echo yes || echo no)" "no"
t_eq "$(seen)" ""

t_case "relay: a call whose body arrives on standard input is not relayed but goes to gh"
relay_reset
answer 1 "done" "" 0
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_RELAY_DIR=$relay TEHAS_RELAY_WAIT=5"
t_run "printf 'from stdin' | $shim issue comment 3 --body-file - >'$T/shim.out' 2>'$T/shim.err'"
T_ENV=''
t_eq "$t_rc" 0
t_eq "$(cat "$T/shim.out")" "done"
t_eq "$(calls)" 1
t_eq "$(ls -A "$relay")" ""

t_case "relay: an argument with spaces and an empty one reach the host whole"
relay_reset
fake_host 0
relay_shim "issue edit 3 --title 'a  b' --body ''"
wait
t_eq "$t_rc" 0
t_eq "$(cat "$T/asked.title")" "a  b"
t_eq "$([ -f "$T/asked.body" ] && echo yes || echo no)" "yes"
t_eq "$(cat "$T/asked.body")" ""

t_case "relay: issue view is not relayed"
relay_reset
answer 1 "the issue" "" 0
relay_shim "issue view 3"
t_eq "$t_rc" 0
t_eq "$(cat "$T/shim.out")" "the issue"
t_eq "$(calls)" 1
t_eq "$(ls -A "$relay")" ""

t_case "relay: a flag off the four is refused naming it and what a write takes"
relay_reset
relay_shim "issue edit 3 --add-label tehas:ready"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "gh-shim: --add-label"
t_contains "$(cat "$T/shim.err")" "an issue write of a cycle takes a title, a body and an issue number only"
t_eq "$(seen)" ""
t_eq "$(ls -A "$relay")" ""

t_case "relay: a flag twice, a flag without its value and a bad number are refused naming them"
relay_reset
relay_shim "issue create --title a --title b --body x"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "--title"
relay_shim "issue edit 3 --title"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "--title needs a value"
relay_shim "issue create 7 --title a --body b"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "create takes no issue number"
relay_shim "issue comment x --body hi"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "an issue number is 1 to 20 ASCII digits"
relay_shim "issue comment 999999999999999999999 --body hi"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "an issue number is 1 to 20 ASCII digits"
relay_shim "issue edit --title x"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "needs the issue number"
relay_shim "issue comment 3 --body hi --body-file f.md"
t_eq "$t_rc" 64
t_contains "$(cat "$T/shim.err")" "body is given once"
t_eq "$(seen)" ""
t_eq "$(ls -A "$relay")" ""

t_case "relay: no answer within TEHAS_RELAY_WAIT is exit 1 with the reason"
relay_reset
wait=1 relay_shim "issue comment 3 --body hi"
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.err")" "tehas-ask: the host did not answer the relay"
t_eq "$(seen)" ""
t_eq "$(ls -A "$relay")" ""

t_case "relay: an answer left by an earlier process of the same id is not taken"
relay_reset
# exec keeps the process id, so the shim and its tehas-ask are $$ of the
# shell that made the answer.
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_RELAY_DIR=$relay TEHAS_RELAY_WAIT=1"
t_run "sh -c 'mkdir \"\$1/res.\$\$\" && echo 0 >\"\$1/res.\$\$/rc\" && : >\"\$1/res.\$\$/done\" && exec \"\$2\" issue comment 3 --body hi' sh '$relay' '$shim' 2>'$T/shim.err'"
T_ENV=''
t_eq "$t_rc" 1
t_eq "$(cat "$T/shim.err")" "tehas-ask: the host did not answer the relay"

t_case "relay: without the relay directory an issue write goes to gh"
stub_reset
answer 1 "done" "" 0
T_ENV="TEHAS_GH_BIN=$T/bin/gh TEHAS_RELAY_DIR=$T/no-relay"
t_run "$shim issue comment 7 --body hi"
T_ENV=''
t_eq "$(calls)" 1
t_eq "$t_out" "done"

t_done
