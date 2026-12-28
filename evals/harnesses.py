"""The agents' harnesses, each driven the same way: start a session with a prompt, or carry it on.

A comparison holds the harness still and changes the model. Claude Code is the default because it
drives both a Claude model and a local llama-server; OpenCode is the second.
"""

import json
import os
import re
import shutil
import signal
import subprocess
import time
import urllib.request
from pathlib import Path

# What an agent may run unasked. Not the network: a replayed fix is public.
SHELL = ["cargo", "just", "mutastic", "./gradlew", "swift", "ls", "cat", "grep", "rg", "find", "head", "tail",
         "sed -n", "wc", "pwd", "git diff", "git status", "git log", "git show", "sh", "jq"]


class InfrastructureError(Exception):
    """The run says nothing about the model: no server, no login, no gate. It isn't counted."""


def key(model):
    name = model.get("key_env")
    if name and not os.environ.get(name):
        raise InfrastructureError(f"{model['name']} needs {name} set")
    return os.environ.get(name, "local") if name else "local"


def served(model):
    """What a local server is really running, held to the model's pin. Results from two runtimes
    aren't one result, so a runtime that isn't the pinned one stops the set."""
    if "base_url" not in model:
        return {}
    request = urllib.request.Request(model["base_url"] + "/props", headers={"Authorization": f"Bearer {key(model)}"})
    try:
        with urllib.request.urlopen(request, timeout=120) as answer:
            props = json.load(answer)
    except OSError as error:
        raise InfrastructureError(f"{model['name']}: no answer from {model['base_url']}: {error}") from error
    now = {"build": props.get("build_info"), "weights": Path(props.get("model_path", "")).name,
           "context": props.get("default_generation_settings", {}).get("n_ctx")}
    for name, pinned in model.get("pin", {}).items():
        if now.get(name) != pinned:
            raise InfrastructureError(f"{model['name']}: {name} is {now.get(name)}, pinned at {pinned}."
                                      " Change the pin in models.toml to start a new series")
    return now


STALLED = 600  # seconds with nothing new in the log: a server that hung, not a model that's slow


SLOW = 1.0  # seconds for a health check: past this, a trial would time the link and not the model


def ready(model):
    """Refuses a trial on a local server that's slow to answer at all. The first check may wake it."""
    if "base_url" not in model:
        return
    took = []
    for _ in range(3):
        start = time.monotonic()
        try:
            urllib.request.urlopen(model["base_url"] + "/health", timeout=30).close()
        except OSError as error:
            raise InfrastructureError(f"{model['name']}: no answer from {model['base_url']}: {error}") from error
        took.append(time.monotonic() - start)
    if min(took) > SLOW:
        raise InfrastructureError(f"{model['name']}: {model['base_url']} takes {min(took):.1f}s to answer a"
                                  " health check, so its runs would time out for the link's sake")


def spawn(command, work, env, log, timeout):
    """Runs an agent, its output kept in the log. True if it ran out of time, and all of it is stopped."""
    with log.open("a") as out, log.with_suffix(".err").open("a") as err:
        process = subprocess.Popen(command, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                                   start_new_session=True)
        try:
            end, heard, size = time.monotonic() + timeout, time.monotonic(), 0
            while time.monotonic() < end:
                try:
                    process.wait(timeout=2)
                    return False
                except subprocess.TimeoutExpired:
                    now = log.stat().st_size
                    if now != size:
                        heard, size = time.monotonic(), now
                    elif time.monotonic() - heard > STALLED:
                        raise InfrastructureError(f"nothing heard for {STALLED // 60} minutes")
            return True
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()


def events(log, start):
    with log.open() as lines:
        lines.seek(start)
        return [json.loads(line) for line in lines if line.startswith("{")]


