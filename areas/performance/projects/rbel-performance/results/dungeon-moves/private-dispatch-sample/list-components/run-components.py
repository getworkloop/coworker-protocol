from pathlib import Path
import subprocess,json,hashlib
p=Path(__file__).parent;doc=p/'source/areas/rbel/private-list-components.rbel.md';binary=Path('/tmp/rbel-len-source-replay/rbel');rows=[]
for i in range(3):
 cmd=['direnv','exec','.',str(binary),'--benchmark',str(doc)]
 with (p/f'components-{i}.stdout.txt').open('w')as out,(p/f'components-{i}.stderr.txt').open('w')as err:r=subprocess.run(cmd,stdout=out,stderr=err,timeout=180)
 rows.append(dict(sample=i,returncode=r.returncode,command=cmd));(p/'component-stages.json').write_text(json.dumps(rows,indent=2));r.check_returncode();print(i,'passed',flush=True)
(p/'component-input-proof.json').write_text(json.dumps(dict(base='2eaf829',document_sha256=hashlib.sha256(doc.read_bytes()).hexdigest(),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),samples=3,prepared=True),indent=2))
