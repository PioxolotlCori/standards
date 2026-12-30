#!/usr/bin/env python3
"""Move an existing service from one `.woodpecker.yaml` to the four workflows of the template (.woodpecker/).
Usage: python templates/split-pipeline.py <clone of the service>

Takes the workflows of the template, puts in the names of the service and carries over what the service added to the old
file: `services`, its own images, variables and first commands of `check`, its own steps of the checks. What it cannot
place safely it prints as TODO and ends with code 1; then finish by hand. It changes files only, no commit and no push.
Remove this script when every service has `.woodpecker/`."""
import difflib
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
OLD_TEMPLATE = "283e849"  # the last commit of standards with templates/rust-service/.woodpecker.yaml
IMAGE_STEPS = {"build", "image-build", "image", "image-date", "digest", "image-scan-and-sbom", "main-revision", "main-order", "tag-main"}
TEXTS = [
    ("woodpecker-cli:v3.21.0 lint .woodpecker.yaml", "woodpecker-cli:v3.21.0 lint .woodpecker"),
    ("cargo-nextest in .woodpecker.yaml", "cargo-nextest in .woodpecker/"),
    ("Dockerfile and .woodpecker.yaml", "Dockerfile and .woodpecker/"),
]


def steps(text):
    """name -> text of the step, without the comment above the next one"""
    parts = re.split(r"(?m)^  - name: ", text[text.index("\nsteps:\n"):])[1:]
    return {part.split("\n", 1)[0]: re.sub(r"\n+(  #.*\n*)*$", "\n", "  - name: " + part) for part in parts}


def comment_above(text, step):
    before = text[: text.index(f"\n  - name: {step}\n") + 1]
    return re.search(r"((?:  #.*\n)*)$", before).group(1)


def place(text, anchor, new):
    if text.count(anchor) != 1:
        sys.exit(f"the template changed, not found once: {anchor!r}")
    return text.replace(anchor, new + anchor)


def readme_paragraph(text):
    """what README.md of the template says about the pipeline"""
    return re.search(r"(?ms)^Potok CI.*?\n(?=\n)", text).group(0)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    repo = pathlib.Path(sys.argv[1])
    old_file = repo / ".woodpecker.yaml"
    old = old_file.read_text()
    found = re.search(r"(?m)^      repo: pioxolotlcori/(\S+)$", old)
    if not found:
        sys.exit("this pipeline makes no image: nothing to split (caches by hand)")
    name = found.group(1)

    def named(text):
        return text.replace("cori-service-template", name).replace("service-template", name)

    def old_template(file):
        git = ["git", "-C", str(HERE), "show", f"{OLD_TEMPLATE}:templates/rust-service/{file}"]
        return subprocess.run(git, check=True, capture_output=True, text=True).stdout

    base = named(old_template(".woodpecker.yaml"))
    new = {path.name: named(path.read_text()) for path in sorted((HERE / "rust-service/.woodpecker").glob("*.yaml"))}
    ci, todo = new["ci.yaml"], []
    old_steps, base_steps = steps(old), steps(base)

    services = re.search(r"(?ms)^(?:#[^\n]*\n)*services:\n.*?(?=^steps:\n)", old)
    if services:
        ci = place(ci, "steps:\n", services.group(0))
    for image in re.findall(r"(?m)^(?:  #.*\n)?  - &\w+ \S+@sha256:\w+$", old):
        if re.search(r"&(\w+)", image).group(1) not in re.findall(r"&(\w+)", base):
            ci = place(ci, "  # Compilation cache: named", image + "\n")

    # own lines of `check`: variables and the commands before the first command of the template
    lines = [line for line in old_steps["check"].splitlines() if line not in base_steps["check"].splitlines()]
    env = [line for line in lines if re.match(r"      [A-Z_]+: ", line)]
    # only what stood before the first command of the template: anything later may compile, and in the new `check` this
    # place is before the lock and the cleaning of the shared volume, so such a line goes to a person (TODO)
    first = old_steps["check"].split("      - rustup component add", 1)[0].splitlines()
    commands = [line for line in lines if re.match(r"      (- |#)", line) and line in first]
    if env:
        ci = place(ci, "      CARGO_TARGET_DIR: /cache/target\n", "\n".join(env) + "\n")
    if commands:
        ci = place(ci, "      - rustup component add rustfmt clippy\n", "\n".join(commands) + "\n")
    if rest := set(lines) - set(env) - set(commands) - {"    environment:"}:
        todo.append("check: " + repr(sorted(rest)))

    # own steps of the checks
    for step, text in old_steps.items():
        if step in base_steps or step in IMAGE_STEPS:
            continue
        ci = place(ci, "  # Released binary with a checked digest instead", comment_above(old, step) + text + "\n")
        if re.search(r"target/|dist/|cargo ", comment_above(old, step) + text):
            todo.append(f"step {step}: it reads or builds files; they are now in /cache/target or in another workflow")
    new["ci.yaml"] = ci

    # changes of the service inside other steps of the template: shown, not guessed
    for step, text in old_steps.items():
        if step == "check" or (step not in base_steps and step != "image-date"):
            continue
        if step == "masz" and "parent=" not in text:
            continue  # the version from before 29.12.2026, replaced by the template
        changed = list(difflib.unified_diff(base_steps.get(step, "").splitlines(), text.splitlines(), lineterm="", n=0))[2:]
        changed = [line for line in changed if line[0] in "+-" and (step not in IMAGE_STEPS or "depends_on:" not in line)]
        if changed:
            todo.append(f"step {step} differs from the old template:\n    " + "\n    ".join(changed))

    target = repo / ".woodpecker"
    target.mkdir(exist_ok=True)
    for file, text in new.items():
        (target / file).write_text(text)
    old_file.unlink()

    texts = [(readme_paragraph(old_template("README.md")), readme_paragraph((HERE / "rust-service/README.md").read_text())), *TEXTS]
    for path in (repo / "README.md", repo / "renovate.json5"):
        if path.exists():
            text = path.read_text()
            for before, after in texts:
                text = text.replace(before, after)
            path.write_text(text)
    grep = ["git", "-C", str(repo), "grep", "-nF", ".woodpecker.yaml", "--", ":!openspec/changes/archive"]
    todo += [f"mentions the old file: {line}" for line in subprocess.run(grep, capture_output=True, text=True).stdout.splitlines()]

    print(f"{name}: wrote {', '.join(sorted(new))} in {target}")
    for item in todo:
        print("TODO", item)
    return 1 if todo else 0


if __name__ == "__main__":
    sys.exit(main())
