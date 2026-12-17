from pathlib import Path
p=Path(__file__).resolve().parent;zero=(p/'fixture.rbel.md').read_text();setup=zero.split('```rbel id=',1)[0]
setup+='''```rbel code
(def probe/capture-find-predicate (instance ref checkpoint)
  (fn ((record-ref version readers data))
    (and (= ref record-ref) (<= version checkpoint))))
(set probe/find-predicate (probe/capture-find-predicate dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint)
     probe/nonmatching-record (get dungeon-crawler/conversations-ref bench-storage))
(if (and probe/nonmatching-record
         (no (= (car probe/nonmatching-record) dungeon-crawler/inbox-ref)))
    t (err 'invalid-nonmatching-prepared-record))
```

'''
for label,record,result in [('matching','bench-first-inbox','t'),('nonmatching','probe/nonmatching-record','nil')]:
 setup+=f"```rbel id=prepared-find-predicate-{label}-lock-err example calls=100\n(dyn lock t (dyn err (fn (message) 'caught) (probe/find-predicate {record})))\n=> {result}\n```\n\n"
(p/'predicate.rbel.md').write_text(setup);(p/'source/areas/rbel/checkpoint-predicate-probes.rbel.md').write_text(setup)
