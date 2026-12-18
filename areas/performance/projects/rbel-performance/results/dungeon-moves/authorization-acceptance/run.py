#!/usr/bin/env python3
import argparse,subprocess,pathlib,json,hashlib,statistics,re,os
p=pathlib.Path(__file__).resolve().parent
ap=argparse.ArgumentParser();ap.add_argument('--binary',required=True,type=pathlib.Path);ap.add_argument('--output',required=True,type=pathlib.Path);ap.add_argument('--samples',type=int,default=3);a=ap.parse_args()
out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);fixture=p/'source/areas/rbel/authorize-probes.rbel.md';expected=re.findall(r'```rbel id=([^\s]+)',fixture.read_text());rows=[]
(out/'metadata.json').write_text(json.dumps(dict(source_revision='2eaf829',binary=str(a.binary.resolve()),binary_sha256=hashlib.sha256(a.binary.read_bytes()).hexdigest(),fixture_sha256=hashlib.sha256(fixture.read_bytes()).hexdigest(),environment={k:os.environ.get(k) for k in ['DIRENV_DIR','IN_NIX_SHELL','RBEL_AOT_DISABLE']},samples=a.samples),indent=2)+'\n')
for sample in range(1,a.samples+1):
 command=[str(a.binary.resolve()),'--benchmark',str(fixture)];r=subprocess.run(command,cwd=p/'source',capture_output=True,text=True,timeout=300)
 (out/f'sample-{sample}.stdout.txt').write_text(r.stdout);(out/f'sample-{sample}.stderr.txt').write_text(r.stderr)
 (out/f'sample-{sample}.status.json').write_text(json.dumps(dict(command=command,returncode=r.returncode))+'\n');r.check_returncode();ids=[]
 for line in r.stdout.splitlines():
  ident,seconds=line.split();ids.append(ident);rows.append(dict(sample=sample,case=ident,seconds=float(seconds)))
 assert ids==expected
 (out/'samples.json').write_text(json.dumps(rows,indent=2)+'\n');print('PASS',sample,flush=True)
with (out/'summary.tsv').open('w') as f:
 print('case','median_ms','min_ms','max_ms',sep='\t',file=f)
 for case in expected:
  v=[r['seconds']*1000 for r in rows if r['case']==case];print(case,*[f'{x:.6f}' for x in [statistics.median(v),min(v),max(v)]],sep='\t',file=f)
