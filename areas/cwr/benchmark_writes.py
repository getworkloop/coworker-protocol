"""Run from the repository root. One process and one graph per invocation."""
import argparse
import csv
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def source(a):
    memo = Path('areas/cwp/memos/task-entity.rbel.md').read_text()
    def binding(name):
        return memo.split('code bind=' + name + '\n')[1].split('```')[0]
    factory = memo.split('(define-function create--graph ()')[1].split('(export create--graph)')[0]
    keys = ' '.join(f'(release task "01940000-0000-7000-8000-{i*7919%65536:04x}{i:08x}")'
                    for i in range(1, (a.backlog or a.size + 1) + 1))
    # Checkpoint rows are applied last to first. Each row prepends.
    order = [i for start in reversed(range(0, a.hot, a.batch))
             for i in range(start, min(start+a.batch, a.hot))]
    def expected(ids):
        return "'(" + ' '.join(f'(release task "01940000-0000-7000-8000-{i*7919%65536:04x}{i:08x}")'
                               for i in (j+1 for j in ids)) + ')'
    links = binding('relationships') if a.links else 'nil'
    index = "'indexes '((assigned-work ((keys (assignee status)))))" if a.index else ''
    graph = '(graph-log/open (create--graph) "log" "write-v1")' if a.durable else '(create--graph)'
    replay = f"""(set reopened {graph})
  (unless (and (= (first (cwr/get--graph-state reopened)) (first (cwr/get--graph-state graph)))
               (= (first (cwr/latest-entry reopened item)) (first (cwr/latest-entry graph item)))
               (= (posting (cwr/get--graph-state reopened)) (posting (cwr/get--graph-state graph))))
    (error 'replay-oracle))""" if a.durable else ''
    return f'''
```rbel code
(namespace nil)
{'(require "~@/areas/cwr/adapters/graph-log.rbel.md")' if a.host else ''}
(require "~@/areas/cwr/entity-index.rbel.md")
(require "~@/areas/cwp/memos/planning-ids.rbel.md")
(require "~@/areas/cwp/compile-entity.rbel.md")
(set type-pins {binding('type-pins')}
     project-definition '((fields ((name text))))
     bindings {binding('bindings')}
     task (record/create 'name '~task 'fields {binding('fields')} 'relationships {links} {index})
     publication {binding('publication')})
(define-function create--graph (){factory}
(do
  (set graph {graph} lee (cwr/open--session graph 'lee)
       keys '({keys}) item (first keys) extra (first (drop keys {a.size}))
       project '(release project "01940000-0000-7000-8000-000000000032")
       data (record/create 'status 'assigned 'summary "Build" 'manager 'lee 'assignee 'sam
                           'reviewer 'pat 'project project)
       other (record/with data 'status 'done)
       readers '(lee sam pat)
       row (function (ref) (list ref data readers))
       owner (list project (record/create 'name "Launch" 'backlog keys) readers)
       pending (append (map (take keys {a.hot}) row)
                       (map (take (drop keys {a.hot}) {a.size-a.hot})
                            (function (ref) (list ref other readers))))
       scalar (list (list item (record/with data 'summary "Built") readers))
       change (list (list item other readers)) restore (list (row item))
       mark (function (label) (rbel/write-text (append label (list \\lf)) rbel/stderr))
       write (function (rows) (cwr/write--entities lee rows '(manage)))
       pin (cwp/revision-ref (record/get (record/get publication 'types) 'task))
       posting (function (state) (second (cwr/find--posting state 'task
                                         (list pin 'assigned-work '(sam assigned))))))
  (mark "setup")
  (write (list owner))
  (mark "parent")
  (while pending
    (set batch (take pending {a.batch}) pending (drop pending {a.batch}))
    (mark "prepare")
    (write batch)
    (mark "insert"))
  (write (list (row extra)))
  (mark "append")
  (set saved (cwr/get--graph-state graph) runs {a.runs})
  (while (> runs 0)
    (mark "start")
    (write scalar)
    (mark "scalar")
    (write change)
    (mark "change")
    (set changed (cwr/get--graph-state graph))
    (write restore)
    (mark "restore")
    (set runs (- runs 1)))
  (unless (and (= (first (cwr/get--graph-state graph)) (+ (first saved) {3*a.runs}))
               (= (third (rest (first (cwr/latest-entry graph item)))) data)
               {f"""(= (posting saved) (prepend {expected(order)} extra))
               (= (posting changed) (prepend {expected([i for i in order if i])} extra))
               (= (posting (cwr/get--graph-state graph)) (prepend (posting changed) item))""" if a.index else 't'})
    (error 'write-oracle))
  {replay}
  (mark "verified")
  nil)
```
'''


def measure(a):
    with tempfile.TemporaryDirectory() as tmp, tempfile.NamedTemporaryFile(
            mode='w', dir='.', suffix='.rbel.md') as doc:
        command = [a.host, str(Path(tmp) / 'log.sqlite')] if a.host else [
            os.getenv('RBEL', 'coworkers/bin/rbel')]
        doc.write(source(a))
        doc.flush()
        writer = csv.writer(sys.stdout, lineterminator='\n')
        writer.writerow('mode,size,hot,links,index,batch,phase,ms'.split(','))
        last = time.perf_counter()
        phases = []
        with subprocess.Popen(command + [Path(doc.name).name],
                              stderr=subprocess.PIPE, text=True, stdout=subprocess.DEVNULL,
                              env=dict(os.environ, RBEL_BUILD_MODE=a.mode)) as child:
            for line in child.stderr:
                now = time.perf_counter()
                phase = line.strip()
                if phase in 'setup parent prepare insert append start scalar change restore verified'.split():
                    phases.append(phase)
                    writer.writerow([a.mode,a.size,a.hot,a.links,a.index,a.batch,phase,round((now-last)*1000,3)])
                    sys.stdout.flush()
                    last = now
                else:
                    print(line, file=sys.stderr, end='')
            if child.wait() or phases != (['setup','parent'] + ['prepare','insert']*((a.size+a.batch-1)//a.batch)
                    + ['append'] + ['start','scalar','change','restore']*a.runs + ['verified']):
                raise RuntimeError('failed workload')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--mode', choices=['baseline','planner'], default='planner')
    for name, default in [('size',8),('hot',None),('batch',4),('runs',4)]:
        p.add_argument('--'+name,type=int,default=default)
    p.add_argument('--links',action='store_true')
    p.add_argument('--index',action='store_true')
    p.add_argument('--backlog',type=int,help='number of parent links, including pending children')
    p.add_argument('--host',help='use rbel-log with a fresh temporary SQLite database')
    p.add_argument('--durable',action='store_true',help='attach the writer and verify replay')
    a = p.parse_args()
    if a.backlog is not None and a.backlog < a.size + 1:
        p.error('backlog must accommodate the insertions and append')
    if a.durable and not (a.host and a.index):
        p.error('durable replay requires --host and --index')
    if a.hot is None:
        a.hot = a.size
    if not (1 <= a.hot <= a.size and min(a.batch,a.runs)>0 and (a.links or not a.index)):
        p.error('require positive sizes, hot <= size, and --links with --index')
    measure(a)
