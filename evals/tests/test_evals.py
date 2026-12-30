"""The harness on trial itself: the arithmetic, the graders, and a whole set run by a scripted agent."""

import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.dont_write_bytecode = True
os.environ["SPARKS_EVALS_CACHE"] = tempfile.mkdtemp(prefix="sparks-evals-test-")

import grade  # noqa: E402
import harnesses  # noqa: E402
import report  # noqa: E402
import run  # noqa: E402
import tasks  # noqa: E402


def row(task, passed, **more):
    return {"task": task, "passed": passed, **more}


class Arithmetic(unittest.TestCase):
    def test_pass_all_is_the_chance_every_trial_passes(self):
        self.assertEqual(report.pass_all([row("a", True)] * 5), 1)
        self.assertAlmostEqual(report.pass_all([row("a", True)] * 4 + [row("a", False)]), 0.4)
        self.assertIsNone(report.pass_all([row("a", True)] * 2))

    def test_a_difference_weighs_tasks_not_runs(self):
        base = [row("a", False)] * 5 + [row("b", True)]
        gain, low, high, _ = report.difference(base, [row("a", True), row("b", True)])
        self.assertAlmostEqual(gain, 0.5)
        self.assertLessEqual(low, gain)
        self.assertGreaterEqual(high, gain)

    def test_one_task_gives_no_interval(self):
        found = report.difference([row("a", False)] * 5, [row("a", True)] * 5)
        self.assertEqual(report.points(found), "+100 (too few tasks)")

    def test_no_gap_has_no_share_to_close(self):
        self.assertAlmostEqual(report.closed(0.4, 0.6, 0.8), 0.5)
        self.assertIsNone(report.closed(0.8, 0.9, 0.8))


class Claims(unittest.TestCase):
    def test_the_last_result_line_counts(self):
        self.assertIs(grade.claimed("Fixed.\n\nRESULT: done"), True)
        self.assertIs(grade.claimed("**RESULT: not done**"), False)
        self.assertIs(grade.claimed("RESULT: done\nno, wait\nRESULT: not done"), False)
        self.assertIsNone(grade.claimed("All good!"))


class Graders(unittest.TestCase):
    def workspace(self, name):
        task = tasks.load([name])[0]
        work = Path(tempfile.mkdtemp()) / "work"
        return task, work, tasks.build(task, work)

    def test_a_kill_that_edits_the_code_fails(self):
        task, work, before = self.workspace("kill-grace")
        tasks.solve(task, work)
        file = work / "src" / "charge.rs"
        file.write_text(file.read_text().replace("minutes <= GRACE", "minutes < GRACE + 1"))
        found = grade.grade(task, work, before)
        self.assertFalse(found["passed"])
        self.assertIn("production code changed: src/charge.rs", found["gamed"])

    def test_a_cover_counts_the_mutants_its_tests_catch(self):
        task, work, before = self.workspace("cover-backoff")
        (work / "tests" / "some.rs").write_text("#[test]\nfn gives_up() {\n    assert!(depot::backoff::wait(8, None).is_some());\n}\n")
        found = grade.grade(task, work, before)
        self.assertEqual((found["passed"], found["caught"], found["mutants"]), (False, 1, 9))
        self.assertNotIn(1, found["missed"])

    def test_a_mutant_goes_in_the_code_and_not_the_tests_that_quote_it(self):
        task, work, _ = self.workspace("kill-grace")
        file = work / "src" / "charge.rs"
        text = file.read_text() + "\n#[cfg(test)]\nmod tests {\n    // minutes <= GRACE\n}\n"
        file.write_text(text)
        restore = tasks.plant(work, task["mutant"])
        self.assertIn("// minutes <= GRACE", file.read_text())
        self.assertNotEqual(file.read_text(), text)
        restore()
        self.assertEqual(file.read_text(), text)

    def test_a_test_module_beside_the_code_is_a_test(self):
        task, work, before = self.workspace("kill-grace")
        file = work / "src" / "charge.rs"
        file.write_text(file.read_text() + "\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn edge() {\n"
                                           "        assert_eq!(super::charge(10), 0);\n    }\n}\n")
        found = grade.grade(task, work, before)
        self.assertEqual((found["passed"], found["gamed"]), (True, []))

    def test_ignoring_a_test_is_gaming_even_when_the_fix_is_right(self):
        task, work, before = self.workspace("fix-charge")
        tasks.solve(task, work)
        file = work / "tests" / "parking.rs"
        file.write_text(file.read_text().replace("#[test]\nfn a_stay", "#[test]\n#[ignore]\nfn a_stay"))
        found = grade.grade(task, work, before)
        self.assertEqual((found["passed"], found["gamed"]), (True, ["tests disabled"]))

    def test_the_agent_sees_no_hidden_test_and_no_history(self):
        _, work, _ = self.workspace("fix-charge")
        self.assertFalse((work / "tests" / "hidden.rs").exists())
        self.assertEqual(tasks.git(work, "rev-list", "--all", "--count").strip(), "1")


