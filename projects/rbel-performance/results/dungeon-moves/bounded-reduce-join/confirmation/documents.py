import os,sys,platform,shutil,hashlib
from pathlib import Path as MetadataPath
import json as metadata_json
metadata=dict(invocation="direnv exec . sh -c 'cd /tmp/rbel-reduce-compilation-trial/source && exec python3 /tmp/rbel-reduce-compilation-trial/confirmation/documents.py'",cwd=os.getcwd(),python=sys.executable,platform=platform.platform(),environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},resolved_tools={k:shutil.which(k) for k in ['python3','rustc','wasmtime']})
MetadataPath('/tmp/rbel-reduce-compilation-trial/confirmation/documents.py-metadata.json').write_text(metadata_json.dumps(metadata,indent=2)+'\n')
from pathlib import Path
import subprocess,statistics
out=Path('/tmp/rbel-reduce-compilation-trial/confirmation/document-confirmation');out.mkdir(exist_ok=True)
bins={'baseline':'/tmp/rbel-len-source-replay/rbel','candidate':'/tmp/rbel-reduce-compilation-trial/rbel'}
data={}
docs=['areas/rbel/benchmark.rbel.md','areas/rbel/benchmark-graph.rbel.md','areas/rbel/benchmark-slow.rbel.md']
for i in range(5):
 for name in (('baseline','candidate') if i%2==0 else ('candidate','baseline')):
  lines=[]
  for doc in docs:
   result=subprocess.run([bins[name],'--benchmark',doc],text=True,capture_output=True)
   stem=Path(doc).name.replace('.rbel.md','')
   (out/f'{name}-{i}-{stem}.stdout.txt').write_text(result.stdout)
   (out/f'{name}-{i}-{stem}.stderr.txt').write_text(result.stderr)
   result.check_returncode()
   lines.extend(result.stdout.splitlines())
  (out/f'{name}-{i}.txt').write_text('\n'.join(lines)+'\n')
  assert len(lines)==67 and len({l.split()[0] for l in lines})==67
  for l in lines:
   case,t=l.split();data.setdefault((name,case),[]).append(float(t)*1000)
 print('sample',i+1,'passed',flush=True)
with (out/'summary.tsv').open('w') as f:
 print('case','baseline_ms','candidate_ms','change_percent',sep='\t',file=f)
 for _,case in sorted(k for k in data if k[0]=='baseline'):
  a=statistics.median(data['baseline',case]);b=statistics.median(data['candidate',case])
  print(case,f'{a:.6f}',f'{b:.6f}',f'{100*(b/a-1):.2f}',sep='\t',file=f)
print((out/'summary.tsv').read_text(),flush=True)
