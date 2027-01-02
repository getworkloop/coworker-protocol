"""Build a separate native HTTP release from a fresh loopback profile."""

import http.client
import os
import re
import select
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parent


def output(*args):
    return subprocess.check_output(args, text=True, cwd=PROJECT).strip()


def toolchain():
    rustc = os.environ.get("RUSTC", "rustc")
    host = output(rustc, "--print", "host-tuple")
    sysroot = Path(output(rustc, "--print", "sysroot"))
    profdata = sysroot / "lib/rustlib" / host / "bin/llvm-profdata"
    if not profdata.is_file():
        raise SystemExit(f"Missing {profdata}. Install llvm-tools-preview for this Rust toolchain.")
    compiler = output(rustc, "-vV")
    llvm = re.search(r"LLVM version: ([\d.]+)", compiler)
    version = output(profdata, "--version")
    if not llvm or not re.search(r"LLVM version " + re.escape(llvm[1]) + r"\b", version):
        raise SystemExit("llvm-profdata does not match rustc")
    return host, profdata, compiler, output("cargo", "-V")


def request(port, i):
    method, path, status, expected = [
        ("GET", "/ping", 200, b"ready"),
        ("POST", "/echo", 200, f"trial {i}".encode()),
        ("GET", "/inventory", 200, b"<p>Inventory</p>"),
        ("GET", "/missing", 404, b"Not found"),
    ][i % 4]
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=15)
    try:
        conn.request(method, path, expected if method == "POST" else None)
        reply = conn.getresponse()
        mime = "text/html" if path == "/inventory" else "text/plain"
        if (reply.read() != expected or reply.status != status
                or reply.getheader("Content-Length") != str(len(expected))
                or reply.getheader("Content-Type") != mime + "; charset=utf-8"
                or reply.getheader("Cache-Control") != "no-store"
                or not reply.getheader("Server-Timing")):
            raise RuntimeError(f"Unexpected training response for {method} {path} at request {i}")
    finally:
        conn.close()


def train(binary, work):
    args = [binary, "0", PROJECT / "http-server.rbel.md", HERE / "train.rbel.md"]
    # A relative name keeps LLVM's % escapes out of the parent directory.
    env = dict(os.environ, LLVM_PROFILE_FILE="train.profraw")
    log = work / "training.log"
    with log.open("w") as errors, subprocess.Popen(
        args, cwd=work, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        stderr=errors, text=True
    ) as server:
        try:
            if not select.select([server.stdout], [], [], 30)[0]:
                raise TimeoutError("Training server did not start")
            address = re.fullmatch(r"listening 127\.0\.0\.1:(\d+)", server.stdout.readline().strip())
            if not address:
                raise RuntimeError("Expected a loopback listener")
            with ThreadPoolExecutor(2) as clients:
                send = partial(request, int(address[1]))
                # Bound outstanding work so a failed request stops training promptly.
                for i in range(0, 600, 2):
                    list(clients.map(send, (i, i + 1)))
            server.stdin.write("x")
            server.stdin.flush()
            if server.wait(timeout=30) != 0:
                raise RuntimeError("Training server failed")
        finally:
            if server.poll() is None:
                server.kill()
    if len(log.read_text().splitlines()) != 600:
        raise RuntimeError("Expected one server receipt per training request")
    print("Checked 600 training responses on loopback", flush=True)


def build():
    tools = toolchain()
    host, profdata, _, _ = tools
    destination = PROJECT / "target/bin"
    destination.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination) as directory:
        work = Path(directory)
        # Use the same explicit target twice to preserve crate identities and
        # exclude host build scripts. Encoded flags keep paths with spaces intact.
        common = ["--release", "--locked", "--target", host, "--target-dir", work / "target"]
        binary = work / "target" / host / "release/rbel-http"
        helper = work / "finish.o"
        env = dict(os.environ, RUSTC=os.environ.get("RUSTC", "rustc"))
        subprocess.run(["cc", "-pthread", "-c", HERE / "finish.c", "-o", helper], check=True)
        subprocess.run(["cargo", "rustc", *common, "--bin", "rbel-http", "--", f"-Clink-arg={helper}"],
                       cwd=PROJECT, env=dict(env, CARGO_ENCODED_RUSTFLAGS="-Cprofile-generate"),
                       check=True)
        train(binary.rename(work / "instrumented"), work)
        if toolchain() != tools:
            raise SystemExit("Toolchain changed during training")
        raw, merged = work / "train.profraw", work / "merged.profdata"
        if not raw.is_file() or not raw.stat().st_size:
            raise SystemExit("Missing or empty training profile")
        subprocess.run([profdata, "merge", "--failure-mode=any", raw, "-o", merged], check=True)
        summary = output(profdata, "show", merged)
        if not re.search(r"Maximum function count: [1-9]", summary):
            raise RuntimeError("Profile contains no execution counts")
        print(summary, flush=True)
        subprocess.run(["cargo", "build", *common], cwd=PROJECT, check=True,
                       env=dict(env, CARGO_ENCODED_RUSTFLAGS=f"-Cprofile-use={merged}"))
        binary.replace(destination / "rbel-http")


if __name__ == "__main__":
    build()
