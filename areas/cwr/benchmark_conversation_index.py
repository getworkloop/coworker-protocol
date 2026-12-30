"""Run from the repository root. Python generates data and times RBel phases."""
import argparse
import os
import random
import subprocess
import sys
import tempfile
import time
import uuid


PHASES = ("start", "cold", "open", "incoming32", "read32", "append", "reopen", "latest32")


def fixture(count, use_uuid):
    rng = random.Random(844)
    root = '"01940000-0000-7000-8000-000000000001"'

    def ref(kind, i):
        # Four IDs per millisecond, with independent random tails.
        bits = ((0x19400000000 + i // 4) << 80) | (7 << 76)
        bits |= (rng.getrandbits(12) << 64) | (2 << 62) | rng.getrandbits(62)
        key = f'"{uuid.UUID(int=bits)}"' if use_uuid else str(i)
        return f"({root} {kind} {key})"

    rooms = [ref("conversation", i) for i in range(max(4, count // 32))]
    posts = [[] for _ in rooms]
    rows, visible, parents, texts = [], [], [], []
    for i in range(count):
        room = 0 if i % 3 == 0 else 1 + i % (len(rooms) - 1)
        msg = ref("message", i + len(rooms))
        posts[room].append(msg)
        readers = "lee" if i % 10 == 0 else "lee dan"
        if "dan" in readers:
            visible.append(msg)
            parents.append(rooms[room])
            texts.append(f'"Planning update {i}"')
        data = f'((conversation_ref {rooms[room]}) (author_ref lee) (text "Planning update {i}"))'
        rows.append(f"({msg} {data} ({readers}))")
    for room, refs in zip(rooms, posts):
        rows.append(f"({room} ((message_refs ({' '.join(refs)}))) (dan lee))")
    sample = random.Random(42).sample(range(len(visible)), 32)
    keys = " ".join(visible[i] for i in sample)
    expected = " ".join(parents[i] for i in sample)
    contents = " ".join(texts[i] for i in sample)
    new = ref("message", count + len(rooms))
    newest = [new]
    visited = 1
    audience = set(visible)
    for post in reversed(posts[0]):
        if len(newest) == 32:
            break
        visited += 1
        if post in audience:
            newest.append(post)
    page = " ".join(reversed(newest))
    return visited, f'''# Conversation workload

```rbel code
(namespace nil)
(require "projects/cwp-launch/examples/conversations/index.rbel.md")
(do
  (define-function mark (label) (rbel/write-text (append label (list \\lf)) rbel/stderr))
  (mark "start")
  (set graph (conversation/initialize--conversation-graph
    '((ref {root}) (runtime_ref local) (bindings ((dan desktop)))
      (grants ((inspect dan (read-resource write-entities)))) (resources ({" ".join(rows)}))))
       history (second (cwr/get--graph-state graph))
       session (cwr/open--session graph 'dan)
       keys '({keys}) parents '({expected}))
  (mark "cold")
  (set view (conversation/open--conversation-index session '(inspect)))
  (mark "open")
  (set links (map keys (function (ref) (view 'incoming ref))))
  (mark "incoming32")
  (set messages (map keys (function (ref) (view 'read ref))))
  (mark "read32")
  (cwr/write--entities session
    '(({new} ((conversation_ref {rooms[0]}) (author_ref dan) (text "Update")) (dan lee))
      ({rooms[0]} ((message_refs (append-link {new}))) (dan lee))) '(inspect))
  (mark "append")
  (set current (conversation/open--conversation-index session '(inspect)))
  (mark "reopen")
  (set page (current 'latest-32 '{rooms[0]}))
  (mark "latest32")
  ; Count the parent and each candidate on a second, untimed traversal.
  (set lookups (list 0) original-lookup cwr/latest-entry)
  (set cwr/latest-entry
    (function (instance ref)
      (bel/xar lookups (+ 1 (first lookups)))
      (original-lookup instance ref)))
  (current 'latest-32 '{rooms[0]})
  (set cwr/latest-entry original-lookup)
  (unless (= (first lookups) {visited + 1}) (error 'unexpected-page-work))
  (unless (identical? history (drop (second (cwr/get--graph-state graph)) 2))
    (error 'copied-history))
  (unless (and (= page '({page})) (= (current 'incoming '{new}) '{rooms[0]})
               (= (record/get (current 'read '{new}) 'version_ref) 1))
    (error 'incorrect-append))
  (unless (and (= links parents) (= '({contents})
               (map messages (function (row) (record/get (record/get row 'data) 'text)))))
    (error 'incorrect-result))
  nil)
```
'''


def measure(binary, count, use_uuid):
    with tempfile.NamedTemporaryFile(mode="w", dir=".", suffix=".rbel.md") as doc:
        visited, source = fixture(count, use_uuid)
        doc.write(source)
        doc.flush()
        with subprocess.Popen([binary, os.path.basename(doc.name)], stderr=subprocess.PIPE,
                              stdout=subprocess.DEVNULL, text=True) as proc:
            marks = {}
            for line in proc.stderr:
                if line.strip() in PHASES:
                    marks[line.strip()] = time.perf_counter()
                else:
                    print(line, end="", flush=True, file=sys.stderr)
            if proc.wait() or len(marks) != len(PHASES):
                raise RuntimeError("workload failed")
    return [visited] + [round((marks[b] - marks[a]) * 1000, 2)
            for a, b in zip(PHASES, PHASES[1:])]


if __name__ == "__main__":
    os.environ.setdefault("RBEL_BUILD_MODE", "planner")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--messages", type=int, default=1024)
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    if args.messages < 40 or args.runs < 1:
        parser.error("use at least 40 messages and one run")
    print("messages,key,candidates", *(p + "_ms" for p in PHASES[1:]), sep=",", flush=True)
    for run in range(args.runs):
        for use_uuid in (False, True) if run % 2 == 0 else (True, False):
            times = measure(os.getenv("RBEL", "coworkers/bin/rbel"), args.messages, use_uuid)
            print(args.messages, "uuid" if use_uuid else "integer", *times, sep=",", flush=True)
