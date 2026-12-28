# The repo's verbs, one word each: `just` lists them. A recipe is one line over a script, so the
# words outlive the tool beneath.

set positional-arguments

_default:
    @just --list

# Tests the eval harness, with a scripted agent in place of a model
test:
    python3 -m unittest discover -s evals/tests

# Runs, lists, validates or reports on the skill evals: just eval run --subject mutastic
eval *ARGS:
    @python3 -B evals/run.py "$@"
