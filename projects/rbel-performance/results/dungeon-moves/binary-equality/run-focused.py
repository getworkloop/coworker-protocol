import pathlib,subprocess,json
p=pathlib.Path(__file__).resolve().parent;rows=[]
names=['binary_equal_kernel_proper_dotted_atoms_and_fuel','binary_equal_cycles_decline_without_identity_success_and_compare_cars_first','binary_equal_optional_adapter_opaque_pairs_arity_and_data_identity','binary_equal_seal_never_renews_on_rebind_restore_or_generic_decode','binary_equal_bundled_macro_shapes_and_protected_descriptor_writes','binary_equal_finite_depth_boundary_matches_original_or_records_divergence']
for name in names:
 print('START',name,flush=True)
 try:r=subprocess.run([str(p/'tests'),name,'--nocapture','--test-threads=1'],cwd=p,capture_output=True,text=True,timeout=60)
 except subprocess.TimeoutExpired as e:
  p.joinpath(name+'.txt').write_text((e.stdout or b'').decode()+(e.stderr or b'').decode());raise
 p.joinpath(name+'.txt').write_text(r.stdout+r.stderr);rows.append(dict(name=name,returncode=r.returncode));p.joinpath('focused-stages.json').write_text(json.dumps(rows,indent=2)+'\n')
 assert r.returncode==0,(name,r.stdout,r.stderr)
 print('PASS',name,flush=True)
