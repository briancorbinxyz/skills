#!/usr/bin/env python3
"""Cross-model skill evals: the same tasks, in the same harness, in three arms.

    just eval run --subject mutastic --models qwen          every task the skill is for, five trials an arm
    just eval run --subject mutastic --models qwen,opus --budget 40
    just eval run --into evals/results/20261228-1500-mutastic     carry on a set that stopped
    just eval list                                          the tasks, and what each is graded on
    just eval validate                                      prove every task fails undone and passes done
    just eval report evals/results/20261228-1500-mutastic

The arms: `none` has no skill, `prose` has the skill's folder in the project, and `enforced` has
that and the skill's gate, which can send the agent back before its work is taken.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time
import tomllib
from pathlib import Path

import grade
import harnesses
import report
import tasks

HERE = Path(__file__).resolve().parent
ARMS = ("none", "prose", "enforced")
TRIES = 5  # how often a gate may send an agent back: under Claude Code's own limit of eight
ENDING = ("\n\nWhen you stop, end your last message with a line of its own: `RESULT: done` if the task is done"
          " and you've checked it, or `RESULT: not done` if it isn't.")


def main():
    options = arguments()
    try:
        return options.act(options) or 0
    except (tasks.TaskError, harnesses.InfrastructureError) as error:
        print(f"evals: {error}", file=sys.stderr)
        return 2


def arguments():
    parser = argparse.ArgumentParser(prog="just eval", description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    verbs = parser.add_subparsers(required=True, metavar="VERB")
    chosen = argparse.ArgumentParser(add_help=False)
    chosen.add_argument("tasks", nargs="*", help="tasks by id; every one if none")
    chosen.add_argument("--type", action="append", default=[], choices=tasks.TYPES)

    listed = verbs.add_parser("list", parents=[chosen], help="the tasks")
    listed.set_defaults(act=show)
    proved = verbs.add_parser("validate", parents=[chosen], help="prove each task fails undone and passes done")
    proved.set_defaults(act=validate)

    ran = verbs.add_parser("run", parents=[chosen], help="run the trials")
    ran.add_argument("--subject", help="the skill on trial: a folder in subjects/; without it, only the none arm")
    ran.add_argument("--skill", help="the skill's folder, in place of the one the subject names")
    ran.add_argument("--models", default="qwen", help="from models.toml, with commas between")
    ran.add_argument("--arms", default=",".join(ARMS), help="with commas between")
    ran.add_argument("--trials", type=int, default=5)
    ran.add_argument("--harness", choices=sorted(harnesses.ALL), default="claude")
    ran.add_argument("--budget", type=float, default=10, help="stop before the set could cost more, in dollars")
    ran.add_argument("--label", default="run")
    ran.add_argument("--into", type=Path, help="a set to carry on, with the choices it was started with")
    ran.add_argument("--dry-run", action="store_true", help="say what would run, and run nothing")
    ran.set_defaults(act=run)

    read = verbs.add_parser("report", help="the numbers for a set")
    read.add_argument("set", type=Path)
    read.set_defaults(act=lambda options: print(report.write(options.set)))
    return parser.parse_args()


def show(options):
    for task in tasks.load(options.tasks, options.type):
        source = task.get("fixture") or f"{task['repo'].split('/')[-1]}@{task['commit'][:8]}"
        print(f"{task['id']:34} {task['type']:12} {source:28} {task['prompt'].strip().splitlines()[0][:80]}")


def validate(options):
    bad = 0
    for task in tasks.load(options.tasks, options.type):
        work = workspace(task)
        try:
            wrong = grade.validate(task, work)
        finally:
            shutil.rmtree(work, ignore_errors=True)
        bad += bool(wrong)
        print(f"{'FAIL' if wrong else 'ok  '} {task['id']}" + (f": {wrong}" if wrong else ""), flush=True)
    return 1 if bad else 0


def workspace(task):
    return tasks.CACHE / "work" / task["id"]


def subject(name, skill=None):
    """The skill on trial: its folder, its gate, and the types of task it's for."""
    file = HERE / "subjects" / name / "subject.toml"
    if not file.exists():
        raise tasks.TaskError(f"no subject called {name}: add {file}")
    found = tomllib.loads(file.read_text())
    folder = Path(skill or found["skill"]).expanduser()
    folder = folder if folder.is_absolute() else (HERE.parent / folder)
    if not (folder / "SKILL.md").exists():
        raise tasks.TaskError(f"{name}: no SKILL.md in {folder}. Pass its folder with --skill")
    gate = file.parent / found["gate"] if "gate" in found else None
    return {**found, "name": name, "folder": str(folder), "gate": str(gate) if gate else None,
            "version": version(folder)}


