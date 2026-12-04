from pathlib import Path
import subprocess,time,json,datetime,hashlib
p=Path(__file__).parent;t=p.parent;s=t/'source';stages=[]
def run(name,cmd,cwd):
 print('START',name,flush=True);start=time.time();entry=dict(name=name,command=cmd,cwd=str(cwd),started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
 with (p/(name+'.stdout.txt')).open('w')as out,(p/(name+'.stderr.txt')).open('w')as err:r=subprocess.run(cmd,cwd=cwd,stdout=out,stderr=err)
 entry.update(returncode=r.returncode,seconds=time.time()-start,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat());stages.append(entry);(p/'correctness-stages.json').write_text(json.dumps(stages,indent=2));r.check_returncode();print('PASS',name,entry['seconds'],flush=True)
run('build-wasm-runtime',['direnv','exec','.', 'sh',str(s/'coworkers/rbel-bootstrap/build.sh'),str(p/'rbel.wasm'),'--target','wasm32-wasip1'],Path('/Users/randallb/.codex/worktrees/rbel-performance/coworker-protocol'))
run('native-full',[str(t/'native-tests'),'--test-threads=4'],s)
assert '193 passed; 0 failed; 0 ignored;' in (p/'native-full.stdout.txt').read_text()
w='/nix/store/w4raw6jyghzdq5k1qpcwlgai0wb3g8fw-wasmtime-50.0.1/bin/wasmtime'
for name,filter in [('reduce','bounded_reduce_join'),('canonical','canonical_macro'),('len','len_'),('regions','closure_regions'),('computed','computed_macro_operator_mutation'),('static','static'),('changed-shape','image_does_not_use_early_cache_for_changed_operand_shape'),('language','tests::bel_language_examples'),('errors','tests::bel_reports_call_and_syntax_errors')]:
 run('wasm-'+name,[w,'run','--dir','.',str(p/'tests.wasm'),filter,'--nocapture','--test-threads=1'],s)
print('ALL CORRECTNESS PASSED',flush=True)
