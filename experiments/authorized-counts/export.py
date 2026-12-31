"""Export only tracked source needed by the synthetic Linux benchmark."""
from pathlib import PurePosixPath as Path
import subprocess
import sys

paths = [
    'LICENSE', 'projects/cwp-launch/examples/document-edit/trace.rbel.md',
    'coworkers/rbel-bootstrap/build.sh', 'coworkers/rbel-bootstrap/compile_bel.py',
    'areas/rbel/default-names.txt', 'areas/rbel/performance/projects/execution-planner/projection.bel',
    'areas/rbel/test-parameters.rbel.md', 'areas/rbel/test-number-json.rbel.md',
    'areas/rbel/test-repl-transcripts.rbel.md', 'areas/rbel/test-callbacks.rbel.md',
    'areas/cwp/memos/planning-ids.rbel.md',
    'areas/cwp/memos/task-entity.rbel.md', 'areas/cwr/adapters/software.rbel.md',
    'areas/cwr/benchmark_remaining.py', 'areas/cwr/benchmark_remaining_pair.py',
    'experiments/block-tree/index.rbel.md', 'experiments/block-tree/tree.rbel.md',
    'experiments/block-tree/cwr.rs', 'experiments/authorized-counts/run.py',
    'experiments/authorized-counts/reader.rbel.md', 'experiments/authorized-counts/linux.sh',
]
for area, names in {
    "cwr": "runtime entity-aggregate entity-index entity-count entity-expressions entity-policy entity-query live-query builtin discovery",
    "cwp": "cwp declarations grants pack-composition compile-entity entity entity-policy entity-expressions entity-path",
}.items():
    paths.extend(f"areas/{area}/{name}.rbel.md" for name in names.split())

rev = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
for name in subprocess.check_output(['git', 'ls-tree', '-r', '--name-only', rev,
                                     'areas/rbel', 'coworkers/rbel-bootstrap'], text=True).splitlines():
    path = Path(name)
    if name.startswith("coworkers/rbel-bootstrap/"):
        if name.endswith(".rs") or path.name in ("LICENSE-MIT", "LICENSE-APACHE"):
            paths.append(name)
    elif (len(path.parts) == 3 and name.endswith(".bel")) or (name.endswith(".rbel.md") and
          (name.startswith("areas/rbel/stdlib/") or
           (len(path.parts) == 3 and not path.name.startswith(('test-', 'INTENT', 'benchmark'))))):
        paths.append(name)
print(rev, len(paths))
subprocess.run(['git', 'archive', '--format=tar.gz', '-o', sys.argv[1], rev, '--', *paths],
               check=True)
