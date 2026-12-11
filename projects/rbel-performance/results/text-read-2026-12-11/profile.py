import subprocess,time,pathlib,os
root='/Users/randallb/code/getworkloop/coworker-protocol--text-next'
out=pathlib.Path('/private/tmp/rbel-text-next')
with (out/'profile.out').open('w') as stdout, (out/'profile.err').open('w') as stderr:
 p=subprocess.Popen([str(out/'main-pgo'),'--benchmark',str(out/'profile.rbel.md')],cwd=root,stdout=stdout,stderr=stderr)
 try:
  for i in range(300):
   if (out/'profile.out').stat().st_size: break
   if p.poll() is not None: raise RuntimeError('workload exited early')
   time.sleep(.1)
  else: raise RuntimeError('no workload output in 30 seconds')
  subprocess.run(['sample',str(p.pid),'5','-file',str(out/'sample.txt')],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
  p.wait(timeout=90)
  if p.returncode: raise RuntimeError(f'workload exited {p.returncode}')
 finally:
  if p.poll() is None:
   p.terminate()
   try: p.wait(timeout=3)
   except subprocess.TimeoutExpired: p.kill();p.wait()
print('completed rows:',sum(1 for _ in (out/'profile.out').open()))
