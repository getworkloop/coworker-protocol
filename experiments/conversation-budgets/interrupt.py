"""Stop disposable chat hosts at two store acknowledgements and count real sandbox starts.

Run python3 -B experiments/conversation-budgets/interrupt.py CHECKOUT NEW_OUTPUT_DIRECTORY.
Requires a built rbel-log and TEAMWORKLOOP_TITLE_WASM from the same checkout.
The injection lives solely in a temporary copy. The original checkout stays untouched.
"""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
import json
import os
from pathlib import Path
import shlex
import shutil
import signal
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

source, output = (Path(v).resolve() for v in sys.argv[1:])
sys.path.insert(0, str(source / "projects/teamworkloop"))
from test_coworkers import store_session


def inject(path, before, after):
    text = path.read_text()
    assert text.count(before) == 1, before
    path.write_text(text.replace(before, after))


def instrument(root):
    app = root / "projects/teamworkloop"
    shutil.copytree(source / "projects/teamworkloop", app)
    (root / "projects/rbel-log").symlink_to(source / "projects/rbel-log")
    # Keep the charge logic and its schema intact. Only instrument the OS boundary.
    integrations = Path("areas/rbel/integrations/typescript")
    shutil.copytree(source / integrations, root / integrations)
    for area in ("areas/cwr", "areas/cwp"):
        shutil.copytree(source / area, root / area)
    shutil.copy2(source / "areas/rbel/turns.rbel.md", root / "areas/rbel")
    inject(app / "io.ts", "if (reply !== null) pendingWrites = 0;", """
        if (reply !== null) pendingWrites = 0;
        if (reply !== null && storeKind === Deno.env.get("CRASH_AFTER")) {
          Deno.kill(Deno.pid, "SIGKILL");
        }""")
    worker = root / integrations / "sandbox_worker.ts"
    inject(worker, "const job = data.job;", """const job = data.job;
  if (!("form" in job)) {
    Deno.writeTextFileSync(Deno.env.get("LAUNCHES")!,
      JSON.stringify({args: job.args, maximum: job.maxSteps, grants: job.grants}) + "\\n",
      {append:true});
  }""")
    inject(worker, "port.postMessage({ result, remaining });", """
  if (Deno.env.get("DROP_READING")) remaining = undefined;
  port.postMessage({ result, remaining });""")
    return app


def decode(value):
    if not isinstance(value, list):
        return value
    tag, *parts = value
    if tag == "list":
        return [decode(v) for v in parts]
    if tag == "symbol":
        return parts[0]
    assert tag in ("integer", "number")
    return int(parts[0])


def inspect(db):
    charges, usage, replies, pending = [], [], {}, {}
    with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True)) as conn:
        for pos, entry in conn.execute("SELECT position,entry FROM log WHERE position>1 ORDER BY position"):
            row = decode(json.loads(entry))
            for op, checkpoint, changes, _ in row[1:] if row[0]=="batch" else [row]:
                assert op == "commit"
                for ref, version, readers, fields, *pins in changes or []:
                    data = dict(fields)
                    if ref[1] == "title-charge":
                        assert pins and readers == ["randall"]
                        charges.append(dict(key=ref[2], position=pos, version=version, data=data))
                    if ref[1] == "usage":
                        assert pins and readers == ["randall"]
                        usage.append(dict(key=ref[2], position=pos, version=version, data=data))
                    if ref[1] == "response":
                        pending[ref[2]] = data["state"]
                    if ref[1] == "message" and "fulfilled_invocation_ref" in data:
                        replies[ref[2]] = dict(source=data["reply_to_message_ref"][2],
                                               job=data["fulfilled_invocation_ref"][2], text=data["text"])
    return dict(charges=charges, usage=usage, replies=list(replies.values()), state=list(pending.values()))


def drive(app, home, stage, wait_for):
    folder = home / "room"
    env = dict(os.environ, PATH=str(home) + ":" + os.environ["PATH"],
               TEAMWORKLOOP_CODEX_HOME=str(home), LAUNCHES=str(home / "launches"))
    for key in ("TEAMWORKLOOP_CODEX_WORKSPACE", "TEAMWORKLOOP_UUID_REFS", "CRASH_AFTER", "DROP_READING"):
        env.pop(key, None)
    if stage in ("title-reading", "title-settle"):
        env["CRASH_AFTER"] = stage
    if stage == "missing":
        env["DROP_READING"] = "1"
    (home / "codex").write_text("#!/bin/sh\nexec deno run --no-lock --cached-only -A " +
                                shlex.quote(str(app / "test_budget_provider.ts")) + ' "$@"\n')
    (home / "codex").chmod(0o700)
    stdout = home / (stage + ".log")
    with stdout.open("w") as logs, subprocess.Popen(
        ["deno", "run", "--no-lock", "-A", app / "io.ts", "chat", "host", folder,
         "--port", "0", "--assistant"], stdout=logs, stderr=logs, env=env) as host:
        try:
            if wait_for == "crash":
                assert host.wait(timeout=240) == -signal.SIGKILL
            else:
                deadline = time.monotonic() + 240
                while host.poll() is None and time.monotonic() < deadline:
                    if wait_for in stdout.read_text():
                        break
                    time.sleep(0.2)
                else:
                    raise RuntimeError("host ended or timed out")
        except BaseException:
            print(stdout.read_text()[-1400:], file=sys.stderr)
            raise
        finally:
            if host.poll() is None:
                host.terminate()
                host.wait(timeout=20)


