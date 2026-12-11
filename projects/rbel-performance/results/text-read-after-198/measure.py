import pathlib,subprocess,json
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-after-198'); out=pathlib.Path('/private/tmp/rbel-text-after-198'); binary=out/'main-pgo';docs=['benchmark-read-text-one.rbel.md','benchmark-read-text-1ms.rbel.md','benchmark-read-text-10ms.rbel.md','benchmark-json-decode.rbel.md']; results={}
for doc in docs:
 rows=[]
 for i in range(5):
  p=subprocess.run([str(binary),'--benchmark',str(root/'areas/rbel'/doc)],cwd=root,text=True,capture_output=True,timeout=120)
  if p.returncode: raise RuntimeError((doc,p.returncode,p.stdout,p.stderr))
  fields=p.stdout.strip().split()
  if len(fields)!=2: raise ValueError((doc,p.stdout))
  rows.append({'id':fields[0],'seconds':float(fields[1])});print(doc,i+1,p.stdout.strip(),flush=True)
 results[doc]=rows
(out/'newbase-results.json').write_text(json.dumps(results,indent=2)+'\n')
