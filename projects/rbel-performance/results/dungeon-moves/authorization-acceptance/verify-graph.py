#!/usr/bin/env python3
"""One serial five-sample sweep of the complete prepared PR69 graph document."""
import argparse,hashlib,json,os,pathlib,re,statistics,subprocess,sys,time
ap=argparse.ArgumentParser();ap.add_argument('--binary',type=pathlib.Path,required=True);ap.add_argument('--source-root',type=pathlib.Path,required=True);ap.add_argument('--output',type=pathlib.Path,required=True);a=ap.parse_args()
root=a.source_root.resolve();binary=a.binary.resolve();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
graph=root/'areas/rbel/benchmark-graph.rbel.md';text=graph.read_text();ids=re.findall(r'^```rbel id=([^\s]+)',text,re.M)
assert ids==['dungeon-find-record','dungeon-find-record-dynamic-err','dungeon-session-binding-dynamic','dungeon-find-record-lock-err','dungeon-demo-read-lock-err','dungeon-read-resource-lock-err','authorize-gm-read-resource-lock-err'],ids
(out/'metadata.json').write_text(json.dumps(dict(source_revision='5c6478540206ad8023aab8c0fa23060e6f769a80',runtime_equivalent='2eaf829',invocation=sys.argv,cwd=str(root),binary=str(binary),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),graph_sha256=hashlib.sha256(graph.read_bytes()).hexdigest(),expected_ids=ids,samples=5,environment={k:os.environ.get(k) for k in ['DIRENV_DIR','DIRENV_FILE','IN_NIX_SHELL','RBEL_AOT_DISABLE','PATH']},note='unchanged runtime; one full graph sweep, not an optimization comparison; no overlapping build/measurement'),indent=2)+'\n')
rows=[]
for sample in range(1,6):
 command=[str(binary),'--benchmark',str(graph)];started=time.time();r=subprocess.run(command,cwd=root,capture_output=True,text=True,timeout=300)
 (out/f'sample-{sample}.stdout.txt').write_text(r.stdout);(out/f'sample-{sample}.stderr.txt').write_text(r.stderr)
 (out/f'sample-{sample}.status.json').write_text(json.dumps(dict(command=command,returncode=r.returncode,started_unix=started,ended_unix=time.time()),indent=2)+'\n');r.check_returncode()
 parsed=[]
 for line in r.stdout.splitlines():
  ident,seconds=line.split();parsed.append(ident);rows.append(dict(sample=sample,case=ident,seconds=float(seconds)))
 assert parsed==ids,(parsed,ids)
 (out/'samples.json').write_text(json.dumps(rows,indent=2)+'\n');print('PASS',sample,'all7 graph expectations',flush=True)
summary=[]
for ident in ids:
 values=[r['seconds']*1000 for r in rows if r['case']==ident];assert len(values)==5
 summary.append(dict(case=ident,median_ms=statistics.median(values),min_ms=min(values),max_ms=max(values),samples_ms=values,target_ms=1))
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
with (out/'summary.tsv').open('w') as f:
 print('case','median_ms','min_ms','max_ms',sep='\t',file=f)
 for r in summary:print(r['case'],*[f"{r[k]:.6f}" for k in ['median_ms','min_ms','max_ms']],sep='\t',file=f)
print((out/'summary.tsv').read_text(),flush=True)
