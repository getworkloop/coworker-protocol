from pathlib import Path
import argparse
p=Path(__file__).resolve().parent;ap=argparse.ArgumentParser();ap.add_argument('--source',required=True,type=Path);args=ap.parse_args()
if (args.source/'.git').exists():ap.error('disposable archive only')
f=args.source/'coworkers/rbel-bootstrap/aot.rs';s=f.read_text();assert 'fn compiler_cell_lookup_measurement(' not in s
index=s.rfind('}');assert index>=0;f.write_text(s[:index]+'\n'+(p/'measurement-test.rs').read_text()+'\n'+s[index:])
