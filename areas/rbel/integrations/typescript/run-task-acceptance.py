"""Run the known task fixture from the repository root on macOS or Linux."""
import os
import sys
import resource
import subprocess
import time

modules = [os.environ[k] for k in ("RBEL_WASM", "RBEL_SANDBOX_WASM")]
command = [
    "deno", "run", "--cached-only", "--no-prompt",
    "--allow-env=RBEL_WASM,RBEL_SANDBOX_WASM",
    "--allow-read=areas,projects/teamworkloop/i2," + ",".join(modules),
    "areas/rbel/integrations/typescript/task_acceptance.ts", *sys.argv[1:],
]
resource.setrlimit(resource.RLIMIT_CPU, (180, 185))
start = time.monotonic()
peak = 0
with subprocess.Popen(command) as process:
    try:
        while process.poll() is None:
            sample = subprocess.run(["ps", "-p", str(process.pid), "-o", "rss="],
                                    capture_output=True, text=True, timeout=2)
            if process.poll() is not None:
                break
            sample.check_returncode()
            peak = max(peak, int(sample.stdout))
            if peak > 1024 * 1024 or time.monotonic() - start > 210:
                raise SystemExit("outer RSS or wall threshold crossed")
            time.sleep(0.2)
    finally:
        if process.poll() is None:
            process.kill()
        process.wait()
        print(f"outer elapsed {time.monotonic()-start:.1f}s, sampled peak {peak} KiB")
    raise SystemExit(process.returncode)
