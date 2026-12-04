from pathlib import Path
import subprocess,json,hashlib,statistics
p=Path(__file__).parent;doc=Path('/tmp/rbel-private-list-components/source/areas/rbel/private-list-components.rbel.md');baseline=Path('/tmp/rbel-len-source-replay/rbel');candidate=p/'rbel'
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
assert sha(baseline)=='cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3'
metadata={'base':'2eaf829','document':str(doc),'document_sha256':sha(doc),'baseline_sha256':sha(baseline),'candidate_sha256':sha(candidate),'samples_per_binary':3,'timing':'unchanged timing=closure prepared operands; builtin expected verification outside timed calls','command_prefix':['direnv','exec','.']}
(p/'screen-metadata.json').write_text(json.dumps(metadata,indent=2))
rows=[]; expected=None
for pair in range(3):
 for name in (['baseline','candidate'] if pair%2==0 else ['candidate','baseline']):
  binary=baseline if name=='baseline' else candidate;stem=f'screen-{pair}-{name}';cmd=['direnv','exec','.',str(binary),'--benchmark',str(doc)]
  with (p/(stem+'.stdout.txt')).open('w')as out,(p/(stem+'.stderr.txt')).open('w')as err:r=subprocess.run(cmd,stdout=out,stderr=err,timeout=180)
  rows.append({'pair':pair,'binary':name,'command':cmd,'exit_code':r.returncode});(p/'screen-stages.json').write_text(json.dumps(rows,indent=2));r.check_returncode()
  result={k:float(v) for k,v in (line.split() for line in (p/(stem+'.stdout.txt')).read_text().splitlines())}
  if expected is None:expected=set(result)
  assert set(result)==expected and len(result)==12
  rows[-1]['seconds_per_call']=result
  print(stem,'passed',flush=True)
summary={}
for k in sorted(expected):
 sides={name:[r['seconds_per_call'][k] for r in rows if r['binary']==name]for name in ('baseline','candidate')}
 stats={name:{'median_ns':statistics.median(v)*1e9,'min_ns':min(v)*1e9,'max_ns':max(v)*1e9,'raw_seconds':v}for name,v in sides.items()}
 stats['percent_change']=(statistics.median(sides['candidate'])/statistics.median(sides['baseline'])-1)*100;summary[k]=stats
(p/'screen-stages.json').write_text(json.dumps(rows,indent=2));(p/'screen-summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
