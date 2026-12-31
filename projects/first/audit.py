"""Read-only synthetic walkthrough audit. Run under the lab service identity."""
import hashlib
import json
import sqlite3
import sys
from pathlib import Path


def database(name):
    uri = (Path(sys.argv[1]).resolve() / (name + ".sqlite")).as_uri()
    return sqlite3.connect(uri + "?mode=ro", uri=True)


ledger = database("budget")
journal = database("first")
identity = database("personal-v2")
claimed = {
    "g-" + hashlib.sha256(principal.encode()).hexdigest()
    for (principal,) in identity.execute(
        "SELECT DISTINCT principal FROM controllers WHERE proven=1 AND retired=0"
    )
}
completed = 0
for (graph,) in journal.execute(
    """SELECT graph FROM journal WHERE seq=6 AND status='exhausted'
       AND json_extract(event, '$[2]')='Keep the Thursday deadline.' ORDER BY committed"""
):
    rows = journal.execute(
        "SELECT event,committed FROM journal WHERE graph=? AND seq<=6 ORDER BY seq",
        (graph,),
    ).fetchall()
    events = [json.loads(row[0]) for row in rows]
    assert graph in claimed
    assert [event[0] for event in events] == ["send","reply","send","reply","edit","send"]
    assert events[1][3] == "2" and events[3][3] == events[4][3] == "4"
    assert events[3][5] == "Friday" and events[4][2] == "Thursday"
    assert len(set(event[1] for event in events if event[0] == "send")) == 3
    results = ledger.execute(
        """SELECT room,message,status,sponsored,disclosed,provider,started,finished,tokens
           FROM inference_receipts WHERE graph=? ORDER BY started LIMIT 3""",
        (graph,),
    ).fetchall()
    assert [r[1] for r in results] == ["2", "4", "8"]
    assert all(r[0] == graph + "/conversation/0" for r in results)
    for i, result in enumerate(results[:2]):
        assert result[2:5] == ("answered", 1, 1)
        assert result[5].startswith("qwen3:1.7b@") and result[8] > 0
        assert rows[2*i][1] <= result[6] <= result[7] <= rows[2*i+1][1]
    assert results[2][2:6] == ("exhausted", 1, 0, None)
    assert results[2][8] is None
    completed += 1
    print("PASS", completed, "ordered commits, same claimed graph and room, intent 4,"
          " Thursday, tokens", [r[8] for r in results], "no fallback provider")
assert completed >= int(sys.argv[2])
