"""Differential delivery tests, including a real backlog without pumping."""
from pathlib import Path
import os,subprocess,sys
root=Path.cwd()
source=Path('areas/cwr/test-live-query.rbel.md').read_text()
prefix=source.split('example=live-label\n')[1].split('  (reverse events))')[0]
prefix=prefix.replace('"live-query.rbel.md"','"~@/areas/cwr/live-query.rbel.md"')
body='''
  (define-function assert--same (actual expected)
    (unless (= actual expected) (error 'unexpected-delivery)))
  (cwr/drain--reads)
  (assert--same (reverse events) '((ok 0 nil) (ok 1 ((title "Ready")))))
  (when (safe (rbel/snapshot 'shared nil)) (cwr/start--readers graph))
  (change 2 "Other" '(lee sam))
  (cwr/drain--reads)
  (assert--same (length events) 2)
  (change 1 "Private" '(lee))
  (cwr/drain--reads)
  (assert--same (first events) '(ok 3 nil))
  (change 1 "Shared" '(lee sam))
  (cwr/drain--reads)
  (assert--same (first events) '(ok 4 ((title "Shared"))))
  (when (rbel/snapshot 'enabled nil)
    (change 1 "Never emit" '(lee sam))
    (assert--same (length events) 4)
    (change 1 "Hidden" '(lee))
    (assert--same (first (cwr/get--graph-state graph)) 6)
    (cwr/drain--reads)
    (assert--same (length events) 5)
    (assert--same (first events) '(ok 6 nil)))
  (set extra nil
       close (cwr/subscribe--entity-query sam '(inspect) query '((id 1))
               (function args (bel/push args extra))))
  (change 1 "Before cancellation" '(lee sam))
  (close)
  (cwr/drain--reads)
  (assert--same (length extra) (if (rbel/snapshot 'enabled nil) 1 2))
  (assert--same (third (first events)) '((title "Before cancellation")))
  (when (rbel/snapshot 'enabled nil)

    ; Extra subscription has been cancelled. All 32 accepted jobs remain
    ; charged until their completion has been pumped, even if superseded.
    (let n 0
      (while (< n 32)
        (change 1 (if (= n 31) "Before cancellation" (to-text n)) '(lee sam))
        (set n (+ 1 n))))
    (assert--same (third (first events)) '((title "Before cancellation")))
    (let size (length events)
      (change 2 "Unrelated" '(lee sam))
      (assert--same (length events) size))
    (change 1 "Overflow" '(lee sam))
    (assert--same (third (first events)) '((title "Overflow")))
    (let count (length events)
      (cwr/drain--reads)
      (assert--same (length events) count))
    (change 1 "Caught up" '(lee sam))
    (cwr/drain--reads)
    (assert--same (third (first events)) '((title "Caught up")))
    (change 1 "Blocked" '(lee sam)))
  (bel/xar graph (record/with (first graph) 'grants '((edit lee (write-entities)))))
  (unless (rbel/snapshot 'enabled nil) (change 1 "Blocked" '(lee sam)))
  (cwr/drain--reads)
  (assert--same (first events) (list 'unavailable (first (cwr/get--graph-state graph)) nil))
  (cancel)
  ; A restoration before the next pump cannot revive a revoked slot.
  (let original (record/with (first graph) 'grants '((edit lee (write-entities)) (inspect sam (read-resource))))
    (bel/xar graph original)
    (set events nil)
    (cwr/subscribe--entity-query sam '(inspect) query '((id 1)) receive)
    (bel/xar graph (record/with original 'grants '((edit lee (write-entities)))))
    (change 1 "Revoked" '(lee sam))
    (bel/xar graph original)
    (change 1 "Restored" '(lee sam))
    (cwr/drain--reads)
    (assert--same (length events) 2)
    (assert--same (first (first events)) 'unavailable))
  (rbel/write-text "PASS" rbel/stdout))
'''
import shutil
exe=Path(os.environ.get('METAL_RBEL','tmp/integrated')).resolve()
modes=sys.argv[1:] or ['serial','image3','root1','root3','root3-slow']
for mode in modes:
    work=root/'tmp/reader-check'/mode
    (work/'tmp').mkdir(parents=True,exist_ok=True)
    shutil.copytree(root/'areas/cwr',work/'areas/cwr',dirs_exist_ok=True)
    for name in ('areas/cwp','areas/rbel','experiments/block-tree'):
        shutil.copytree(root/name,work/name,dirs_exist_ok=True,ignore=shutil.ignore_patterns('out','raw'))
    if mode=='root3-slow':
        # Give the writer time to hide row 1 after the read begins but
        # before the old worker resolves its root. Inspect it only in the
        # trusted worker, then verify it was never delivered to the user.
        module=work/'areas/cwr/shared-reader.rbel.md'
        text=module.read_text().replace(
            '(unless (= base (bt/bt-get root "base"))',
            r"""(when (= target "5")
    (let n 0 (while (< n 4000) (set n (+ n 1))))
    (rbel/write-text (append "@resolving-old-root" (list \lf)) rbel/stderr))
  (unless (= base (bt/bt-get root "base"))""").replace(
            '(cwr/execute--entity-query session grants query bindings)',
            r"""(let projected (cwr/execute--entity-query session grants query bindings)
      (when (= target "5")
        (unless (= projected '((title "Never emit"))) (error 'wrong-snapshot))
        (rbel/write-text (append "@pinned-before-withdrawal" (list \lf)) rbel/stderr))
      projected)""")
        module.write_text(text)
    path=work/'tmp/race.rbel.md'
    path.write_text('```rbel code\n'+prefix+body+'\n```\n')
    result=subprocess.run([exe,'tmp/race.rbel.md'],cwd=work,
        env=dict(os.environ,RBEL_BUILD_MODE='planner',RBEL_SNAPSHOT_SHARED='1' if mode.startswith('root') else '0',
        RBEL_SNAPSHOT_TRACE='1',RBEL_SNAPSHOT_WORKERS='0' if mode=='serial' else mode.split('-')[0][-1]),
        capture_output=True,text=True,timeout=180)
    (root/'tmp'/('race-'+mode+'.log')).write_text(result.stderr)
    print(mode,result.stdout[-100:],result.stderr[-650:],flush=True)
    assert result.returncode==0 and 'PASS' in result.stdout
    if mode.startswith('root'):
        assert result.stderr.count(' publish ')==40,result.stderr.count(' publish ')
        assert 'failure ' not in result.stderr and 'freeze ' not in result.stderr
    if mode=='root3-slow':
        lines=result.stderr.splitlines()
        begin=next(i for i,x in enumerate(lines) if ' begin ' in x and x.endswith(' 5'))
        sixth=next(i for i,x in enumerate(lines) if ' begin ' in x and x.endswith(' 6'))
        publish=max(i for i,x in enumerate(lines[:sixth]) if ' publish ' in x)
        assert begin < publish < lines.index('@resolving-old-root') < lines.index('@pinned-before-withdrawal') < sixth

