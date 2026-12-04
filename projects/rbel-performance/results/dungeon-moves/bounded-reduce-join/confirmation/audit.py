"""Audit independent right-fold confirmation from raw runs and frozen inputs."""
import hashlib
import json
from pathlib import Path
import re
import statistics
import subprocess

ROOT = Path(__file__).resolve().parent
TRIAL = ROOT.parent
BASE = '2eaf829'
NEW = {'bootstrap-some-no-one', 'bootstrap-reduce-join-two', 'bootstrap-map-car-two'}
VARIANTS = ('baseline', 'candidate')
PHASES = ('startup', 'load_prepared_adventure', 'examine_bell', 'leave_crypt')
DOCUMENTS = {'benchmark': (57, 1), 'benchmark-graph': (3, 1), 'benchmark-slow': (7, 20)}


def signature(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def ids(source):
    names = re.findall(r'^```rbel id=([^\s]+) example\b', source, re.M)
    assert len(names) == len(set(names))
    return set(names)


def git_bytes(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'])


def stats(samples):
    return {'samples_ms': samples, 'median_ms': statistics.median(samples),
            'min_ms': min(samples), 'max_ms': max(samples)}


def comparison(data):
    result = {}
    for name, baseline in sorted(data['baseline'].items()):
        a = stats(baseline)
        b = stats(data['candidate'][name])
        result[name] = {'baseline': a, 'candidate': b,
                        'change_percent': 100 * (b['median_ms'] / a['median_ms'] - 1),
                        'ranges_overlap': max(a['min_ms'], b['min_ms']) <= min(a['max_ms'], b['max_ms'])}
    return result


def main():
    metadata = json.loads((TRIAL / 'final-metadata.json').read_text())
    frozen = json.loads((TRIAL / 'frozen-source.json').read_text())
    assert metadata['runtime_base'] == BASE and len(frozen) == 4
    assert signature(TRIAL / 'candidate.patch') == metadata['patch_sha256']
    assert signature(TRIAL / 'rbel') == metadata['candidate_binary_sha256']
    assert signature(TRIAL / 'native-tests') == metadata['test_binary_sha256']
    assert signature(Path('/tmp/rbel-len-source-replay/rbel')) == 'cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3'
    for name, sha in frozen.items():
        assert signature(TRIAL / 'source' / name) == sha, name
    for name in ('bel', 'rbel'):
        file = f'areas/rbel/{name}.rbel.md'
        assert git_bytes(file) == (TRIAL / 'source' / file).read_bytes(), file
    root_doc = ROOT / 'root-document.rbel.md'
    assert signature(root_doc) == signature(Path('/tmp/rbel-private-list-tier/fixture.rbel.md'))
    assert signature(root_doc) == signature(TRIAL / 'source' / 'areas/rbel/benchmark.rbel.md')
    old = ids(git_bytes('areas/rbel/benchmark.rbel.md').decode())
    assert len(old) == 54 and ids(root_doc.read_text()) == old | NEW
    for name in ('benchmark-graph', 'benchmark-slow'):
        file = f'areas/rbel/{name}.rbel.md'
        assert git_bytes(file) == (TRIAL / 'source' / file).read_bytes(), file

    stages = json.loads((ROOT / 'correctness-stages.json').read_text())
    test_list = (ROOT / 'native-test-list.txt').read_text()
    assert '193 tests, 0 benchmarks' in test_list
    assert sum('bounded_reduce_join_' in line for line in test_list.splitlines()) == 5
    completed = {}
    for stage in stages:
        assert stage['returncode'] == 0
        if stage['name'] == 'build-wasm-runtime':
            continue
        report = (ROOT / f'{stage["name"]}.stdout.txt').read_text()
        result = re.search(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored', report)
        assert result, stage['name']
        completed[stage['name']] = int(result[1])
    assert completed['native-full'] == 193 and completed['wasm-reduce'] == 5
    assert sum(name.startswith('wasm-') for name in completed) == 9

    official = {}
    data = {kind: {} for kind in VARIANTS}
    targets = {}
    for kind in VARIANTS:
        for i in range(5):
            for doc, (count, target) in DOCUMENTS.items():
                log = ROOT / 'document-confirmation' / f'{kind}-{i}-{doc}.stdout.txt'
                rows = [line.split() for line in log.read_text().splitlines()]
                names = {name for name, _ in rows}
                assert len(rows) == len(names) == count
                assert names == official.setdefault(doc, names)
                for name, seconds in rows:
                    assert targets.setdefault(name, target) == target
                    data[kind].setdefault(name, []).append(float(seconds) * 1000)
    assert official['benchmark'] == old | NEW
    assert all(len(samples) == 5 for variant in data.values() for samples in variant.values())

    reference = json.loads((TRIAL / 'control.json').read_text())
    reference_values = [(p['phase'], p['submission'], p['output']) for p in reference['phases']]
    real = {kind: {phase: [] for phase in PHASES} for kind in VARIANTS}
    for kind in VARIANTS:
        for i in range(6):
            result = json.loads((ROOT / 'real-confirmation' / f'{kind}-{i}.json').read_text())
            assert result['completed'] and result['provider_calls'] == 0
            values = [(p['phase'], p['submission'], p['output']) for p in result['phases']]
            assert tuple(x[0] for x in values) == PHASES and values == reference_values
            if i:
                for item in result['phases']:
                    real[kind][item['phase']].append(round(item['elapsed_seconds'] * 1000))
    docs = comparison(data)
    warm = comparison(real)
    audit = {'base': BASE, 'runtime_sha256': metadata['candidate_binary_sha256'],
             'right_fold_source_hashes': frozen, 'correctness': completed,
             'official_expectations': 10 * len(docs), 'real_exact_pairs_including_prime': 6,
             'provider_calls': 0, 'documents': docs, 'warm_real': warm,
             'flagged_documents': [name for name, row in docs.items() if row['change_percent'] > 10],
             'new_target_misses': [name for name, row in docs.items()
                                  if row['baseline']['median_ms'] <= targets[name] < row['candidate']['median_ms']],
             'flagged_real': [name for name, row in warm.items() if row['change_percent'] > 10]}
    assert audit['official_expectations'] == 670
    (ROOT / 'independent-audit.json').write_text(json.dumps(audit, indent=2) + '\n')
    keys = ('correctness', 'official_expectations', 'warm_real', 'flagged_documents', 'new_target_misses', 'flagged_real')
    print(json.dumps({key: audit[key] for key in keys} | {'new_cases': {name: docs[name] for name in sorted(NEW)}}, indent=2))


if __name__ == '__main__':
    main()
