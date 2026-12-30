"""The tasks: reading them, building each trial's fresh workspace, and solving one with its reference."""

import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
CACHE = Path(os.environ.get("SPARKS_EVALS_CACHE", Path.home() / ".cache" / "sparks-evals"))
TYPES = ("kill-mutant", "cover", "fix-bug", "replay", "custom")
FIELDS = {"id", "type", "prompt", "fixture", "repo", "commit", "wip", "bug", "mutant", "mutants", "hidden",
          "hidden_from", "hidden_paths", "check", "reference", "protected", "timeout", "notes"}


class TaskError(Exception):
    """A task that's written wrong, said so before anything is run."""


def load(names=(), kinds=()):
    """Every task, or those named or of the types given, in the order the files hold them."""
    found = []
    for file in sorted((HERE / "tasks").glob("*/task.toml")):
        task = tomllib.loads(file.read_text())
        task["dir"] = file.parent
        verify(task)
        found.append(task)
    known = {task["id"] for task in found}
    missing = [name for name in names if name not in known]
    if missing:
        raise TaskError(f"no task called {', '.join(missing)}. To see them all: just eval list")
    return [t for t in found if (not names or t["id"] in names) and (not kinds or t["type"] in kinds)]


def verify(task):
    where = task["dir"].name
    unknown = set(task) - FIELDS - {"dir"}
    if unknown:
        raise TaskError(f"{where}: unknown field {', '.join(sorted(unknown))}")
    for field in ("id", "type", "prompt", "check"):
        if not task.get(field):
            raise TaskError(f"{where}: needs {field}")
    if task["id"] != where:
        raise TaskError(f"{where}: its id is {task['id']}; name the folder the same")
    if task["type"] not in TYPES:
        raise TaskError(f"{where}: type is one of {', '.join(TYPES)}, not {task['type']}")
    if ("fixture" in task) == ("repo" in task):
        raise TaskError(f"{where}: needs a fixture, or a repo and commit, and not both")
    needs = {"kill-mutant": ["mutant", "reference"], "cover": ["mutants", "reference"], "fix-bug": ["bug", "hidden"],
             "replay": ["repo", "commit", "hidden_paths"], "custom": ["reference"]}[task["type"]]
    for field in needs:
        if field not in task:
            raise TaskError(f"{where}: a {task['type']} task needs {field}")


