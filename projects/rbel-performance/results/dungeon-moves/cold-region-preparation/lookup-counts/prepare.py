from pathlib import Path
import subprocess,tarfile,io,difflib,json,hashlib,ast
p=Path(__file__).resolve().parent;root=p/'source';root.mkdir(exist_ok=True);prior=Path('/tmp/rbel-region-cold-split')
a=subprocess.run(['git','archive','2eaf829'],check=True,stdout=subprocess.PIPE).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(root,filter='data')
patch=(prior/'cold-split.patch').read_bytes();(p/'prior-cold-split.patch').write_bytes(patch)
r=subprocess.run(['patch','-p1','-d',str(root)],input=patch,capture_output=True);(p/'patch.stdout.txt').write_bytes(r.stdout);(p/'patch.stderr.txt').write_bytes(r.stderr);r.check_returncode()
r=root/'coworkers/rbel-bootstrap';(r/'region_lookup.rs').write_text((p/'region_lookup.rs').read_text())
f=r/'bootstrap.rs';s=f.read_text().replace('mod region_profile;','mod region_profile;\nmod region_lookup;',1);f.write_text(s)
f=r/'region_profile.rs';s=f.read_text();s=s.replace('    }));\n}\n\npub(crate) fn count','    }));\n    super::region_lookup::begin();\n}\n\npub(crate) fn count',1)
s=s.replace('RBEL_REGION_COLD_SPLIT_V1','RBEL_REGION_LOOKUP_V1')
s=s.replace('\\"events\\":[{}]}}",','\\"events\\":[{}],\\"lookups\\":{}}}",',1)
s=s.replace('phase.name, end_ns, phase.nesting_valid, phase.active.len(), counts, events)','phase.name, end_ns, phase.nesting_valid, phase.active.len(), counts, events, super::region_lookup::finish())',1);assert 'lookups' in s;f.write_text(s)
f=r/'aot.rs';s=f.read_text();a=s.index('pub(in super::super) fn make_region(');b=s.index('\npub(in super::super) fn same_syntax',a);part=s[a:b]
part=part.replace('    let environment = list([\n        globe,','    let lookup_globe = globe.clone();\n    let lookup_fuel = PUBLIC_LOOKUP_FUEL.with(Clone::clone);\n    let environment = list([\n        globe,',1)
part=part.replace('        PUBLIC_LOOKUP_FUEL.with(Clone::clone),','        lookup_fuel.clone(),',1)
part=part.replace('    let prepared = lowerer(','    let lookup_scope = super::super::super::region_lookup::RegionScope::enter(lookup_globe, lookup_fuel);\n    let prepared = lowerer(',1)
part=part.replace('    let prepared = match prepared {','    lookup_scope.finish(&prepared);\n    drop(lookup_scope);\n    let prepared = match prepared {',1);s=s[:a]+part+s[b:];f.write_text(s)
f=r/'compile_bel.py';s=f.read_text();needle='        return out + body + ["}", ""]\n\ndef lower_symbol_span';assert s.count(needle)==1
addition='''        if self.name == "public-plan-cell":
            assert list(self.params) == ["key", "entries", "fuel"]
            assert form == ["if", ["no", "entries"], "nil", ["no", "fuel"],
                            ["err", "'public-plan-lookup-budget"],
                            ["id", "key", ["car", ["car", "entries"]]], ["car", "entries"],
                            ["public-plan-cell", "key", ["cdr", "entries"], ["cdr", "fuel"]]]
            # Preserve the original generated branches and loop. Local counters
            # observe entry inspections; aggregate once around the same Result.
            text = "\\n".join(body)
            marker = "                if identical(&v_0, &(car(&(car(&v_1)?))?)) {"
            assert text.count(marker) == 1
            text = text.replace(marker, "                lookup.nodes += 1;\\n" + marker)
            hit = "                    return Ok(car(&v_1)?);"
            assert text.count(hit) == 1
            text = text.replace(hit, "                    lookup.hit = true;\\n" + hit)
            lines = text.splitlines()
            errors = [index for index, line in enumerate(lines) if "evaluator.error_text(error)" in line]
            assert len(errors) == 1
            lines.insert(errors[0], "                lookup.budget = true;")
            return out + [
                "    let mut lookup = super::super::super::region_lookup::Lookup::begin(&args[1], &args[2]);",
                "    let result = (|| -> Result<Value> {",
                *["    " + line for line in lines],
                "    })();",
                "    lookup.finish(&result);",
                "    result",
                "}", "",
            ]
'''
s=s.replace(needle,addition+needle,1);f.write_text(s)
for name in ['trace-dungeon.py','analyze.py','outcomes.py','distributions.py','audit-config.json']:
 text=(prior/name).read_text().replace('RBEL_REGION_COLD_SPLIT_V1','RBEL_REGION_LOOKUP_V1').replace('/tmp/rbel-region-cold-split/unused','/tmp/rbel-region-lookup-counts/unused');(p/name).write_text(text)
ref=(prior/'control.json').read_bytes();assert hashlib.sha256(ref).hexdigest()=='e75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234';(p/'control.json').write_bytes(ref)
for f in p.glob('*.py'):ast.parse(f.read_text())
# Python generator only; assert it emitted the target rather than silent fallback.
result=subprocess.run(['python3',str(r/'compile_bel.py'),str(p/'generated.rs')],capture_output=True);(p/'generator.stdout.txt').write_bytes(result.stdout);(p/'generator.stderr.txt').write_bytes(result.stderr);result.check_returncode();text=(p/'generated.rs').read_text();assert 'lookup.nodes += 1;' in text and 'lookup.finish(&result);' in text
names=['bootstrap.rs','document_repl.rs','closure_regions.rs','aot.rs','compile_bel.py','region_profile.rs','region_lookup.rs'];patch=''
for name in names:
 old='' if name in ['region_profile.rs','region_lookup.rs'] else subprocess.run(['git','show','2eaf829:coworkers/rbel-bootstrap/'+name],check=True,capture_output=True,text=True).stdout
 patch+=''.join(difflib.unified_diff(old.splitlines(True),(r/name).read_text().splitlines(True),fromfile='/dev/null' if name in ['region_profile.rs','region_lookup.rs'] else 'a/coworkers/rbel-bootstrap/'+name,tofile='b/coworkers/rbel-bootstrap/'+name))
(p/'lookup-counts.patch').write_text(patch);(p/'source-metadata.json').write_text(json.dumps(dict(base='2eaf829',source_sha256={n:hashlib.sha256((r/n).read_bytes()).hexdigest() for n in names},generator_target_verified=True,prior_trace_preserved=str(prior)),indent=2)+'\n')
print('Generated original lookup instrumented with local node/hit/budget fields and one aggregate per return')
