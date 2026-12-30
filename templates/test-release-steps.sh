#!/bin/sh
# Tests of the steps that decide what the deployer gets: `scanned` in release.yaml, `history` and `tag-main` in
# publish.yaml. The scripts are taken from the template as they are and run on a small real repository; `regctl` is a stub.
# STEP_SHELL: the shell that runs the steps (default sh; also run with `busybox sh`, the shell of the regctl image).
set -eu
root=$(cd "$(dirname "$0")" && pwd)
flows="$root/rust-service/.woodpecker"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

die() { echo "FAIL: $1" >&2; [ ! -e "$tmp/out" ] || cat "$tmp/out" >&2; exit 1; }
ok() { echo "ok: $1"; }

# ---- the scripts of the steps

step() { # <file> <step>; prints the script block of the step
    awk -v name="$2" '$0 == "  - name: " name { step = 1; next }
         step && /^  (- name:|#)/ { exit }
         step && /^      - \|$/ { script = 1; next }
         script && /^        / { sub(/^        /, ""); print; next }
         script && /^$/ { print; next }
         script { exit }' "$1"
}
step "$flows/release.yaml" scanned >"$tmp/scanned.sh"
step "$flows/publish.yaml" history >"$tmp/history.sh"
step "$flows/publish.yaml" tag-main >"$tmp/tag-main.sh"
grep -q 'regctl image copy' "$tmp/scanned.sh" || die "the script of the step scanned was not found"
grep -q 'ancestors.list' "$tmp/history.sh" || die "the script of the step history was not found"
grep -q 'regctl image copy' "$tmp/tag-main.sh" || die "the script of the step tag-main was not found"
for script in scanned history tag-main; do
    ${STEP_SHELL:-sh} -n "$tmp/$script.sh" || die "$script: syntax"
    # Woodpecker replaces ${NAME} in the file before any shell sees it, and an unknown name becomes nothing
    if grep -n '\${' "$tmp/$script.sh"; then die "$script: \${...} is replaced by Woodpecker, use \$NAME"; fi
done
# every call to the registry has a time limit: a stalled connection must not hold a release
if sed 's/^ *#.*//' "$tmp/tag-main.sh" | grep 'regctl ' | grep -v 'timeout [0-9]* regctl '; then
    die "tag-main: a call of regctl without a time limit"
fi
ok "the scripts of the steps were found"

# ---- what the files must keep

if grep -n 'volumes:\|cori-ci-' "$flows/release.yaml" "$flows/publish.yaml" "$flows/image-pr.yaml"; then
    die "cache volumes outside ci.yaml: a pull request could reach the image"
fi
grep -q '^depends_on: \[ci, release\]$' "$flows/publish.yaml" || die "publish must wait for ci and release"
if grep -n 'ghcr_token' "$flows/ci.yaml" "$flows/image-pr.yaml"; then die "the registry secret in a workflow of pull requests"; fi
if grep -n 'service-template:main' "$flows/release.yaml"; then die "release.yaml must not touch the tag main"; fi
ok "volumes, secrets and dependencies are where they should be"

# ---- stubs

mkdir "$tmp/bin"
cat >"$tmp/bin/regctl" <<'STUB'
#!/bin/sh
# a registry in $REG: tags/<tag> holds a digest, images/<digest> holds the revision label of the image
set -eu
file() { # <reference>; prints the file with the digest or the image
    case "$1" in *@*) echo "$REG/images/${1##*@}" ;; *) echo "$REG/images/$(cat "$REG/tags/${1##*:}")" ;; esac
}
echo "$1 $2" >>"$REG/log"
[ "${REG_FAIL:-}" != "$1 $2" ] || { echo "stub: registry error" >&2; exit 1; }
# $REG/fail-<command>-<subcommand> holds how many more calls of this command fail (a connection that comes back)
flaky="$REG/fail-$1-$2"
if [ -e "$flaky" ] && [ "$(cat "$flaky")" -gt 0 ]; then
    echo $(($(cat "$flaky") - 1)) >"$flaky"
    case "$1 $2" in
    "image copy") # cut after the registry took it, or while another release moved main
        if [ -e "$REG/copy-arrives" ]; then basename "$(file "$3")" >"$REG/tags/${4##*:}"; fi
        if [ -e "$REG/copy-race" ]; then mv "$REG/copy-race" "$REG/tags/main"; fi ;;
    *) echo half-of-an-answer ;;
    esac
    echo "stub: connection timed out" >&2
    exit 1
