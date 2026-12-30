#!/bin/sh
# Tests of the base that the `masz` step of the service pipeline gives to `masz check`: the script of the step is taken
# from the template as it is and run on small real repositories, with `uvx` replaced by a stub that records the base.
set -eu
root=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

awk '/^  - name: masz$/ { step = 1; next }
     step && /^  (- name:|#)/ { exit }
     step && /^      - \|$/ { script = 1; next }
     script { sub(/^        /, ""); print }' "$root/rust-service/.woodpecker/ci.yaml" >"$tmp/step.sh"
grep -q 'masz check --base' "$tmp/step.sh" || { echo "FAIL: the script of the masz step was not found" >&2; exit 1; }

mkdir "$tmp/bin"
cat >"$tmp/bin/uvx" <<'STUB'
#!/bin/sh
while [ $# -gt 0 ]; do
    [ "$1" = --base ] && { echo "$2" >"$MASZ_BASE_FILE"; exit 0; }
    shift
done
exit 1
STUB
chmod +x "$tmp/bin/uvx"

export PATH="$tmp/bin:$PATH" MASZ_BASE_FILE="$tmp/base" GIT_CONFIG_GLOBAL="$tmp/gitconfig" GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@invalid GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@invalid

commit() { # <repository> <file>; prints the new commit
    echo "$2" >"$1/$2"
    git -C "$1" add -- "$2"
    git -C "$1" commit -qm "$2"
    git -C "$1" rev-parse HEAD
}

new_repo() { # <repository>
    git init -q -b main "$1"
    mkdir "$1/.masz"
    printf '[maszynownia]\ntag = "v0.0.0"\n' >"$1/.masz/wersje.toml"
    git -C "$1" add .masz
}

run_step() { # <repository> <event> <CI_PREV_COMMIT_SHA>; runs the script of the step in the repository
    rm -f "$MASZ_BASE_FILE"
    (cd "$1" && CI_PIPELINE_EVENT=$2 CI_PREV_COMMIT_SHA=$3 CI_COMMIT_TARGET_BRANCH=main sh "$tmp/step.sh") >"$tmp/out" 2>&1
}

expect() { # <case> <repository> <event> <CI_PREV_COMMIT_SHA> <expected base>
    run_step "$2" "$3" "$4" || { echo "FAIL: $1: the step failed" >&2; cat "$tmp/out" >&2; exit 1; }
    got=$(cat "$MASZ_BASE_FILE")
    [ "$got" = "$5" ] || { echo "FAIL: $1: base $got, expected $5" >&2; cat "$tmp/out" >&2; exit 1; }
    echo "ok: $1"
}

# a merged PR: main A - M, branch A - B1 - B2
r="$tmp/merge"
new_repo "$r"
a=$(commit "$r" a)
git -C "$r" checkout -qb feature
commit "$r" b1 >/dev/null
b2=$(commit "$r" b2)
git -C "$r" checkout -q main
git -C "$r" merge -q --no-ff -m merge feature
m=$(git -C "$r" rev-parse HEAD)
expect "merged PR, previous pipeline was the PR head" "$r" push "$b2" "$a"
expect "merged PR, previous pipeline was main" "$r" push "$a" "$a"
expect "merged PR, no previous pipeline" "$r" push "" "$a"
expect "merged PR, unknown previous commit" "$r" push 0000000000000000000000000000000000000000 "$a"
expect "manual run of a merge commit" "$r" manual "$m" "$a"
commit "$r" n >/dev/null
expect "commit after the merge, previous pipeline was the head of the merged PR" "$r" push "$b2" "$m"
expect "commit after the merge, previous pipeline was main before it" "$r" push "$a" "$a"

# commits without a merge: A - C - D
r="$tmp/linear"
new_repo "$r"
a=$(commit "$r" a)
expect "first commit of the repository" "$r" push "" "$a"
expect "manual run of the first commit" "$r" manual "$a" "$a"
git init -q -b main "$tmp/message"
mkdir "$tmp/message/.masz"
cp "$r/.masz/wersje.toml" "$tmp/message/.masz/"
git -C "$tmp/message" add .masz
git -C "$tmp/message" commit -qm first -m "parent $a"
expect "first commit with a line 'parent' in its message" "$tmp/message" push "" "$(git -C "$tmp/message" rev-parse HEAD)"
c=$(commit "$r" c)
expect "one commit" "$r" push "$a" "$a"
d=$(commit "$r" d)
expect "several commits at once, previous pipeline was main" "$r" push "$a" "$a"
expect "several commits at once, previous commit unknown" "$r" push "" "$c"
expect "manual run, previous pipeline was this commit" "$r" manual "$d" "$c"

# a pull request: the merge base with the target branch
git clone -q "file://$tmp/linear" "$tmp/pr"
git -C "$tmp/pr" checkout -qb feature
commit "$tmp/pr" p >/dev/null
expect "pull request" "$tmp/pr" pull_request "" "$d"
git -C "$tmp/pr" checkout -q --orphan unrelated
git -C "$tmp/pr" commit -qm unrelated
if run_step "$tmp/pr" pull_request ""; then echo "FAIL: pull request without a common base: the step passed" >&2; exit 1; fi
[ ! -e "$MASZ_BASE_FILE" ] || { echo "FAIL: pull request without a common base: masz check ran" >&2; exit 1; }
echo "ok: pull request without a common base is red"

# shallow clones: without the parent the step is red, never the tree against itself
git clone -q --depth 1 "file://$tmp/linear" "$tmp/shallow1"
for event in push manual; do
    if run_step "$tmp/shallow1" "$event" "$c"; then echo "FAIL: shallow clone ($event): the step passed" >&2; exit 1; fi
    [ ! -e "$MASZ_BASE_FILE" ] || { echo "FAIL: shallow clone ($event): masz check ran" >&2; exit 1; }
    grep -q 'not in the clone' "$tmp/out" || { echo "FAIL: shallow clone ($event): failed for another reason" >&2; cat "$tmp/out" >&2; exit 1; }
    echo "ok: shallow clone without the parent ($event) is red"
done
git clone -q --depth 2 "file://$tmp/linear" "$tmp/shallow2"
expect "shallow clone with the parent" "$tmp/shallow2" push "" "$c"
echo "masz step: base OK"
