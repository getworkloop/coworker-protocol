import subprocess,pathlib,json
p=pathlib.Path(__file__).resolve().parent
rows=[]
for name in ['withs_cyclic_binding_payload_does_not_prevent_first_initializer_escape','withs_dotted_payloads_preserve_initializer_and_error_order','withs_expander_admits_one_layer_with_standard_dynamic_slots','withs_expansion_shares_remaining_bindings_and_copies_only_body_spines','withs_one_layer_preserves_sequential_and_live_helper_semantics','canonical_macro']:
 print('START',name,flush=True)
 try:
  r=subprocess.run([str(p/'tests'),name,'--nocapture','--test-threads=1'],capture_output=True,text=True,cwd=p,timeout=45)
  (p/(name+'.txt')).write_text(r.stdout+r.stderr)
  rows.append(dict(name=name,returncode=r.returncode));(p/'focused-stages.json').write_text(json.dumps(rows,indent=2)+'\n')
  assert r.returncode==0,(name,r.stdout,r.stderr)
 except subprocess.TimeoutExpired as e:
  (p/(name+'.txt')).write_text((e.stdout or b'').decode()+(e.stderr or b'').decode());raise
 print('PASS',name,flush=True)
