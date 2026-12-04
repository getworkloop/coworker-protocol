"""Prepared only. One explicit control/diagnostic pair at a chosen offset."""
from pathlib import Path
import argparse,subprocess,sys,json,hashlib,os
p=Path(__file__).resolve().parent;ap=argparse.ArgumentParser();ap.add_argument('--control-binary',required=True,type=Path);ap.add_argument('--diagnostic-binary',required=True,type=Path);ap.add_argument('--offset',type=int,default=0);ap.add_argument('--output',required=True,type=Path);a=ap.parse_args();a.output.mkdir(parents=True,exist_ok=False)
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest();assert sha(a.control_binary)=='cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3';assert sha(p/'control.json')=='e75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234'
source=json.loads((p/'source-metadata.json').read_text())
for n,digest in source['source_sha256'].items():assert sha(p/'source/coworkers/rbel-bootstrap'/n)==digest
(a.output/'metadata.json').write_text(json.dumps(dict(base='2eaf829',diagnostic_only=True,not_benchmark=True,offset=a.offset%32,rate=32,order=['control','diagnostic'],binaries={k:dict(path=str(v.resolve()),sha256=sha(v)) for k,v in [('control',a.control_binary),('diagnostic',a.diagnostic_binary)]},environment={k:os.environ.get(k) for k in ['DIRENV_DIR','IN_NIX_SHELL','RBEL_AOT_DISABLE']}),indent=2)+'\n')
for mode,binary in [('control',a.control_binary),('diagnostic',a.diagnostic_binary)]:
 out=a.output/mode/'observations.json';cmd=[sys.executable,str(p/'trace-dungeon.py'),'--binary',str(binary.resolve()),'--runtime-revision','2eaf829','--cwd',str(p/'source'),'--reference-json',str(p/'control.json'),'--output',str(out),'--mode',mode,'--offset',str(a.offset%32)]
 with (a.output/(mode+'.log')).open('wb') as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT,timeout=660)
 (a.output/(mode+'.status.json')).write_text(json.dumps(dict(command=cmd,returncode=r.returncode))+'\n');r.check_returncode();print(mode,'exact parity passed',flush=True)
