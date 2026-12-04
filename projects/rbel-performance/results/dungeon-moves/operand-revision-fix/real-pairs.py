import subprocess,json,pathlib,statistics
out=pathlib.Path('/tmp/rbel-core-fix-18d5eb1/real-confirmation');out.mkdir(exist_ok=True)
bins={'baseline':'/tmp/rbel-main-9cc3884/rbel','candidate':'/tmp/rbel-core-fix-18d5eb1/rbel'}
times={}
for sample in range(6):
 pair={}
 for name in (('baseline','candidate') if sample%2==0 else ('candidate','baseline')):
  dest=out/f'{name}-{sample}.json'
  with (out/f'{name}-{sample}.log').open('w') as log:
   subprocess.run(['python3','/tmp/rbel-core-fix-18d5eb1/driver.py',str(dest),bins[name]],stdout=log,stderr=subprocess.STDOUT,check=True)
  r=json.loads(dest.read_text());assert r['completed'] and r['provider_calls']==0
  pair[name]=r
 a,b=pair['baseline']['phases'],pair['candidate']['phases']
 assert [(x['phase'],x['submission'],x['output']) for x in a]==[(x['phase'],x['submission'],x['output']) for x in b]
 if sample:
  for n,r in pair.items():
   for x in r['phases']:times.setdefault((n,x['phase']),[]).append(x['elapsed_seconds']*1000)
 print('pair',sample,'passed',flush=True)
for (n,p),v in times.items():print(n,p,statistics.median(v),min(v),max(v),flush=True)