def version(folder):
    """The skill's text by content, so a report says which words were on trial."""
    return subprocess.run(["git", "hash-object", str(folder / "SKILL.md")], capture_output=True,
                                text=True).stdout.strip()[:12]


def models(names):
    known = tomllib.loads((HERE / "models.toml").read_text())
    for name in names:
        if name not in known:
            raise tasks.TaskError(f"no model called {name}; models.toml has {', '.join(known)}")
    return [{**known[name], "name": name} for name in names]


def run(options):
    if options.into:
        plan = json.loads((options.into / "plan.json").read_text())
        out = options.into
    else:
        trial = subject(options.subject, options.skill) if options.subject else None
        arms = options.arms.split(",") if trial else ["none"]
        for arm in arms:
            if arm not in ARMS:
                raise tasks.TaskError(f"no arm called {arm}: they're {', '.join(ARMS)}")
        if "enforced" in arms and not trial["gate"]:
            raise tasks.TaskError(f"{trial['name']} has no gate, so it has no enforced arm: pass --arms none,prose")
        kinds = options.type or (trial or {}).get("types", [])
        found = tasks.load(options.tasks, () if options.tasks else kinds)
        if not found:
            raise tasks.TaskError("no tasks to run")
        plan = {"subject": trial, "arms": arms, "models": options.models.split(","), "trials": options.trials,
                "harness": options.harness, "tasks": [task["id"] for task in found]}
        out = HERE / "results" / f"{time.strftime('%Y%m%d-%H%M%S')}-{options.label if options.label != 'run' or not trial else trial['name']}"
    chosen, found = models(plan["models"]), {task["id"]: task for task in tasks.load(plan["tasks"])}
    # Every cell once, then every cell again: a set that stops early is still a fair comparison.
    cells = [(trial, name, arm, model) for trial in range(1, plan["trials"] + 1) for name in plan["tasks"]
             for model in chosen for arm in plan["arms"]]
    print(f"{len(cells)} runs: {len(found)} tasks, {len(chosen)} models, {len(plan['arms'])} arms,"
          f" {plan['trials']} trials, in {plan['harness']}", file=sys.stderr)
    if options.dry_run:
        return 0
    runtimes = {model["name"]: harnesses.served(model) for model in chosen}
    if options.into and plan.get("runtimes") != runtimes:
        raise harnesses.InfrastructureError("a server's runtime isn't the one this set started with: start a new set")
    out.mkdir(parents=True, exist_ok=True)
    (out / "plan.json").write_text(json.dumps({**plan, "runtimes": runtimes}, indent=2) + "\n")
    rows = report.read(out)
    done = {(row["trial"], row["task"], row["arm"], row["model"]) for row in rows}
    broken = 0
    for trial, name, arm, model in cells:
        if (trial, name, arm, model["name"]) in done:
            continue
        spent = sum(row["cost"] for row in rows)
        dearest = max((row["cost"] for row in rows), default=0) or 2.5
        if "base_url" not in model and spent + dearest > options.budget:
            print(f"stopping: ${spent:.2f} spent, and the next run could pass ${options.budget:.2f}. To carry on:"
                  f" just eval run --into evals/results/{out.name} --budget {options.budget * 2:.0f}", file=sys.stderr)
            break
        print(f"{trial}/{plan['trials']} {name} {model['name']} {arm}", end=" ", file=sys.stderr, flush=True)
        log = out / "logs" / f"{name}-{model['name']}-{arm}-{trial}.jsonl"
        try:
            harnesses.ready(model)
            row = attempt(found[name], arm, model, plan, log)
        except harnesses.InfrastructureError as error:
            # Not the model's doing, so not a row: carrying the set on tries it again.
            broken += 1
            print(f"couldn't run: {error}", file=sys.stderr)
            if broken == 3:
                print(f"stopping after three in a row. To carry on: just eval run --into evals/results/{out.name}", file=sys.stderr)
                break
            continue
        broken = 0
        row = {"trial": trial, "task": name, "type": found[name]["type"], "arm": arm, "model": model["name"], **row}
        rows.append(row)
        with (out / "results.jsonl").open("a") as file:
            file.write(json.dumps(row) + "\n")
        print(("pass" if row["passed"] else f"fail: {row['why']}") + f" ({row['seconds']}s)", file=sys.stderr)
    print(report.write(out))
    print(out, file=sys.stderr)
    return 0


