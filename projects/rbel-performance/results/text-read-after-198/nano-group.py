import json,pathlib,re,statistics,subprocess,sys
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-after-198'); out=pathlib.Path('/private/tmp/rbel-text-after-198');src=(root/'areas/rbel/benchmark-0-nano.rbel.md').read_text();ids=['public-get-first-id','bel-continuation-dynamic-abort'];pieces=[]
for name in ids:
 m=re.search(r'```rbel id='+re.escape(name)+r'[^\n]*\n.*?\n```',src,re.S)
 if not m:raise ValueError(name)
 pieces.extend(m.group().replace('id='+name,'id='+name+f'-{i:02d}') for i in range(50))
doc=out/'nano-group.rbel.md';doc.write_text('# Checked grouped guardrails\n\n'+'\n\n'.join(pieces)+'\n')
mode=sys.argv[1];n=5 if mode=='noise' else 10; bins={'a':out/'main-pgo','b':out/('main-pgo' if mode=='noise' else 'trial-pgo')};rows=[]
for i in range(n):
 pair=[]
 for arm in (('a','b') if i%2==0 else ('b','a')):
  p=subprocess.run([str(bins[arm]),'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,check=True,timeout=180); lines=p.stdout.strip().splitlines()
  vals={name:[] for name in ids}
  for line in lines:
   k,v=line.split()
   for name in ids:
    if k.startswith(name+'-'): vals[name].append(float(v))
  if any(len(v)!=50 for v in vals.values()):raise ValueError(p.stdout)
  pair.append({'arm':arm,'medians':{name:statistics.median(v) for name,v in vals.items()},'samples':vals})
 rows.append(pair);print(mode,i+1,json.dumps({x['arm']:x['medians'] for x in pair}),flush=True)
(out/f'nano-group-{mode}.json').write_text(json.dumps(rows,indent=2)+'\n')
