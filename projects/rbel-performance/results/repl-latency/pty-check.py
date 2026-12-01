from pathlib import Path
import errno
import os
import pty
import select
import subprocess
import sys
import time

root = Path(__file__).parent
master, slave = pty.openpty()
process = subprocess.Popen([sys.argv[1] if len(sys.argv) > 1 else root / "combined-native"], stdin=slave, stdout=slave, stderr=slave, cwd=root)
os.close(slave)
tty_output = bytearray()

def read_until(expected):
    boundary = time.monotonic() + 12
    while expected not in tty_output:
        remaining = boundary - time.monotonic()
        if remaining <= 0 or not select.select([master], [], [], remaining)[0]:
            raise TimeoutError((expected[-30:], tty_output[-180:]))
        try:
            data = os.read(master, 65536)
        except OSError as error:
            if error.errno != errno.EIO:
                raise
            data = b""
        if not data:
            raise EOFError((expected, tty_output[-1500:]))
        tty_output.extend(data)

try:
    read_until(b"rbel example>")
    source = b"'ready => ready\n" * 256
    os.write(master, b"\x1b[200~" + source + b"\x1b[201~\r")
    check_mark = "✓".encode()
    # The 256th result is followed by the next prompt.
    read_until((check_mark + b"\r\n") * 256 + b"\r\x1b[Jrbel example>")
    os.write(master, b"\x1b[100;5u")
    read_until(b"\x1b[?2004l")
    assert process.wait(10) == 0
    print("Native terminal accepted the 256-example paste and printed all 256 check marks.")
finally:
    if process.poll() is None:
        process.terminate()
        process.wait(5)
    os.close(master)
    (root / "tty-output.bin").write_bytes(tty_output)
