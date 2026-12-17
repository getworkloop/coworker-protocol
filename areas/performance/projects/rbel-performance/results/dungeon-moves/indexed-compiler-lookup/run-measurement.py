"""Prepared paired runner; invoke only after CPU/build authorization."""
from pathlib import Path
import argparse,subprocess,json,hashlib,re,statistics,os
p=Path(__file__).resolve().parent;ap=argparse.ArgumentParser();ap.add_argument('--baseline',type=Path,required=True);ap.add_argument('--candidate',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);ap.add_argument('--pairs',type=int,default=5);args=ap.parse_args();args.output.mkdir(exist_ok=False,parents=True)
assert not os.environ.get('RBEL_AOT_DISABLE')
binaries={name:getattr(args,name).resolve() for name in ['baseline','candidate']};sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest();rows=[];expected=None
(args.output/'metadata.json').write_text(json.dumps(dict(base='2eaf829',harness_sha256=sha(p/'measurement-test.rs'),primary='warm-late450',calls=10000,pairs=args.pairs,binaries={k:dict(path=str(v),sha256=sha(v)) for k,v in binaries.items()},environment={k:os.environ.get(k) for k in ['DIRENV_DIR','IN_NIX_SHELL','RBEL_AOT_DISABLE']},timing='actual generated public_plan_cell calls; all setup and identity checks outside timer'),indent=2)+'\n')
for pair in range(1,args.pairs+1):
 for variant in (['baseline','candidate'] if pair%2 else ['candidate','baseline']):
  cmd=[str(binaries[variant]),'eval::base::aot::tests::compiler_cell_lookup_measurement','--exact','--ignored','--nocapture','--test-threads=1']
  r=subprocess.run(cmd,capture_output=True,text=True,timeout=180)
  stem=args.output/f'pair-{pair}-{variant}';stem.with_suffix('.stdout.txt').write_text(r.stdout);stem.with_suffix('.stderr.txt').write_text(r.stderr);stem.with_suffix('.status.json').write_text(json.dumps(dict(command=cmd,returncode=r.returncode))+'\n');r.check_returncode()
  found=[json.loads(m) for m in re.findall(r'COMPILER_CELL_MEASURE_V1 (\{[^\n]*\})',r.stdout)];assert len(found)==9
  ids=[r['case'] for r in found]
  if expected is None:expected=ids
  assert ids==expected
  for row in found:rows.append(dict(pair=pair,variant=variant,**row,ns_per_call=row['elapsed_ns']/row['calls']))
  (args.output/'samples.json').write_text(json.dumps(rows,indent=2)+'\n');print('PASS',pair,variant,flush=True)
with (args.output/'summary.tsv').open('w') as f:
 print('case','variant','median_ns','min_ns','max_ns','samples',sep='\t',file=f)
 for case in expected:
  for variant in binaries:
   values=[r['ns_per_call'] for r in rows if r['case']==case and r['variant']==variant];print(case,variant,*[f'{v:.6f}' for v in [statistics.median(values),min(values),max(values)]],len(values),sep='\t',file=f)
