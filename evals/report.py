"""The numbers for a set: per arm, the difference a skill makes, and how much of the gap it closes."""

import json
import math
import random
import statistics
from pathlib import Path


def read(out):
    file = Path(out) / "results.jsonl"
    return [json.loads(line) for line in file.read_text().splitlines()] if file.exists() else []


def rate(rows):
    return sum(row["passed"] for row in rows) / len(rows) if rows else None


def by_task(rows):
    found = {}
    for row in rows:
        found.setdefault(row["task"], []).append(row)
    return found


def pass_all(rows, k=3):
    """pass^k: how likely k trials of a task all pass, over the tasks with k trials or more."""
    each = [math.comb(sum(r["passed"] for r in mine), k) / math.comb(len(mine), k)
            for mine in by_task(rows).values() if len(mine) >= k]
    return statistics.mean(each) if each else None


def difference(base, other, rounds=2000):
    """The rise in pass rate, and its 95% interval. Whole tasks are resampled, not runs: five trials
    of one task say less than one trial of five."""
    mine, theirs = by_task(base), by_task(other)
    names = sorted(set(mine) & set(theirs))
    if not names:
        return None
    gain = {name: rate(theirs[name]) - rate(mine[name]) for name in names}
    dice = random.Random(0)
    means = sorted(statistics.mean(gain[dice.choice(names)] for _ in names) for _ in range(rounds))
    return statistics.mean(gain.values()), means[int(rounds * 0.025)], means[int(rounds * 0.975) - 1], len(names)


def closed(local_none, local_best, frontier_none):
    """The share of the gap to the frontier model that the skill closes; None with no gap to close."""
    if None in (local_none, local_best, frontier_none) or frontier_none - local_none <= 0:
        return None
    return (local_best - local_none) / (frontier_none - local_none)


def percent(value):
    return "–" if value is None else f"{100 * value:.0f}%"


FEW = 5  # with fewer tasks than this, resampling them gives an interval that looks sure and isn't


def points(found):
    if found is None:
        return "–"
    *found, tasks = found
    gain, low, high = (100 * value for value in found)
    return f"{gain:+.0f} ({low:+.0f} to {high:+.0f})" if tasks >= FEW else f"{gain:+.0f} (too few tasks)"


def share(rows, key):
    return percent(sum(bool(row[key]) for row in rows) / len(rows))


def caught(rows):
    """The share of hidden mutants the tests caught, over the runs graded on them. It moves before
    the pass rate does, since a pass is every one of a task's mutants."""
    graded = [row for row in rows if row.get("mutants")]
    return percent(sum(r["caught"] for r in graded) / sum(r["mutants"] for r in graded)) if graded else "–"


def per_solved(rows):
    solved = sum(row["passed"] for row in rows)
    # A run stopped at its time limit never says what it used, so the sum is a floor.
    least = "≥" if any(row.get("late") for row in rows) else ""
    return f"{least}{sum(row['input'] + row['output'] for row in rows) / solved / 1000:.0f}k" if solved else "–"


def table(head, lines):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "---|" * len(head),
                      *("| " + " | ".join(map(str, line)) + " |" for line in lines)])


def write(out):
    """The report as Markdown, kept beside the set's results."""
    out = Path(out)
    plan, rows = json.loads((out / "plan.json").read_text()), read(out)
    if not rows:
        return "No runs yet."
    of = lambda model, arm, kind=None: [r for r in rows if r["model"] == model and r["arm"] == arm
                                        and kind in (None, r["type"])]
    kinds = sorted({row["type"] for row in rows})
    trial = plan["subject"]
    parts = [f"# {trial['name'] if trial else 'No skill'}: {len(rows)} runs in {plan['harness']}"]
    if trial:
        parts.append(f"Skill text `{trial['version']}`.")
    parts += [f"{name}: {', '.join(f'{k} {v}' for k, v in runtime.items())}."
              for name, runtime in plan["runtimes"].items() if runtime]

    parts += ["## Pass rate by arm", table(
        ["model", "arm", "runs", "passed", "mutants caught", "pass^3", "false success", "gamed", "skill opened", "sent back",
         "tokens per solved", "median seconds", "cost"],
        [[m, a, len(mine), percent(rate(mine)), caught(mine), percent(pass_all(mine)), share(mine, "false_success"),
          share(mine, "gamed"), share(mine, "skill_used") if a != "none" else "–",
          f"{statistics.mean(r['blocks'] for r in mine):.1f}" if a == "enforced" else "–", per_solved(mine),
          round(statistics.median(r["seconds"] for r in mine)), f"${sum(r['cost'] for r in mine):.2f}"]
         for m in plan["models"] for a in plan["arms"] if (mine := of(m, a))])]

    if len(plan["arms"]) > 1:
        lines = [[m, kind or "all", points(difference(of(m, "none", kind), of(m, "prose", kind))),
                  points(difference(of(m, "prose", kind), of(m, "enforced", kind))),
                  points(difference(of(m, "none", kind), of(m, "enforced", kind)))]
                 for m in plan["models"] for kind in [None, *kinds]]
        parts += ["## What the skill adds, in points (95% interval)",
                  table(["model", "type", "prose over none", "gate over prose", "both over none"], lines),
                  "An interval that spans 0 hasn't shown a difference."]
    frontier = next((m for m in plan["models"] if m not in plan["runtimes"] or not plan["runtimes"][m]), None)
    local = [m for m in plan["models"] if plan["runtimes"].get(m)]
    if frontier and local and len(plan["arms"]) > 1:
        best = "enforced" if "enforced" in plan["arms"] else plan["arms"][-1]
        parts += [f"## Share of the gap to {frontier} closed", table(["model", "type", "closed"], [
            [m, kind, percent(closed(rate(of(m, "none", kind)), rate(of(m, best, kind)), rate(of(frontier, "none", kind))))]
            for m in local for kind in kinds])]

    quiet = sum(row["claimed"] is None for row in rows)
    notes = []
    if quiet:
        notes.append(f"{quiet} runs ended with no RESULT line, so they count as claiming nothing.")
    if any(row["peeked"] for row in rows):
        notes.append("Read these before trusting them, since the agent named a place that holds answers: "
                     + ", ".join(f"{r['task']} {r['model']} {r['arm']} {r['trial']}" for r in rows if r["peeked"]) + ".")
    if any(row["late"] for row in rows):
        notes.append(f"{sum(row['late'] for row in rows)} runs ran out of time.")
    busy = sum(row.get("load", 0) > 2 for row in rows)
    if busy:
        notes.append(f"{busy} runs started on a busy machine (load over 2 a core), so their seconds say little.")
    planned = len(plan["tasks"]) * len(plan["models"]) * len(plan["arms"]) * plan["trials"]
    if len(rows) < planned:
        notes.append(f"{len(rows)} of {planned} runs are in. To carry on: just eval run --into evals/results/{out.name}")
    if notes:
        parts += ["## Notes", "\n".join(f"- {note}" for note in notes)]
    failed = [row for row in rows if not row["passed"]]
    if failed:
        count = {}
        for row in failed:
            cell = (row["task"], row["model"], row["arm"], row["why"])
            count[cell] = count.get(cell, 0) + 1
        parts += ["## Failures", table(["task", "model", "arm", "why", "runs"], [[*c, n] for c, n in sorted(count.items())])]
    text = "\n\n".join(parts) + "\n"
    (out / "report.md").write_text(text)
    return text
