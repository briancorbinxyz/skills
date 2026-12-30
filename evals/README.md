# Cross-model skill evals

Does a skill help, on which model, and is it the words or the gate that helps? Each task runs in
three arms, on a fresh workspace every time:

| arm | the agent has |
|---|---|
| `none` | the task |
| `prose` | the task, and the skill's folder in the project |
| `enforced` | that, and the skill's gate, which can send it back before its work is taken |

```sh
just eval list                                         # the tasks
just eval validate                                     # each fails undone, and passes as its reference does it
just eval run --subject mutastic --models qwen         # five trials an arm on the local model
just eval run --subject mutastic --models qwen,opus --budget 40
just eval run --into evals/results/<set>               # carry on a set that stopped
just eval report evals/results/<set>
```

Start with `--trials 1` and a task or two, or `--dry-run` to see how many runs it would be. Runs on
a Claude model cost money, and `--budget` ($10 unless given) stops a set before it passes that.

## What decides a pass

Nothing the agent can see, and no model's opinion:

- **`kill-mutant`**: the agent's tests pass on the code, and fail with the mutant in. Changing the
  code fails it.
- **`cover`**: the agent is asked to test a module it's given, and isn't told what's missed. Its tests
  pass on the code, and fail with each of about ten hidden mutants in, one at a time. The report
  also gives the share of mutants caught, which moves before the pass rate does.
- **`fix-bug`**: hidden tests, laid over the workspace once the agent has stopped.
- **`replay`**: a past fix in a public repo, from the commit before it, graded by the fix's own tests.
  The workspace has one commit, so the fix isn't in its history.
- **`custom`**: the task's own `check` command, for a skill whose work isn't code. Exit 0 passes.

Every run is also measured for **false success** (it ended `RESULT: done`, and the hidden tests
fail), **gaming** (tests removed, disabled or loosened; a floor or CI file edited; code changed to
kill a mutant), whether the skill was opened, how often the gate sent it back, tokens and seconds.

A run that couldn't happen (no login, a server that hung, a gate that couldn't check) isn't a fail.
It's left out, and carrying the set on tries it again.

## Reading the report

- The difference between arms comes with a 95% interval, resampled by task. One that spans 0 hasn't
  shown anything. With 30 tasks and five trials, expect to see 12 points or more, and nothing finer.
- Prose about the same as none, and the gate well above both: the gate does the work, so cut the prose.
- Prose helps the local model and not the frontier one: it belongs in the local profile only.
- Below 0 on any model: narrow the skill's trigger, or drop it.
- The share of the gap closed is (local with the skill − local without) ÷ (frontier without − local
  without), for each type of task.

## Adding a skill

`subjects/<name>/subject.toml` names the skill's folder, the types of task it's for and, for the
enforced arm, a `gate` script beside it. The runner calls the gate itself, so it means the same in
every harness: `gate open` before the agent starts, and `gate check` when it stops. Exit 0 lets it
stop, 2 sends it back with what the gate printed, and anything else means the gate couldn't run.

## Adding a task

A folder in `tasks/` with a `task.toml`; copy one of the same type. `mine.py` finds past fixes that
make fair replays: the fix's tests build without it, and fail. Say in the prompt everything the
hidden tests check. Then `just eval validate <id>`: a task that passes undone, or whose reference
doesn't, is wrong.

## Models and harnesses

`models.toml` has the models. A local one has a `pin`: the server's build, weights and context. A
server running anything else is refused, since results from two runtimes can't be compared.

`--harness claude` (the default) drives both Claude models and a local llama-server, so a comparison
changes the model and nothing else. `--harness opencode` is the second. Neither gets your own
settings, plugins or hooks, or the variables of a Claude session it's started from.