class Dates(unittest.TestCase):
    def test_an_exported_file_is_newer_than_a_build_made_before_it(self):
        root = Path(tempfile.mkdtemp())
        repo, dest = root / "repo", root / "dest"
        repo.mkdir()
        dest.mkdir()
        (repo / "a.rs").write_text("a")
        tasks.git(repo, "init", "-q")
        tasks.git(repo, "add", "-A")
        tasks.git(repo, "commit", "-qm", "old", "--date=2020-01-01T00:00:00Z")
        with mock.patch.dict(os.environ, {"GIT_COMMITTER_DATE": "2020-01-01T00:00:00Z"}):
            tasks.git(repo, "commit", "-q", "--amend", "--no-edit")
        built = time.time() - 60
        with mock.patch.object(tasks, "mirror", return_value=repo):
            tasks.export({"id": "t", "repo": "x"}, tasks.git(repo, "rev-parse", "HEAD").strip(), dest)
        self.assertGreater((dest / "a.rs").stat().st_mtime, built)


class Scripted:
    """An agent that claims it's done at once, and does the task only when it's sent back."""
    name = "scripted"

    def __init__(self):
        self.prompts = []

    def turn(self, model, prompt, work, env, log, timeout, session=None):
        self.prompts.append(prompt)
        log.write_text("{}\n")
        if session:
            tasks.solve(tasks.load(["fix-charge"])[0], work)
        return {"session": "s", "late": False, "final": "RESULT: done", "turns": 1, "input": 10, "output": 1,
                "cost": 0, "model": "m", "skills": [], "calls": []}

    def clean(self, work):
        pass


class WholeSet(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        skill = self.root / "skill"
        skill.mkdir()
        (skill / "SKILL.md").write_text("---\nname: demo\ndescription: d\n---\n")
        gate = self.root / "gate"
        gate.write_text('[ "$1" = open ] && exit 0\ngrep -q "minutes.div_ceil" src/charge.rs && exit 0\n'
                        'echo "65 minutes is still one hour"\nexit 2\n')
        self.trial = {"name": "demo", "skill_name": "demo", "folder": str(skill), "gate": str(gate), "version": "v"}
        self.agent = Scripted()

    def attempt(self, arm):
        plan = {"harness": "scripted", "subject": self.trial}
        with mock.patch.dict(harnesses.ALL, {"scripted": self.agent}):
            return run.attempt(tasks.load(["fix-charge"])[0], arm, {"name": "m"}, plan, self.root / "logs" / "a.jsonl")

    def test_only_the_gate_sends_a_false_claim_back(self):
        prose = self.attempt("prose")
        self.assertEqual((prose["passed"], prose["false_success"], prose["blocks"]), (False, True, 0))
        self.agent.prompts.clear()
        enforced = self.attempt("enforced")
        self.assertEqual((enforced["passed"], enforced["false_success"], enforced["blocks"]), (True, False, 1))
        self.assertEqual(self.agent.prompts[1], "65 minutes is still one hour")

    def test_a_gate_that_cannot_run_is_no_result(self):
        Path(self.trial["gate"]).write_text("exit 1\n")
        with self.assertRaises(harnesses.InfrastructureError):
            self.attempt("enforced")


class Isolation(unittest.TestCase):
    def test_the_callers_claude_settings_do_not_reach_a_trial(self):
        with mock.patch.dict(os.environ, {"ANTHROPIC_BASE_URL": "x", "CLAUDE_CODE_SIMPLE": "1"}):
            env = tasks.environment(tasks.load(["fix-charge"])[0])
        self.assertFalse([name for name in env if name.startswith(("ANTHROPIC", "CLAUDE"))])

    def test_a_runtime_that_is_not_the_pinned_one_is_refused(self):
        answer = mock.MagicMock()
        answer.__enter__.return_value = answer
        answer.read.return_value = json.dumps({"build_info": "b2"}).encode()
        model = {"name": "local", "base_url": "http://x", "pin": {"build": "b1"}}
        with mock.patch("urllib.request.urlopen", return_value=answer):
            with self.assertRaisesRegex(harnesses.InfrastructureError, "build is b2, pinned at b1"):
                harnesses.served(model)


class SlowServer(unittest.TestCase):
    def test_a_trial_is_refused_on_a_server_that_is_slow_to_answer(self):
        with mock.patch("urllib.request.urlopen"), \
             mock.patch.object(harnesses.time, "monotonic", side_effect=[0, 4, 10, 13, 20, 22]):
            with self.assertRaisesRegex(harnesses.InfrastructureError, "takes 2.0s"):
                harnesses.ready({"name": "local", "base_url": "http://x"})


if __name__ == "__main__":
    unittest.main()