def exercise(app, seed, name):
    home = seed.parent / name
    shutil.copytree(seed / "room", home / "room")
    db = home / "room/launch.sqlite"
    drop = name == "missing"
    limited = name == "exhausted"
    crash = name.startswith("title-")
    limit = 655 if limited else 10000
    inputs = [["title", {"request_id":"repeat", "max_steps":limit}]] * 2 + [["read", {}]]
    with store_session(db, "coordinate-assistant") as call:
        room = call("create", "dan", "branch", "Design review", 1, 0)[1]
        sent = call("ask", "dan", "work", "@assistant budget " + json.dumps(inputs), room, 1)
        assert sent[1] == "queued"
        source_id = call("jobs")[1][4]
    settings = dict(issuer="randall", decision="test-1", valid_from=1, expires_at=4102444800000,
                    program_scope=room)
    (home / "room/title-budget.json").write_text(json.dumps(settings))
    drive(app, home, name, "crash" if crash else "Completed ")
    first = inspect(db)
    if crash:
        assert not first["replies"] and first["state"] == ["pending"]
        seq = ["claimed","measured"] + (["settled"] if name == "title-settle" else [])
        assert [row["data"]["state"] for row in first["charges"]] == seq
        drive(app, home, "resume", "Completed ")
    final = inspect(db)
    assert final["state"] == ["completed"], final
    # Open the actual graph again with normal startup recovery enabled.
    drive(app, home, "reopen", "Listening on ")
    assert inspect(db) == final
    calls = [json.loads(x) for x in (home / "launches").read_text().splitlines()]
    assert calls == [dict(args=["Design review"], maximum=limit, grants=[])], calls
    record, = [json.loads(x) for x in (home / "budget-actions.jsonl").read_text().splitlines()]
    reply, retry, usage = record["results"]
    assert reply == retry and reply["status_code"] == 200, record
    result = reply["body"]
    assert [v["data"]["state"] for v in final["charges"]] == (
        ["claimed"] if drop else ["claimed","measured","settled"])
    assert len({v["key"] for v in final["charges"]}) == 1
    charge = final["charges"][-1]["data"]
    if drop:
        assert result == dict(state="pending", request_id="repeat")
        assert final["usage"] == []
    else:
        spent = 655 if limited else 656
        assert result["spent"] == spent == limit - charge["remaining"]
        reading, = final["usage"]
        measured = final["charges"][1]
        assert (reading["position"], reading["version"]) == (measured["position"], measured["version"])
        assert reading["data"] == dict(operation=measured["key"], action="@assistant--read--budgeted_title",
                                       scope=room, unit="rbel_wasm_dispatch", amount=spent)
        assert result["state"] == ("exhausted" if limited else "settled")
    assert usage == dict(status_code=200, body=dict(unit="rbel_wasm_dispatch", used=0 if drop else spent))
    expected = "pending" if drop else "exhausted" if limited else "Design review"
    assert final["replies"] == [dict(text=expected, job=charge["job"], source=source_id)]
    report = dict(scenario=name, launches=calls, receipt=result, budget=usage["body"], before_resume=first, final=final)
    (output / (name + ".json")).write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print("PASS", name, result, flush=True)


if __name__ == "__main__":
    if not __debug__ or not Path(os.environ["TEAMWORKLOOP_TITLE_WASM"]).is_file():
        raise RuntimeError("Use an assertion-enabled interpreter and a metered sandbox image")
    output.mkdir()
    with TemporaryDirectory() as work:
        root = Path(work)
        app = instrument(root)
        seed = root / "seed"
        seed.mkdir()
        drive(app, seed, "bootstrap", "Listening on ")
        with ThreadPoolExecutor(max_workers=4) as pool:
            tasks = [pool.submit(exercise, app, seed, name)
                     for name in ("title-reading","title-settle","missing","exhausted")]
            for future in tasks:
                future.result()
