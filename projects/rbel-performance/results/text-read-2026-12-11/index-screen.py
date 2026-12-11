import pathlib,subprocess,statistics,json
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-next'); out=pathlib.Path('/private/tmp/rbel-text-next'); doc=out/'group.rbel.md'
bins={'a':out/'main-pgo','b':out/'index-pgo'}; rows=[]
for i in range(5):
 pair=[]
 for arm in ('a','b') if i%2==0 else ('b','a'):
  p=subprocess.run([str(bins[arm]),'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,check=True,timeout=90)
  lines=p.stdout.strip().splitlines()
  if len(lines)!=10 or any(not s.startswith(f'read-{j:02d} ') for j,s in enumerate(lines)): raise ValueError((p.stdout,p.stderr))
  samples=[float(line.split()[1]) for line in lines]
  pair.append({'arm':arm,'seconds':statistics.median(samples),'samples':samples})
 rows.append(pair); print(json.dumps(pair),flush=True)
(out/'index-screen.json').write_text(json.dumps(rows,indent=2)+'\n')
