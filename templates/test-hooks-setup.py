#!/usr/bin/env python3
"""Tests of hooks-setup.py: `gh` is replaced by a model of the webhooks of one repository, nothing leaves the machine.
Usage: python templates/test-hooks-setup.py"""
import contextlib
import importlib.util
import io
import json
import pathlib
import subprocess
import sys
import unittest
from unittest import mock

sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("hooks_setup", pathlib.Path(__file__).with_name("hooks-setup.py"))
setup = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(setup)

REPO = "PioxolotlCori/cori-test"
SECRET = "x" * 32  # made up; low entropy, so that the secret scan does not take it for a real one
TOKEN = "ci-token-that-must-not-show"
CI = f"https://ci.example/api/hook?access_token={TOKEN}"


def hook(number, url, events, active=True, **config):
    base = {"url": url, "content_type": "json", "insecure_ssl": "0", "secret": "********"}
    return {"id": number, "active": active, "events": events, "config": {**base, **config}}


def good():
    return [hook(1, CI, ["push", "pull_request"]), hook(2, setup.ATLAS, ["push"]), hook(3, setup.DEPLOYER, ["status"])]


class FakeGitHub:
    def __init__(self, hooks, fail=None):
        self.hooks, self.fail, self.calls = hooks, fail, []

    def __call__(self, command, input=None, **_):
        assert command[:3] == ["gh", "api", "-X"], command
        method, path = command[3], command[4]
        assert command[5:] == ([] if input is None else ["--input", "-"]), command
        body = None if input is None else json.loads(input)
        self.calls.append((method, path, body, command))
        if method == self.fail:
            # the worst case: gh quotes what it has seen
            noise = f"gh: Validation Failed (HTTP 422) {CI} {input}"
            return subprocess.CompletedProcess(command, 1, noise, noise)
        if method == "POST":
            added = {"id": 100 + len(self.hooks), **{key: body[key] for key in ("active", "events", "config")}}
            self.hooks.append(added)
        elif method == "PATCH":
            found = next(item for item in self.hooks if str(item["id"]) == path.split("/")[4])
            if path.endswith("/config"):
                found["config"].update(body)
            else:
                assert "config" not in body, "a config without the secret would remove it"
                found.update(body)
        return subprocess.CompletedProcess(command, 0, json.dumps(self.hooks if method == "GET" else {}), "")

    def writes(self):
        return [(method, path, body) for method, path, body, _ in self.calls if method != "GET"]


class Stdin:
    def __init__(self, text, tty=False):
        self.buffer, self.tty = io.BytesIO(text.encode()), tty

    def isatty(self):
        return self.tty


