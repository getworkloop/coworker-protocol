from pathlib import Path
import subprocess,tarfile,io,json,hashlib,ast
p=Path(__file__).resolve().parent;baseline=Path('/tmp/rbel-region-cold-split');candidate=p/'source';candidate.mkdir(exist_ok=True);sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
base_meta=json.loads((baseline/'source-metadata.json').read_text())
for name,digest in base_meta['source_sha256'].items():assert sha(baseline/'source/coworkers/rbel-bootstrap'/name)==digest
assert sha(baseline/'rbel')==json.loads((baseline/'STATUS.json').read_text())['binary_sha256']
a=subprocess.run(['git','archive','e08f43b'],capture_output=True,check=True).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(candidate,filter='data')
patch=(baseline/'cold-split.patch').read_bytes();(p/'same-cold-split.patch').write_bytes(patch)
r=subprocess.run(['patch','-p1','-d',str(candidate)],input=patch,capture_output=True);(p/'patch.stdout.txt').write_bytes(r.stdout);(p/'patch.stderr.txt').write_bytes(r.stderr);r.check_returncode()
# Same observer module, hooks and complete timed bodies, not just same labels.
b=baseline/'source/coworkers/rbel-bootstrap';c=candidate/'coworkers/rbel-bootstrap'
proof={}
for name in ['region_profile.rs','closure_regions.rs','document_repl.rs','bootstrap.rs']:
 assert (b/name).read_bytes()==(c/name).read_bytes();proof[name]=sha(c/name)
def region_body(file):
 text=file.read_text();start=text.index('pub(in super::super) fn make_region(');end=text.index('\npub(in super::super) fn same_syntax',start);return text[start:end]
assert region_body(b/'aot.rs')==region_body(c/'aot.rs');proof['aot.make_region']=hashlib.sha256(region_body(c/'aot.rs').encode()).hexdigest()
assert 'const PUBLIC_LOOKUP_LIMIT: usize = 512;' in (c/'aot.rs').read_text()
reference=(baseline/'control.json').read_bytes();assert hashlib.sha256(reference).hexdigest()=='e75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234';(p/'control.json').write_bytes(reference)
for name in ['audit-config.json','analyze.py','outcomes.py','distributions.py']:(p/name).write_text((baseline/name).read_text())
driver=(baseline/'trace-dungeon.py').read_text();driver=driver.replace("parser.add_argument('--binary',required=True,type=pathlib.Path)","parser.add_argument('--binary',required=True,type=pathlib.Path)\nparser.add_argument('--runtime-revision',required=True)")
driver=driver.replace("head=config['source_revision']","head=args.runtime_revision,workload_revision=config['source_revision']")
(p/'trace-dungeon.py').write_text(driver);ast.parse(driver)
(p/'instrumentation-proof.json').write_text(json.dumps(dict(baseline_base='2eaf829',candidate_base='e08f43b',baseline_binary=str(baseline/'rbel'),baseline_binary_sha256=sha(baseline/'rbel'),exact_same_patch_sha256=hashlib.sha256(patch).hexdigest(),identical_observer_and_timed_body_sha256=proof,lookup_fuel_limit_both_512=True,reference_sha256=hashlib.sha256(reference).hexdigest(),candidate_source_sha256={n:sha(c/n) for n in ['eval.rs','aot.rs','compile_bel.py','region_profile.rs','document_repl.rs','closure_regions.rs','bootstrap.rs']}),indent=2)+'\n')
print('Existing baseline binary/source verified; exact same observer and timed-body bytes on candidate')
