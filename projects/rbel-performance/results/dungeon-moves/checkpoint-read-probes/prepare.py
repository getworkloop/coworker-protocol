from pathlib import Path
import re
p=Path(__file__).resolve().parent;source=p/'source';original=(source/'areas/rbel/benchmark-graph.rbel.md').read_text();blocks=re.findall(r'```rbel code\n(.*?)```',original,re.S)
setup=''.join('```rbel code\n'+body+'```\n\n' for body in blocks[:2])
zero='(lit num (+ nil (t)) (+ nil (t)))'
expected=f'((checkpoint_ref {zero}) (version_ref {zero}) (data ((items nil))))'
setup+='''```rbel code
(set probe/actor (car (cwr/demo-session-binding bench-gm))
     probe/version (cadr bench-first-inbox)
     probe/latest (car (cwr/demo-state dungeon-crawler/graph))
     probe/zero (lit num (+ nil (t)) (+ nil (t)))
     probe/data (car (cdr (cdr (cdr bench-first-inbox)))))
(if (and (id probe/actor 'gm)
         (= probe/version probe/zero)
         (= bench-checkpoint probe/zero)
         (= probe/latest probe/zero)
         (= probe/data '((items nil))))
    t (err 'unexpected-prepared-graph-state))
(set probe/envelope (cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant)))
(if (and (id (std/field probe/envelope 'checkpoint_ref) bench-checkpoint)
         (id (std/field probe/envelope 'version_ref) probe/version)
         (id (std/field probe/envelope 'data) probe/data))
    t (err 'read-envelope-lost-prepared-field-identity))
```

'''
find='(id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)'
read='(id (cwr/demo-read dungeon-crawler/graph probe/actor dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)'
resource="(cwr/read-resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))"
exact="(cwr/read-resource bench-gm dungeon-crawler/inbox-ref bench-checkpoint '(gm-read-grant))"
dyn=lambda s:"(dyn lock t (dyn err (fn (message) 'caught) "+s+'))'
cases=[('find-plain',find,'t'),('find-err-only',"(dyn err (fn (message) 'caught) "+find+')','t'),('find-lock-err',dyn(find),'t'),('demo-read-plain',read,'t'),('demo-read-lock-err',dyn(read),'t'),('read-resource-latest-plain',resource,expected),('read-resource-latest-lock-err',dyn(resource),expected),('read-resource-exact-lock-err',dyn(exact),expected),('record-version-lte-checkpoint-plain','(<= probe/version bench-checkpoint)','t'),('record-version-lte-checkpoint-lock-err',dyn('(<= probe/version bench-checkpoint)'),'t'),('zero-lte-checkpoint-lte-latest-plain','(<= probe/zero bench-checkpoint probe/latest)','t'),('zero-lte-checkpoint-lte-latest-lock-err',dyn('(<= probe/zero bench-checkpoint probe/latest)'),'t')]
text='# Fresh graph checkpoint-zero read component diagnostics\n\n'+setup
for name,form,expect in cases:text+=f'```rbel id={name} example calls=20\n{form}\n=> {expect}\n```\n\n'
f=source/'areas/rbel/checkpoint-read-probes.rbel.md';f.write_text(text);(p/'fixture.rbel.md').write_text(text);(p/'source-implementations.txt').write_text((source/'areas/cwr/runtime.rbel.md').read_text().split('```rbel code=graph-storage\n',1)[1].split('Creating a conversation',1)[0])
print('Prepared',len(cases),'cases at',f)
