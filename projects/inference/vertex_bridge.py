"""VM-local Vertex adapter with a durable reservation ledger."""
import http.client
import json
import os
from pathlib import Path
import time
import sqlite3
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

MODEL = "gemini-3.1-flash-lite"
PROJECT = "workloop-graph-lab-v2"
PATH = f"/v1/projects/{PROJECT}/locations/global/publishers/google/models/{MODEL}:generateContent"
STATE = Path("/srv/graph-lab/vertex")
HOLD = 400_000_000  # nanodollars, retained for every attempt
LIMIT = 100_000_000_000
slots = threading.BoundedSemaphore(2)


def ledger():
    path = STATE / "calls.sqlite"
    if STATE.is_symlink() or path.is_symlink() or STATE.stat().st_mode & 0o077:
        raise PermissionError("Unsafe ledger path")
    return sqlite3.connect(path.as_uri() + "?mode=rw", uri=True)


def reserve(db, key):
    with db:
        db.execute("BEGIN IMMEDIATE")
        count, held = db.execute("SELECT count(*),sum(reserved) FROM calls").fetchone()
        if count < 2 or held + HOLD > LIMIT:
            return False
        db.execute("INSERT INTO calls(id,reserved) VALUES (?,?)", (key, HOLD))
        return True


def request_body(data):
    turns = data["turns"]
    if not isinstance(turns, list) or len(turns) not in (1, 3, 5, 7, 9):
        raise ValueError()
    contents = []
    size = 0
    for i, turn in enumerate(turns):
        text = turn["content"]
        if turn["role"] != ("user" if i % 2 == 0 else "assistant") or not isinstance(text, str):
            raise ValueError()
        size += len(text.encode())
        contents.append({"role": "user" if i % 2 == 0 else "model", "parts": [{"text": text}]})
    prompt = data["instructions"]
    if size > 6144 or not isinstance(prompt, str) or len(prompt) > 1024:
        raise ValueError()
    return json.dumps({
        "systemInstruction": {"parts": [{"text": prompt}]},
        "contents": contents,
        "generationConfig": {"candidateCount": 1, "maxOutputTokens": 512,
                             "thinkingConfig": {"thinkingLevel": "MINIMAL"}},
    })


def access_token():
    conn = http.client.HTTPConnection("metadata.google.internal", timeout=5)
    try:
        conn.request("GET", "/computeMetadata/v1/instance/service-accounts/"
                     f"first-lab-vertex@{PROJECT}.iam.gserviceaccount.com/token",
                     headers={"Metadata-Flavor": "Google"})
        resp = conn.getresponse()
        if resp.status != 200 or resp.getheader("Metadata-Flavor") != "Google":
            raise PermissionError("VM identity unavailable")
        return json.loads(resp.read(16384))["access_token"]
    finally:
        conn.close()


def generate(body, key):
    started = time.monotonic()
    with ledger() as db:
        if not reserve(db, key):
            return 429, {}
        token = access_token()
        ready = time.monotonic()
        conn = http.client.HTTPSConnection("aiplatform.googleapis.com", timeout=30)
        try:
            conn.request("POST", PATH, body, {
                "Content-Type": "application/json", "Authorization": "Bearer " + token,
                "X-Goog-User-Project": PROJECT, "X-Vertex-AI-LLM-Request-Type": "shared"})
            resp = conn.getresponse()
            if resp.status != 200:
                print("Vertex status", resp.status, flush=True)
                return 502, {}
            result = json.loads(resp.read(262144))
        finally:
            conn.close()
        print("Gemini setup_ms=%d provider_ms=%d" % (1000 * (ready - started),
              1000 * (time.monotonic() - ready)), flush=True)
        usage = result["usageMetadata"]
        inputs = usage["promptTokenCount"]
        outputs = usage["totalTokenCount"] - inputs
        thinking = usage.get("thoughtsTokenCount", 0)
        db.execute("UPDATE calls SET input=?,output=?,thinking=?,estimate=? WHERE id=?",
                   (inputs, outputs, thinking, 250 * inputs + 1500 * outputs, key))
        candidate = result["candidates"][0]
        if candidate["finishReason"] != "STOP":
            return 502, {}
        answer = "".join(p.get("text", "") for p in candidate["content"]["parts"]
                         if not p.get("thought")).strip()
        return 200, {"model": MODEL, "answer": answer, "tokens": outputs}


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        self.send_response(204 if self.path == "/ready" else 404)
        self.end_headers()

    def do_POST(self):
        if self.path != "/chat" or self.headers.get("Origin") or not slots.acquire(False):
            return self.send_error(403)
        try:
            size = int(self.headers.get("Content-Length", 0))
            if not 0 < size <= 20000:
                return self.send_error(413)
            data = json.loads(self.rfile.read(size))
            import uuid
            key = "first-" + str(uuid.UUID(data["id"]))
            status, response = generate(request_body(data), key)
        except Exception as exc:
            print("Provider error", type(exc).__name__, flush=True)
            status, response = 502, {}
        finally:
            slots.release()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps(response).encode())


if __name__ == "__main__":
    os.umask(0o077)
    with ledger() as db:
        assert db.execute("SELECT count(*) FROM calls").fetchone()[0] >= 2
    with ThreadingHTTPServer(("127.0.0.1", 11438), Handler) as server:
        server.serve_forever()
