"""Local file and HTTP bridge for the Atlas RBel room."""
import argparse
import copy
import html
import json
import os
import random
import subprocess
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
FEATURES = ("Opening", "Explanation", "Detail", "Ending", "Other")


def display(value):
    if isinstance(value, list):
        return [display(x) for x in value]
    return html.escape(value) if isinstance(value, str) else value


def render(state):
    texts = [x["text"] for x in state["samples"]]
    marks = state["marks"]
    # Slice the immutable source again on replay, independently of the saved quote.
    excerpts = [texts[i][a:b] for i, a, b, *_ in marks]
    marks = [[i, str(a), str(b), *rest] for i, a, b, *rest in marks]
    args = [display(state["title"]), excerpts, marks, display(texts),
            display(marks), display(state["decisions"])]
    run = subprocess.run([os.environ.get("RBEL", "rbel"), "--eval-with",
                          "projects/atlas/room.rbel.md", "(atlas/read-room)"],
                         input=json.dumps(args, ensure_ascii=False) + "\n",
                         cwd=HERE.parents[1], text=True, stdout=subprocess.PIPE, check=True)
    body = run.stdout.removesuffix("nil\n")
    if not body.startswith("<nav>") or not body.endswith("</output>"):
        raise ValueError("Incomplete view")
    return ("""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Atlas · Grading room</title><link rel="stylesheet" href="/room.css">
<script defer src="/bridge.js"></script><body>""" + body + "</body></html>").encode()


def valid_text(value, limit):
    return isinstance(value, str) and len(value) <= limit and "\x00" not in value


def apply(state, event):
    if "mark" in event:
        i, a, b, quote, score, comment, feature = event["mark"]
        if not (all(type(n) is int for n in (i, a, b, score)) and 0 <= i < 6
                and score in (-1, 1) and feature in FEATURES and valid_text(comment, 1000)):
            raise ValueError
        text = state["samples"][i]["text"]
        if not (0 <= a < b <= len(text) and text[a:b] == quote and quote.strip()):
            raise ValueError
        state["marks"].append(event["mark"])
    else:
        feature, question, choice = event["decision"]
        if not (feature in FEATURES[:-1] and choice in ("try", "skip")
                and valid_text(question, 500) and question.strip()):
            raise ValueError
        state["decisions"] = [d for d in state["decisions"] if d[0] != feature]
        state["decisions"].append(event["decision"])


def new_round(path):
    state = json.loads(path.read_text())
    if len(state["samples"]) != 6:
        raise ValueError("Expected six samples")
    # Freeze the same line endings that browsers expose in template text.
    for sample in state["samples"]:
        sample["text"] = sample["text"].replace("\r\n", "\n").replace("\r", "\n")
    random.SystemRandom().shuffle(state["samples"])
    state.update(marks=[], decisions=[])
    return state


def save(path, state):
    tmp = path.with_suffix(".pending")
    tmp.write_text(json.dumps(state, ensure_ascii=False))
    tmp.replace(path)


class Room(BaseHTTPRequestHandler):
    def reply(self, data, mime="text/html"):
        self.send_response(200)
        self.send_header("Content-Type", mime + "; charset=utf-8")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Security-Policy", "default-src 'self'; frame-ancestors 'none'")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path == "/":
            self.reply(self.server.page)
        elif self.path in ("/room.css", "/bridge.js"):
            self.reply((HERE / self.path[1:]).read_bytes(),
                       "text/css" if self.path.endswith(".css") else "text/javascript")
        else:
            self.send_error(404)

    def do_POST(self):
        host = f"127.0.0.1:{self.server.server_port}"
        if (self.path != "/" or self.headers.get("Origin") != "http://" + host
                or self.headers.get("Content-Type") != "application/json"):
            return self.send_error(403)
        state = copy.deepcopy(self.server.state)
        try:
            length = int(self.headers["Content-Length"])
            if not 0 < length <= 100000:
                raise ValueError
            apply(state, json.loads(self.rfile.read(length)))
            page = render(state)
            save(self.server.path, state)
        except (ValueError, KeyError, TypeError, OSError, subprocess.CalledProcessError):
            return self.send_error(400, "Could not save this change")
        self.server.page, self.server.state = page, state
        self.reply(page)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", type=Path, default=HERE / "demo.json")
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--port", type=int, default=8716)
    options = parser.parse_args()
    os.umask(0o077)
    server = HTTPServer(("127.0.0.1", options.port), Room)
    server.path = options.state
    if options.state.exists():
        server.state = json.loads(options.state.read_text())
    else:
        server.state = new_round(options.samples)
        save(options.state, server.state)
    server.page = render(server.state)
    print(f"Open http://127.0.0.1:{server.server_port}/", flush=True)
    server.serve_forever()
