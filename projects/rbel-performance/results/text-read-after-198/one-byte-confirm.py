import pathlib,subprocess,statistics,json
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-after-198'); out=pathlib.Path('/private/tmp/rbel-text-after-198'); doc=out/'group.rbel.md'
bins={'a':out/'main-pgo','b':out/'trial-pgo'}; rows=[]
for i in range(10):
 pair=[]
 for arm in ('a','b') if i%2==0 else ('b','a'):
  p=subprocess.run([str(bins[arm]),'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,check=True,timeout=90)
  lines=p.stdout.strip().splitlines()
  if len(lines)!=10 or any(not s.startswith(f'read-{j:02d} ') for j,s in enumerate(lines)): raise ValueError((p.stdout,p.stderr))
  samples=[float(line.split()[1]) for line in lines]
  pair.append({'arm':arm,'seconds':statistics.median(samples),'samples':samples})
 rows.append(pair); print(json.dumps(pair),flush=True)
(out/'one-byte-confirm.json').write_text(json.dumps(rows,indent=2)+'\n')
