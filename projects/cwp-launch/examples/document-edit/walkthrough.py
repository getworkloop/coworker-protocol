"""Run the document-edit walkthrough against two disposable files."""

from difflib import unified_diff
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
RBEL = HERE.parents[3] / "coworkers/bin/rbel"
REQUEST = "~@/requests/meeting-location"
GRANT = "~@/grants/meeting-location"
ORIGINAL = b"Location: Room 3\n"
UPDATED = b"Location: Room 4\n"


def record(kind, **fields):
    print(json.dumps({"record": kind, **fields}), flush=True)


def editor(path):
    before = path.read_bytes()
    if before != ORIGINAL:
        raise RuntimeError("the fixture no longer matches the proposed patch")
    path.write_bytes(UPDATED)
    return "".join(unified_diff(
        before.decode().splitlines(keepends=True),
        path.read_text().splitlines(keepends=True),
        fromfile=f"a/{path.name}",
        tofile=f"b/{path.name}",
    ))


def attempt(path, expected):
    invocation = f"~@/invocations/{path.stem}-edit"
    target = f"cwp://org.example/{path.name}"
    record("invocation", ref=invocation, request=REQUEST, caller="ai",
           designated_actor="editor", action="apply-patch", target=target)
    expression = f"""(edit-in-scope meeting-edit-grant 'editor 'apply-patch "{target}")"""
    verdict = subprocess.run(
        [RBEL, "--eval-with", HERE / "edit-scope.rbel.md", expression],
        check=True, capture_output=True, text=True,
    ).stdout.strip()
    if verdict not in ("t", "nil"):
        raise RuntimeError(f"unexpected scope verdict: {verdict}")
    allowed = verdict == "t"
    record("authority-decision", invocation=invocation, grant=GRANT, allowed=allowed)
    if allowed != expected:
        raise RuntimeError(f"unexpected authority decision for {target}")
    if allowed:
        diff = editor(path)
        if path.read_bytes() != UPDATED:
            raise RuntimeError("the editor did not apply the patch")
        record("outcome", ref=f"~@/outcomes/{path.stem}-edit", invocation=invocation,
               result="applied", dispatched=True, diff=diff)
    else:
        if path.read_bytes() != ORIGINAL:
            raise RuntimeError("the denied target changed")
        record("outcome", ref=f"~@/outcomes/{path.stem}-edit", invocation=invocation,
               result="denied", dispatched=False, reason="target mismatch", unchanged=True)


def main():
    record("request", ref=REQUEST, requester="person", addressee="ai",
           text="Change Room 3 to Room 4 in team-meeting.md and return the diff.")
    record("grant", ref=GRANT, request=REQUEST, grantor="person", grantee="editor",
           action="apply-patch", target="cwp://org.example/team-meeting.md")
    with TemporaryDirectory(prefix="cwp-document-edit-") as directory:
        for name, expected in (("team-meeting.md", True), ("other-meeting.md", False)):
            path = Path(directory) / name
            path.write_bytes(ORIGINAL)
            attempt(path, expected)


if __name__ == "__main__":
    main()
