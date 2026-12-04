from pathlib import Path
import subprocess,tarfile,io,difflib,json,hashlib,ast
p=Path(__file__).resolve().parent;root=p/'source';root.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','2eaf829'],capture_output=True,check=True).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(root,filter='data')
r=root/'coworkers/rbel-bootstrap';names=['bootstrap.rs','base.rs','document_repl.rs'];old={n:(r/n).read_text() for n in names}
(r/'dispatch_profile.rs').write_text((p/'dispatch_profile.rs').read_text())
f=r/'bootstrap.rs';f.write_text(f.read_text().replace('mod benchmark;','mod benchmark;\nmod dispatch_profile;',1))
f=r/'base.rs';s=f.read_text();needle='    fn run_machine(&mut self, mut step: Step, mut machine: Machine) -> Result<Value> {\n        loop {';assert s.count(needle)==1
s=s.replace(needle,'    pub(crate) fn dispatch_profile_begin(&self) { super::super::dispatch_profile::begin(self.globals.iter()); }\n\n'+needle+'\n            #[cfg(rbel_dispatch_count_steps)]\n            super::super::dispatch_profile::step(match &step { Step::Fold(_) => 0, Step::Done(_) => 1, Step::Eval(_) => 2, Step::Call(_,_) => 3, Step::Template(_,_) => 4 });',1)
a=s.index('                Step::Call(Value::Closure(closure), mut arguments) => {');b=s.index('                Step::Call(_, _) => return Err',a);part=s[a:b]
part=part.replace('mut arguments) => {','mut arguments) => {\n                    super::super::dispatch_profile::entry();',1)
part=part.replace('                            if let Some(result) = (plan.code)(self, &arguments)? {','                            super::super::dispatch_profile::aot(0);\n                            if let Some(result) = (plan.code)(self, &arguments)? {\n                                super::super::dispatch_profile::aot(1);',1)
part=part.replace('                                continue;\n                            }\n                        }\n                    }\n                    let bindings','                                continue;\n                            }\n                            super::super::dispatch_profile::aot(2);\n                        }\n                    }\n                    // Read-only selection hint; the original program read remains below.\n                    let generic_hint = closure.program.get().is_none_or(|program| program.revision != self.syntax_revision);\n                    let mut sample = super::super::dispatch_profile::Sample::enter(&closure, &closure.parameters, generic_hint, arguments.len());\n                    sample.binding_start();\n                    let bindings',1)
assert 'generic_hint' in part
part=part.replace('                    let program = closure.program.get()','                    sample.bound(bindings.is_none());\n                    let program = closure.program.get()',1)
old_call='''                                if let Some(value) = self.try_template(call, bindings.as_ref().unwrap_or(&closure.lexical), &mut None)? {
                                    step = Step::Done(value);
                                    continue;
                                }'''
new_call='''                                sample.template_start();
                                let candidate = self.try_template(call, bindings.as_ref().unwrap_or(&closure.lexical), &mut None);
                                sample.template_end(candidate.is_err());
                                if let Some(value) = candidate? {
                                    step = Step::Done(value);
                                    sample.finish("template_success");
                                    continue;
                                }'''
assert old_call in part;part=part.replace(old_call,new_call,1)
part=part.replace('                    machine.recycle_operands(arguments);\n                    machine.scope','                    sample.admission_start();\n                    machine.recycle_operands(arguments);\n                    machine.scope',1)
part=part.replace('''                        Some(program) => self.start_control(program.form.clone(), &mut machine)?,
                        None => Step::Eval(closure.body.clone()),''','''                        Some(program) => {
                            let next = self.start_control(program.form.clone(), &mut machine)?;
                            sample.finish("prepared_control");
                            next
                        }
                        None => {
                            let next = Step::Eval(closure.body.clone());
                            sample.finish("generic_body");
                            next
                        }''',1)
