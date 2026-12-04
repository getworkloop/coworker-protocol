import subprocess,json,os,sys,hashlib
from pathlib import Path
p=Path('/tmp/rbel-binary-equality-2eaf829');results={}
metadata=dict(invocation='direnv exec . python3 /tmp/rbel-binary-equality-2eaf829/real-pair.py',cwd=os.getcwd(),python=sys.executable,environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},observed_fixture_sha256=hashlib.sha256(Path('projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md').read_bytes()).hexdigest(),note='one screening pair; metadata head labels workload main, explicit executable digests in metadata.json')
(p/'real-metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
for label,binary in [('baseline','/tmp/rbel-len-source-replay/rbel'),('candidate',str(p/'rbel'))]:
 with (p/f'real-{label}.log').open('w') as log:
  subprocess.run([sys.executable,str(p/'driver.py'),str(p/f'real-{label}.json'),binary],stdout=log,stderr=subprocess.STDOUT,check=True)
 r=json.loads((p/f'real-{label}.json').read_text());assert r['completed'] and r['provider_calls']==0;results[label]=r
 print('PASS',label,flush=True)
a,b=results['baseline']['phases'],results['candidate']['phases'];assert [(r['phase'],r['submission'],r['output']) for r in a]==[(r['phase'],r['submission'],r['output']) for r in b]
summary=[]
for x,y in zip(a,b):
 summary.append(dict(phase=x['phase'],baseline_seconds=x['elapsed_seconds'],candidate_seconds=y['elapsed_seconds'],change_percent=100*(y['elapsed_seconds']/x['elapsed_seconds']-1),exact_source_and_output_parity=True))
(p/'real-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2),flush=True)
