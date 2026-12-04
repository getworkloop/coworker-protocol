"""Prepared runner: execute only when parent returns the CPU slot."""
from pathlib import Path
import subprocess,json,hashlib,os,datetime
p=Path(__file__).resolve().parent;root=p/'source/coworkers/rbel-bootstrap';frozen=json.loads((p/'frozen-source.json').read_text());sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
def verify():
 for name,digest in frozen['production_files'].items():assert sha(root/name)==digest
 assert 'fn compiler_cell_lookup_measurement(' not in (root/'aot.rs').read_text()
verify();command=['sh',str(root/'build.sh'),str(p/'rbel')]
with (p/'build-runtime.log').open('wb') as log:r=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT)
meta=dict(command=command,exit_code=r.returncode,base='2eaf829',source=frozen['production_files'],environment={k:os.environ.get(k) for k in ['DIRENV_DIR','IN_NIX_SHELL','RBEL_AOT_DISABLE','PATH']},finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
if r.returncode==0:verify();meta['binary_sha256']=sha(p/'rbel')
(p/'runtime-build-metadata.json').write_text(json.dumps(meta,indent=2)+'\n');r.check_returncode()
