import subprocess, pathlib, json, statistics, time
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-next')
bin='/private/tmp/rbel-text-next/main-pgo'
doc=pathlib.Path('/private/tmp/rbel-text-next/group.rbel.md')
rows=[]
for i in range(10):
    pair=[]
    for arm in ('a','b') if i%2==0 else ('b','a'):
        p=subprocess.run([bin,'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,timeout=90,check=True)
        lines=p.stdout.strip().splitlines()
        if len(lines)!=10: raise ValueError((p.stdout,p.stderr))
        times=[float(line.split()[1]) for line in lines]
        pair.append({'arm':arm,'seconds':statistics.median(times),'samples':times})
    rows.append(pair)
    print(json.dumps(pair),flush=True)
pathlib.Path('/private/tmp/rbel-text-next/group-noise.json').write_text(json.dumps(rows,indent=2)+'\n')
