"""Compare native baseline and candidate outputs with the candidate Wasm port."""
import json
import subprocess
import sys

baseline, candidate, wasm = sys.argv[1:]
expressions = [
    r'(std/json/decode "\"a\"")',
    r'(std/json/decode "\"abc\\n\\t\\r\\b\\f\\\\\\\"😀\"")',
    r'(list (bel/all std/json/reader/control-character? (bel/map bel/car (bel/first 32 bel/chars))) (std/json/reader/control-character? (bel/car (bel/nth 33 bel/chars))) (std/json/reader/control-character? \😀))',
    r'''(bel/onerr 'invalid (std/json/reader/string (list (bel/car "\"") (bel/car (bel/nth 1 bel/chars)) (bel/car "\""))))''',
    r'''(dyn bel/chars (list (list \a)) (std/json/reader/control-character? \a))''',
    r'''(dyn bel/first (fn (n rows) (list (list \z))) (std/json/reader/control-character? \z))''',
    r'''(dyn std/json/reader/string-character (fn (text) (list \x (bel/cdr text))) (std/json/reader/string "\"a\""))''',
    r'''(dyn std/json/reader/control-character? (fn (c) nil) (std/json/reader/string "\"a\""))''',
    r'''(bel/onerr 'invalid (std/json/decode "\"bad\\q\""))''',
    r'''(bel/onerr 'incomplete (std/json/decode "\"a"))''',
    r'''(std/json/decode "{\"a\":true,\"b\":null,\"a\":false}")''',
    r'''(std/json/decode "[{\"a\":true}, {\"b\":false}]" (list (std/json/schema/types/array)))''',
]
for expression in expressions:
    outputs = []
    for cmd in ([baseline], [candidate], ['wasmtime', wasm]):
        result = subprocess.run([*cmd, '--eval', expression], capture_output=True,
                                text=True, timeout=120)
        if result.returncode:
            raise SystemExit(f'{expression} {cmd} {result.stderr[-500:]}')
        outputs.append(result.stdout)
    if len(set(outputs)) != 1:
        raise SystemExit(f'{expression} {outputs}')
    print(json.dumps(dict(expression=expression, output=outputs[0])), flush=True)
