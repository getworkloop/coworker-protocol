#!/usr/bin/env python3
import json, os, sys, time
mode = os.environ.get("APPLE_FAKE_MODE", "wrong-id")
for line in sys.stdin:
    request = json.loads(line)
    if mode == "timeout":
        time.sleep(10)
    if mode == "malformed":
        print("not json", flush=True)
    elif mode == "wrong-id":
        print(json.dumps({"id": "wrong", "text": "stale"}), flush=True)
    else:
        print(json.dumps({"id": request["id"], "text": "ok"}), flush=True)
