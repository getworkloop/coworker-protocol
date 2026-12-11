from pathlib import Path
import json,os,re,subprocess,time
root=Path.home()/'code/getworkloop/coworker-protocol--json-nontail'
out=Path.home()/'pgo-followup-studio'
bins={x:out/x for x in ('pgo-5df','non-tail-candidate')}
docs=['benchmark-0-nano.rbel.md','benchmark-0-micro.rbel.md','benchmark-graph-micro.rbel.md','benchmark-json-decode-micro.rbel.md','benchmark-1ms.rbel.md','benchmark-graph.rbel.md','benchmark-text.rbel.md','benchmark-json-decode.rbel.md','benchmark-source-match.rbel.md','benchmark-read-text-1ms.rbel.md','benchmark-read-text-one.rbel.md','benchmark-10ms.rbel.md','benchmark-read-text-10ms.rbel.md','benchmark-slow.rbel.md','benchmark-100ms.rbel.md','benchmark-1s.rbel.md','benchmark-10s.rbel.md','benchmark-1min.rbel.md','benchmark-long.rbel.md']
example=re.compile(r'^```rbel[ \t]+[^\n]*?(?<!\S)example(?=[ \t]|$)',re.M)
with (out/'non-tail-broad.jsonl').open('w',buffering=1) as f:
 for doc in docs:
  path=root/'areas/rbel'/doc
  if not example.search(path.read_text()):
   print('skip no examples',doc,flush=True);continue
  for pair in range(1,6):
   for name in (('pgo-5df','non-tail-candidate') if pair%2 else ('non-tail-candidate','pgo-5df')):
    start=time.time();r=subprocess.run([str(bins[name]),'--benchmark',str(path)],cwd=root,text=True,capture_output=True,timeout=1800)
    f.write(json.dumps({'document':doc,'pair':pair,'name':name,'start':start,'seconds':time.time()-start,'load':os.getloadavg(),'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr})+'\n')
    print(doc,pair,name,'exit',r.returncode,'wall',round(time.time()-start,1),flush=True)
    if r.returncode:raise SystemExit('benchmark failed')
(out/'non-tail-broad-complete').write_text('ok\n')
