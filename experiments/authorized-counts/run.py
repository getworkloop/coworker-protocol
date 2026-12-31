"""Run from the checkout root. See README for host build and timing protocol."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
tree = here.parent / "block-tree"
out = tree / "out"
sys.path.insert(0, str(here.parents[1] / "areas/cwr"))
from benchmark_remaining_pair import paired, VERIFY

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("size", type=int)
parser.add_argument("mode", choices=("scan", "ivm", "aggregate", "paired"))
parser.add_argument("--verify", action="store_true")
args = parser.parse_args()
assert args.size >= 2
for name in ("areas/cwr", "areas/cwp", "areas/rbel", "projects/cwp-launch/examples"):
    shutil.copytree(name, out / name, dirs_exist_ok=True)
for name in ("index.rbel.md", "tree.rbel.md"):
    shutil.copy(tree / name, out / name)
fixture = paired(args.size, 2, False).split('  (set original cwr/derived-children')[0]
fixture = fixture.replace('(namespace nil)', '(namespace nil)\n(require "index.rbel.md")\n(set published nil)')
start = fixture.index('       mark (function')
end = fixture.index('  (mark "seed")', start)
fixture = fixture[:start] + '''       mark (function (label)
              (unless (= label "batch") (rbel/capability "phase" label))))
''' + fixture[end:]
fixture += '''
  (set plan (cwr/entity-plan snapshot) rules (cwr/aggregate-rules plan))
  (unless (= (if rules t nil) (= "1" (rbel/getenv "CWR_AUTHORIZED_AGGREGATES")))
    (error 'missing-rules))
  (when rules
    (set rebuilt (cwr/update--aggregates 'release plan nil rebuilt (list owner-row))
         snapshot (append (take snapshot 4) (list rebuilt) (drop snapshot 5)))
    (bel/xar (second graph) snapshot))
  (mark "backfill")
'''
if args.verify:
    fixture += VERIFY
both = args.mode == 'paired'
if both:
    fixture += '''
  ; Bulk-import identical entity, posting and membership blocks just once.
  ; Keep the actor summaries and compact owner projection on a separate
  ; branch of the same project tree. Neither branch sees the other's edits.
  (set projects (record/get rebuilt 'project)
       clean (filter projects (function (pair)
                (not (contains? '(aggregate aggregate-owner) (first pair)))))
       snapshot (blocks/migrate (append (take snapshot 4)
                    (list (record/with rebuilt 'project clean)) (drop snapshot 5)))
       baseline (third (drop snapshot 2)) target (record/get baseline 'project))
  (mark "import")
  (set paths (list (list 'aggregate-owner project)))
  (each rule rules
    (each actor (third owner-row)
      (bel/push (list 'aggregate pin (second rule) project actor 'bound) paths)))
  (each path paths
    (let value (cwr/find--entry projects path)
      (unless (and value (not (cwr/find--entry target path))) (error 'invalid-base))
      (set target (cwr/with-entry target path value))))
  (set roots (record/with baseline 'project target))
  (mark "overlay")
'''
else:
    fixture += '''
  (set snapshot (blocks/migrate snapshot) baseline nil roots (third (drop snapshot 2)))
  (mark "import")
'''
fixture += '''
  (set published (rbel/capability "write-datum"
        (list (first snapshot) roots (cwr/compiled--schema plan)
              (record/get (first graph) 'bindings) (record/get (first graph) 'grants)
              project (take keys 2) size baseline)))
  (mark "manifest")
  nil)
```
'''
(out / 'trial.rbel.md').write_text(fixture)
shutil.copy(here / 'reader.rbel.md', out)
if both:
    control = (here / 'reader.rbel.md').read_text()
    control = control.replace('enabled (cwr/aggregate-rules plan)', 'plan (take plan 5) enabled nil')
    control = control.replace('version roots schema people permissions project items count baseline)',
                              'version indexed schema people permissions project items count roots)')
    (out / 'control.rbel.md').write_text(control)
for name in ['trial.rbel.md', 'reader.rbel.md', 'cwr'] + (['control.rbel.md'] if both else []):
    print(name, hashlib.sha256((out / name).read_bytes()).hexdigest(), file=sys.stderr)
env = dict(os.environ, RBEL_BUILD_MODE="planner",
           CWR_AUTHORIZED_AGGREGATES=str(int(both or args.mode == "aggregate")),
           CWR_PAIRED_ROOTS=str(int(both)),
           CWR_DISABLE_INCREMENTAL=str(int(args.mode == "scan")))
for key in ("RBEL_AOT_DISABLE", "RBEL_PLANNER_STATS"):
    env.pop(key, None)
subprocess.run(["./cwr"], env=env, cwd=out, check=True)
