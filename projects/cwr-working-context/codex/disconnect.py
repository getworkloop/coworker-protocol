#!/usr/bin/env python3
"""Run disconnect checks from the repository development shell."""

import json
import os
from pathlib import Path
import subprocess
import sys


def reply(request_id, result):
    send({"id": request_id, "result": result})


def send(message):
    print(json.dumps(message), flush=True)


def app_server(mode):
    thread = "fixture-thread"
    turn = "fixture-turn"
    for line in sys.stdin:
        request = json.loads(line)
        request_id = request.get("id")
        match request.get("method"):
            case "initialize":
                reply(request_id, {"userAgent": "cwr-disconnect-fixture"})
            case "initialized":
                continue
            case "model/list":
                reply(request_id, {"data": [{"model": "fixture", "isDefault": True}]})
            case "config/read":
                reply(request_id, {"config": {}})
            case "mcpServerStatus/list":
                reply(request_id, {"data": [], "nextCursor": None})
            case "thread/start":
                reply(request_id, {"thread": {"id": thread}})
            case "thread/inject_items":
                call, result = request["params"]["items"]
                assert call["type"] == "function_call"
                assert result["type"] == "function_call_output"
                assert call["call_id"] == result["call_id"]
                if mode == "before-turn":
                    return
                reply(request_id, {})
            case "turn/start":
                assert request["params"]["input"] == []
                reply(request_id, {"turn": {"id": turn}})
                send({
                    "id": "fixture-provider-request",
                    "method": "item/tool/call",
                    "params": {
                        "threadId": thread,
                        "turnId": turn,
                        "namespace": "cwp",
                        "tool": "vault--open--parcel",
                        "callId": "fixture-vault-call",
                        "arguments": {"parcel": 1},
                    },
                })
            case None if request_id == "fixture-provider-request":
                assert request["result"]["success"]
                return
            case method:
                raise ValueError(f"Unexpected app-server method: {method}")


def verify():
    script = Path(__file__).resolve()
    root = script.parents[3]
    for mode in ("before-turn", "after-tool"):
        subprocess.run(
            [root / "coworkers/bin/rbel", script.with_suffix(".rbel.md")],
            cwd=root,
            env=dict(os.environ, RBEL_CODEX=str(script), CWR_FIXTURE_DISCONNECT=mode),
            check=True,
        )


if __name__ == "__main__":
    if sys.argv[1:] == ["app-server", "--listen", "stdio://"]:
        app_server(os.environ["CWR_FIXTURE_DISCONNECT"])
    else:
        verify()
