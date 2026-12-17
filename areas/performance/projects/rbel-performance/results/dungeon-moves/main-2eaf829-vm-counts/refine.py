from pathlib import Path
import subprocess,difflib
p=Path(__file__).resolve().parent;r=p/'source/coworkers/rbel-bootstrap'
(r/'vm_counts.rs').write_text((p/'vm_counts.rs').read_text())
s=(r/'base.rs').read_text()
s=s.replace('if let Some(result) = (plan.code)(self, &arguments)? {','super::super::vm_counts::route(&closure, "aot_attempted");\n                            if let Some(result) = (plan.code)(self, &arguments)? {\n                                super::super::vm_counts::route(&closure, "aot_accepted");',1)
s=s.replace('                                continue;\n                            }\n                        }\n                    }\n                    let bindings', '                                continue;\n                            }\n                            super::super::vm_counts::route(&closure, "aot_attempted_declined");\n                        }\n                    }\n                    let bindings',1)
s=s.replace('                                    step = Step::Done(value);','                                    super::super::vm_counts::route(&closure, "prepared_template_accepted");\n                                    step = Step::Done(value);',1)
s=s.replace('Some(program) => self.start_control(program.form.clone(), &mut machine)?,\n                        None => Step::Eval(closure.body.clone()),','Some(program) => {\n                            super::super::vm_counts::route(&closure, "prepared_control_launched");\n                            self.start_control(program.form.clone(), &mut machine)?\n                        }\n                        None => {\n                            super::super::vm_counts::route(&closure, "generic_body_fallback");\n                            Step::Eval(closure.body.clone())\n                        }',1)
(r/'base.rs').write_text(s)
region = r/'closure_regions.rs'
text = region.read_text()
text = text.replace('        if !reusable {', '        super::super::super::vm_counts::region(if reusable { "template_reusable" } else { "template_cold_or_invalidated" });\n        if !reusable {', 1)
text = text.replace('        if dispatched {\n            // Recheck', '        if dispatched {\n            super::super::super::vm_counts::region("dispatch_initialization");\n            // Recheck', 1)
text = text.replace('            for row in bounded_list(cached_bridges, 256)? {', '            for row in bounded_list(cached_bridges, 256)? {\n                super::super::super::vm_counts::region("canonical_bridge_row_examined");', 1)
region.write_text(text)
patch=''
for name in ['bootstrap.rs','base.rs','document_repl.rs','closure_regions.rs','vm_counts.rs']:
 old='' if name=='vm_counts.rs' else subprocess.run(['git','show','2eaf829:coworkers/rbel-bootstrap/'+name],check=True,capture_output=True,text=True).stdout
 patch+=''.join(difflib.unified_diff(old.splitlines(True),(r/name).read_text().splitlines(True),fromfile='/dev/null' if name=='vm_counts.rs' else 'a/coworkers/rbel-bootstrap/'+name,tofile='b/coworkers/rbel-bootstrap/'+name))
(p/'vm-counts.patch').write_text(patch)
driver = p/'count-dungeon.py'
text = driver.read_text()
text += '''\n# Require exactly the two reviewed move reports, with none during load/startup.
for record in records:
    reports_in_phase = re.findall(r'^RBEL_VM_COUNTS_V1 ([^\\n]*)$', record['output'], flags=re.M)
    wanted = 1 if record['phase'] in ('examine_bell', 'leave_crypt') else 0
    if len(reports_in_phase) != wanted: raise SystemExit(4)
    for report in reports_in_phase: json.loads(report)
'''
driver.write_text(text)
text = driver.read_text()
text += '''\n# Completed closure entries must each choose exactly one final execution route.
final_routes = {'aot_accepted', 'prepared_template_accepted', 'prepared_control_launched', 'generic_body_fallback'}
for record in records:
    for payload in re.findall(r'^RBEL_VM_COUNTS_V1 ([^\\n]*)$', record['output'], flags=re.M):
        report = json.loads(payload)
        entries = report['private_identity_entries']
        finals = {}
        for key, count in report['private_identity_routes'].items():
            identity, route = key.rsplit('::', 1)
            if route in final_routes: finals[identity] = finals.get(identity, 0) + count
        if entries != finals: raise SystemExit(5)
'''
driver.write_text(text)
