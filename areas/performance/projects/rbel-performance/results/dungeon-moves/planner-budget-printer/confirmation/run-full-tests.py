import subprocess,pathlib,json,time
p=pathlib.Path(__file__).resolve().parent
stages=[]
def run(name,args):
 print('START',name,flush=True);start=time.time()
 with (p/(name+'.txt')).open('w') as log:
  subprocess.run(args,cwd=p/'source',stdout=log,stderr=subprocess.STDOUT,check=True)
 stages.append(dict(name=name,seconds=time.time()-start));(p/'test-stages.json').write_text(json.dumps(stages,indent=2)+'\n')
 print('PASS',name,stages[-1]['seconds'],flush=True)
run('native-full',[str(p/'native-tests'),'--test-threads=4'])
w='/nix/store/w4raw6jyghzdq5k1qpcwlgai0wb3g8fw-wasmtime-50.0.1/bin/wasmtime'
for name,filter in [('wasm-planner','planner_decline_tests'),('wasm-canonical','canonical_macro'),('wasm-len','len_'),('wasm-regions','closure_regions'),('wasm-computed','computed_macro_operator_mutation'),('wasm-static','static'),('wasm-changed-shape','image_does_not_use_early_cache_for_changed_operand_shape'),('wasm-language','tests::bel_language_examples'),('wasm-errors','tests::bel_reports_call_and_syntax_errors')]:
 run(name,[w,'run','--dir','.',str(p/'tests.wasm'),filter,'--nocapture','--test-threads=1'])
