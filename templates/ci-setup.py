#!/usr/bin/env python3
"""Woodpecker settings that the service pipeline needs (docs/template.md): trusted volumes for the cache of ci.yaml and
the 60 minute limit. Then lists the secrets the pipeline reads: names and events only, never values.
Usage: python templates/ci-setup.py PioxolotlCori/cori-<name> [--check]     --check: change nothing, only report
Exit code 0: everything is in place, 1: something is missing."""
import json
import pathlib
import sys
import urllib.request

API = "https://ci.maszlanka.pl/api"
WANTED = {"timeout": 60, "trusted": {"volumes": True}}
# secret -> events in which a workflow reads it; a missing secret stops the pipeline before its first step
SECRETS = {
    "clone_ssh_key": {"push", "pull_request", "manual"},
    "ghcr_token": {"push", "manual"},
}


def call(method, path, body=None):
    token = (pathlib.Path.home() / ".config/cori/woodpecker-token").read_text().strip()
    request = urllib.request.Request(
        API + path,
        method=method,
        data=None if body is None else json.dumps(body).encode(),
        headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json", "User-Agent": "ci-setup"},
    )
    with urllib.request.urlopen(request, timeout=30) as answer:
        return json.load(answer)


def in_place(repo):
    return repo["timeout"] >= WANTED["timeout"] and repo["trusted"]["volumes"]


def main():
    names = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    if len(names) != 1 or {arg for arg in sys.argv[1:] if arg.startswith("--")} - {"--check"}:
        sys.exit(__doc__)
    repo = call("GET", f"/repos/lookup/{names[0]}")
    if not in_place(repo) and "--check" not in sys.argv:
        call("PATCH", f"/repos/{repo['id']}", WANTED)
        repo = call("GET", f"/repos/{repo['id']}")  # what the server kept, not what was sent
    ok = in_place(repo)
    print(f"{repo['full_name']}: timeout {repo['timeout']} min, trusted volumes: {repo['trusted']['volumes']}")

    found = {}
    # the secret of the repository wins over the one of the organization
    for path in (f"/orgs/{repo['org_id']}/secrets?perPage=50", f"/repos/{repo['id']}/secrets?perPage=50"):
        for secret in call("GET", path) or []:
            found[secret["name"]] = set(secret["events"])
    for name, events in SECRETS.items():
        missing = events - found.get(name, set())
        ok = ok and not missing
        print(f"secret {name}: " + ("ok" if not missing else "MISSING for " + ", ".join(sorted(missing))))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
