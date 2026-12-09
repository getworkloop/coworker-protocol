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
    starts = 0

    def reject_server_request(method, request_id):
        send({"id": request_id, "method": method,
              "params": {"threadId": thread, "turnId": turn}})
        response = json.loads(sys.stdin.readline())
        assert response["id"] == request_id, response
        assert response["error"]["code"] == -32601, response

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
                params = request["params"]
                if mode == "settings":
                    starts += 1
                    if starts == 1:
                        assert not {"config", "approvalPolicy", "sandbox", "environments", "runtimeWorkspaceRoots"} & params.keys()
                    else:
                        assert params["config"] == {"web_search": "live", "features.shell_tool": False}
                        assert params["approvalPolicy"] == "never"
                        assert params["sandbox"] == "read-only"
                        assert params["environments"] == []
                        assert params["runtimeWorkspaceRoots"] == []
                elif mode != "approvals":
                    assert params["config"]["web_search"] == "disabled"
                    assert params["config"]["features.shell_tool"] is False
                if mode == "approvals":
                    reject_server_request("item/commandExecution/requestApproval", request_id)
                reply(request_id, {"thread": {"id": thread}})
            case "thread/inject_items":
                call, result = request["params"]["items"]
                assert call["type"] == "function_call"
                assert result["type"] == "function_call_output"
                assert call["call_id"] == result["call_id"]
                if mode == "settings":
                    if call["name"] == "other_tool":
                        assert call["arguments"] == '{"value":1}'
                        assert result["output"] == "payload"
                    else:
                        assert call["name"] == "structured_tool"
                        assert call["arguments"] == '{}'
                        assert json.loads(result["output"]) == {"items": [{"text": "hello"}]}
                if mode == "before-turn":
                    return
                reply(request_id, {})
            case "turn/start" if mode == "approvals":
                reject_server_request("item/commandExecution/requestApproval", "approval-before-ack")
                reply(request_id, {"turn": {"id": turn}})
                reject_server_request("item/fileChange/requestApproval", "approval-after-ack")
                reject_server_request("item/unknown/request", "unknown-request")
                send({"method": "item/completed", "params": {"threadId": thread, "turnId": turn,
                    "item": {"type": "agentMessage", "text": "DONE"}}})
                send({"method": "turn/completed", "params": {"threadId": thread,
                    "turn": {"id": turn, "status": "completed"}}})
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
    subprocess.run(
        [root / "coworkers/bin/rbel", script.with_name("settings.rbel.md")],
        cwd=root,
        env=dict(os.environ, RBEL_CODEX=str(script), CWR_FIXTURE_DISCONNECT="settings"),
        check=True,
    )
    subprocess.run(
        [root / "coworkers/bin/rbel", script.with_name("context-check.rbel.md")],
        cwd=root,
        env=dict(os.environ, RBEL_CODEX=str(script), CWR_FIXTURE_DISCONNECT="settings"),
        check=True,
    )
    subprocess.run(
        [root / "coworkers/bin/rbel", script.with_name("approvals.rbel.md")],
        cwd=root,
        env=dict(os.environ, RBEL_CODEX=str(script), CWR_FIXTURE_DISCONNECT="approvals"),
        check=True,
        timeout=30,
    )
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
