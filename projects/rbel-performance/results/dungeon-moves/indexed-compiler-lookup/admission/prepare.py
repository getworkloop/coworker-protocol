from pathlib import Path
import subprocess,tarfile,io,json,hashlib,difflib,ast
p=Path(__file__).resolve().parent;root=p/'source';root.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','e08f43b'],capture_output=True,check=True).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(root,filter='data')
r=root/'coworkers/rbel-bootstrap';names=['bootstrap.rs','document_repl.rs','eval.rs','aot.rs','compile_bel.py'];original={n:(r/n).read_text() for n in names}
# Confirm runtime equals the candidate actually screened, excluding test-only edits.
for name in ['eval.rs','aot.rs','compile_bel.py']:
 expected=Path('/tmp/rbel-cold-index-trial/source/coworkers/rbel-bootstrap')/name
 assert (r/name).read_text().split('#[cfg(test)]')[0]==expected.read_text().split('#[cfg(test)]')[0],name
(r/'admission.rs').write_text((p/'admission.rs').read_text())
f=r/'bootstrap.rs';f.write_text(f.read_text().replace('mod benchmark;','mod benchmark;\nmod admission;',1))
f=r/'document_repl.rs';s=f.read_text().replace('        let displayed_input = event == "enter"','        if event == "enter" { super::admission::begin(); }\n        let displayed_input = event == "enter"',1)
s=s.replace('        (prompt, editing) = view(evaluator, state.clone())?;\n        draw(output, &prompt, &editing, &mut previous)?;','        (prompt, editing) = view(evaluator, state.clone())?;\n        if event == "enter" {\n            if let Some(report) = super::admission::finish() { writeln!(output, "{report}")?; }\n        }\n        draw(output, &prompt, &editing, &mut previous)?;',1);f.write_text(s)
f=r/'eval.rs';s=f.read_text();a=s.index('    fn public_cell(');b=s.index('    pub(super) fn values_equal',a);part=s[a:b]
part=part.replace('        if !fresh {\n            let mut cells','        if !fresh {\n            let build = super::admission::IndexBuild::start(entries, self.expansion_revision);\n            let mut cells',1).replace('                cells, extent,\n            });','                cells, extent,\n            });\n            build.finish(extent);',1)
a2=part.index('    fn compiler_public_cell(')
part=part[:a2]+'''    fn compiler_public_cell(&self, key: &Value, entries: &Value, limit: usize) -> Option<Value> {
        let note = |reason, position, actual_known| super::admission::decision(
            reason, self.expansion_revision, entries, self.globals.get("globe"),
            self.public_cells.as_ref().map(|index| (index.revision, &index.root, index.extent)),
            position, actual_known);
        let Value::Symbol(key) = key else { note("unsupported_key", None, false); return None };
        let Some(globe) = self.globals.get("globe") else { note("no_current_globe", None, false); return None };
        if !identical(entries, globe) { note("not_current_globe", None, false); return None }
        let Some(index) = self.public_cells.as_ref() else { note("cold_index", None, false); return None };
        if index.revision != self.expansion_revision || !identical(&index.root, entries) {
            let reason = match (index.revision != self.expansion_revision, !identical(&index.root, entries)) {
                (true, true) => "stale_epoch_and_root", (true, false) => "stale_epoch",
                (false, true) => "stale_root", _ => unreachable!(),
            };
            note(reason, None, false);
            return None;
        }
        match index.cells.get(key) {
            Some((cell, position)) if *position <= limit => {
                note("indexed_hit", Some(*position), true); Some(cell.clone())
            }
            Some((_, position)) => { note("out_of_bound_hit", Some(*position), true); None }
            None if index.extent <= limit => { note("indexed_miss", None, true); Some(Value::Nil) }
            None => { note("out_of_bound_miss", None, true); None }
        }
    }

'''
s=s[:a]+part+s[b:];f.write_text(s)
f=r/'compile_bel.py';s=f.read_text();needle='                "        if let Some(cell) = evaluator.compiler_public_cell(&args[0], &args[1], PUBLIC_LOOKUP_LIMIT) {",';assert needle in s
s=s.replace(needle,'                "        let _fuel = super::super::super::admission::FuelScope::enter(&args[2]);",\n'+needle,1);f.write_text(s)
f=r/'aot.rs';s=f.read_text();a=s.index('pub(in super::super) fn make_region(');b=s.index('\npub(in super::super) fn same_syntax',a);part=s[a:b]
part=part.replace('    let environment = list([\n        globe,','    let lookup_globe = globe.clone();\n    let lookup_fuel = PUBLIC_LOOKUP_FUEL.with(Clone::clone);\n    let environment = list([\n        globe,',1).replace('        PUBLIC_LOOKUP_FUEL.with(Clone::clone),','        lookup_fuel.clone(),',1)
part=part.replace('    let prepared = PUBLIC_REGION?(','    let lowerer = PUBLIC_REGION?;\n    let scope = super::super::super::admission::RegionScope::enter(lookup_globe, lookup_fuel);\n    let prepared = lowerer(',1)
part=part.replace('    ).ok()?;','    );\n    scope.finish(&prepared);\n    drop(scope);\n    let prepared = prepared.ok()?;',1)
s=s[:a]+part+s[b:];f.write_text(s)
prior=Path('/tmp/rbel-region-lookup-counts')
driver=(prior/'trace-dungeon.py').read_text().replace('RBEL_REGION_LOOKUP_V1','RBEL_INDEX_ADMISSION_V1').replace('/tmp/rbel-region-lookup-counts/unused','/tmp/rbel-cold-index-admission/unused');driver=driver.replace("or report['open_spans']: raise SystemExit(5)","or report['open_spans'] or report['open_fuel_scopes']: raise SystemExit(5)");ast.parse(driver);(p/'trace-dungeon.py').write_text(driver);(p/'audit-config.json').write_text((prior/'audit-config.json').read_text());(p/'control.json').write_bytes((prior/'control.json').read_bytes())
config=json.loads((p/'audit-config.json').read_text())
for name,digest in config['workload_sha256'].items():assert hashlib.sha256((root/name).read_bytes()).hexdigest()==digest
patch=''
for name in names+['admission.rs']:
 old=original.get(name,'');patch+=''.join(difflib.unified_diff(old.splitlines(True),(r/name).read_text().splitlines(True),fromfile='a/coworkers/rbel-bootstrap/'+name if name in original else '/dev/null',tofile='b/coworkers/rbel-bootstrap/'+name))
(p/'admission.patch').write_text(patch)
(p/'source-metadata.json').write_text(json.dumps(dict(base='e08f43b',runtime_matches_frozen_screened_candidate_before_instrumentation=True,source_sha256={n:hashlib.sha256((r/n).read_bytes()).hexdigest() for n in names+['admission.rs']},no_new_clocks=True,prepared_only=True),indent=2)+'\n')
print('Admission counts prepared only, screened candidate runtime prefixes verified')
