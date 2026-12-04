from pathlib import Path
import subprocess,statistics
out=Path('/tmp/rbel-core-fix-18d5eb1/document-confirmation');out.mkdir(exist_ok=True)
bins={'baseline':'/tmp/rbel-main-9cc3884/rbel','candidate':'/tmp/rbel-core-fix-18d5eb1/rbel'}
data={}
docs=['areas/rbel/benchmark.rbel.md','areas/rbel/benchmark-graph.rbel.md','areas/rbel/benchmark-slow.rbel.md']
for i in range(5):
 for name in (('baseline','candidate') if i%2==0 else ('candidate','baseline')):
  lines=[]
  for doc in docs:
   lines.extend(subprocess.check_output([bins[name],'--benchmark',doc],text=True).splitlines())
  (out/f'{name}-{i}.txt').write_text('\n'.join(lines)+'\n')
  assert len(lines)==62 and len({l.split()[0] for l in lines})==62
  for l in lines:
   case,t=l.split();data.setdefault((name,case),[]).append(float(t)*1000)
 print('sample',i+1,'passed',flush=True)
with (out/'summary.tsv').open('w') as f:
 print('case','baseline_ms','candidate_ms','change_percent',sep='\t',file=f)
 for _,case in sorted(k for k in data if k[0]=='baseline'):
  a=statistics.median(data['baseline',case]);b=statistics.median(data['candidate',case])
  print(case,f'{a:.6f}',f'{b:.6f}',f'{100*(b/a-1):.2f}',sep='\t',file=f)
print((out/'summary.tsv').read_text(),flush=True)
