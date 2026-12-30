#!/bin/sh
# Tests of the steps that decide what the deployer gets: `digest`, `image-scan-and-sbom` and `scanned` in release.yaml,
# `history` and `tag-main` in publish.yaml. The scripts are taken from the template as they are and run on a small real
# repository; `regctl` and `trivy` are stubs.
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
step "$flows/release.yaml" digest >"$tmp/digest.sh"
step "$flows/release.yaml" image-scan-and-sbom >"$tmp/scan.sh"
step "$flows/release.yaml" scanned >"$tmp/scanned.sh"
step "$flows/publish.yaml" history >"$tmp/history.sh"
step "$flows/publish.yaml" tag-main >"$tmp/tag-main.sh"
grep -q 'image.digest' "$tmp/digest.sh" || die "the script of the step digest was not found"
grep -q 'trivy image' "$tmp/scan.sh" || die "the script of the step image-scan-and-sbom was not found"
grep -q 'regctl image copy' "$tmp/scanned.sh" || die "the script of the step scanned was not found"
grep -q 'ancestors.list' "$tmp/history.sh" || die "the script of the step history was not found"
grep -q 'regctl image copy' "$tmp/tag-main.sh" || die "the script of the step tag-main was not found"
for script in digest scan scanned history tag-main; do
    ${STEP_SHELL:-sh} -n "$tmp/$script.sh" || die "$script: syntax"
    # Woodpecker replaces ${NAME} in the file before any shell sees it, and an unknown name becomes nothing
    if grep -n '\${' "$tmp/$script.sh"; then die "$script: \${...} is replaced by Woodpecker, use \$NAME"; fi
done
# every call to the registry has a time limit: a stalled connection must not hold a release
if sed 's/^ *#.*//' "$tmp/digest.sh" "$tmp/scanned.sh" "$tmp/tag-main.sh" | grep 'regctl ' | grep -v 'timeout [0-9]* regctl '; then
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
"image copy") # $REG/copy-other: the registry ends up with another image under the new tag
    if [ -e "$REG/copy-other" ]; then cat "$REG/copy-other" >"$REG/tags/${4##*:}"; else basename "$(file "$3")" >"$REG/tags/${4##*:}"; fi ;;
*) echo "stub: unknown command $*" >&2; exit 1 ;;
esac
STUB
cat >"$tmp/bin/trivy" <<'STUB'
#!/bin/sh
# $REG/trivy-plan holds one word per call: how that call ends. Error texts are those of trivy 0.76.2.
set -eu
echo "$*" >>"$REG/trivy-log"
outcome=$(sed -n 1p "$REG/trivy-plan")
sed 1d "$REG/trivy-plan" >"$REG/trivy-plan.rest" && mv "$REG/trivy-plan.rest" "$REG/trivy-plan"
code=0 format=table output=
while [ $# -gt 0 ]; do
    case "$1" in
    --exit-code) code=$2; shift ;;
    --format) format=$2; shift ;;
    --output) output=$2; shift ;;
    esac
    shift
done
# a failed SBOM leaves a cut file behind, as a killed or failed writer may: only the status of trivy tells
[ "$outcome" = ok ] || [ "$format" != cyclonedx ] || printf '{"bom-ref": "a", "purl": "pkg:cargo/serde@1.0.0"' >"$output"
fatal() { printf '2026-12-30T16:07:02Z\tFATAL\tFatal error\trun error: image scan error: scan error: %b\n' "$1" >&2; exit 1; }
layer='scan failed: failed analysis: analyze error: pipeline error: failed to analyze layer (sha256:bd3c): unable to get uncompressed layer sha256:bd3c: failed to get the layer content (sha256:bd3c):'
find='unable to initialize a scan service: unable to initialize an image scan service: unable to find the specified image "ghcr.io/pioxolotlcori/service-template" in ["remote"]: 1 error occurred:\n\t* remote error:'
url=https://ghcr.io/v2/pioxolotlcori/service-template
db='init error: DB error: failed to download vulnerability DB: OCI artifact error: failed to download artifact from ghcr.io/aquasecurity/trivy-db:2:'
case "$outcome" in
ok)
    echo "report: nothing found"
    [ "$format" != cyclonedx ] || printf '{"bom-ref": "a", "purl": "pkg:cargo/serde@1.0.0"}\n' >"$output" ;;