# Inject a slow failing second subscription while the first stays healthy.
# Require actual receiver delivery while the second job is still running.
if 'root3-slow' in modes:
    work=root/'tmp/reader-check/root3-slow'
    module=work/'areas/cwr/shared-reader.rbel.md'
    text=module.read_text().replace('(when (= target "5")\n    (let n',r'''(when (and (= target "7") (= key "1"))
    (rbel/write-text (append "@blocking" (list \lf)) rbel/stderr)
    (let i 0 (while (< i 6000) (set i (+ 1 i))))
    (error 'injected-read-error))
  (when (= target "5")
    (let n''')
    module.write_text(text)
    probe=prefix.replace('(bel/push (list status checkpoint value) events)',
      r'''(bel/push (list status checkpoint value) events)
    (when (= checkpoint 7) (rbel/write-text (append "@healthy" (list \lf)) rbel/stderr))''')
    probe+=body.split('  (close)')[0]+'''
  (cwr/drain--reads)
  (assert--same (first extra) '(unavailable 7 nil))
  (assert--same (first events) '(ok 7 ((title "Before cancellation"))))
  (change 1 "Still live" '(lee sam))
  (cwr/drain--reads)
  (assert--same (first events) '(ok 8 ((title "Still live"))))
  (assert--same (length extra) 2)
  (rbel/write-text "PASS" rbel/stdout))
'''
    (work/'tmp/failure.rbel.md').write_text('```rbel code\n'+probe+'\n```\n')
    result=subprocess.run([exe,'tmp/failure.rbel.md'],cwd=work,
        env=dict(os.environ,RBEL_BUILD_MODE='planner',RBEL_SNAPSHOT_SHARED='1',
        RBEL_SNAPSHOT_TRACE='1',RBEL_SNAPSHOT_WORKERS='3'),
        capture_output=True,text=True,timeout=180)
    (root/'tmp/race-failure.log').write_text(result.stderr)
    assert result.returncode==0 and 'PASS' in result.stdout,result.stderr[-1000:]
    assert result.stderr.index('@blocking') < result.stderr.index('@healthy') < result.stderr.index(' failure ')
    print('isolated failure PASS')

    # Force a real cooperative timeout in one lane.
    module.write_text(text.replace('(< i 6000)', 't'))
    result=subprocess.run([exe,'tmp/failure.rbel.md'],cwd=work,
        env=dict(os.environ,RBEL_BUILD_MODE='planner',RBEL_SNAPSHOT_SHARED='1',
        RBEL_SNAPSHOT_TRACE='1',RBEL_SNAPSHOT_WORKERS='3'),
        capture_output=True,text=True,timeout=180)
    (root/'tmp/deadline.log').write_text(result.stderr)
    assert result.returncode==0 and 'PASS' in result.stdout,result.stderr[-1000:]
    assert 'deadline exceeded' in result.stderr
    print('isolated timeout PASS')
