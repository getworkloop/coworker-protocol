"""Record a separate bounded observation for the slow public + mutation."""
from concurrent.futures import ThreadPoolExecutor
import json
import subprocess
import sys

expression = """(let slot (bel/cddr (bel/cddr +))
         (let saved (bel/car slot)
           (bel/xar slot '(quote replaced))
           (let answer (+ 1) (bel/xar slot saved) answer)))"""


def observe(program):
    name, command = program
    record = dict(name=name, expression=expression, timeout=60)
    try:
        run = subprocess.run([*command, '--eval', expression],
                             capture_output=True, timeout=60)
        record.update(status=run.returncode, output=run.stdout.decode())
    except subprocess.TimeoutExpired:
        record.update(status='timeout')
    return record


if __name__ == '__main__':
    baseline, candidate, wasm = sys.argv[1:]
    programs = {'baseline': [baseline], 'candidate': [candidate], 'wasm': ['wasmtime', wasm]}
    with ThreadPoolExecutor(3) as pool:
        for record in pool.map(observe, programs.items()):
            print(json.dumps(record), flush=True)
