#!/bin/sh
# Creates a new service repository from templates/rust-service.
# Usage: templates/new-service.sh <name> <SPEC-PREFIX> <target-dir>
#   name         service name, lowercase with dashes (e.g. `scheduler`); repository in PioxolotlCori, image and crate
#                are cori-<name> (a leading `cori-` in <name> is not doubled)
#   SPEC-PREFIX  uppercase prefix of requirement ids in openspec/specs/ (e.g. `KRN` gives KRN-001, scenario KRN-001.1)
#   target-dir   new directory, must not exist
set -eu

if [ $# -ne 3 ]; then
    sed -n '2,7p' "$0" | sed 's/^# \{0,1\}//'
    exit 2
fi
name=${1#cori-}
prefix=$2
target=$3

echo "$name" | grep -Eq '^[a-z][a-z0-9-]*[a-z0-9]$' || { echo "name must be lowercase letters, digits and dashes" >&2; exit 2; }
echo "$prefix" | grep -Eq '^[A-Z]{3}$' || { echo "SPEC-PREFIX must be 3 uppercase letters (maszynownia: one prefix per capability)" >&2; exit 2; }
[ ! -e "$target" ] || { echo "$target already exists" >&2; exit 2; }

# English names only: every word of the name must be on the list (a Polish word often has no Polish letter to detect).
words=$(dirname "$0")/name-words.txt
[ -r "$words" ] || { echo "$words is missing" >&2; exit 2; }
for word in $(echo "$name" | tr '-' ' '); do
    grep -qxF -e "$word" "$words" || {
        echo "'$word' is not in templates/name-words.txt. Names are English: change a Polish word; add an English word or a proper name to the list in a PR (docs/template.md)" >&2
        exit 2
    }
done

template=$(cd "$(dirname "$0")/rust-service" && pwd)
snake=$(echo "$name" | tr '-' '_')
mkdir -p "$target"
(cd "$template" && tar --exclude=./target -cf - .) | (cd "$target" && tar -xf -)

# Order matters: the full crate name first, then the bare `service-template` (repository and image name).
find "$target" -type f ! -path '*/target/*' -exec sed -i \
    -e "s/cori-service-template/cori-$name/g" \
    -e "s/cori_service_template/cori_$snake/g" \
    -e "s/service-template/cori-$name/g" \
    -e "s/SVC-/$prefix-/g" \
    {} +
today=$(date +%Y-%m-%d)
sed -i "s/RRRR-MM-DD/$today/" "$target/openspec/specs/zycie-procesu/spec.md" "$target/docs/howto/instalacja.md"

echo "Created $target (repository, image and crate cori-$name, requirements $prefix-NNN, scenarios $prefix-NNN.n). Next steps: docs/template.md in PioxolotlCori/standards."
echo "Before the first pipeline: python templates/ci-clone-key.py PioxolotlCori/cori-$name (clone key) and"
echo "python templates/ci-setup.py PioxolotlCori/cori-$name (trusted volumes for the cache, time limit, check of the secrets)."
