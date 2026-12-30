"""Compare all three sessions before, during and after a synthetic approval."""
import json
import os
from pathlib import Path
import subprocess

exe = os.environ.get("METAL_RBEL", "tmp/integrated")
approval = json.dumps(["0", "approve", "Review first"]) + "\n"
for mode, workers, shared in (("serial", 0, 0), ("image3", 3, 0), ("root1", 1, 1), ("root3", 3, 1)):
    result = subprocess.run(
        [exe, "projects/metal/pack.rbel.md"], input=approval, text=True,
        capture_output=True, timeout=240,
        env=dict(os.environ, RBEL_SNAPSHOT_WORKERS=str(workers), RBEL_SNAPSHOT_SHARED=str(shared),
                 RBEL_SNAPSHOT_TRACE="1", RBEL_BUILD_MODE="planner"))
    Path(f"tmp/metal-{mode}.log").write_text(result.stderr)
    assert result.returncode == 0, result.stderr[-1200:]
    lines = iter(line for line in result.stdout.splitlines() if line != "nil")
    assert next(lines) == "ready", result.stdout[:240]
    pages = [next(lines) for _ in range(3)]
    if workers:
        assert next(lines) == "stream"
        for status in ("progress", "ok"):
            batch = {}
            for _ in range(3):
                label, slot = next(lines).split()
                assert label == "page"
                batch[int(slot)] = next(lines)
            pages.extend(batch[i] for i in range(3))
            assert next(lines) == status
        marker = " publish " if shared else " freeze "
        assert result.stderr.count(marker) == 2, result.stderr[-1200:]
        assert pages == baseline, mode
    else:
        for status in ("progress", "ok"):
            assert next(lines) == status
            pages.extend(next(lines) for _ in range(3))
        baseline = pages
        assert "queued" in pages[3] and "prepared" in pages[6]
    assert all(line == "nil" for line in lines)
    print(mode, len(pages), "pages PASS", flush=True)
