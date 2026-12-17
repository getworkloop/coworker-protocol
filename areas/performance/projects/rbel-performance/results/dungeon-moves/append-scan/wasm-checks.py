#!/usr/bin/env python3
from pathlib import Path
import subprocess,json,time
root=Path(__file__).resolve().parent
wasmtime='/nix/store/w4raw6jyghzdq5k1qpcwlgai0wb3g8fw-wasmtime-50.0.1/bin/wasmtime'
stages=[]
for name,pattern in [('append','compiled_append'),('len','len_bridge_trial_tests'),('regions','closure_regions'),('canonical','canonical_macro'),('computed','computed_macro_operator_mutation'),('static','static'),('changed-shape','image_does_not_use_early_cache_for_changed_operand_shape'),('language','tests::bel_language_examples'),('errors','tests::bel_reports_call_and_syntax_errors')]:
    print('START',name,flush=True);start=time.monotonic()
    with (root/f'wasm-{name}.txt').open('w') as log:
        subprocess.run([wasmtime,'run','--dir','.',str(root/'tests.wasm'),pattern,'--nocapture','--test-threads=1'],stdout=log,stderr=subprocess.STDOUT,check=True)
    stages.append(dict(name=name,seconds=time.monotonic()-start));(root/'wasm-stages.json').write_text(json.dumps(stages,indent=2)+'\n')
    print('PASS',name,stages[-1]['seconds'],flush=True)
