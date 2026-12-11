import json,subprocess,pathlib
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--relevant-bindings');out=pathlib.Path('/private/tmp/rbel-text-next');bins={'a':out/'latest-base-pgo','b':out/'latest-candidate-pgo'};doc=root/'areas/rbel/benchmark-0-nano.rbel.md';rows=[]
for i in range(10):
 pair=[]
 for arm in (('a','b') if i%2==0 else ('b','a')):
  p=subprocess.run([str(bins[arm]),'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,check=True,timeout=180)
  matches=[line.split() for line in p.stdout.splitlines() if line.startswith('bel-catch-throw ')]
  if len(matches)!=1 or len(matches[0])!=2:raise ValueError(p.stdout)
  pair.append({'arm':arm,'seconds':float(matches[0][1])})
 rows.append(pair);print(json.dumps(pair),flush=True)
(out/'catch-pairs.json').write_text(json.dumps(rows,indent=2)+'\n')
