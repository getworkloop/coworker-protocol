from pathlib import Path
import subprocess,tarfile,io,difflib,ast,json,hashlib
p=Path(__file__).resolve().parent;s=p/'source';s.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','2eaf829'],stdout=subprocess.PIPE,check=True).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(s,filter='data')
r=s/'coworkers/rbel-bootstrap';original={n:(r/n).read_text() for n in ['bootstrap.rs','base.rs','document_repl.rs']}
module='''//! Disposable counts-only instrumentation. No per-step clocks.
use std::{cell::RefCell, collections::{HashMap, BTreeMap}, rc::Rc};
use super::{Value, eval::Closure};
struct Counts { steps: [u64;5], pairs: u64, entries: HashMap<usize,(Vec<String>,u64)>, _roots: Vec<Rc<Closure>>, unknown:u64 }
thread_local! { static ACTIVE: RefCell<Option<Counts>> = const { RefCell::new(None) }; }
pub(crate) fn begin<'a>(globals: impl Iterator<Item=(&'a Rc<str>, &'a Value)>) {
 let mut c=Counts{steps:[0;5],pairs:0,entries:HashMap::new(),_roots:Vec::new(),unknown:0};
 for (name,value) in globals { if let Value::Closure(f)=value {
  let entry=c.entries.entry(Rc::as_ptr(f) as usize).or_insert_with(||(Vec::new(),0));
  entry.0.push(name.to_string()); c._roots.push(f.clone());
 }}
 for (names,_) in c.entries.values_mut(){names.sort();}
 ACTIVE.with(|slot|*slot.borrow_mut()=Some(c));
}
pub(crate) fn step(kind:usize){ACTIVE.with(|s|if let Some(c)=s.borrow_mut().as_mut(){c.steps[kind]+=1;});}
pub(crate) fn pair(){ACTIVE.with(|s|if let Some(c)=s.borrow_mut().as_mut(){c.pairs+=1;});}
pub(crate) fn closure(f:&Rc<Closure>){ACTIVE.with(|s|if let Some(c)=s.borrow_mut().as_mut(){
 if let Some((_,n))=c.entries.get_mut(&(Rc::as_ptr(f) as usize)){*n+=1;}else{c.unknown+=1;}
});}
pub(crate) fn finish()->Option<String>{ACTIVE.with(|s|s.borrow_mut().take().map(|c|{
 let mut groups=BTreeMap::new();for (_, (names,n)) in c.entries {if n>0{groups.insert(names.join("|"),n);}}
 let groups=groups.iter().map(|(k,v)|format!("{:?}:{}",k,v)).collect::<Vec<_>>().join(",");
 format!("RBEL_VM_COUNTS_V1 {{\\"steps\\":{{\\"fold\\":{},\\"done\\":{},\\"eval\\":{},\\"call\\":{},\\"template\\":{}}},\\"pair_at_allocations\\":{},\\"unknown_private_closure_entries\\":{},\\"private_identity_entries\\":{{{}}}}}",c.steps[0],c.steps[1],c.steps[2],c.steps[3],c.steps[4],c.pairs,c.unknown,groups)
}))}
'''
(r/'vm_counts.rs').write_text(module)
b=original['bootstrap.rs'].replace('mod benchmark;','mod benchmark;\nmod vm_counts;').replace('    fn pair_at(car: Self, cdr: Self, source: Option<Rc<source::SourceSite>>) -> Self {','    fn pair_at(car: Self, cdr: Self, source: Option<Rc<source::SourceSite>>) -> Self {\n        vm_counts::pair();')
(r/'bootstrap.rs').write_text(b)
b=original['base.rs'].replace('    fn run_machine(&mut self, mut step: Step, mut machine: Machine) -> Result<Value> {\n        loop {','    pub(crate) fn vm_counts_begin(&self) { super::super::vm_counts::begin(self.globals.iter()); }\n\n    fn run_machine(&mut self, mut step: Step, mut machine: Machine) -> Result<Value> {\n        loop {\n            super::super::vm_counts::step(match &step { Step::Fold(_) => 0, Step::Done(_) => 1, Step::Eval(_) => 2, Step::Call(_,_) => 3, Step::Template(_,_) => 4 });').replace('                Step::Call(Value::Closure(closure), mut arguments) => {','                Step::Call(Value::Closure(closure), mut arguments) => {\n                    super::super::vm_counts::closure(&closure);')
(r/'base.rs').write_text(b)
b=original['document_repl.rs'].replace('        let displayed_input = event == "enter"','        if event == "enter" { evaluator.vm_counts_begin(); }\n        let displayed_input = event == "enter"').replace('        (prompt, editing) = view(evaluator, state.clone())?;\n        draw(output, &prompt, &editing, &mut previous)?;','        (prompt, editing) = view(evaluator, state.clone())?;\n        if event == "enter" { if let Some(report) = super::vm_counts::finish() { writeln!(output, "{report}")?; } }\n        draw(output, &prompt, &editing, &mut previous)?;')
(r/'document_repl.rs').write_text(b)
patch=''
for n in original:patch+=''.join(difflib.unified_diff(original[n].splitlines(True),(r/n).read_text().splitlines(True),fromfile='a/coworkers/rbel-bootstrap/'+n,tofile='b/coworkers/rbel-bootstrap/'+n))
patch+=''.join(difflib.unified_diff([],module.splitlines(True),fromfile='/dev/null',tofile='b/coworkers/rbel-bootstrap/vm_counts.rs'))
(p/'vm-counts.patch').write_text(patch)
# Adapt only the prepared driver's non-timed configuration/output, remove sample brackets/helpers.
driver=Path('/tmp/rbel-dungeon-sampling/sample-dungeon.py').read_text()
driver=driver.replace("if hashlib.sha256(binary.read_bytes()).hexdigest()!=config['binary_sha256']:\n    parser.error('binary differs from audited baseline; audit it and update configuration deliberately before running')","instrumented_sha256=hashlib.sha256(binary.read_bytes()).hexdigest()")
a=driver.index('sampling=[]');b=driver.index('\ntry:\n    collect',a)
driver=driver[:a]+'''def parity_result():
    wanted=[(r['phase'],r['submission'],r['output']) for r in reference['phases']]
    actual=[(r['phase'],r['submission'],re.sub(r'^RBEL_VM_COUNTS_V1 [^\\n]*\\n','',r['output'],flags=re.M)) for r in records]
    return dict(reference=str(args.reference_json.resolve()),exact_phase_submission_output_match=wanted==actual)
'''+driver[b:]
for phase in ['examine_bell','leave_crypt']:
 for f in ['begin_sample','finish_sample']:driver=driver.replace(f'    {f}({phase!r})\n','')
a=driver.index('    for phase in list(active_samplers)');b=driver.index('    output_path.write_text',a)
driver=driver[:a]+"    result=dict(head=config['source_revision'],provider_calls=0,completed=completed,shutdown=shutdown,phases=records,diagnostic_only=True,latencies_are_benchmarks=False,binary=str(binary),binary_sha256=instrumented_sha256,parity=parity_result())\n"+driver[b:]
a=driver.index("if len(sampling)!=2");driver=driver[:a]
ast.parse(driver)
base=Path('/tmp/rbel-dungeon-sampling/original-repro.py').read_text()
for name in ['collect','submit']:
 def segment(text):return ast.get_source_segment(text,next(n for n in ast.parse(text).body if isinstance(n,ast.FunctionDef) and n.name==name))
 assert segment(driver)==segment(base)
(p/'count-dungeon.py').write_text(driver)
(p/'audit-config.json').write_text(Path('/tmp/rbel-dungeon-sampling/audit-config.json').read_text())
print('Prepared counts patch and source-preserving driver only; not built or run')
