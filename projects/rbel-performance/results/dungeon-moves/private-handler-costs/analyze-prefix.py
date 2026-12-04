from pathlib import Path
from collections import defaultdict
from statistics import median
import json
p=Path('/tmp/private-handler-bench');groups=defaultdict(list);rows=[]
for line in p.joinpath('raw-prefix.txt').read_text().splitlines():
 if 'PREFIX\t' not in line:continue
 line='PREFIX\t'+line.split('PREFIX\t',1)[1]
 _,sample,name,calls,ns,mutations=line.split('\t');sample,calls,ns,mutations=map(int,[sample,calls,ns,mutations]);assert calls==200 and mutations==0
 row=dict(sample=sample,name=name,calls=calls,ns=ns,mutations=mutations,ms=ns/calls/1e6);rows.append(row);groups[name].append(row['ms'])
summaries=[]
for name,v in groups.items():
 assert len(v)==5
 summaries.append(dict(name=name,median_ms=median(v),min_ms=min(v),max_ms=max(v),samples_ms=v))
p.joinpath('prefix-summary.json').write_text(json.dumps(summaries,indent=2)+'\n');p.joinpath('prefix-rows.json').write_text(json.dumps(rows,indent=2)+'\n')
base=median(groups['diagnostic/mev'])
for x in summaries:print(x['name'],f"{x['median_ms']:.6f}",f"({x['min_ms']:.6f}–{x['max_ms']:.6f})",'less_diag_mev_ms',f"{x['median_ms']-base:.6f}",x['samples_ms'])
