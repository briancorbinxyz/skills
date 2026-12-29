#!/usr/bin/env python3
"""Finds fix commits that make fair replay tasks, and prints one JSON line for each it tried.

    ./mine.py ~/Code/mutastic-rs --limit 40

A fix is fair when its tests build against the code from before it and at least one fails there,
and all of them pass with it. End-to-end suites are left out: they start builds of their own. Tests that don't build before the fix name something only the fix
adds, which no agent could guess from the prompt.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout


def changed(repo, commit):
    files = git(repo, "show", "--format=", "--name-only", "--diff-filter=AM", commit).split()
    # A crate's tests/ directory; a tests module inside src/ is neither: it's the fix's own.
    tests = [f for f in files if re.search(r"^(?!.*\bsrc/).*\btests/.*\.rs$", f)]
    sources = [f for f in files if re.search(r"(^|/)src/.*\.rs$", f) and not re.search(r"\btests(/.*)?\.rs$", f)]
    return sources, tests


def targets(tree, tests):
    """The cargo test targets the changed test files belong to, as (package, target, filter): a file
    that's a module of a target is run as that module, since the whole target can take minutes."""
    found = set()
    for test in tests:
        crate, rest = re.match(r"(?:(.*)/)?tests/(.*)$", test).groups()
        manifest = tree / (crate or ".") / "Cargo.toml"
        if not manifest.exists():
            continue
        name = re.search(r'^\s*name\s*=\s*"([^"]+)"', manifest.read_text(), re.M).group(1)
        if "/" not in rest:
            found.add((name, rest[:-3], ""))
        elif any((manifest.parent / "tests" / rest.split("/")[0]).with_suffix(end).exists() for end in (".rs", "")
                 if end or (manifest.parent / "tests" / rest.split("/")[0] / "main.rs").exists()):
            found.add((name, rest.split("/")[0], rest.split("/")[1].removesuffix(".rs")))
    return sorted(found)


def cargo(tree, target_dir, found, *more):
    names = [only for _, _, only in found]
    command = ["cargo", "test", *[x for p in sorted({p for p, _, _ in found}) for x in ("-p", p)],
               *[x for t in sorted({t for _, t, _ in found}) for x in ("--test", t)], *more,
               *(["--", *(name + "::" for name in names)] if all(names) and "--no-run" not in more else [])]
    try:
        done = subprocess.run(["nice", *command], cwd=tree, capture_output=True, text=True, timeout=600,
                              env={**os.environ, "CARGO_TARGET_DIR": str(target_dir), "CARGO_BUILD_JOBS": "3", "RUST_TEST_THREADS": "3"})
    except subprocess.TimeoutExpired:
        return None, "timed out"
    return done.returncode, done.stdout + done.stderr


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("repo", type=Path)
    parser.add_argument("--commit", action="append", default=[], help="try this one; the log's fixes if none")
    parser.add_argument("--limit", type=int, default=20, help="the most candidates to try")
    parser.add_argument("--max-sources", type=int, default=3, help="skip a fix that changes more source files")
    options = parser.parse_args()
    repo = options.repo.expanduser().resolve()
    work = Path(tempfile.mkdtemp(prefix="mine-"))
    tree, target_dir = work / "tree", work / "target"
    subprocess.run(["git", "clone", "-q", "--shared", "--no-checkout", str(repo), str(tree)], check=True)
    try:
        tried = 0
        for commit in (options.commit or
                       git(repo, "log", "origin/HEAD", "--no-merges", "--format=%H", "--grep=^fix").split()):
            commit = git(repo, "rev-parse", commit).strip()
            sources, tests = changed(repo, commit)
            if not options.commit and not (tests and 0 < len(sources) <= options.max_sources):
                continue
            if tried == options.limit:
                break
            tried += 1
            row = {"commit": commit, "subject": git(repo, "log", "-1", "--format=%s", commit).strip(),
                   "sources": sources, "tests": tests}
            git(tree, "checkout", "-qf", commit)
            git(tree, "clean", "-qfd")
            found = targets(tree, tests)
            row["targets"] = found
            if any(target == "e2e" for _, target, _ in found):
                # These start builds of their own, dozens at once: minutes a trial, and they swamp the machine.
                tried -= 1
                continue
            if not found:
                row["verdict"] = "no test target"
            else:
                after, said_after = cargo(tree, target_dir, found)
                git(tree, "checkout", "-qf", commit + "^")
                git(tree, "checkout", "-q", commit, "--", *tests)
                built, _ = cargo(tree, target_dir, found, "--no-run")
                before, said = cargo(tree, target_dir, found, "--no-fail-fast") if built == 0 else (built, "")
                row["failing"] = re.findall(r"^test (\S+) \.\.\. FAILED", said, re.M)
                row["verdict"] = ("fails with the fix" if after != 0 else "doesn't build before the fix" if built != 0
                                  else "fair" if before and row["failing"] else "passes before the fix")
                if after != 0:
                    row["said"] = said_after[-600:]
            print(json.dumps(row), flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
