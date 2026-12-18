"""Check Bel bit I/O, file lifecycle, stdout/stderr, and the system primitive."""
import argparse
import pathlib
import select
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--timeout', type=int, default=120)
parser.add_argument('--wasi', action='store_true', help='expect the WASI subprocess capability error')
parser.add_argument('command', nargs=argparse.REMAINDER)
options = parser.parse_args()
if not options.command:
    parser.error('supply an RBel CLI command')


def run(expression, *, data=b'', cwd=None, ok=True):
    result = subprocess.run([*options.command, '--eval', expression], cwd=cwd, input=data,
                            capture_output=True, timeout=options.timeout)
    assert (result.returncode == 0) == ok, (expression, result)
    return result


def write_byte(port, byte):
    return '(list ' + ' '.join(f'(bel/wrb \\{bit} {port})' for bit in f'{byte:08b}') + ')'


def read_byte(port, function='bel/rdb'):
    return '(list ' + ' '.join(f'({function} {port})' for _ in range(8)) + ')'


assert run('rbel/stdout').stdout == b'<stream>\n'
next_bit = "(def next-bit (s) (let b (bel/rdb s) (if b b (next-bit s))))"
assert run(f"(do {next_bit} {read_byte('rbel/stdin', 'next-bit')})", data=b'A').stdout == b'"01000001"\n'
with tempfile.TemporaryDirectory() as directory:
    write = write_byte('s', 65)
    read = read_byte('s')
    result = run(f'''(let s (bel/ops "stream-test" 'out)
        (if (and (bel/id (bel/stat s) 'out) (= {write} "01000001")
                 (bel/no (bel/cls s)) (bel/id (bel/stat s) 'closed)
                 (let s (bel/ops "stream-test" 'in)
                   (and (bel/id (bel/stat s) 'in) (= {read} "01000001")
                        (bel/id (bel/rdb s) 'eof) (bel/no (bel/cls s)))))
            "pass" "fail"))''', cwd=directory)
    assert pathlib.Path(directory, 'stream-test').read_bytes() == b'A'
    assert result.stdout == b'"pass"\n' and not result.stderr, result
    result = run('''(let s (bel/ops "stream-test" 'in)
        (let first (bel/bitc s)
          (let end (bel/bitc s)
            (bel/cls s)
            (if (and (bel/id first \\A) (bel/id end 'eof)) "pass" "fail"))))''', cwd=directory)
    assert result.stdout == b'"pass"\n' and not result.stderr, result

result = run(f'''(do {next_bit}
    (if (and (= {read_byte('nil', 'next-bit')} "01000001")
             (bel/id (next-bit rbel/stdin) 'eof)) "pass" "fail"))''', data=b'A')
assert result.stdout == b'"pass"\n', result
result = run(f'''(do {write_byte('nil', 65)} {write_byte('rbel/stderr', 66)}
    (if (= (list (type rbel/stderr) (bel/stat rbel/stdin) (bel/stat rbel/stdout) (bel/stat rbel/stderr))
           '(stream in out out)) "pass" "fail"))''')
assert result.stdout == b'A"pass"\n' and result.stderr == b'B', result
for expression in ["(bel/wrb 'bad nil)", '(bel/rdb rbel/stdout)', '(bel/wrb \\0 rbel/stdin)',
                   '(do (bel/cls rbel/stderr) (bel/wrb \\0 rbel/stderr))', "(bel/stat 'bad)"]:
    result = run(expression, ok=False)
    assert result.stderr, result


def check_live_reader(expression, expected):
    with subprocess.Popen([*options.command, '--eval', "'ready", expression],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          bufsize=0) as child:
        try:
            assert select.select([child.stdout], [], [], options.timeout)[0], 'reader did not start'
            assert child.stdout.readline() == b'ready\n'
            # Let the reader reach an empty stdin pipe before writing.
            time.sleep(0.25)
            child.stdin.write(b'a\n')
            assert select.select([child.stdout], [], [], 4)[0], f'{expression} stalled on a live pipe'
            assert child.stdout.readline() == expected
            assert child.wait(timeout=options.timeout) == 0
        finally:
            if child.poll() is None:
                child.kill()


def check_live_lines():
    program = r"""(do
        (def echo-line () (rbel/write-text (rbel/read-line rbel/stdin) rbel/stdout))
        (echo-line) (echo-line) (echo-line)
        (bel/id (rbel/read-line rbel/stdin) nil))"""
    with subprocess.Popen([*options.command, '--eval', "'ready", program],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0) as child:
        def read(expected):
            assert select.select([child.stdout], [], [], 4)[0], 'line reader stalled'
            assert child.stdout.readline() == expected

        try:
            read(b'ready\n')
            child.stdin.write(b'{"text":"caf\xc3')
            assert not select.select([child.stdout], [], [], 0.1)[0], 'emitted a partial frame'
            child.stdin.write(b'\xa9"}\nnext\n\n')
            read(b'{"text":"caf\xc3\xa9"}\n')
            read(b'next\n')
            read(b'\n')
            child.stdin.close()
            read(b't\n')
            assert child.wait(timeout=options.timeout) == 0
        finally:
            if child.poll() is None:
                child.kill()


check_live_lines()
large_line = b'a' * 8191 + 'é\n'.encode()
assert run('(rbel/write-text (rbel/read-line) rbel/stdout)', data=large_line).stdout == large_line + b'nil\n'
for expression, data, error in [
    ('(rbel/read-line)', b'partial', b'truncated input line at EOF'),
    ('(rbel/read-line)', b'\xff\n', b'invalid UTF-8 input line'),
    ('(rbel/read-line rbel/stdout)', b'', b'expected an input stream'),
    ('(do (rbel/read-line) (bel/rdb rbel/stdin))', b'a\nb\n', b'already in line mode'),
    (f'(do {next_bit} (next-bit rbel/stdin) (rbel/read-line))', b'a\n', b'already in bit mode'),
]:
    assert error in run(expression, data=data, ok=False).stderr


if options.wasi:
    result = run('(bel/sys "true")', ok=False)
    assert b'unavailable' in result.stderr, result
else:
    result = run('(rbel/write-text "café" rbel/stdout)')
    assert result.stdout == "cafénil\n".encode() and not result.stderr, result
    check_live_reader('(bel/rdc)', b'\\a\n')
    check_live_reader('(bel/peek)', b'\\a\n')
    check_live_reader('(bel/read)', b'a\n')
    result = run('(if (bel/sys "true") "fail" "pass")')
    assert result.stdout == b'"pass"\n', result
    assert run('(bel/sys "false")', ok=False).stderr
print('Passed bit and stream lifecycle checks, separate stdout/stderr, EOF, and system capability.')