s=s[:a]+part+s[b:];f.write_text(s)
f=r/'document_repl.rs';s=f.read_text().replace('        let displayed_input = event == "enter"','        if event == "enter" { evaluator.dispatch_profile_begin(); }\n        let displayed_input = event == "enter"',1)
s=s.replace('        (prompt, editing) = view(evaluator, state.clone())?;\n        draw(output, &prompt, &editing, &mut previous)?;','        (prompt, editing) = view(evaluator, state.clone())?;\n        if event == "enter" {\n            if let Some(report) = super::dispatch_profile::finish() { writeln!(output, "{report}")?; }\n        }\n        draw(output, &prompt, &editing, &mut previous)?;',1);f.write_text(s)
patch=''
for name in names+['dispatch_profile.rs']:
 patch+=''.join(difflib.unified_diff(old.get(name,'').splitlines(True),(r/name).read_text().splitlines(True),fromfile='a/coworkers/rbel-bootstrap/'+name if name in old else '/dev/null',tofile='b/coworkers/rbel-bootstrap/'+name))
(p/'dispatch-sample.patch').write_text(patch)
prior=Path('/tmp/rbel-cold-index-stage-pair');driver=(prior/'trace-dungeon.py').read_text().replace('RBEL_REGION_COLD_SPLIT_V1','RBEL_PRIVATE_DISPATCH_V1');driver=driver[:driver.index('\nfor record in records:\n    for payload')]
driver=driver.replace("parser.add_argument('--runtime-revision',required=True)","parser.add_argument('--runtime-revision',required=True)\nparser.add_argument('--offset',type=int,default=0)\nparser.add_argument('--mode',choices=['control','diagnostic'],default='diagnostic')")
driver=driver.replace('p=subprocess.Popen([str(binary)]','os.environ["RBEL_DISPATCH_OFFSET"]=str(args.offset % 32)\np=subprocess.Popen([str(binary)]',1)
driver=driver.replace("wanted = 1 if record['phase'] in ('examine_bell', 'leave_crypt') else 0","wanted = 1 if args.mode=='diagnostic' and record['phase'] in ('examine_bell', 'leave_crypt') else 0")
driver=driver.replace("diagnostic_only=True,latencies_are_benchmarks=False","diagnostic_only=True,latencies_are_benchmarks=False,sample_offset=args.offset % 32,mode=args.mode")
driver += "\n# Export parsed full frames only after all original collect windows completed.\nreport_dir=output_path.parent/'reports'\nreport_dir.mkdir(exist_ok=True)\nfor record in records:\n    for payload in re.findall(r'^RBEL_PRIVATE_DISPATCH_V1 ([^\\n]*)$', record['output'], flags=re.M):\n        report=json.loads(payload)\n        (report_dir/(record['phase']+'.json')).write_text(json.dumps(report,indent=2)+'\\n')\n"
(p/'trace-dungeon.py').write_text(driver)
for n in ['audit-config.json','control.json']:(p/n).write_bytes((prior/n).read_bytes())
for f in p.glob('*.py'):ast.parse(f.read_text())
original_driver=subprocess.run(['git','show','2eaf829:projects/cwp-launch/repro-dungeon-repl.py'],capture_output=True,check=True,text=True).stdout
(p/'original-repro.py').write_text(original_driver)
for name in ['collect','submit']:
 def segment(text):return ast.get_source_segment(text,next(n for n in ast.parse(text).body if isinstance(n,ast.FunctionDef) and n.name==name))
 assert segment(driver)==segment(original_driver)
def submissions(text):
 tree=ast.parse(text);main=next(n for n in tree.body if isinstance(n,ast.Try))
 return [ast.dump(n.value,include_attributes=False) for n in main.body if isinstance(n,ast.Expr) and isinstance(n.value,ast.Call) and isinstance(n.value.func,ast.Name) and n.value.func.id=='submit']
assert submissions(driver)==submissions(original_driver)
(p/'driver-preservation.json').write_text(json.dumps(dict(collect_submit_byte_identical=True,all_three_original_submit_asts_identical=True,frame_protocol='full JSON marker before the only final ANSI prompt; JSON escaped controls; deterministic count validation',prepared_only=True),indent=2)+'\n')
(p/'source-metadata.json').write_text(json.dumps(dict(base='2eaf829',prepared_only=True,sampling_rate=32,base_offset_default=0,phase_rotations={'examine_bell':0,'leave_crypt':16},source_sha256={n:hashlib.sha256((r/n).read_bytes()).hexdigest() for n in names+['dispatch_profile.rs']},native_compile_run=False),indent=2)+'\n')
print('Prepared sampled private dispatch patch only')
