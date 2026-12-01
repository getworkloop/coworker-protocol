import errno
import os
from pathlib import Path
import pty
import re
import select
import statistics
import time

root = Path(__file__).parent
binary = root/'rbel'
image = root/'repl.rbs'
os.chdir(root)

def run(mode=None, evaluate=False):
    environment = os.environ.copy()
    if mode:
        environment['RBEL_' + mode + '_IMAGE'] = str(image)
    started = time.monotonic()
    pid, tty = pty.fork()
    if pid == 0:
        os.execve(binary, [str(binary)], environment)
    deadline = started + 20
    output = bytearray()
    prompt = None
    sent = False
    while (left := deadline - time.monotonic()) > 0 and select.select([tty], [], [], left)[0]:
        try:
            chunk = os.read(tty, 8192)
        except OSError as error:
            if error.errno == errno.EIO:
                break
            raise
        if not chunk:
            break
        output.extend(chunk)
        if prompt is None and b'\x1b[Jrbel example> ' in output:
            prompt = time.monotonic()-started
            if evaluate:
                os.write(tty, b"\x1b[200~'ready => ready\x1b[201~\r")
            else:
                os.write(tty, b'\x04')
        if evaluate and not sent and '✓'.encode() in output:
            os.write(tty, b'\x04')
            sent = True
    os.close(tty)
    assert os.waitpid(pid, 0)[1] == 0, output
    assert mode == 'SAVE' or prompt is not None, output
    assert not evaluate or sent, output
    phases = re.findall(rb'IMAGE ([^\r\n]+)',output)
    print(mode or 'stock', prompt, phases, flush=True)
    return prompt, re.sub(rb'IMAGE [^\r\n]+\r?\n', b'', output)

run('SAVE')
stock = run(evaluate=True)
loaded = run('LOAD', evaluate=True)
assert stock[1] == loaded[1], (stock[1], loaded[1])
print('Stock and restored prompt plus successful checked interactive submission transcripts match.',flush=True)
times = [run('LOAD')[0] for _ in range(5)]
print('Restored end-to-end median including file and terminal I/O', statistics.median(times))
