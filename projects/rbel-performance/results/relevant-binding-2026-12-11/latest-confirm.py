import pathlib,subprocess,statistics,json,sys
root=pathlib.Path('/Users/randallb/code/getworkloop/coworker-protocol--text-next'); out=pathlib.Path('/private/tmp/rbel-text-next');doc=root/'areas/rbel/benchmark-read-text-1ms.rbel.md'
mode=sys.argv[1];bins={'a':out/'latest-base-pgo','b':out/('latest-base-pgo' if mode=='noise' else 'latest-candidate-pgo')};rows=[]
for i in range(10):
 pair=[]
 for arm in ('a','b') if i%2==0 else ('b','a'):
  p=subprocess.run([str(bins[arm]),'--benchmark',str(doc)],cwd=root,text=True,capture_output=True,check=True,timeout=90)
  fields=p.stdout.strip().split()
  if len(fields)!=2 or fields[0]!='read-text-small-616': raise ValueError((p.stdout,p.stderr))
  pair.append({'arm':arm,'seconds':float(fields[1])})
 rows.append(pair);print(json.dumps(pair),flush=True)
(out/f'latest-confirm-{mode}.json').write_text(json.dumps(rows,indent=2)+'\n')
