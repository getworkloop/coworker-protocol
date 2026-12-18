#!/usr/bin/env python3
import subprocess,json,os,sys,hashlib,statistics,platform
from pathlib import Path
p=Path(__file__).resolve().parent
binary=Path('/tmp/rbel-len-source-replay/rbel')
meta=dict(runtime_equivalent_main='2b1c4f6',binary=str(binary),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),invocation='direnv exec . python3 /tmp/len-residual-probes/run.py',cwd=os.getcwd(),python=sys.executable,platform=platform.platform(),environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},fixtures={name:hashlib.sha256((p/name).read_bytes()).hexdigest() for name in ['private-inc-compose.rbel.md','public-inc-locked.rbel.md']})
(p/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
rows=[]
for sample in range(1,4):
    for label,fixture,count in [('private','private-inc-compose.rbel.md',16),('public','public-inc-locked.rbel.md',6)]:
        r=subprocess.run([str(binary),'--benchmark',str(p/fixture)],capture_output=True,text=True,timeout=180)
        (p/f'{label}-{sample}.stdout.txt').write_text(r.stdout)
        (p/f'{label}-{sample}.stderr.txt').write_text(r.stderr)
        r.check_returncode()
        lines=r.stdout.splitlines();assert len(lines)==count,(label,len(lines))
        for line in lines:
            name,seconds=line.split();rows.append(dict(sample=sample,fixture=label,case=name,seconds=float(seconds)))
        print('PASS',sample,label,count,'expectations',flush=True)
        (p/'samples.json').write_text(json.dumps(rows,indent=2)+'\n')
with (p/'summary.tsv').open('w') as out:
    print('case','median_ms','min_ms','max_ms','samples',sep='\t',file=out)
    for case in sorted({r['case'] for r in rows}):
        values=[r['seconds']*1000 for r in rows if r['case']==case]
        assert len(values)==3
        print(case,f'{statistics.median(values):.6f}',f'{min(values):.6f}',f'{max(values):.6f}',3,sep='\t',file=out)
print((p/'summary.tsv').read_text(),flush=True)
