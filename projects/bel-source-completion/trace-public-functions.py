"""Trace public reference functions reached by examples and library checks.

The observer changes execution paths and can record starts without completions.
Call counts establish reachability only; they do not establish correctness or
cover the evaluator's separate internal bindings. Names outside the observer's
accepted character set require separate checks.
"""
import argparse
import concurrent.futures
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--test-binary', required=True, help='native Rust test executable built with startup images')
parser.add_argument('--cli', required=True, help='native RBel CLI built from the same source')
parser.add_argument('--output', required=True, help='JSON report path')
parser.add_argument('--jobs', type=int, default=3)
args = parser.parse_args()
cli = str(Path(args.cli).resolve())
test_binary = str(Path(args.test_binary).resolve())
rows = runpy.run_path(str(here / 'reference-index.py'))['inventory']()
names = sorted({row['name'] for row in rows if row.get('operator') == 'def'
                and row.get('phase') in ('public library', 'evaluator and public library')})
accepted = [name for name in names if re.fullmatch(r'[A-Za-z0-9_/?!*+<>=.\-]+', name)]
unsupported = [name for name in names if name not in accepted]
groups = [accepted[i:i + 28] for i in range(0, len(accepted), 28)]


def read_counts(files, selected):
    counts = {name: {'starts': 0, 'completions': 0} for name in selected}
    for path in files:
        for line in path.read_text().splitlines():
            fields = line.split('\t')
            if fields[0] == 'function' and fields[2] in counts:
                counts[fields[2]]['starts'] += int(fields[3])
                counts[fields[2]]['completions'] += int(fields[4])
    return counts


def run(command, env, label):
    result = subprocess.run(command, env=env, capture_output=True, text=True, timeout=360)
    if result.returncode:
        raise RuntimeError(f'{label} failed:\n{result.stdout}\n{result.stderr}')


with tempfile.TemporaryDirectory(prefix='rbel-reference-trace-') as tmp:
    root = Path(tmp)
    wrapper = root / 'profile-cli.py'
    wrapper.write_text('#!' + sys.executable + '\n'
                       'import os, sys\n'
                       "os.environ['RBEL_FUNCTION_PROFILE'] = os.environ['RBEL_TRACE_PREFIX'] + '-' + str(os.getpid()) + '.tsv'\n"
                       "os.execv(os.environ['RBEL_TRACE_CLI'], [os.environ['RBEL_TRACE_CLI'], *sys.argv[1:]])\n")
    wrapper.chmod(0o700)

    def batch(item):
        index, group = item
        env = os.environ.copy()
        env.update(RBEL_PROFILE_NAMES=','.join(group), RBEL_TRACE_CLI=cli)
        example = root / f'example-{index}.tsv'
        env['RBEL_FUNCTION_PROFILE'] = str(example)
        run([test_binary, 'document::tests::active_reference_examples_run_in_source_order', '--exact'], env, 'source examples')
        example_counts = read_counts([example], group)
        del env['RBEL_FUNCTION_PROFILE']
        prefix = root / f'library-{index}'
        env['RBEL_TRACE_PREFIX'] = str(prefix)
        run([sys.executable, str(here / 'check-library.py'), str(wrapper)], env, 'library checks')
        library_counts = read_counts(root.glob(prefix.name + '-*.tsv'), group)
        return {name: {'examples': example_counts[name], 'library': library_counts[name]} for name in group}

    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        counts = {name: values for batch_result in pool.map(batch, enumerate(groups))
                  for name, values in batch_result.items()}
    env = os.environ.copy()
    env.update(RBEL_PROFILE_NAMES='bitc', RBEL_TRACE_CLI=cli,
               RBEL_TRACE_PREFIX=str(root / 'streams'))
    run([sys.executable, str(here / 'check-streams.py'), str(wrapper)], env, 'stream checks')
    counts['bitc']['streams'] = read_counts(root.glob('streams-*.tsv'), ['bitc'])['bitc']
    report = {'description': __doc__.strip(), 'unsupported_names': unsupported,
              'functions': dict(sorted(counts.items()))}
    # Keep one function per line so a change in coverage is easy to review.
    lines = ['{', '  "description": ' + json.dumps(report['description']) + ',',
             '  "unsupported_names": ' + json.dumps(unsupported) + ',', '  "functions": {']
    entries = list(report['functions'].items())
    for index, (name, values) in enumerate(entries):
        comma = ',' if index + 1 < len(entries) else ''
        lines.append('    ' + json.dumps(name) + ': ' + json.dumps(values, sort_keys=True) + comma)
    lines.extend(['  }', '}'])
    Path(args.output).write_text('\n'.join(lines) + '\n')
    seen = sum(any(part['starts'] for part in evidence.values()) for evidence in counts.values())
    print(f'Observed calls to {seen} of {len(accepted)} profileable public functions; '
          f'{len(unsupported)} names require separate checks.')