vuln)
    # words of a download error in the report and in a warning must not matter
    echo "report: CVE-0000-0000 HIGH connection reset by peer"
    printf 'WARN\tGet "https://ghcr.io/v2/": i/o timeout\n' >&2
    exit "$code" ;;
blob) fatal "$layer GET $url/blobs/sha256:5263: BLOB_UNKNOWN: blob unknown to registry" ;;
manifest) fatal "$find GET $url/manifests/sha256:7f70: MANIFEST_UNKNOWN: manifest unknown\n\n" ;;
server) fatal "$find GET $url/manifests/sha256:7f70: unexpected status code 503 Service Unavailable\n\n" ;;
timeout) fatal "$find Get \"https://ghcr.io/v2/\": dial tcp 140.82.121.33:443: i/o timeout\n\n" ;;
blobhost) fatal "$layer Get \"https://pkg-containers.githubusercontent.com/ghcr1/blobs/sha256:5263?se=1\": net/http: TLS handshake timeout" ;;
cut) fatal "$layer read tcp 172.17.0.2:5000->185.199.111.154:443: read: connection reset by peer" ;;
token) fatal "$find GET https://ghcr.io/token?scope=repository%3Apioxolotlcori%2Fservice-template%3Apull&service=ghcr.io: unexpected status code 503 Service Unavailable\n\n" ;;
denied) fatal "$find GET https://ghcr.io/token?scope=repository%3Apioxolotlcori%2Fservice-template%3Apull&service=ghcr.io: DENIED: requested access to the resource is denied\n\n" ;;
# the database from ghcr.io: not the image
db-ping) fatal "$db OCI repository error: 1 error occurred:\n\t* Get \"https://ghcr.io/v2/\": dial tcp 127.0.0.1:443: connect: connection refused\n\n" ;;
db-limit) fatal "$db OCI repository error: 1 error occurred:\n\t* GET https://ghcr.io/v2/aquasecurity/trivy-db/manifests/2: TOOMANYREQUESTS: retry later\n\n" ;;
db-token) fatal "$db OCI repository error: 1 error occurred:\n\t* GET https://ghcr.io/token?scope=repository%3Aaquasecurity%2Ftrivy-db%3Apull&service=ghcr.io: unexpected status code 503 Service Unavailable\n\n" ;;
db-blob) fatal "$db oci download error: failed to fetch the layer: Get \"https://pkg-containers.githubusercontent.com/ghcrblobs07/blobs/sha256:23f6\": dial tcp 127.0.0.1:443: connect: connection refused" ;;
database) fatal 'init error: DB error: failed to download vulnerability DB: Get "https://mirror.gcr.io/v2/": dial tcp: i/o timeout' ;;
corrupt) fatal "$layer unexpected data in the tar header" ;;
silent) echo 'WARN	GET https://ghcr.io/v2/x: MANIFEST_UNKNOWN' >&2; exit 1 ;;
killed) exit 137 ;;
*) echo "stub: no plan for this call" >&2; exit 99 ;;
esac
STUB
# the steps wait between attempts; the tests do not
printf '#!/bin/sh\n' >"$tmp/bin/sleep"
chmod +x "$tmp/bin/regctl" "$tmp/bin/trivy" "$tmp/bin/sleep"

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

# ---- scanned

scanned_step() { run scanned "$p" CI_COMMIT_SHA="$c" CI_PIPELINE_NUMBER=12 GHCR_TOKEN=registry-key; }
unscanned() { registry "$b"; rm "$REG/tags/$scanned" "$REG/log"; }
for flaky in registry-login image-copy image-digest; do
    unscanned
    echo 2 >"$REG/fail-$flaky"
    scanned_step || die "scanned: $flaky fails twice: the step failed"
    [ "$(cat "$REG/tags/$scanned")" = "$(img 1)" ] || die "scanned: $flaky fails twice: wrong tag"
    ok "scanned: $flaky fails twice, then works"
    unscanned
    echo 9 >"$REG/fail-$flaky"
    if scanned_step; then die "scanned: $flaky never works: the step passed"; fi
    [ "$(cat "$REG/fail-$flaky")" = 6 ] || die "scanned: $flaky never works: not three attempts"
    ok "scanned: $flaky never works: red after three attempts"
