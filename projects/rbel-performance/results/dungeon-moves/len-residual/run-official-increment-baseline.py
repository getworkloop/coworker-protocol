import subprocess,json,statistics,os,sys,hashlib,re
from pathlib import Path
p=Path('/tmp/len-residual-probes');out=p/'official-increment-baseline';out.mkdir(exist_ok=True)
fixture=Path('areas/rbel/benchmark.rbel.md');text=fixture.read_text();old=Path('/tmp/rbel-len-source-replay/frozen-source/areas/rbel/benchmark.rbel.md').read_text()
def cases(t):return re.findall(r'```rbel id=([^\s]+)([^`]*?)```',t)
a,b=cases(old),cases(text);assert len(a)==52 and len(b)==54;ad,bd=dict(a),dict(b);assert all(bd[k]==v for k,v in a);assert [k for k,v in b if k in ad]==[k for k,v in a]
(out/'workload.rbel.md').write_text(text)
metadata=dict(invocation='direnv exec . python3 /tmp/len-residual-probes/run-official-increment-baseline.py',cwd=os.getcwd(),workload=str(fixture.resolve()),workload_sha256=hashlib.sha256(fixture.read_bytes()).hexdigest(),binary='/tmp/rbel-len-source-replay/rbel',runtime_equivalent='2b1c4f6',python=sys.executable,environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},previous_52_case_bodies_headers_order_unchanged=True,new_ids=[k for k,v in b if k not in ad])
(out/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
rows=[]
for n in range(1,6):
 r=subprocess.run([metadata['binary'],'--benchmark',str(fixture)],capture_output=True,text=True)
 (out/f'sample-{n}.stdout.txt').write_text(r.stdout);(out/f'sample-{n}.stderr.txt').write_text(r.stderr);r.check_returncode()
 lines=r.stdout.splitlines();assert len(lines)==54
 for line in lines:
  name,seconds=line.split();rows.append(dict(sample=n,case=name,seconds=float(seconds)))
 print('PASS',n,'all54expectations',flush=True)
 (out/'samples.json').write_text(json.dumps(rows,indent=2)+'\n')
with (out/'summary.tsv').open('w') as f:
 print('case','median_ms','min_ms','max_ms','samples',sep='\t',file=f)
 for case in sorted({r['case'] for r in rows}):
  v=[r['seconds']*1000 for r in rows if r['case']==case];assert len(v)==5
  print(case,f'{statistics.median(v):.6f}',f'{min(v):.6f}',f'{max(v):.6f}',5,sep='\t',file=f)
for case in metadata['new_ids']:
 values=[r['seconds']*1000 for r in rows if r['case']==case];print(case,'median',statistics.median(values),'range',min(values),max(values),flush=True)
