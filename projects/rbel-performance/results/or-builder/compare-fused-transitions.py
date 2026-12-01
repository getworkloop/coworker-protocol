from pathlib import Path
import shutil
import subprocess

root=Path(__file__).parent
relative=Path('coworkers/rbel-bootstrap')
for version in ('wider-global-cache','fused-argument-native'):
    source=root/version
    tree=root/(version+'-scheduler-events')
    for folder in ('areas','coworkers','projects'):
        shutil.copytree(source/folder,tree/folder,dirs_exist_ok=True)
    base=tree/relative/'base.rs'
    text=base.read_text()
    insert='''use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

static TRACE_STEPS: AtomicBool = AtomicBool::new(false);
static STEP_EVENTS: [AtomicUsize; 5] = [const { AtomicUsize::new(0) }; 5];

pub(in super::super) fn trace_scheduler(active: bool) {
    if active {
        for counter in &STEP_EVENTS { counter.store(0, Relaxed); }
    }
    TRACE_STEPS.store(active, Relaxed);
    if !active {
        for (name, counter) in ["all", "eval-pair", "resume-arguments", "native-call", "all-calls"].iter().zip(&STEP_EVENTS) {
            eprintln!("SCHEDULER_EVENT {name} {}", counter.load(Relaxed));
        }
    }
}

'''
    text=text.replace('pub(super) struct Program {',insert+'pub(super) struct Program {',1)
    key='''        loop {
            step = match step {'''
    event='''        loop {
            if TRACE_STEPS.load(Relaxed) {
                STEP_EVENTS[0].fetch_add(1, Relaxed);
                match &step {
                    Step::Eval(Value::Pair(_)) => { STEP_EVENTS[1].fetch_add(1, Relaxed); }
                    Step::Done(_) if matches!(machine.frames.last().map(|f| &f.continuation),
                        Some(Continuation::Arguments { .. })) => { STEP_EVENTS[2].fetch_add(1, Relaxed); }
                    Step::Call(callable, _) => {
                        STEP_EVENTS[4].fetch_add(1, Relaxed);
                        if matches!(callable, Value::Primitive(_)) { STEP_EVENTS[3].fetch_add(1, Relaxed); }
                    }
                    _ => {}
                }
            }
            step = match step {'''
    assert text.count(key)==1
    base.write_text(text.replace(key,event))
    path=tree/relative/'eval.rs'
    path.write_text(path.read_text().replace('mod base;','mod base;\npub(super) use base::trace_scheduler;'))
    path=tree/relative/'benchmark.rs'
    marker='    document::check_expectation(evaluator, example.form.clone(), expected.clone(), true)?;\n    let start'
    data=path.read_text()
    assert data.count(marker)==1
    data=data.replace(marker,marker.replace('    let start','    super::eval::trace_scheduler(true);\n    let start'))
    marker='    Ok(start.elapsed().as_secs_f64() / f64::from(calls))\n}'
    assert data.count(marker)==1
    path.write_text(data.replace(marker,'    let elapsed = start.elapsed();\n    super::eval::trace_scheduler(false);\n    Ok(elapsed.as_secs_f64() / f64::from(calls))\n}'))
    subprocess.run(['rustc','--edition=2021','-O',tree/relative/'bootstrap.rs','-o',tree/'rbel'],check=True)
    print(version,flush=True)
    for _ in range(3):
        output=subprocess.run([tree/'rbel','--benchmark',root/'count-one.rbel.md'],cwd=root,check=True,capture_output=True,text=True)
        print(output.stdout.strip(),flush=True)
        print(output.stderr.strip(),flush=True)
