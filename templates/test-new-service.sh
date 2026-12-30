#!/bin/sh
# Tests of the name check in new-service.sh: an English name creates the repository, a Polish one creates nothing.
set -eu
script=$(dirname "$0")/new-service.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

for name in tasks cori-tasks ci-check; do
    sh "$script" "$name" TST "$tmp/$name" >/dev/null || { echo "FAIL: $name rejected" >&2; exit 1; }
    [ -f "$tmp/$name/Cargo.toml" ] || { echo "FAIL: $name not created" >&2; exit 1; }
    # the pipeline came along, and the service has its own cache volumes and its own image
    full=cori-${name#cori-}
    for file in ci release publish image-pr; do
        [ -f "$tmp/$name/.woodpecker/$file.yaml" ] || { echo "FAIL: $name: no .woodpecker/$file.yaml" >&2; exit 1; }
    done
    for volume in registry target uv; do
        grep -q "cori-ci-$full-$volume:" "$tmp/$name/.woodpecker/ci.yaml" || { echo "FAIL: $name: no own volume $volume" >&2; exit 1; }
    done
    grep -qx "        repo=ghcr.io/pioxolotlcori/$full" "$tmp/$name/.woodpecker/publish.yaml" || { echo "FAIL: $name: wrong image" >&2; exit 1; }
    if grep -rn 'service-template' "$tmp/$name/.woodpecker"; then echo "FAIL: $name: a name of the template was left" >&2; exit 1; fi
done
# whole words only: `task` and `atlasy` are not on the list although `tasks` and `atlas` are
for name in zadania cori-nauka tasks-domu task atlasy; do
    if sh "$script" "$name" TST "$tmp/$name" >/dev/null 2>"$tmp/err"; then echo "FAIL: $name accepted" >&2; exit 1; fi
    grep -q 'name-words.txt' "$tmp/err" || { echo "FAIL: $name rejected for another reason" >&2; cat "$tmp/err" >&2; exit 1; }
    [ ! -e "$tmp/$name" ] || { echo "FAIL: $name left files" >&2; exit 1; }
done
echo "new-service.sh: name check OK"