fi
case "$1 $2" in
"registry login") [ "$(cat)" = registry-key ] && : >"$REGCTL_CONFIG" ;;
"tag ls") if [ -e "$REG/cut-list" ]; then cat "$REG/cut-list"; else ls "$REG/tags"; fi ;;
"image digest") cat "$REG/tags/${3##*:}" ;;
"image config")
    case "$3" in *:main) [ "${REG_FAIL:-}" != main ] || { echo "stub: registry error" >&2; exit 1; } ;; esac
    cat "$(file "$3")"
    # another release moves main right after the first look at it
    case "$3" in *:main) if [ -e "$REG/race" ]; then mv "$REG/race" "$REG/tags/main"; fi ;; esac ;;
"image copy") basename "$(file "$3")" >"$REG/tags/${4##*:}" ;;
*) echo "stub: unknown command $*" >&2; exit 1 ;;
esac
STUB
# the steps wait between attempts; the tests do not
printf '#!/bin/sh\n' >"$tmp/bin/sleep"
chmod +x "$tmp/bin/regctl" "$tmp/bin/sleep"

export PATH="$tmp/bin:$PATH" GIT_CONFIG_GLOBAL="$tmp/gitconfig" GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@invalid GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@invalid

commit() { # <repository> <file>; prints the new commit
    echo "$2" >"$1/$2"
    git -C "$1" add -f -- "$2"
    git -C "$1" commit -qm "$2"
    git -C "$1" rev-parse HEAD
}

run() { # <script> <repository> [NAME=value ...]; the shell reads the script from standard input, as in Woodpecker
    script=$1 repo=$2
    shift 2
    (cd "$repo" && env "$@" ${STEP_SHELL:-sh} -e <"$tmp/$script.sh") >"$tmp/out" 2>&1
}

# ---- history, scanned and tag-main

# main A - B - C - D; the pipeline is the one of C; E is a commit beside main; its clone knows A - D and E
p="$tmp/release"
git init -q -b main "$p"
a=$(commit "$p" a)
b=$(commit "$p" b)
c=$(commit "$p" c)
d=$(commit "$p" d)
git -C "$p" checkout -q -b beside "$b"
e=$(commit "$p" e)
git -C "$p" checkout -q --detach "$c"
export REG="$tmp/reg"
img() { printf 'sha256:%064d' "$1"; } # <number>; the digest of a test image

registry() { # <revision of main, or -> : a registry with the images 1 (this commit) and 2 (main)
    rm -rf "$REG"
    mkdir -p "$REG/tags" "$REG/images"
    echo "$c" >"$REG/images/$(img 1)"
    img 1 >"$REG/tags/sha-$(printf %.12s "$c")"
    if [ "$1" != - ]; then
        echo "$1" >"$REG/images/$(img 2)"
        img 2 >"$REG/tags/main"
    fi
    img 1 >"$p/image.digest"
    run scanned "$p" CI_COMMIT_SHA="$c" CI_PIPELINE_NUMBER=12 GHCR_TOKEN=registry-key || die "the step scanned failed"
}
scanned="scanned-$(printf %.12s "$c")-12"
tag_main() { run tag-main "$p" CI_COMMIT_SHA="$c" CI_PIPELINE_NUMBER=12 GHCR_TOKEN=registry-key "$@"; }
main_is() { [ "$(cat "$REG/tags/main" 2>/dev/null)" = "$(img "$1")" ]; }

moved() { # <case>
    tag_main || die "$1: the step tag-main failed"
    main_is 1 || die "$1: main was not moved"
    ok "tag-main: $1: main is moved"
}
red() { # <case> <words of the error> [NAME=value ...]; red, and main stays (or is still missing)
    label=$1 words=$2
    shift 2
    before=$(cat "$REG/tags/main" 2>/dev/null || true)
    if tag_main "$@"; then die "$label: the step passed"; fi
    grep -q "$words" "$tmp/out" || die "$label: red for another reason"
    [ "$(cat "$REG/tags/main" 2>/dev/null || true)" = "$before" ] || die "$label: main was moved"
    if grep -q 'image copy' "$REG/log" && [ "$(grep -c 'image copy' "$REG/log")" != 1 ]; then die "$label: something was copied"; fi
    ok "tag-main: $label: red, main stays"
}

