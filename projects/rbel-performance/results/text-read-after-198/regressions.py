import json,pathlib,subprocess
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-after-198');out=pathlib.Path('/private/tmp/rbel-text-after-198');bins={'a':out/'main-pgo','b':out/'trial-pgo'}
docs={'benchmark-0-nano.rbel.md':['public-get-first-id','bel-continuation-dynamic-abort'],'benchmark-0-micro.rbel.md':['bel-pcase-number'],'benchmark-1ms.rbel.md':['prs-nested-string-64']};results={}
for filename,ids in docs.items():
 rows=[]
 for i in range(10):
  pair=[]
  for arm in (('a','b') if i%2==0 else ('b','a')):
   p=subprocess.run([str(bins[arm]),'--benchmark',str(root/'areas/rbel'/filename)],cwd=root,text=True,capture_output=True,check=True,timeout=240)
   values={parts[0]:float(parts[1]) for line in p.stdout.splitlines() if len(parts:=line.split())==2}
   if not all(id in values for id in ids):raise ValueError((filename,p.stdout,p.stderr))
   pair.append({'arm':arm,'values':{id:values[id] for id in ids}})
  rows.append(pair);print(filename,i+1,json.dumps(pair),flush=True)
 results[filename]=rows
(out/'regressions.json').write_text(json.dumps(results,indent=2)+'\n')
