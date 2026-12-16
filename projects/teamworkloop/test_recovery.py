"""Exercise CWR through the compiled RBel log host in three fresh processes."""
import sqlite3
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HOST = ROOT / "projects/rbel-log/target/debug/rbel-log"
DOC = Path(__file__).with_name("recovery.rbel.md").resolve()


def run(database, document=DOC):
    return subprocess.run([HOST, database, document], cwd=ROOT, capture_output=True,
                          text=True, timeout=180)


def entries(database):
    with sqlite3.connect(database) as db:
        return db.execute("SELECT position, entry FROM log ORDER BY position").fetchall()


with tempfile.TemporaryDirectory() as directory:
    database = Path(directory) / "graph.sqlite"
    for expected in ("model 2", "model 4"):
        result = run(database)
        assert result.returncode == 0 and result.stdout == expected, result
    history = entries(database)
    assert len(history) > 1
    replay = run(database)
    assert replay.returncode == 0 and replay.stdout == "4", replay
    assert entries(database) == history
    wrong = Path(directory) / "wrong.rbel.md"
    wrong.write_text(DOC.read_text().replace('"demo-v1"', '"demo-v2"'))
    rejected = run(database, wrong)
    assert rejected.returncode != 0 and "wrong-graph-log" in rejected.stderr, rejected
    assert entries(database) == history
    print("Passed restart, reply links, stale writes, retries, replay and revision checks.")

    # Exercise the reader after the restart checks. Only this disposable log
    # receives a synthetic retry receipt and an invalid final entry.
    incremental = Path(directory) / "incremental.rbel.md"
    incremental.write_text(DOC.read_text() + """
```rbel code=incremental
(set view (fresh))
(set refresh (graph-log/reader view "log" "demo-v1"))
(def snapshot () (cwr/get--graph-state view))
(set initial (snapshot) start (refresh))
(unless (id initial (snapshot)) (err 'replayed-history))
(unless (id (eif problem (create-thread view) problem nil) 'read-only-graph)
  (err 'reader-accepted-write))
(create-thread graph)
(unless (and (id initial (snapshot)) (= (refresh) (+ 1 start))
             (= (first (snapshot)) (checkpoint)))
  (err 'wrong-incremental-state))
(set receipt (list 'commit (checkpoint) nil '(retry)))
(set pos (log/append "log" (refresh) receipt))
(unless (and (= pos (refresh)) (id 'retry (first (third (snapshot)))))
  (err 'missing-receipt))
(set stable (snapshot))
(log/append "log" (log/append "log" pos receipt) '(commit 0 nil nil))
(unless (and (id (eif problem (refresh) problem nil) 'invalid-graph-commit)
             (id stable (snapshot)))
  (err 'partial-refresh))
```
""")
    result = run(database, incremental)
    assert result.returncode == 0 and result.stdout == "4", result
    print("Passed incremental refresh, read-only state, receipts and invalid suffix checks.")
