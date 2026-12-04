from pathlib import Path
import subprocess,tarfile,io,json,hashlib
p=Path(__file__).resolve().parent;s=p/'source';s.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','2eaf829'],check=True,stdout=subprocess.PIPE).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(s,filter='data')
fixture='''# Prepared Dungeon authorization components

```rbel code
(load "../cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set auth/you (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph 'you 'you-rbel-session)
     auth/gm (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph 'gm 'gm-person-integration))
(set auth/rows (std/field (car dungeon-crawler/graph) 'grants)
     auth/operation 'read-resource)
```
'''
cases=[]
def fence(ident,expr,expected):
 cases.append(ident)
 return f'\n```rbel id={ident} example calls=20\n{expr}\n=> {expected}\n```\n'
def locked(body):return "(dyn lock t (dyn err (fn (message) 'caught) "+body+'))'
for actor in ['gm','you']:
 grants=f"'({actor}-read-grant)"
 suffix='auth/rows'
 for _ in range(4 if actor=='gm' else 2): suffix=f'(cdr {suffix})'
 fixture+=f"\n```rbel code\n(set auth/{actor}-expected-suffix {suffix})\n(if (id (car (car auth/{actor}-expected-suffix)) '{actor}-read-grant) t (err 'unexpected-grant-position))\n```\n"
 fixture+=f'''\n```rbel code
(set auth/{actor}-grants {grants})
(set auth/{actor}-predicate
  (let actor '{actor}
    (let grants auth/{actor}-grants
      (let operation auth/operation
        (fn ((ref grantee operations))
          (and (id actor grantee) (mem ref grants) (mem operation operations)))))))
(set auth/{actor}-accepted-row (find (fn ((ref grantee operations)) (id ref '{actor}-read-grant)) auth/rows))
(if (and auth/{actor}-accepted-row
         (id (car auth/{actor}-accepted-row) '{actor}-read-grant)
         (id (cadr auth/{actor}-accepted-row) '{actor})
         (= (caddr auth/{actor}-accepted-row) '(read-resource)))
    t (err 'unexpected-accepted-grant-row))
```
'''
 fixture+=fence(f'authorize-{actor}-read-resource-lock-err',locked(f"(let (actor instance) (cwr/demo-authorize auth/{actor} auth/operation auth/{actor}-grants) (list actor (id instance dungeon-crawler/graph)))"),f'({actor} t)')
 fixture+=fence(f'authorize-{actor}-some-inline-lock-err',locked(f"(let actor '{actor} (let grants auth/{actor}-grants (let operation auth/operation (id (some (fn ((ref grantee operations)) (and (id actor grantee) (mem ref grants) (mem operation operations))) auth/rows) auth/{actor}-expected-suffix))))"),'t')
 fixture+=fence(f'authorize-{actor}-some-prepared-lock-err',locked(f'(id (some auth/{actor}-predicate auth/rows) auth/{actor}-expected-suffix)'),'t')
 fixture+=fence(f'authorize-{actor}-accepted-row-predicate-lock-err',locked(f'(auth/{actor}-predicate auth/{actor}-accepted-row)'),'(read-resource)')
 fixture+=fence(f'authorize-{actor}-accepted-row-grantee-lock-err',locked(f"(id '{actor} (cadr auth/{actor}-accepted-row))"),'t')
 fixture+=fence(f'authorize-{actor}-accepted-row-ref-membership-lock-err',locked(f'(mem (car auth/{actor}-accepted-row) auth/{actor}-grants)'),f'({actor}-read-grant)')
 fixture+=fence(f'authorize-{actor}-accepted-row-operation-membership-lock-err',locked(f'(mem auth/operation (caddr auth/{actor}-accepted-row))'),'(read-resource)')
# Actual first row rejects by actor. Actual gm receipt row rejects by ref despite matching actor.
fixture+='''\n```rbel code
(set auth/first-row (car auth/rows)
     auth/gm-other-row (find (fn ((ref grantee operations)) (id ref 'gm-read-receipt-grant)) auth/rows))
(if (and (= auth/first-row '(roller-execute-grant roller/coworker (execute--invocation complete--invocation)))
         (= auth/gm-other-row '(gm-read-receipt-grant gm (publish-read-receipt))))
    t (err 'unexpected-negative-grant-rows))
```
'''
fixture+=fence('authorize-gm-foreign-actor-row-predicate-lock-err',locked('(auth/gm-predicate auth/first-row)'),'nil')
fixture+=fence('authorize-gm-other-ref-row-predicate-lock-err',locked('(auth/gm-predicate auth/gm-other-row)'),'nil')
(p/'authorize.rbel.md').write_text(fixture);(s/'areas/rbel/authorize-probes.rbel.md').write_text(fixture)
(p/'provenance.json').write_text(json.dumps(dict(revision='2eaf829',cases=cases,calls=20,prepared_only=True,source='areas/cwr/runtime.rbel.md demo-authorize; areas/cwp/text-adventuring/pack.rbel.md required-grants',readme='No live state mutation is timed; graph checkpoint-zero. Full authorize validates accepted actor and original graph identity inside timing; smaller predicates return original mem tail shape.'),indent=2)+'\n')
