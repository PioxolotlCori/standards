#!/usr/bin/env python3
"""GitHub webhooks that a new service repository needs (docs/template.md): `push` to Atlas and `status` to the deployer.
Creates the missing ones, turns on and corrects the wrong ones, never creates a second one, never deletes.
Usage: python templates/hooks-setup.py PioxolotlCori/cori-<name> [--check] [--atlas-only]
  --check       change nothing, only report
  --atlas-only  the repository has no `images` entry in deployer.yaml, so it needs no deployer webhook
The signing secret of Atlas (the same value in every repository) is read from standard input only, and only when a
webhook of Atlas needs it. The secret of the deployer webhook is random and kept nowhere.
Addresses are printed without their query (the webhook of CI carries a token there); answers of GitHub and the
output of `gh` are never printed.
Exit code 0: everything is in place, 1: something is missing or wrong."""
import json
import re
import secrets
import subprocess
import sys
import urllib.parse

ATLAS = "https://deploy.maszlanka.pl/hooks/atlas-repos"
DEPLOYER = "https://deploy.maszlanka.pl/hooks/github"
# name, address, events
WANTED = (("Atlas", ATLAS, ["push"]), ("deployer", DEPLOYER, ["status"]))
FLAGS = {"--check", "--atlas-only"}


def safe(url):
    """The address without query, fragment and credentials: the only form that may be printed."""
    parts = urllib.parse.urlsplit(url or "")
    return urllib.parse.urlunsplit((parts.scheme, parts.netloc.rpartition("@")[2], parts.path, "", ""))


def gh(method, path, body=None):
    command = ["gh", "api", "-X", method, path]
    if body is not None:
        command += ["--input", "-"]  # never in the arguments: the body carries the secret
    answer = subprocess.run(
        command, input=None if body is None else json.dumps(body), capture_output=True, encoding="utf-8", check=False
    )
    if answer.returncode:
        # stderr and stdout of gh can quote addresses with tokens or the body that was sent: only the status goes out
        status = re.search(r"HTTP (\d{3})", answer.stderr or "")
        sys.exit(f"gh api {method} {path.partition("?")[0]} failed" + (f": HTTP {status[1]}" if status else f", exit {answer.returncode}"))
    try:
        return json.loads(answer.stdout or "null")
    except ValueError:
        sys.exit(f"gh api {method} {path.partition("?")[0]}: the answer is not JSON")


def matching(hooks, url):
    return [hook for hook in hooks if safe(hook["config"].get("url")) == url]


def faults(hook, events):
    config = hook["config"]
    found = []
    if not hook["active"]:
        found.append("disabled")
    if sorted(hook["events"]) != events:
        found.append(f"events {', '.join(sorted(hook['events'])) or 'none'} instead of {', '.join(events)}")
    if config.get("content_type") != "json":
        found.append("content type is not json")
    if str(config.get("insecure_ssl", "0")) != "0":
        found.append("certificate check is off")
    if not config.get("secret"):  # GitHub answers with asterisks when there is one
        found.append("no signing secret")
    return found


def read_secret():
    """The secret of Atlas from standard input. Refuses a terminal (it would echo) and anything that is not one word."""
    if sys.stdin is None or sys.stdin.isatty():
        sys.exit("the signing secret of Atlas is needed: pipe it to standard input (docs/template.md); nothing changed")
    # utf-8-sig and strip: a pipe of Windows PowerShell may add a byte order mark and a line end
    value = sys.stdin.buffer.read().decode("utf-8-sig", errors="replace").strip()
    if not re.fullmatch(r"[!-~]{16,}", value):
        sys.exit("standard input does not hold a secret (one word, at least 16 characters); nothing changed")
    return value


def create(repo, url, events, secret):
    config = {"url": url, "content_type": "json", "insecure_ssl": "0", "secret": secret}
    gh("POST", f"repos/{repo}/hooks", {"name": "web", "active": True, "events": events, "config": config})


def repair(repo, hook, url, events, secret):
    # without `config` GitHub keeps the secret; the `config` endpoint changes only the fields that were sent
    if not hook["active"] or sorted(hook["events"]) != events:
        gh("PATCH", f"repos/{repo}/hooks/{hook['id']}", {"active": True, "events": events})
    config = hook["config"]
    change = {}
    if config.get("content_type") != "json":
        change["content_type"] = "json"
    if str(config.get("insecure_ssl", "0")) != "0":
        change["insecure_ssl"] = "0"
    if not config.get("secret"):
        change["secret"] = secret
        change["url"] = url
    if change:
        gh("PATCH", f"repos/{repo}/hooks/{hook['id']}/config", change)


def state(hooks, url, events):
    """(in place, description) of one wanted webhook."""
    found = matching(hooks, url)
    if not found:
        return False, "MISSING"
    ids = ", ".join(str(hook["id"]) for hook in found)
    if len(found) > 1:
        return False, f"DUPLICATE (hooks {ids}): delete all but one by hand, then run again"
    wrong = faults(found[0], events)
    if wrong:
        return False, f"WRONG (hook {ids}): " + "; ".join(wrong)
    return True, f"ok (hook {ids})"


def main():
    flags = {arg for arg in sys.argv[1:] if arg.startswith("-")}
    names = [arg for arg in sys.argv[1:] if not arg.startswith("-")]
    # the arguments are not echoed: somebody might have put the secret there
    if len(names) != 1 or flags - FLAGS or not re.fullmatch(r"[A-Za-z0-9-]+/[A-Za-z0-9._-]+", names[0]):
        sys.exit(__doc__)
    repo = names[0]
    wanted = WANTED[:1] if "--atlas-only" in flags else WANTED
    listing = f"repos/{repo}/hooks?per_page=100"  # GitHub allows 20 webhooks per event, one page is enough
    hooks = gh("GET", listing)

    if "--check" not in flags:
        todo = []
        for name, url, events in wanted:
            found = matching(hooks, url)
            in_place, text = state(hooks, url, events)
            if in_place or len(found) > 1:  # which of two to keep is a decision of a human
                continue
            print(f"{repo}: {name} {url}: {text}, {'correcting' if found else 'creating'}")
            todo.append((name, url, events, found[0] if found else None))
        # read before the first change, so a missing secret leaves the repository as it was
        atlas = None
        if any(name == "Atlas" and (hook is None or not hook["config"].get("secret")) for name, _, _, hook in todo):
            atlas = read_secret()
        for name, url, events, hook in todo:
            secret = atlas if name == "Atlas" else secrets.token_hex(32)
            if hook is None:
                create(repo, url, events, secret)
            else:
                repair(repo, hook, url, events, secret)
        if todo:
            hooks = gh("GET", listing)  # what GitHub kept, not what was sent

    ok = True
    for name, url, events in wanted:
        in_place, text = state(hooks, url, events)
        ok = ok and in_place
        print(f"{repo}: {name} {url}: {text}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
