import subprocess, pathlib, json, statistics, time
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-next')
bin='/private/tmp/rbel-text-next/main-pgo'
doc=root/'areas/rbel/benchmark-read-text-one.rbel.md'
rows=[]
for i in range(10):
    pair=[]
    for arm in ('a','b') if i%2==0 else ('b','a'):
        p=subprocess.run([bin,'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,timeout=90,check=True)
        fields=p.stdout.strip().split()
        if len(fields)!=2 or fields[0]!='read-text-single-byte': raise ValueError((p.stdout,p.stderr))
        pair.append({'arm':arm,'seconds':float(fields[1])})
    rows.append(pair)
    print(json.dumps(pair),flush=True)
pathlib.Path('/private/tmp/rbel-text-next/noise.json').write_text(json.dumps(rows,indent=2)+'\n')