echo planted >"$p/ancestors.list"
echo planted >"$p/commits.list"
run history "$p" CI_COMMIT_SHA="$c" || die "the step history failed"
[ "$(cat "$p/ancestors.list")" = "$(printf '%s\n%s\n%s' "$c" "$b" "$a")" ] || die "history: wrong ancestors"
[ "$(sort "$p/commits.list")" = "$(printf '%s\n' "$a" "$b" "$c" "$d" "$e" | sort)" ] || die "history: wrong commits"
if run history "$p" CI_COMMIT_SHA="$d"; then die "history: a clone at another commit passed"; fi
run history "$p" CI_COMMIT_SHA="$c" || die "the step history failed"
ok "history: ancestors and known commits, only at the commit of the pipeline"

registry -
[ "$(cat "$REG/tags/$scanned")" = "$(img 1)" ] || die "scanned: wrong tag"
ok "scanned: the scanned digest has the tag of this commit and pipeline"
moved "no main yet"
[ ! -e /tmp/regctl-config.json ] || die "the login was left behind"
registry "$b"
moved "main from an ancestor"
registry "$c"
moved "main from this commit"

registry "$b"
echo "$c" >"$REG/images/$(img 3)"
img 3 >"$REG/tags/sha-$(printf %.12s "$c")"
moved "the tag sha- was overwritten after the scan"

for other in "$d" "$e"; do
    registry "$other"
    tag_main || die "main from $other: the step failed"
    main_is 2 || die "main moved backwards or sideways"
    grep -q 'NOT moved' "$tmp/out" || die "main from $other: no reason"
done
ok "tag-main: main from a newer commit or from beside: green, main stays"

registry 0123456789012345678901234567890123456789
red "main from a commit this clone does not know" "does not know"
for label in "" "<no value>" unknown none "$b$b"; do
    registry "$label"
    red "revision label '$label' under main" "no usable revision label"
done
for failing in "registry login" "tag ls" "image config" "image digest" main; do
    registry "$b"
    red "registry error in $failing" "registry error" REG_FAIL="$failing"
done
registry "$b"
echo "sha-$(printf %.12s "$c")" >"$REG/cut-list"
red "cut list of tags" "cannot read main"
registry "$b"
: >"$REG/cut-list"
red "empty list of tags" "cannot read main"
registry "$b"
rm "$REG/tags/$scanned"
red "no scan in this pipeline" "no scanned image"
registry "$b"
mv "$REG/tags/$scanned" "$REG/tags/scanned-$(printf %.12s "$c")-11"
red "scan of another pipeline only" "no scanned image"
registry "$b"
echo "$b" >"$REG/images/$(img 1)"
red "the scanned image is from another commit" "has revision label"
registry "$b"
echo latest >"$REG/tags/$scanned"
red "not a digest" "is not a digest"
registry "$b"
echo "$d" >"$REG/images/$(img 3)"
img 3 >"$REG/race"
if tag_main; then die "race: the step passed"; fi
grep -q 'main changed during this release' "$tmp/out" || die "race: red for another reason"
main_is 3 || die "race: the newer release was replaced"
ok "tag-main: main moved during the release: red, the newer release stays"
for flaky in registry-login tag-ls image-config image-digest image-copy; do
    registry "$b"
    echo 2 >"$REG/fail-$flaky"
    moved "$flaky fails twice, then works"
done
registry "$b"
echo 1 >"$REG/fail-image-copy"
: >"$REG/copy-arrives"
moved "the copy was cut, but the registry had it"
registry "$b"
echo "$d" >"$REG/images/$(img 3)"
img 3 >"$REG/copy-race"
echo 1 >"$REG/fail-image-copy"
if tag_main; then die "race after a failed copy: the step passed"; fi
grep -q 'main changed during this release' "$tmp/out" || die "race after a failed copy: red for another reason"
main_is 3 || die "race after a failed copy: the newer release was replaced"
ok "tag-main: main moved between two attempts of the copy: red, the newer release stays"
registry "$b"
echo 9 >"$REG/fail-image-copy"
if tag_main; then die "copy never works: the step passed"; fi
grep -q 'after the copy' "$tmp/out" && main_is 2 || die "copy never works: wrong result"
[ "$(cat "$REG/fail-image-copy")" = 6 ] || die "copy never works: not three attempts"
ok "tag-main: the copy fails three times: red, main stays"
registry "$b"
echo 3 >"$REG/fail-image-copy"
: >"$REG/copy-arrives"
moved "every copy was cut, but the registry had it"
registry "$b"
rm "$p/ancestors.list"
red "no history" "no history"

echo "release steps: OK"
