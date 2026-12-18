"""Run in the disposable patched source tree under direnv exec ."""
import datetime
import hashlib
import json
from pathlib import Path
import subprocess
import time

cwd = Path(__file__).resolve().parent
binary = cwd/'rbel-profile'
fixture = cwd/'public-call.rbel.md'
def now():
    return {'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'monotonic': time.monotonic()}
meta = {'revision': '3c70a962b6a4f71bf1cc86488a7a67911b071288',
        'toolchain': subprocess.check_output(['rustc', '-Vv'],text=True),
        'patch_sha256': hashlib.sha256((cwd/'profile.patch').read_bytes()).hexdigest(),
        'build': ['rustc','--edition=2021','-O','-g','-C','split-debuginfo=packed',
                  'coworkers/rbel-bootstrap/bootstrap.rs','-o',str(binary)]}
subprocess.run(meta['build'],cwd=cwd,check=True)
meta['run'] = [str(binary),'--benchmark',str(fixture)]
p = subprocess.Popen(meta['run'],cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,bufsize=1)
try:
    meta['pid']=p.pid
    first = p.stderr.readline().strip()
    meta['begin'] = dict(now(), line=first)
    assert first == f'PROFILE_BEGIN pid={p.pid} calls=1200', first
    sample_cmd = ['/usr/bin/sample',str(p.pid),'5','2','-fullPaths','-file',str(cwd/'native.sample.txt')]
    meta['sample_command']=sample_cmd
    meta['sample_start']=now()
    r = subprocess.run(sample_cmd,cwd=cwd,capture_output=True,text=True)
    meta['sample_return'] = dict(now(),code=r.returncode,stdout=r.stdout,stderr=r.stderr,benchmark_still_alive=p.poll() is None)
    if r.returncode:
        raise RuntimeError(r.stderr)
    assert meta['sample_return']['benchmark_still_alive']
    last = p.stderr.readline().strip()
    meta['end']=dict(now(),line=last)
    out,err=p.communicate()
    meta['exit']=dict(now(),code=p.returncode,stdout=out,stderr=err)
    assert last == f'PROFILE_END pid={p.pid} calls=1200' and p.returncode==0, meta
finally:
    if p.poll() is None:
        p.terminate()
        p.wait()
    (cwd/'run.json').write_text(json.dumps(meta,indent=2)+'\n')