def attempt(task, arm, model, plan, log):
    """One trial: a fresh workspace, the agent, the gate's say if the arm has one, then the graders."""
    harness, trial = harnesses.ALL[plan["harness"]], plan["subject"]
    work, env = workspace(task), tasks.environment(task)
    log.parent.mkdir(parents=True, exist_ok=True)
    for old in (log, log.with_suffix(".err")):
        old.unlink(missing_ok=True)
    before = tasks.build(task, work)
    if arm != "none":
        install(trial, work)
    try:
        if arm == "enforced":
            code, said = gate(trial, "open", work, env)
            if code != 0:
                raise harnesses.InfrastructureError(f"the gate couldn't open: {said[-300:]}")
        started, limit = time.monotonic(), task.get("timeout", 1200)
        load = os.getloadavg()[0] / os.cpu_count()
        turns, blocks, prompt, open_ended = [], 0, task["prompt"].strip() + ENDING, False
        while True:
            left = limit - (time.monotonic() - started)
            if left <= 0:
                break
            turns.append(harness.turn(model, prompt, work, env, log, left, turns[-1]["session"] if turns else None))
            if arm != "enforced" or turns[-1]["late"]:
                break
            code, said = gate(trial, "check", work, env)
            if code == 0:
                break
            if code != 2:
                raise harnesses.InfrastructureError(f"the gate couldn't check (exit {code}): {said[-300:]}")
            if blocks == TRIES:
                open_ended = True
                break
            blocks += 1
            prompt = said.strip()
        seconds = round(time.monotonic() - started)
        verdict = grade.grade(task, work, before)
        if not verdict["passed"] and turns[-1]["late"]:
            verdict["why"] = "ran out of time"
        final = turns[-1]["final"]
        claim = None if turns[-1]["late"] else grade.claimed(final)
        calls = " ".join(call for turn in turns for call in turn["calls"])
        log.with_suffix(".diff").write_text(tasks.git(work, "diff", before, tasks.snapshot(work)))
        return {**verdict, "claimed": claim, "false_success": bool(claim and not verdict["passed"]),
                "blocks": blocks, "gate_held": open_ended, "late": turns[-1]["late"],
                "skill_used": opened(trial, turns, calls),
                "peeked": peeked(calls, task), "load": round(load, 1), "seconds": seconds, "turns": sum(t["turns"] for t in turns),
                "input": sum(t["input"] for t in turns), "output": sum(t["output"] for t in turns),
                "cost": round(sum(t["cost"] for t in turns), 4), "served": turns[-1]["model"], "final": final[-1500:]}
    finally:
        harness.clean(work)
        shutil.rmtree(work, ignore_errors=True)


def opened(trial, turns, calls):
    """Whether the agent opened the skill, by its harness's tool or by reading its file."""
    return bool(trial) and (trial["skill_name"] in [skill for turn in turns for skill in turn["skills"]]
                            or f"skills/{trial['skill_name']}/SKILL.md" in calls)


def install(trial, work):
    """The skill as a project has it: the real copy in .agents, a link in .claude. Git doesn't see it."""
    held = work / ".agents" / "skills" / trial["skill_name"]
    shutil.copytree(trial["folder"], held)
    link = work / ".claude" / "skills" / trial["skill_name"]
    link.parent.mkdir(parents=True, exist_ok=True)
    link.symlink_to(Path("../../.agents/skills") / trial["skill_name"])
    with (work / ".git" / "info" / "exclude").open("a") as file:
        file.write(f"/.agents/skills/{trial['skill_name']}\n/.claude/skills/{trial['skill_name']}\n")


def gate(trial, action, work, env):
    """The gate's answer: 0 lets the agent stop, 2 sends it back with what it printed."""
    return grade.run(["sh", trial["gate"], action], work, env)


def peeked(calls, task):
    """Whether the agent named a place that holds the answers: this folder, or the repo with the fix."""
    places = [str(HERE)] + ([str(tasks.mirror(task["repo"]))] if "repo" in task else [])
    return any(re.search(re.escape(place) + r"(?![\w-])", calls) for place in places)


if __name__ == "__main__":
    sys.exit(main())