def git(work, *args):
    done = subprocess.run(["git", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null",
                           "-c", "user.name=eval", "-c", "user.email=eval@localhost", *args],
                          cwd=work, capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f"git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout


def mirror(repo):
    """A local copy of a public repo, fetched once: a checkout beside this one if there is one."""
    name = repo.rstrip("/").split("/")[-1].removesuffix(".git")
    beside = Path(os.environ.get("SPARKS_EVALS_REPOS", Path.home() / "Code")) / name
    if (beside / ".git").exists():
        return beside
    held = CACHE / "repos" / name
    if not held.exists():
        held.parent.mkdir(parents=True, exist_ok=True)
        print(f"cloning {repo}", file=sys.stderr)
        subprocess.run(["git", "clone", "-q", "--bare", repo, str(held)], check=True)
    return held


def export(task, commit, dest, paths=()):
    """A commit's files, or some of them, without its history: the fix is in the history."""
    source = mirror(task["repo"])
    if subprocess.run(["git", "-C", str(source), "cat-file", "-e", commit + "^{commit}"],
                      capture_output=True).returncode:
        raise TaskError(f"{task['id']}: {source} has no commit {commit[:12]}. To get it: git -C {source} fetch")
    archive = subprocess.Popen(["git", "-C", str(source), "archive", commit, *paths], stdout=subprocess.PIPE)
    # -m: dated now. An archive's files carry the commit's date, and cargo, seeing files older than
    # its last build, would grade that build in place of this workspace.
    subprocess.run(["tar", "-x", "-m", "-C", str(dest)], stdin=archive.stdout, check=True)
    if archive.wait():
        raise TaskError(f"{task['id']}: couldn't read {commit[:12]} from {source}")


def edit(work, change):
    """One exact replacement, which must match once: a task whose code moved says so."""
    file = work / change["file"]
    text = file.read_text()
    if text.count(change["old"]) != 1:
        raise TaskError(f"{change['file']}: {change['old']!r} is there {text.count(change['old'])} times, not once")
    file.write_text(text.replace(change["old"], change["new"]))


def plant(work, change):
    """Puts a mutant in the code, and not in a Rust test module below it, which may quote the same
    line. Gives back what takes it out again."""
    file = work / change["file"]
    text = file.read_text()
    module = re.search(r"^\s*#\[cfg\(test\)\]", text, flags=re.M)
    code, rest = (text[:module.start()], text[module.start():]) if module else (text, "")
    if code.count(change["old"]) != 1:
        raise TaskError(f"{change['file']}: {change['old']!r} is there {code.count(change['old'])} times, not once")
    file.write_text(code.replace(change["old"], change["new"]) + rest)
    return lambda: file.write_text(text)


def lay(source, work):
    shutil.copytree(source, work, dirs_exist_ok=True, copy_function=shutil.copy)  # dated now, too


def build(task, work):
    """A fresh workspace as the agent finds it, and the tree everything it does is measured from."""
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    if "fixture" in task:
        shutil.copytree(HERE / "fixtures" / task["fixture"], work, dirs_exist_ok=True,
                        ignore=shutil.ignore_patterns("target", "build", ".gradle"))
    else:
        export(task, task["commit"] + ("^" if task["type"] == "replay" else ""), work)
    if "bug" in task:
        edit(work, task["bug"])
    git(work, "init", "-q", "-b", "main")
    if "wip" in task:  # work in progress: committed empty, so all of the file is the task's change
        text = (work / task["wip"]).read_text()
        (work / task["wip"]).write_text("")
        git(work, "add", "-A")
        git(work, "commit", "-qm", "start")
        (work / task["wip"]).write_text(text)
    else:
        git(work, "add", "-A")
        git(work, "commit", "-qm", "start")
    return snapshot(work)


def snapshot(work):
    """The working tree as a git tree, untracked files too, with the index left as it was."""
    index = work / ".git" / "eval-index"
    env = {**os.environ, "GIT_INDEX_FILE": str(index)}
    try:
        subprocess.run(["git", "add", "-A"], cwd=work, env=env, check=True, capture_output=True)
        return subprocess.run(["git", "write-tree"], cwd=work, env=env, check=True,
                              capture_output=True, text=True).stdout.strip()
    finally:
        index.unlink(missing_ok=True)


def hide(task, work):
    """Lays the held-back tests over what the agent left: only now does the workspace have them."""
    if "hidden" in task:
        lay(task["dir"] / task["hidden"], work)
    if "hidden_paths" in task:
        export(task, task.get("hidden_from", task["commit"]), work, task["hidden_paths"])


def solve(task, work):
    """Does the task as its reference does, to prove it can be done and the graders agree."""
    if task["type"] == "fix-bug" and "reference" not in task:
        edit(work, {"file": task["bug"]["file"], "old": task["bug"]["new"], "new": task["bug"]["old"]})
    elif task["type"] == "replay":
        export(task, task["commit"], work)
    else:
        lay(task["dir"] / task["reference"], work)


def environment(task, graded=False):
    """What a command in the workspace runs with. A real repo keeps its build between trials, since
    a cold build is minutes; the graders have their own, so no hidden test is left in the agent's."""
    env = {key: value for key, value in os.environ.items() if not key.startswith(("ANTHROPIC", "CLAUDE"))}
    if "repo" in task:
        name = task["repo"].rstrip("/").split("/")[-1]
        env["CARGO_TARGET_DIR"] = str(CACHE / ("graded" if graded else "target") / name)
    return env
