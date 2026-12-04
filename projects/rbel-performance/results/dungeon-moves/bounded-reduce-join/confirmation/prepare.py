from pathlib import Path
import json,hashlib,subprocess,re
p=Path(__file__).resolve().parent;t=p.parent;s=t/'source';sha=lambda x:hashlib.sha256(x.read_bytes()).hexdigest()
proof=json.loads((t/'frozen-source.json').read_text());assert all(sha(s/n)==h for n,h in proof.items());assert sha(t/'rbel')=='66865ecbeeb6f2f2b02a226fb40a9debd7040b32695e481ffa9d1b7a79516f73'
listing=subprocess.check_output([str(t/'native-tests'),'--list'],text=True);(p/'native-test-list.txt').write_text(listing);assert re.search(r'193 tests, 0 benchmarks',listing);assert listing.count('bounded_reduce_join_')==5;assert 'measurement' not in listing
root=Path.cwd();fixture=Path('/tmp/rbel-private-list-tier/fixture.rbel.md');doc=root/'areas/rbel/benchmark.rbel.md';assert doc.read_bytes()==fixture.read_bytes();(p/'root-document.rbel.md').write_bytes(doc.read_bytes())
(s/'areas/rbel/benchmark.rbel.md').write_bytes(doc.read_bytes())
for n,count in [('benchmark.rbel.md',57),('benchmark-graph.rbel.md',3),('benchmark-slow.rbel.md',7)]:
 text=(s/'areas/rbel'/n).read_text();assert len(re.findall(r'^```rbel .*example',text,re.M))==count,(n,count)
 if n!='benchmark.rbel.md':assert (s/'areas/rbel'/n).read_bytes()==subprocess.check_output(['git','show','2eaf829:areas/rbel/'+n])
(p/'freeze.json').write_text(json.dumps(dict(base='2eaf829',source=proof,runtime_sha256=sha(t/'rbel'),native_tests_sha256=sha(t/'native-tests'),native_test_count=193,native_diagnostic_fixture=False,documents={n:sha(s/'areas/rbel'/n)for n in ['benchmark.rbel.md','benchmark-graph.rbel.md','benchmark-slow.rbel.md']},root_matches_tier_fixture=True),indent=2))
print('Exact frozen runtime/source verified;193 listed tests incl5 reduce cases,no measurement;67 document cases.')
