#!/usr/bin/env python3
"""Measure peak RSS and optional allocator diagnostics for a benchmark document."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import signal
import subprocess
import sys
import tempfile
import time


def interrupted(signum, frame):
    raise RuntimeError('document measurement interrupted')
signal.signal(signal.SIGTERM, interrupted)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary', type=Path, required=True)
    p.add_argument('--document', type=Path, required=True)
    p.add_argument('--cwd', type=Path, required=True, help='source tree matching the built binary')
    p.add_argument('--out', type=Path, required=True)
    p.add_argument('--heap-probe', action='store_true', help='expect per-example diagnostic allocator intervals')
    p.add_argument('--timeout', type=int, default=900)
    a = p.parse_args()
    binary, document, cwd = (x.resolve(strict=True) for x in (a.binary, a.document, a.cwd))
    out = a.out.resolve()
    if out.exists(): p.error('output already exists')
    headers = re.findall(r'^```rbel\s+([^\n]*\bexample\b[^\n]*)$', document.read_text(), re.M)
    ids = []
    for header in headers:
        match = re.search(r'(?:^|\s)id=([^\s]+)', header)
        if not match: p.error('benchmark example has no id')
        ids.append(match.group(1))
    if not ids or len(set(ids)) != len(ids): p.error('missing or duplicate benchmark ids')
    out.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
        child = subprocess.Popen([str(binary), '--benchmark', str(document)], cwd=cwd, stdout=stdout, stderr=stderr)
        deadline = time.monotonic() + a.timeout
        try:
            while True:
                pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                if pid:
                    child.returncode = os.waitstatus_to_exitcode(status)
                    break
                if time.monotonic() >= deadline: raise TimeoutError('benchmark timed out')
                time.sleep(.05)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
        stdout.seek(0); stderr.seek(0)
        text, diagnostics = stdout.read().decode(), stderr.read().decode()
    out.with_suffix('.stdout.txt').write_text(text)
    out.with_suffix('.stderr.txt').write_text(diagnostics)
    if child.returncode: raise RuntimeError(f'benchmark failed; see {out.with_suffix(".stderr.txt")}')
    rows = [line.split() for line in text.splitlines()]
    if any(len(row)!=2 for row in rows) or [row[0] for row in rows]!=ids:
        raise RuntimeError('benchmark output IDs do not match the document')
    intervals = re.findall(r'^heap-interval calls=(\d+) requested_bytes=(\d+) live_delta=(-?\d+)$', diagnostics, re.M)
    if a.heap_probe and len(intervals)!=len(ids):
        raise RuntimeError('expected exactly one allocator interval per benchmark ID')
    if not a.heap_probe and intervals: raise RuntimeError('unexpected instrumented allocator; pass --heap-probe')
    allocations = {name:dict(zip(('calls','requested_bytes','live_delta_bytes'), map(int, values))) for name, values in zip(ids, intervals)}
    result = {'kind':'rbel-memory-document-v1', 'binary':str(binary), 'binary_sha256':sha(binary),
              'document':str(document), 'document_sha256':sha(document), 'platform':platform.platform(),
              'heap_probe':a.heap_probe, 'peak_rss_bytes':usage.ru_maxrss if sys.platform=='darwin' else usage.ru_maxrss*1024,
              'seconds_per_op':{key:float(value) for key,value in rows}, 'allocations':allocations}
    out.write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(result, indent=2))

if __name__ == '__main__':
    main()
