#!/usr/bin/env python3
"""Sample one long-lived RBel worker at deterministic input boundaries."""
import argparse
import hashlib
import json
import os
import platform
from pathlib import Path
import select
import signal
import statistics
import subprocess
import sys
import tempfile
import time

def interrupted(signum, frame):
    raise RuntimeError('memory session interrupted')
signal.signal(signal.SIGTERM, interrupted)

HERE = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def resident(pid):
    # Both macOS and Linux ps report rss in KiB, independent of ru_maxrss units.
    value = subprocess.check_output(['ps', '-o', 'rss=', '-p', str(pid)], text=True).strip()
    if not value.isdecimal() or int(value) <= 0:
        raise RuntimeError('could not read process RSS')
    return int(value) * 1024


def receive(stream, expected, timeout):
    data = bytearray()
    deadline = time.monotonic() + timeout
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([stream], [], [], remaining)[0]:
            raise TimeoutError(f'waiting for {expected!r}')
        part = os.read(stream.fileno(), 1)
        if not part:
            raise RuntimeError(f'worker exited before {expected!r}: {bytes(data)!r}')
        data += part
        if len(data) > 4096:
            raise RuntimeError('unexpected worker output')
        if data.endswith(b'\n'):
            if bytes(data) == expected: return
            if bytes(data) != b'nil\n':
                raise RuntimeError(f'expected {expected!r}, got {bytes(data)!r}')
            data.clear()


def run(binary, fixture, mode, batches, warmup, timeout, output):
    if batches < 3 or not 0 <= warmup < batches - 1:
        raise ValueError('need at least three batches and two measured checkpoints')
    rows = []
    with tempfile.TemporaryFile() as errors:
        child = subprocess.Popen([str(binary), str(fixture)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                 stderr=errors, start_new_session=True, bufsize=0)
        try:
            child.stdin.write((mode + '\n').encode())
            child.stdin.flush()
            receive(child.stdout, b'MEMORY_READY\n', timeout)
            initial = resident(child.pid)
            for i in range(batches):
                started = time.monotonic()
                child.stdin.write(b'go\n')
                child.stdin.flush()
                receive(child.stdout, b'MEMORY_DONE\n', timeout)
                rows.append({'batch': i+1, 'rss_bytes': resident(child.pid),
                             'elapsed_seconds': time.monotonic()-started, 'warmup': i < warmup})
            child.stdin.write(b'verify\n')
            child.stdin.flush()
            receive(child.stdout, b'MEMORY_DONE\n', timeout)
            child.stdin.write(b'clear\n')
            child.stdin.flush()
            receive(child.stdout, b'MEMORY_DONE\n', timeout)
            after_clear = resident(child.pid)
            child.stdin.close()
            deadline = time.monotonic()+timeout
            while True:
                pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                if pid:
                    child.returncode = os.waitstatus_to_exitcode(status)
                    break
                if time.monotonic() >= deadline:
                    raise TimeoutError('worker did not exit')
                time.sleep(.05)
            if child.returncode:
                raise RuntimeError(f'worker exited {child.returncode}')
        finally:
            if child.poll() is None:
                try: os.killpg(child.pid, signal.SIGTERM)
                except ProcessLookupError: pass
                try: child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    try: os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError: pass
                    child.wait()
            errors.seek(0)
            output.with_suffix('.stderr.txt').write_bytes(errors.read())
    measured = rows[warmup:]
    points = [x['rss_bytes'] for x in measured]
    # Median of pairwise slopes is robust to one-off allocator page changes.
    slopes = [(points[j]-points[i])/(j-i) for i in range(len(points)) for j in range(i+1,len(points))]
    result = {'kind':'rbel-memory-session-v1', 'mode': mode, 'binary': str(binary),
              'binary_sha256': digest(binary), 'fixture_sha256': digest(fixture),
              'platform':platform.platform(), 'python':platform.python_version(),
              'rss_source':'ps rss (KiB) at worker input boundaries',
              'initial_rss_bytes':initial, 'after_clear_rss_bytes':after_clear,
              'peak_rss_bytes':usage.ru_maxrss if sys.platform == 'darwin' else usage.ru_maxrss*1024,
              'median_rss_bytes':statistics.median(points), 'final_rss_bytes':points[-1],
              'median_slope_bytes_per_batch':statistics.median(slopes), 'samples':rows}
    output.write_text(json.dumps(result, indent=2)+'\n')
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary', type=Path, required=True)
    p.add_argument('--mode', choices=('bounded','retained','acyclic','cycle'), required=True)
    p.add_argument('--batches', type=int, default=50)
    p.add_argument('--warmup', type=int, default=10)
    p.add_argument('--timeout', type=float, default=120)
    p.add_argument('--out', type=Path, required=True)
    args = p.parse_args()
    binary = args.binary.resolve(strict=True)
    output = args.out.resolve()
    if output.exists() or output.with_suffix('.stderr.txt').exists():
        p.error('output already exists')
    output.parent.mkdir(parents=True, exist_ok=True)
    result = run(binary, HERE/'session.rbel.md', args.mode, args.batches, args.warmup, args.timeout, output)
    print(json.dumps({k:v for k,v in result.items() if k!='samples'}, indent=2))


if __name__ == '__main__':
    main()
