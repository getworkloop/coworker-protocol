from pathlib import Path
import subprocess,tarfile,io,json,hashlib,difflib,ast
p=Path(__file__).resolve().parent;root=p/'source';root.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','2eaf829'],check=True,stdout=subprocess.PIPE).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(root,filter='data')
prior=Path('/tmp/rbel-region-cost-diagnostic');patch=(prior/'region-cost.patch').read_bytes();(p/'first-stage.patch').write_bytes(patch)
result=subprocess.run(['patch','-p1','-d',str(root)],input=patch,capture_output=True);(p/'patch.stdout.txt').write_bytes(result.stdout);(p/'patch.stderr.txt').write_bytes(result.stderr);result.check_returncode()
r=root/'coworkers/rbel-bootstrap';module=r/'region_profile.rs';s=module.read_text();needle='    pub(crate) fn preparation() -> Self { Self::start("prepare_body", None) }'
new='''    // Attach a substage to the true active preparation root, retaining the
    // currently active stage as temporal parent. Never create a new body root.
    pub(crate) fn current_stage(label: &'static str) -> Self {
        let preparation = ACTIVE.with(|slot| {
            let borrowed = slot.borrow();
            let phase = borrowed.as_ref()?;
            let active = *phase.active.last()?;
            Some(phase.events[active].preparation)
        });
        match preparation {
            Some(root) => Self::start(label, Some(root)),
            None => Self { id: None, outcome: "inactive" },
        }
    }
'''
assert needle in s;s=s.replace(needle,new+needle,1);s=s.replace('RBEL_REGION_COST_V1','RBEL_REGION_COLD_SPLIT_V1');module.write_text(s);(p/'region_profile.rs').write_text(s)
f=r/'closure_regions.rs';s=f.read_text();old='''            let bindings = symbol_bindings(globe.clone())?;
            let (dependencies, referenced) = dependencies(self, params, body, &names, &bindings)?;'''
new='''            let substage = region.stage("cold_symbol_bindings_globe");
            let bindings = symbol_bindings(globe.clone());
            substage.finish(if bindings.is_some() { "completed" } else { "invalid_decline" });
            let Some(bindings) = bindings else {
                super::super::super::region_profile::count("cold_symbol_bindings_invalid");
                return None;
            };
            let substage = region.stage("cold_dependencies_walk");
            let discovered = dependencies(self, params, body, &names, &bindings);
            substage.finish(if discovered.is_some() { "completed" } else { "declined" });
            let (dependencies, referenced) = discovered?;'''
assert old in s;s=s.replace(old,new,1)
# These are the only two '?' early exits in the original dependency walk.
a=s.index('fn dependencies(');b=s.index('\nimpl Evaluator',a);part=s[a:b]
assert part.count('budget = budget.checked_sub(1)?;')==1
part=part.replace('budget = budget.checked_sub(1)?;','''budget = match budget.checked_sub(1) {
            Some(next) => next,
            None => {
                super::super::super::region_profile::count("dependencies_budget_decline");
                return None;
            }
        };''',1)
assert part.count('let arguments = bounded_list(tail.clone(), 128)?;')==1
part=part.replace('let arguments = bounded_list(tail.clone(), 128)?;','''let Some(arguments) = bounded_list(tail.clone(), 128) else {
                    super::super::super::region_profile::count("dependencies_bounded_arguments_decline");
                    return None;
                };''',1);s=s[:a]+part+s[b:];f.write_text(s)
f=r/'aot.rs';s=f.read_text();a=s.index('pub(in super::super) fn make_region(');b=s.index('\npub(in super::super) fn same_syntax',a);part=s[a:b];profile='super::super::super::region_profile::'
part=part.replace('    let bridges = evaluator.public_region_bridges()?;',f'''    let stage = {profile}Span::current_stage("make_region_public_bridges");
    let bridges = evaluator.public_region_bridges();
    stage.finish(if bridges.is_some() {{ "completed" }} else {{ "declined" }});
    let Some(bridges) = bridges else {{
        {profile}count("make_region_bridges_decline");
        return None;
    }};
    let stage = {profile}Span::current_stage("make_region_lowerer_arguments");''',1)
part=part.replace('    let prepared = PUBLIC_REGION?(',f'''    stage.finish("completed");
    let stage = {profile}Span::current_stage("make_region_public_lowerer_call");
    let Some(lowerer) = PUBLIC_REGION else {{
        {profile}count("make_region_lowerer_absent");
        return None;
    }};
    let prepared = lowerer(''',1)
part=part.replace('    ).ok()?;\n    let Value::Pair(prepared) = prepared else { return None };',f'''    );
    let prepared = match prepared {{
        Ok(value) => value,
        Err(error) => {{
            {profile}count("make_region_lowerer_error");
            {profile}count(if error == "public-plan-lookup-budget" {{ "make_region_lookup_budget_error" }} else {{ "make_region_other_error" }});
            stage.finish("error_decline");
            return None;
        }}
    }};
    stage.finish(if matches!(prepared, Value::Pair(_)) {{ "lowered" }} else {{ "nonpair_decline" }});
    let Value::Pair(prepared) = prepared else {{
        {profile}count(if matches!(prepared, Value::Nil) {{ "make_region_lowerer_nil" }} else {{ "make_region_lowerer_other_nonpair" }});
        return None;
    }};
    let stage = {profile}Span::current_stage("make_region_factory_assembly_runtime_form");''',1)
part=part.replace('    evaluator.runtime_form(factory).ok().map(|factory| {','    let result = evaluator.runtime_form(factory).ok().map(|factory| {',1)
part=part.replace('        (factory, callees, if dispatched { bridges } else { Value::Nil })\n    })','        (factory, callees, if dispatched { bridges } else { Value::Nil })\n    });\n    stage.finish(if result.is_some() { "completed" } else { "runtime_form_decline" });\n    result',1)
s=s[:a]+part+s[b:];f.write_text(s)
for name in ['trace-dungeon.py','analyze.py','outcomes.py','audit-config.json']:
 content=(prior/name).read_text().replace('RBEL_REGION_COST_V1','RBEL_REGION_COLD_SPLIT_V1').replace('/tmp/rbel-region-cost-diagnostic/unused','/tmp/rbel-region-cold-split/unused');(p/name).write_text(content)
for name in ['trace-dungeon.py','analyze.py','outcomes.py']:ast.parse((p/name).read_text())
ref=prior/'main-2eaf829-profile/control.json';expected='e75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234';assert hashlib.sha256(ref.read_bytes()).hexdigest()==expected;(p/'control.json').write_bytes(ref.read_bytes())
patch='';names=['bootstrap.rs','document_repl.rs','closure_regions.rs','aot.rs','region_profile.rs']
for name in names:
 old='' if name=='region_profile.rs' else subprocess.run(['git','show','2eaf829:coworkers/rbel-bootstrap/'+name],check=True,capture_output=True,text=True).stdout
 patch+=''.join(difflib.unified_diff(old.splitlines(True),(r/name).read_text().splitlines(True),fromfile='/dev/null' if name=='region_profile.rs' else 'a/coworkers/rbel-bootstrap/'+name,tofile='b/coworkers/rbel-bootstrap/'+name))
(p/'cold-split.patch').write_text(patch)
(p/'source-metadata.json').write_text(json.dumps(dict(base='2eaf829',source_sha256={name:hashlib.sha256((r/name).read_bytes()).hexdigest() for name in names},reference_sha256=expected,first_trace_preserved=str(prior),variant='cold-split',no_per_node_clocks=True),indent=2)+'\n')
print('Separate cold-split variant prepared from exact merged archive')
