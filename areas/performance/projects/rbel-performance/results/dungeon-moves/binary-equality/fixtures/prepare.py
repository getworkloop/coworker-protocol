import pathlib,re,subprocess,tarfile,io,json,hashlib
p=pathlib.Path(__file__).resolve().parent
legs=pathlib.Path('/tmp/rbel-whole-count-legs/legs.rbel.md').read_text();nz=pathlib.Path('/tmp/rbel-checkpoint-read-probes/nonzero.rbel.md').read_text()
ids=['equal-input-to-prepared-reconstruction-18','equal-input-to-prepared-reconstruction-5','whole-count-original-5','whole-count-original-18']
blocks=re.findall(r'```rbel id=([^\s]+)[^\n]*\n.*?```',legs,re.S)
selected=[]
for ident in ids:
 matches=re.findall(r'```rbel id='+re.escape(ident)+r'[^\n]*\n.*?```',legs,re.S);assert len(matches)==1
 selected.append(matches[0])
(p/'equality.rbel.md').write_text('# Frozen measured equality screen\n\n'+'\n\n'.join(selected)+'\n')
(p/'checkpoint.rbel.md').write_text(nz)
(p/'original-legs.rbel.md').write_text(legs)
(p/'original-nonzero.rbel.md').write_text(nz)
source=p/'source';source.mkdir(exist_ok=True)
archive=subprocess.run(['git','archive','2eaf829'],check=True,stdout=subprocess.PIPE).stdout
with tarfile.open(fileobj=io.BytesIO(archive)) as t:t.extractall(source,filter='data')
(p/'provenance.json').write_text(json.dumps(dict(source_revision='2eaf829',primary=ids[0],selected_leg_ids=ids,comparator_source='/tmp/rbel-checkpoint-read-probes/nonzero.rbel.md',leg_source='/tmp/rbel-whole-count-legs/legs.rbel.md',copied_fences_byte_identical=True,prepared_only=True,extra_controls='No standalone plain structural equality/atom controls found in pinned official root fixture; none invented.'),indent=2)+'\n')
