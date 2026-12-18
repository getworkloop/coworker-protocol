from pathlib import Path
import difflib,subprocess,json
p=Path(__file__).resolve().parent;f=p/'source/coworkers/rbel-bootstrap/compile_bel.py';old=f.read_text()
s=old.replace('bootstrap-expand-fn bootstrap-expand-if bootstrap-expand-let','host-expand-pattern-fn bootstrap-expand-fn bootstrap-expand-if bootstrap-expand-let',1)
s=s.replace('fallback = frozenset("""sym nom host-pattern-bind coin','fallback = frozenset("""sym nom host-pattern-bind host-fresh-name coin',1)
s=s.replace('    core = (root / "areas/rbel/bootstrap-core.bel").read_text()','    sources.append((root / "areas/rbel/bootstrap-patterns.bel").read_text())\n    core = (root / "areas/rbel/bootstrap-core.bel").read_text()',1)
f.write_text(s);(p/'generator-only.patch').write_text(''.join(difflib.unified_diff(old.splitlines(True),s.splitlines(True),fromfile='a/coworkers/rbel-bootstrap/compile_bel.py',tofile='b/coworkers/rbel-bootstrap/compile_bel.py')))
result=subprocess.run(['python3',str(f),str(p/'full-generated.rs')],capture_output=True,text=True)
(p/'generator.stdout.txt').write_text(result.stdout);(p/'generator.stderr.txt').write_text(result.stderr);result.check_returncode()
text=(p/'full-generated.rs').read_text();assert 'fn host_expand_pattern_fn(' in text;assert '("host-expand-pattern-fn", (2, 2)' in text;assert 'const NATIVE: &[Entry] = &[];' not in text
(p/'full-generator-status.json').write_text(json.dumps(dict(exit_code=0,target_emitted=True,native_table_nonempty=True,only_generator_python_executed=True,no_rust_build_or_runtime=True),indent=2)+'\n')
print('Full existing generator emitted target and nonempty NATIVE table; no Rust build/runtime')
