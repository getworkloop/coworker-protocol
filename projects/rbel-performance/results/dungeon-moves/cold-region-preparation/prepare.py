from pathlib import Path
import subprocess,tarfile,io,difflib,ast,json,hashlib
p=Path(__file__).resolve().parent;root=p/'source';root.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','2eaf829'],check=True,stdout=subprocess.PIPE).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(root,filter='data')
r=root/'coworkers/rbel-bootstrap';names=['bootstrap.rs','document_repl.rs','closure_regions.rs'];original={name:(r/name).read_text() for name in names}
(r/'region_profile.rs').write_text((p/'region_profile.rs').read_text())
s=original['bootstrap.rs'].replace('mod benchmark;','mod benchmark;\nmod region_profile;',1);(r/'bootstrap.rs').write_text(s)
s=original['document_repl.rs'].replace('        let displayed_input = event == "enter"','        if event == "enter" { super::region_profile::begin(); }\n        let displayed_input = event == "enter"',1)
s=s.replace('        (prompt, editing) = view(evaluator, state.clone())?;\n        draw(output, &prompt, &editing, &mut previous)?;','        (prompt, editing) = view(evaluator, state.clone())?;\n        if event == "enter" {\n            if let Some(report) = super::region_profile::finish() { writeln!(output, "{report}")?; }\n        }\n        draw(output, &prompt, &editing, &mut previous)?;',1);(r/'document_repl.rs').write_text(s)
s=original['closure_regions.rs'];prefix='super::super::super::region_profile::'
s=s.replace('        if let Some(target) = preparation.proved.get(&key) {','        if let Some(target) = preparation.proved.get(&key) {\n            '+prefix+'count("proved_preparation_hit");',1)
s=s.replace('            || !preparation.active.insert(key)\n        {\n            return None;','            || !preparation.active.insert(key)\n        {\n            '+prefix+'count("budget_depth_or_cycle_decline");\n            return None;',1)
a=s.index('    fn prepare_public_region_body(');b=s.index('\n}\n\n#[cfg(test)]',a);body=s[a:b]
def replace(old,new):
 global body
 assert body.count(old)==1,old
 body=body.replace(old,new,1)
replace('        let parts = bounded_list(source.clone(), 6)?;','        let region = '+prefix+'Span::preparation();\n        let stage = region.stage("descriptor_capture_pattern_key");\n        let parts = bounded_list(source.clone(), 6)?;')
replace('        let cached = self','        stage.finish("completed");\n        let stage = region.stage("cache_lookup_dependency_validation");\n        let cached = self')
replace('        if !reusable {','        stage.finish(if reusable { "reusable" } else { "cold_or_invalidated" });\n        if !reusable {\n            let stage = region.stage("cold_dependency_discovery");')
replace('            let captures = list(names.iter().map(|name| Value::Symbol(name.clone())));','            stage.finish("completed");\n            let stage = region.stage("cold_bel_lowering");\n            let captures = list(names.iter().map(|name| Value::Symbol(name.clone())));')
replace('            let (target, callees, bridges) = match compiled {','            stage.finish(if compiled.is_some() { "lowered" } else { "declined" });\n            let stage = region.stage("cold_cache_publish");\n            let (target, callees, bridges) = match compiled {')
replace('        let entry = self.library.regions.templates.get(&key)?;','            stage.finish("completed");\n        }\n        let stage = region.stage("activation_snapshot_shadows");\n        let entry = self.library.regions.templates.get(&key)?;')
# Previous insertion replaces the existing closing brace with one after timer close.
body=body.replace('            );\n        }\n            stage.finish("completed");\n        }','            );\n            stage.finish("completed");\n        }',1)
replace('        if dispatched {\n            // Recheck','        stage.finish("completed");\n        if dispatched {\n            '+prefix+'count("dispatch_initialization");\n            let stage = region.stage("canonical_bridge_filter");\n            // Recheck')
replace('            for row in bounded_list(cached_bridges, 256)? {','            for row in bounded_list(cached_bridges, 256)? {\n                '+prefix+'count("canonical_bridge_row_examined");')
replace('            let mut seen = HashSet::new();','            stage.finish("completed");\n            let stage = region.stage("captured_callee_preparation");\n            let mut seen = HashSet::new();')
replace('        let mut arguments: Vec<_> = names.iter().map(|name| captures[name].clone()).collect();','            stage.finish("completed");\n        }\n        let stage = region.stage("factory_arguments_and_call");\n        let mut arguments: Vec<_> = names.iter().map(|name| captures[name].clone()).collect();')
body=body.replace('            }\n        }\n            stage.finish("completed");\n        }','            }\n            stage.finish("completed");\n        }',1)
replace('        self.call(target, arguments, &Scope::default(), 0).ok()','        let result = self.call(target, arguments, &Scope::default(), 0).ok();\n        stage.finish(if result.is_some() { "accepted" } else { "call_error_decline" });\n        region.finish(if result.is_some() { "accepted" } else { "declined" });\n        result')
s=s[:a]+body+s[b:];(r/'closure_regions.rs').write_text(s)
patch=''
for name in names+['region_profile.rs']:
 old=original.get(name,'');patch+=''.join(difflib.unified_diff(old.splitlines(True),(r/name).read_text().splitlines(True),fromfile='a/coworkers/rbel-bootstrap/'+name if name in original else '/dev/null',tofile='b/coworkers/rbel-bootstrap/'+name))
(p/'region-cost.patch').write_text(patch)
driver=Path('/tmp/rbel-dungeon-vm-counts/count-dungeon.py').read_text();driver=driver[:driver.index('# Completed closure entries')]
driver=driver.replace('RBEL_VM_COUNTS_V1','RBEL_REGION_COST_V1').replace('sample the two unchanged warmed Dungeon moves','trace coarse region preparation in the two unchanged warmed Dungeon moves')
driver=driver.replace("parser.add_argument('--reports',required=True,type=pathlib.Path)","parser.add_argument('--reports',type=pathlib.Path,default=pathlib.Path('/tmp/rbel-region-cost-diagnostic/unused'))")
driver+='''\nfor record in records:
    for payload in re.findall(r'^RBEL_REGION_COST_V1 ([^\\n]*)$', record['output'], flags=re.M):
        report = json.loads(payload)
        if report['phase'] != record['phase'] or not report['nesting_valid'] or report['open_spans']: raise SystemExit(5)
'''
ast.parse(driver)
original_driver=Path('/tmp/rbel-dungeon-sampling/original-repro.py').read_text()
for name in ['collect','submit']:
 def segment(text):return ast.get_source_segment(text,next(n for n in ast.parse(text).body if isinstance(n,ast.FunctionDef) and n.name==name))
 assert segment(driver)==segment(original_driver)
(p/'trace-dungeon.py').write_text(driver);(p/'audit-config.json').write_text(Path('/tmp/rbel-dungeon-vm-counts/audit-config.json').read_text())
print('Prepared coarse stage patch and exact-function PTY driver only')