done
unscanned
echo 1 >"$REG/fail-image-copy"
: >"$REG/copy-arrives"
scanned_step || die "scanned: cut copy that arrived: the step failed"
ok "scanned: the copy was cut, but the registry had it"
unscanned
img 3 >"$REG/copy-other"
if scanned_step; then die "scanned: another digest: the step passed"; fi
grep -q ", not $(img 1)" "$tmp/out" || die "scanned: another digest: red for another reason"
[ "$(grep -c 'image copy' "$REG/log")" = 1 ] && [ "$(grep -c 'image digest' "$REG/log")" = 1 ] || die "scanned: another digest was tried again"
ok "scanned: another digest under the tag: red at once"

# ---- digest

digest() { run digest "$p" CI_COMMIT_SHA="$c" GHCR_TOKEN=registry-key "$@"; }
pushed() { # <revision of the pushed image>
    rm -rf "$REG"
    mkdir -p "$REG/tags" "$REG/images"
    echo "$1" >"$REG/images/$(img 1)"
    img 1 >"$REG/tags/sha-$(printf %.12s "$c")"
    rm -f "$p/image.digest"
}
pushed "$c"
digest || die "digest: the step failed"
[ "$(cat "$p/image.digest")" = "$(img 1)" ] || die "digest: wrong digest"
ok "digest: the digest of the pushed image"
for flaky in registry-login image-digest image-config; do
    pushed "$c"
    echo 2 >"$REG/fail-$flaky"
    digest || die "digest: $flaky fails twice: the step failed"
    [ "$(cat "$p/image.digest")" = "$(img 1)" ] || die "digest: $flaky fails twice: wrong digest"
    ok "digest: $flaky fails twice, then works"
    pushed "$c"
    echo 9 >"$REG/fail-$flaky"
    if digest; then die "digest: $flaky never works: the step passed"; fi
    [ "$(cat "$REG/fail-$flaky")" = 6 ] || die "digest: $flaky never works: not three attempts"
    ok "digest: $flaky never works: red after three attempts"
done
pushed "$b"
if digest; then die "digest: another commit: the step passed"; fi
grep -q 'has revision label' "$tmp/out" && [ "$(grep -c 'image config' "$REG/log")" = 1 ] || die "digest: another commit: wrong result"
ok "digest: the image of another commit: red at once"

# ---- image-scan-and-sbom

scan() { # <outcome of each call of trivy> ...
    rm -rf "$REG" "$p/sbom.cdx.json"
    mkdir -p "$REG"
    printf '%s\n' "$@" >"$REG/trivy-plan"
    img 1 >"$p/image.digest"
    run scan "$p"
}
calls() { [ "$(wc -l <"$REG/trivy-log")" -eq "$1" ]; }

scan ok ok || die "scan: the step failed"
calls 2 && [ -s "$p/sbom.cdx.json" ] || die "scan: no SBOM"
[ "$(grep -c "@$(img 1)\$" "$REG/trivy-log")" = 2 ] || die "scan: not the digest"
sed -n 1p "$REG/trivy-log" | grep -q -- '--exit-code 10 --severity HIGH,CRITICAL --ignore-unfixed' || die "scan: the scan was weakened"
ok "scan: green scan and SBOM of the digest"
for passing in blob manifest server token timeout blobhost cut; do
    scan "$passing" "$passing" ok ok || die "scan: $passing twice, then works: the step failed"
    calls 4 || die "scan: $passing: wrong number of calls"
    ok "scan: $passing twice, then works"
done
scan vuln ok ok && die "scan: a finding passed"
calls 1 || die "scan: a finding was scanned again"
grep -q 'found vulnerabilities' "$tmp/out" || die "scan: a finding: red for another reason"
ok "scan: a finding: red at once, no second attempt"
scan blob vuln ok ok && die "scan: a finding after a failed download passed"
calls 2 || die "scan: a finding after a failed download was scanned again"
ok "scan: a finding after a failed download: red, no further attempt"
scan blob blob blob ok ok && die "scan: the download never works: the step passed"
calls 3 || die "scan: the download never works: not three attempts"
ok "scan: the download never works: red after three attempts"
for other in denied database db-ping db-limit db-token db-blob corrupt silent killed; do
    scan "$other" ok ok && die "scan: $other: the step passed"
    calls 1 || die "scan: $other was tried again"
    ok "scan: $other: red at once"
done
scan ok blob ok || die "SBOM: a failed download, then works: the step failed"
calls 3 || die "SBOM: wrong number of calls"
ok "scan: the download for the SBOM fails once, then works"
scan ok corrupt && die "SBOM: an unknown error passed"
calls 2 || die "SBOM: an unknown error was tried again"
ok "scan: an unknown error of the SBOM: red at once"

echo "release steps: OK"