class HooksSetup(unittest.TestCase):
    def run_script(self, github, *args, stdin=SECRET, tty=False):
        out = io.StringIO()
        self.stdin = Stdin(stdin, tty)
        with (
            mock.patch.object(setup.subprocess, "run", github),
            mock.patch.object(sys, "argv", ["hooks-setup.py", REPO, *args]),
            mock.patch.object(sys, "stdin", self.stdin),
            contextlib.redirect_stdout(out),
            contextlib.redirect_stderr(out),
        ):
            try:
                code = setup.main()
            except SystemExit as stop:
                if isinstance(stop.code, str):
                    print(stop.code)
                code = 1
        text = out.getvalue()
        for hidden in (TOKEN, SECRET, "access_token", "?"):
            self.assertNotIn(hidden, text)
        for *_, command in github.calls:  # the listing has `?per_page`, no secret is ever an argument
            self.assertNotIn(SECRET, " ".join(command))
        return code, text

    def test_creates_both_when_missing_and_only_once(self):
        github = FakeGitHub([good()[0]])
        code, _ = self.run_script(github, stdin=f"﻿{SECRET}\r\n")
        self.assertEqual(code, 0)
        atlas, deployer = (body for _, _, body in github.writes())
        self.assertEqual((atlas["events"], atlas["config"]["url"]), (["push"], setup.ATLAS))
        self.assertEqual(atlas["config"]["secret"], SECRET)
        self.assertEqual((deployer["events"], deployer["config"]["url"]), (["status"], setup.DEPLOYER))
        self.assertRegex(deployer["config"]["secret"], r"^[0-9a-f]{64}$")
        github.calls.clear()
        self.assertEqual(self.run_script(github)[0], 0)
        self.assertEqual(github.writes(), [])

    def test_correct_hooks_are_left_and_stdin_is_not_read(self):
        github = FakeGitHub(good())
        self.assertEqual(self.run_script(github, stdin="", tty=True)[0], 0)
        self.assertEqual(github.writes(), [])

    def test_check_changes_nothing_and_fails(self):
        for hooks, word in (
            ([], "MISSING"),
            ([good()[2], hook(2, setup.ATLAS, ["push"], active=False)], "disabled"),
            ([good()[1], hook(3, setup.DEPLOYER, ["push"])], "events push instead of status"),
        ):
            github = FakeGitHub(hooks)
            code, text = self.run_script(github, "--check")
            self.assertEqual(code, 1)
            self.assertIn(word, text)
            self.assertEqual(github.writes(), [])
            self.assertEqual(self.stdin.buffer.tell(), 0)
        self.assertEqual(self.run_script(FakeGitHub(good()), "--check")[0], 0)

    def test_repair_keeps_the_secret(self):
        hooks = [hook(2, setup.ATLAS, ["*"], active=False, content_type="form", insecure_ssl="1"), good()[2]]
        github = FakeGitHub(hooks)
        code, text = self.run_script(github, stdin="", tty=True)  # no secret needed
        self.assertEqual(code, 0)
        self.assertIn("disabled", text)
        self.assertEqual(len(hooks), 2)
        self.assertEqual(hooks[0]["config"]["secret"], "********")
        self.assertEqual((hooks[0]["active"], hooks[0]["events"]), (True, ["push"]))
        self.assertEqual((hooks[0]["config"]["content_type"], hooks[0]["config"]["insecure_ssl"]), ("json", "0"))

    def test_hook_without_a_secret_gets_one(self):
        hooks = [hook(2, setup.ATLAS, ["push"], secret=""), good()[2]]
        self.assertEqual(self.run_script(FakeGitHub(hooks))[0], 0)
        self.assertEqual(hooks[0]["config"]["secret"], SECRET)

    def test_address_with_a_query_is_the_same_hook(self):
        hooks = [hook(2, f"{setup.ATLAS}?access_token={TOKEN}", ["push"]), good()[2]]
        github = FakeGitHub(hooks)
        self.assertEqual(self.run_script(github)[0], 0)
        self.assertEqual(github.writes(), [])
        self.assertEqual(setup.safe(f"https://user:pass@host/p?t={TOKEN}#x"), "https://host/p")

    def test_duplicates_are_reported_and_not_touched(self):
        github = FakeGitHub([*good(), hook(4, setup.ATLAS, ["push"], active=False)])
        code, text = self.run_script(github)
        self.assertEqual(code, 1)
        self.assertIn("DUPLICATE (hooks 2, 4)", text)
        self.assertEqual(github.writes(), [])

    def test_no_secret_means_no_change_at_all(self):
        for stdin, tty in (("", False), ("", True), ("two words of an error message", False), ("short", False)):
            github = FakeGitHub([])
            code, text = self.run_script(github, stdin=stdin, tty=tty)
            self.assertEqual(code, 1)
            self.assertIn("nothing changed", text)
            self.assertEqual(github.writes(), [])

    def test_atlas_only(self):
        github = FakeGitHub([])
        self.assertEqual(self.run_script(github, "--atlas-only")[0], 0)
        self.assertEqual([body["config"]["url"] for _, _, body in github.writes()], [setup.ATLAS])

    def test_errors_of_gh_show_only_the_status(self):
        for method in ("GET", "POST"):
            code, text = self.run_script(FakeGitHub([good()[0]], fail=method))
            self.assertEqual(code, 1)
            self.assertIn("HTTP 422", text)

    def test_wrong_arguments_are_not_echoed(self):
        for extra in (SECRET, f"--secret={SECRET}"):
            github = FakeGitHub([])
            self.assertEqual(self.run_script(github, extra)[0], 1)
            self.assertEqual(github.calls, [])


if __name__ == "__main__":
    unittest.main()
