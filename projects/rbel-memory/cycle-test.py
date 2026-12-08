#!/usr/bin/env python3
"""Characterize actual RBel pair lifetime in a disposable committed checkout."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile

HERE = Path(__file__).resolve().parent
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--repo', type=Path, required=True)
p.add_argument('--revision', required=True)
p.add_argument('--out', type=Path, required=True)
a = p.parse_args()
repo, out = a.repo.resolve(), a.out.resolve()
if out.exists(): p.error('output already exists')
out.mkdir(parents=True)
revision = subprocess.check_output(['git','-C',str(repo),'rev-parse',a.revision+'^{commit}'], text=True).strip()
with tempfile.TemporaryDirectory(prefix='rbel-cycle-test-') as tmp, tempfile.TemporaryFile() as archive:
    subprocess.run(['git','-C',str(repo),'archive',revision],stdout=archive,check=True)
    archive.seek(0)
    with tarfile.open(fileobj=archive,mode='r:') as tar:
        tar.extractall(tmp,filter='data')
    source = Path(tmp)/'coworkers/rbel-bootstrap/bootstrap.rs'
    original = source.read_text()
    source.write_text(original+'\n'+(HERE/'cycle_test.rs').read_text())
    binary=Path(tmp)/'rbel-tests'
    with (out/'build.log').open('w') as log:
        subprocess.run(['sh',str(source.parent/'build.sh'),str(binary),'--test'],cwd=tmp,stdout=log,stderr=subprocess.STDOUT,check=True)
    with (out/'test.log').open('w') as log:
        subprocess.run([str(binary),'memory_cycle_characterization::','--nocapture'],cwd=tmp,stdout=log,stderr=subprocess.STDOUT,check=True)
    text=(out/'test.log').read_text()
    if '2 passed' not in text or '0 failed' not in text:
        raise RuntimeError('expected exactly two passing lifetime checks')
    metadata={'revision':revision,'bootstrap_sha256':hashlib.sha256(original.encode()).hexdigest(),
              'test_sha256':hashlib.sha256((HERE/'cycle_test.rs').read_bytes()).hexdigest(),
              'status':'passed','note':'Characterizes one Rust Rc pair self-cycle, not general leak detection.'}
    (out/'result.json').write_text(json.dumps(metadata,indent=2)+'\n')
    print(json.dumps(metadata,indent=2))
