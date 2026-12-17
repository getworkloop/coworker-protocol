from pathlib import Path
import json, subprocess, time
root=Path(__file__).parent
binary=root/'native/rbel'
command=[binary,'--benchmark',root/'native-cons.rbel.md']
process=subprocess.Popen(command,cwd=root,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
record={'benchmark':[str(x) for x in command]}
try:
    marker=process.stderr.readline().strip()
    assert marker==f'PROFILE_BEGIN pid={process.pid} calls=65',marker
    record['benchmark_begin']=time.monotonic()
    sample=['/usr/bin/sample',str(process.pid),'5','2','-fullPaths','-file',str(root/'native-stacks.txt')]
    record['sample_command']=sample
    result=subprocess.run(sample,cwd=root,capture_output=True,text=True)
    record['sample_end']=time.monotonic()
    record['sample_status']=result.returncode
    record['sample_stderr']=result.stderr
    record['measured_process_alive']=process.poll() is None
    result.check_returncode()
    assert record['measured_process_alive']
    end=process.stderr.readline().strip()
    record['benchmark_end']=time.monotonic()
    stdout,stderr=process.communicate()
    record['benchmark_result']=stdout.strip()
    assert end==f'PROFILE_END pid={process.pid} calls=65' and not stderr and process.returncode==0
    print('Native stack capture completed inside the verified loop.',stdout.strip(),flush=True)
finally:
    if process.poll() is None:
        process.terminate()
        process.wait()
    (root/'native.json').write_text(json.dumps(record,indent=2)+'\n')
