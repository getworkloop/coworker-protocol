from pathlib import Path
import json,re
p=Path(__file__).resolve().parent;r=json.loads((p/'nonzero-pty.json').read_text());assert r['completed'] and r['provider_calls']==0;phase=r['phases'][-1];assert phase['phase']=='diagnostic_nonzero_checkpoint' and '✓' in phase['output'];match=re.search(r'=> \((\d+) (\d+) (\d+)\)',phase['output']);assert match
version,checkpoint,latest=map(int,match.groups());assert 0<version<checkpoint==latest
num=lambda n:'(lit num (+ '+('('+' '.join(['t']*n)+')' if n else 'nil')+' (t)) (+ nil (t)))'
s=f'''# Nonzero comparator-only controls from validated live capture

```rbel code
(set probe/nz-version {num(version)}
     probe/nz-checkpoint {num(checkpoint)}
     probe/nz-latest probe/nz-checkpoint
     probe/nz-zero {num(0)})
(if (and (id probe/nz-checkpoint probe/nz-latest)
         (< probe/nz-zero probe/nz-version)
         (< probe/nz-version probe/nz-checkpoint))
    t (err 'invalid-captured-comparison-values))
```

'''
for name,form in [('captured-nonzero-version-lte-checkpoint-lock-err','(<= probe/nz-version probe/nz-checkpoint)'),('captured-zero-lte-nonzero-checkpoint-lte-latest-lock-err','(<= probe/nz-zero probe/nz-checkpoint probe/nz-latest)')]:
 s+=f"```rbel id={name} example calls=20\n(dyn lock t (dyn err (fn (message) 'caught) {form}))\n=> t\n```\n\n"
(p/'nonzero.rbel.md').write_text(s);(p/'source/areas/rbel/nonzero-comparison-probes.rbel.md').write_text(s)
(p/'nonzero-origin.json').write_text(json.dumps(dict(capture='nonzero-pty.json',capture_phase=phase['phase'],record='dungeon-crawler/door-message actual graph record after unchanged observed moves',version=version,requested_checkpoint=checkpoint,latest=latest,independent_checks='0<version<checkpoint and checkpoint=latest passed in live REPL',provider_calls=0,preparation='canonical numeric structure equivalent to captured values; latest aliases checkpoint',note='comparator-only; graph is not reloaded per sample; not a real workflow timing cohort'),indent=2)+'\n')
