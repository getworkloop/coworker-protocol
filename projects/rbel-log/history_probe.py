"""Time one in-memory ask after seeding a graph from an actual Echo exchange."""
import argparse
import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile
from time import perf_counter

from profile_echo import HERE, HOST


def seed(db, turns):
    # Expand the three real commit templates. Replace only checkpoint numbers,
    # retry IDs and the growing conversation list. Never write synthesized data.
    def render(x):
        if x is None:
            return "nil"
        if isinstance(x, str):
            return {"cwr-say-1": ",prompt-key", "reply-3": ",reply-key"}.get(x, json.dumps(x))
        tag, *items = x
        if tag == "symbol":
            return items[0]
        if tag == "integer":
            return {"2": ",posted", "3": ",work", "4": ",done"}.get(items[0], items[0])
        assert tag == "list"
        if items and items[0] == ["symbol", "message_refs"]:
            return "(message_refs ,refs)"
        return "(" + " ".join(map(render, items)) + ")"

    with sqlite3.connect(db) as conn:
        entries = [json.loads(row[0]) for row in conn.execute(
            "select entry from log where position>2 order by position")]
    assert entries[0][:2] == ["list", ["symbol", "batch"]]
    entries = entries[0][2:] + entries[1:]
    assert len(entries) == 3
    steps = []
    for entry, key in zip(entries, ["posted", "work", "done"]):
        if key != "work":
            steps.append(f"(set refs (append refs (list (list 'echo-graph 'message {key}))))")
        steps.append(f"(set rows (append `{render(entry[3])} rows) receipts (append `{render(entry[4])} receipts))")
    return f"""(let (checkpoint rows receipts . indexes) (cwr/get--graph-state runner/graph)
      (let refs nil
        (repeat {turns}
          (withs (posted (+ checkpoint 1) work (+ posted 1) done (+ work 1)
                  prompt-key (append "cwr-say-" (to-text checkpoint))
                  reply-key (append "reply-" (to-text work)))
            {' '.join(steps)}
            (set checkpoint done)))
        (xar (second runner/graph) (list checkpoint rows receipts))
        (list checkpoint (length refs) (length receipts))))""".replace("\n", " ")


def check_reversal(submit):
    # Run the opening steps of ask, then isolate the history reversal in next--response.
    steps = [
        ("message ID", "(set key (cwr/create--message-id runner/graph 'console (first (cwr/get--graph-state runner/graph))))"),
        ("send", """(set post (cwr/send--message runner/owner runner/thread
            (record/create 'send_id key 'text "hello") '(console)))"""),
        ("admission", """(cwr/request--invocation runner/owner 'echo 'respond_to--message
            (record/create 'request_id key 'source_message_ref (record/get post 'message_ref))
            '(console))"""),
        ("reverse graph records", "(reverse (second (cwr/get--graph-state runner/graph)))"),
    ]
    for label, form in steps:
        print(label, flush=True)
        assert submit("(do " + form.replace("\n", " ") + " 'ok)") == "=> ok"


def run(turns, reversal):
    if not __debug__ or turns < 0:
        raise ValueError("Use a nonnegative turn count and enable Python assertions")
    with tempfile.TemporaryDirectory() as tmp:
        db = Path(tmp) / "template.sqlite"
        cmd = [HOST, "--project", HERE.parent / "echo"]
        ask = """(ask 'echo "hello")"""
        subprocess.run([*cmd, db], input=ask + "\n", text=True, check=True)
        with subprocess.Popen([*cmd, Path(tmp) / "seed.sqlite"], stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, text=True) as p:
            def submit(form):
                print(form, file=p.stdin, flush=True)
                line = p.stdout.readline()
                if not line:
                    raise SystemExit(f"Host exited during {form[:32]} (status {p.wait()})")
                return line.strip()
            try:
                assert submit("(do (xdr (second runner/graph) nil) (set runner/sync (fn () nil) "
                              "runner/edit (fn (edit) (let (value entry) (graph-log/stage runner/draft "
                              "(cwr/get--graph-state runner/graph) edit) (xar (second runner/graph) "
                              "(cwr/get--graph-state runner/draft)) value))) nil)") == "=> nil"
                summary = submit(seed(db, turns))
                print(summary, flush=True)
                assert summary == f"=> ({1+3*turns} {2*turns} {3*turns})"
                if reversal:
                    return check_reversal(submit)
                start = perf_counter()
                reply = submit(ask)
                elapsed = perf_counter() - start
                assert reply == '=> "HELLO"', reply
                print(f"message {2*turns+2}: {elapsed:.4f} s")
            finally:
                p.stdin.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("turns", type=int)
    parser.add_argument("--reversal", action="store_true", help="Isolate the history reversal after admission")
    args = parser.parse_args()
    run(args.turns, args.reversal)