class Claude:
    name = "claude"

    def turn(self, model, prompt, work, env, log, timeout, session=None):
        env = {**env, "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1"}
        if "base_url" in model:
            env |= {"ANTHROPIC_BASE_URL": model["base_url"], "ANTHROPIC_AUTH_TOKEN": key(model)}
            env |= {f"ANTHROPIC{which}_MODEL": model["model"] for which in
                    ("", "_DEFAULT_HAIKU", "_DEFAULT_SONNET", "_DEFAULT_OPUS")}
        command = ["claude", "-p", prompt, "--model", model["model"], "--output-format", "stream-json", "--verbose",
                   # The project's settings only: the user's plugins, hooks and servers aren't on trial.
                   "--setting-sources", "project", "--strict-mcp-config", "--permission-mode", "acceptEdits",
                   "--allowedTools", *[f"Bash({command}:*)" for command in SHELL], "Skill",
                   "--disallowedTools", "WebFetch", "WebSearch"]
        if session:
            command += ["--resume", session]
        start = log.stat().st_size if log.exists() else 0
        late = spawn(command, work, env, log, timeout)
        said = events(log, start)
        result = next((e for e in reversed(said) if e.get("type") == "result"), {})
        if not late and (not result or result.get("is_error") and result.get("num_turns", 0) <= 1):
            raise InfrastructureError(str(result.get("result") or log.with_suffix(".err").read_text()[-400:]))
        used = result.get("usage", {})
        tools = [part for e in said if e.get("type") == "assistant" for part in e["message"].get("content", [])
                 if part.get("type") == "tool_use"]
        first = next((e for e in said if e.get("subtype") == "init"), {})
        return {"session": result.get("session_id") or first.get("session_id"), "late": late,
                "final": result.get("result") or "", "turns": result.get("num_turns", 0),
                "input": sum(used.get(k, 0) for k in ("input_tokens", "cache_read_input_tokens",
                                                      "cache_creation_input_tokens")),
                "output": used.get("output_tokens", 0),
                "cost": 0 if "base_url" in model else result.get("total_cost_usd", 0),
                "model": first.get("model"),
                "skills": [t["input"].get("skill") for t in tools if t["name"] == "Skill"],
                "calls": [json.dumps(t["input"]) for t in tools]}

    def clean(self, work):
        """Claude Code keeps a directory's sessions under ~/.claude/projects: leave none there."""
        name = re.sub(r"[^A-Za-z0-9]", "-", str(work.resolve()))
        shutil.rmtree(Path.home() / ".claude" / "projects" / name, ignore_errors=True)


class OpenCode:
    name = "opencode"

    def turn(self, model, prompt, work, env, log, timeout, session=None):
        config = {"permission": {"external_directory": "deny", "webfetch": "deny", "websearch": "deny"}}
        provider = model["model"]
        if "base_url" in model:
            provider = f"local/{model['model']}"
            config["provider"] = {"local": {
                "npm": "@ai-sdk/openai-compatible", "name": "local",
                "options": {"baseURL": model["base_url"] + "/v1", "apiKey": "{env:SPARKS_EVALS_KEY}"},
                "models": {model["model"]: {"name": model["model"], "limit": {
                    "context": model.get("pin", {}).get("context", 65536), "output": 32768}}}}}
            env = {**env, "SPARKS_EVALS_KEY": key(model)}
        env = {**env, "OPENCODE_CONFIG_CONTENT": json.dumps(config)}
        command = ["opencode", "run", "--standalone", "--format", "json", "--auto", "-m", provider]
        if session:
            command += ["--session", session]
        start = log.stat().st_size if log.exists() else 0
        late = spawn([*command, prompt], work, env, log, timeout)
        parts = [(e.get("sessionID"), e.get("type"), e.get("part", {})) for e in events(log, start)]
        steps = [part for _, kind, part in parts if kind == "step_finish"]
        if not late and not steps:
            raise InfrastructureError(log.with_suffix(".err").read_text()[-400:] or "opencode said nothing")
        tools = [part for _, kind, part in parts if kind == "tool_use"]
        used = [step.get("tokens", {}) for step in steps]
        texts = [part.get("text", "") for _, kind, part in parts if kind == "text"]
        return {"session": next((s for s, _, _ in parts if s), session), "late": late,
                "final": texts[-1] if texts else "", "turns": len(steps),
                "input": sum(u.get("input", 0) + u.get("cache", {}).get("read", 0) + u.get("cache", {}).get("write", 0)
                             for u in used),
                "output": sum(u.get("output", 0) + u.get("reasoning", 0) for u in used),
                "cost": 0 if "base_url" in model else sum(step.get("cost", 0) for step in steps),
                "model": model["model"],
                "skills": [t["state"]["input"].get("id") or t["state"]["input"].get("name")
                           for t in tools if t.get("tool") == "skill"],
                "calls": [json.dumps(t.get("state", {}).get("input", {})) for t in tools]}

    def clean(self, work):
        pass


ALL = {harness.name: harness for harness in (Claude(), OpenCode())}
