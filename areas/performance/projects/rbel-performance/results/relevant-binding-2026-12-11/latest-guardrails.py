import json,pathlib,re,statistics,subprocess
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--relevant-bindings'); out=pathlib.Path('/private/tmp/rbel-text-next');bins={'a':out/'latest-base-pgo','b':out/'latest-candidate-pgo'}
def extract(src,id,dest):
 s=(root/'areas/rbel'/src).read_text(); pattern=r'```rbel id='+re.escape(id)+r'[^\n]*\n.*?\n```'; m=re.search(pattern,s,re.S)
 if not m:raise ValueError(id)
 dest.write_text('# Guardrail\n\n'+m.group()+'\n')
extract('benchmark-0-nano.rbel.md','bootstrap-closure-calls',out/'guard-closure.rbel.md')
extract('benchmark-1ms.rbel.md','repl-example-paste',out/'guard-reader.rbel.md')
docs=[root/'areas/rbel/benchmark-read-text-one.rbel.md',root/'areas/rbel/benchmark-read-text-10ms.rbel.md',root/'areas/rbel/benchmark-json-decode.rbel.md',out/'guard-closure.rbel.md',out/'guard-reader.rbel.md'];results={}
for doc in docs:
 rows=[]
 for i in range(5):
  pair=[]
  for arm in (('a','b') if i%2==0 else ('b','a')):
   p=subprocess.run([str(bins[arm]),'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,check=True,timeout=180);fields=p.stdout.strip().split()
   if len(fields)!=2:raise ValueError((doc,p.stdout,p.stderr))
   pair.append({'arm':arm,'id':fields[0],'seconds':float(fields[1])})
  rows.append(pair);print(doc.name,i+1,json.dumps(pair),flush=True)
 results[doc.name]=rows
(out/'latest-guardrails.json').write_text(json.dumps(results,indent=2)+'\n')
