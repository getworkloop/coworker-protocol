import os,sys,platform,shutil,hashlib
from pathlib import Path as MetadataPath
import json as metadata_json
metadata=dict(invocation="direnv exec . sh -c 'cd /tmp/rbel-withs-one-layer-2eaf829 && exec python3 /tmp/rbel-withs-one-layer-2eaf829/real-pairs.py'",cwd=os.getcwd(),python=sys.executable,platform=platform.platform(),environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},resolved_tools={k:shutil.which(k) for k in ['python3','rustc','wasmtime']})
MetadataPath('/tmp/rbel-withs-one-layer-2eaf829/real-pairs.py-metadata.json').write_text(metadata_json.dumps(metadata,indent=2)+'\n')
import subprocess,json,pathlib,statistics
out=pathlib.Path('/tmp/rbel-withs-one-layer-2eaf829/real-confirmation');out.mkdir(exist_ok=True)
bins={'baseline':'/tmp/rbel-len-source-replay/rbel','candidate':'/tmp/rbel-withs-one-layer-2eaf829/rbel'}
times={}
for sample in range(6):
 pair={}
 for name in (('baseline','candidate') if sample%2==0 else ('candidate','baseline')):
  dest=out/f'{name}-{sample}.json'
  with (out/f'{name}-{sample}.log').open('w') as log:
   subprocess.run(['python3','/tmp/rbel-withs-one-layer-2eaf829/driver.py',str(dest),bins[name]],stdout=log,stderr=subprocess.STDOUT,check=True)
  r=json.loads(dest.read_text());assert r['completed'] and r['provider_calls']==0
  pair[name]=r
 a,b=pair['baseline']['phases'],pair['candidate']['phases']
 assert [(x['phase'],x['submission'],x['output']) for x in a]==[(x['phase'],x['submission'],x['output']) for x in b]
 if sample:
  for n,r in pair.items():
   for x in r['phases']:times.setdefault((n,x['phase']),[]).append(x['elapsed_seconds']*1000)
 print('pair',sample,'passed',flush=True)
summary={};
for (n,p),v in times.items():
 summary.setdefault(p,{})[n]=dict(samples_ms=v,median_ms=statistics.median(v),min_ms=min(v),max_ms=max(v));print(n,p,statistics.median(v),min(v),max(v),flush=True)
(out.parent/'confirmation-real-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
