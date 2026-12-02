"""Exercise public stream primitives through an RBel CLI, native or WASI."""
import pathlib
import subprocess
import sys
import tempfile

command = sys.argv[1:]
if not command:
    raise SystemExit('usage: python3 check-streams.py /path/to/rbel')

def run(*forms, data=b'', cwd=None, ok=True):
    result = subprocess.run([*command, '--eval', *forms], cwd=cwd, input=data,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    assert (result.returncode == 0) == ok, (forms, result)
    return result

def write_byte(port, byte):
    return ' '.join(f'(wrb \\{bit} {port})' for bit in f'{byte:08b}')

def read_byte(port):
    return '(list ' + ' '.join(f'(rdb {port})' for _ in range(8)) + ')'

bits = b'"01000001"'
with tempfile.TemporaryDirectory() as directory:
    result = run('(set s (ops "stream-test" \'out))', '(if (id (stat s) \'out) "out")',
                 '(list ' + write_byte('s', 65) + ')', '(if (no (cls s)) "closed output")',
                 '(if (id (stat s) \'closed) "closed")',
                 '(if (set input (ops "stream-test" \'in)) "opened input")',
                 read_byte('input'), '(if (id (rdb input) \'eof) "eof")',
                 '(if (no (cls input)) "closed input")', cwd=directory)
    assert pathlib.Path(directory, 'stream-test').read_bytes() == b'A'
    assert result.stdout.splitlines() == [
        b'<stream>', b'"out"', bits, b'"closed output"', b'"closed"',
        b'"opened input"', bits, b'"eof"', b'"closed input"',
    ], result
    assert result.stderr == b''
result = run('(if (def next-bit (s) (let b (rdb s) (if b b (next-bit s)))) "ready")',
             read_byte('nil').replace('(rdb ', '(next-bit '),
             '(if (id (next-bit rbel/stdin) \'eof) "eof")', data=b'A')
assert result.stdout.splitlines()[-2:] == [bits, b'"eof"'], result
result = run('(list ' + write_byte('nil', 65) + ')',
             '(list ' + write_byte('rbel/stderr', 66) + ')')
assert result.stdout.startswith(b'A"') and result.stderr == b'B', result
result = run('(if (= (list (type rbel/stderr) (stat rbel/stdin) (stat rbel/stdout) (stat rbel/stderr)) '
             '\'(stream in out out)) "stream modes")')
assert result.stdout == b'"stream modes"\n', result
for forms in [("(wrb 'bad nil)",), ('(rdb rbel/stdout)',), ('(wrb \\0 rbel/stdin)',),
              ('(cls rbel/stderr)', '(wrb \\0 rbel/stderr)'), ("(stat 'bad)",)]:
    result = run(*forms, ok=False)
    assert result.stderr, result
print('Passed stream bytes, direction, closure, stdout/stderr separation and EOF.')
