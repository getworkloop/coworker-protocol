"""Measure a Desktop store replay on a private copy. No listeners or provider.
Run on Linux with an explicit offline SQLite backup, role and member.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
from time import monotonic

from store_wire import command, read_call

APP = Path(__file__).resolve().parent


def request(proc, *args):
    proc.stdin.write(command(args) + "\n")
    proc.stdin.flush()
    answer = read_call(proc.stdout.readline())
    if answer[0] != args[0]:
        raise RuntimeError("unexpected store response")
    return answer[1:]


def replay(readers, member, rooms):
    """Mirror the bounded Desktop window. Read one continuation ahead per task."""
    rows = []
    calls = 0
    spans = []
    tasks = iter(rooms[i:i+8] for i in range(0, len(rooms), 8))
    with ThreadPoolExecutor(len(readers)) as pool:
        pending = []

        def page(reader, task, offset):
            fields = dict(member=member, conversations=task, offset=offset, mode="normal")
            start = monotonic()
            result = request(reader, "history-turn", fields)
            spans.append((start, monotonic()))
            return result

        def begin(reader, task):
            reply = page(reader, task, 0)
            remaining, offset = reply[0]
            ahead = pool.submit(page, reader, remaining, offset) if remaining else None
            return reply, ahead

        def launch(reader):
            task = next(tasks, None)
            if task:
                pending.append((reader, task, pool.submit(begin, reader, task)))

        for reader in readers:
            launch(reader)
        while pending:
            reader, task, first = pending.pop(0)
            offset = 0
            reply, ahead = first.result()
            while task:
                continuation, *batch = reply
                calls += 1
                if not batch:
                    raise RuntimeError("empty batch")
                for room, next_offset, *messages in batch:
                    if room != task[0] or (next_offset and next_offset != offset + len(messages)):
                        raise RuntimeError("bad cursor")
                    rows.extend([room, row] for row in messages)
                    offset = next_offset
                    if not offset:
                        rows.append([room])
                        task = task[1:]
                if continuation != [task, offset]:
                    raise RuntimeError("wrong task continuation")
                if task:
                    reply = ahead.result() if ahead else page(reader, task, offset)
                    ahead = None
            launch(reader)
    busy = last = 0
    for start, end in sorted(spans):
        busy += max(0, end - max(start, last))
        last = max(last, end)
    return rows, calls, busy, sum(end - start for start, end in spans)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("backup", type=Path)
    parser.add_argument("role")
    parser.add_argument("member")
    parser.add_argument("--binary", type=Path, default=APP.parent / "rbel-log/target/debug/rbel-log")
    parser.add_argument("--readers", type=int, choices=range(1, 5), default=1)
    parser.add_argument("--catalog-only", type=int, metavar="RUNS",
                        help="time repeated desktop-catalog calls on the writer, without sends")
    args = parser.parse_args()
    if args.catalog_only is not None and args.catalog_only < 1:
        parser.error("--catalog-only requires a positive count")
    with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
        db = Path(tmp) / "copy.sqlite"
        shutil.copyfile(args.backup, db)

        def start(flag):
            child = stack.enter_context(subprocess.Popen(
                [args.binary.resolve(), flag, APP, db, args.role],
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True))
            stack.callback(child.kill)
            return child

        writer = start("--project")
        if args.catalog_only:
            if read_call(writer.stdout.readline()) != ["ready"]:
                raise RuntimeError("writer startup failed")
            position = request(writer, "log-position")
            times = []
            for _ in range(args.catalog_only):
                begin = monotonic()
                result = request(writer, "desktop-catalog", args.member)
                times.append(round(monotonic() - begin, 3))
                if len(times) == 1:
                    expected = result
                elif result != expected:
                    raise RuntimeError("catalog changed between calls")
            if request(writer, "log-position") != position:
                raise RuntimeError("writer advanced during catalog reads")
            print(json.dumps(dict(rooms=len(expected[1]), seconds=times,
                                  digest=hashlib.sha256(json.dumps(expected).encode()).hexdigest())))
            writer.stdin.close()
            writer.wait(timeout=60)
            return
        readers = [start("--project-reader") for _ in range(args.readers)]
        for child in (writer, *readers):
            if read_call(child.stdout.readline()) != ["ready"]:
                raise RuntimeError("startup failed")
        print("stores ready", flush=True)
        begin = monotonic()
        catalog = request(writer, "desktop-catalog", args.member)[1]
        rooms = [row[0] for row in catalog]
        position = request(writer, "log-position")
        if any(request(reader, "pin") != position for reader in readers):
            raise RuntimeError("pin mismatch")
        pinned = monotonic()
        with ThreadPoolExecutor(1) as pool:
            result = pool.submit(replay, readers, args.member, rooms)
            sent = monotonic()
            ack_rows = request(writer, "send", args.member, "bench-replay", "isolated write", rooms[0], 1)
            if not ack_rows or not isinstance(ack_rows[0], list):
                raise RuntimeError("isolated send rejected")
            ack = monotonic()
            rows, calls, busy, work = result.result()
        end = monotonic()
        rss = sum(int(line.split()[1]) for p in (writer, *readers)
                  for line in Path(f"/proc/{p.pid}/status").read_text().splitlines()
                  if line.startswith("VmRSS:"))
        print(json.dumps(dict(rooms=len(rooms), messages=len(rows)-len(rooms),
                              calls=calls, reader_busy=round(busy, 3), reader_work=round(work, 3),
                              catalog_pin=round(pinned-begin, 3),
                              replay=round(end-pinned, 3), send=round(ack-sent, 3),
                              total=round(end-begin, 3), rss_mib=rss//1024,
                              digest=hashlib.sha256(json.dumps([catalog, rows]).encode()).hexdigest())))
        for child in (writer, *readers):
            child.stdin.close()
            child.wait(timeout=60)


if __name__ == "__main__":
    main()
