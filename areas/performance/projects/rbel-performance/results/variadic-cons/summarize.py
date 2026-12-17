from collections import Counter
from pathlib import Path
from statistics import median

root=Path(__file__).parent
def timings(variant):
    numbers=[]
    for i in range(1,4):
        file=root/f'{variant}-{i}.out'
        values=[float(line.split()[1])*1000 for line in file.read_text().splitlines()]
        numbers.append(values)
    return list(zip(*numbers))
print('median/range (ms), plus the three samples')
baseline=median(timings('stock')[0])
for variant in ('stock','owner','joining'):
    for idx, xs in enumerate(timings(variant),1):
        print(variant,idx,f'{median(xs):.3f}',f'{min(xs):.3f}–{max(xs):.3f}',*[round(x,3) for x in xs])

phase=Counter()
macro=Counter()
owner=Counter()
cross=Counter()
total=0
runs=[]
for i in range(1,4):
    counts=Counter()
    events={}
    n=0
    for line in (root/f'owner-{i}.err').read_text().splitlines():
        fields=line.split('\t')
        if fields[0]=='CALLS':
            events[fields[1]]=int(fields[2])/55
        if fields[0]=='SAMPLES':
            n=int(fields[1])
        if fields[0]=='BIN':
            _, group, transform, name, count=fields
            count=int(count)
            counts[group]+=count
            phase[group]+=count
            macro[transform]+=count
            owner[name]+=count
            cross[(group,transform)]+=count
    assert sum(counts.values())==n and n
    total+=n
    print('run',i,n,'calls per eval',events)
    runs.append((n,counts))
def share(counter,limit=None):
    rows=[]
    for key,n in counter.most_common(limit):
        print(key,n,f'{n/total:.2%}',f'{n*baseline/total:.3f} ms')
        rows.append((key,n))
    return rows
print('phases')
for group,n in share(phase):
    portions=[count[group]/sample for sample,count in runs]
    print('phase range',group,f'{min(portions):.2%}–{max(portions):.2%}')
print('transformer context')
share(macro)
print('nearest named runtime closure')
share(owner,15)
print('overlapping transformer and phase')
share(cross,16)
site = Counter()
site_total = 0
site_counts = Counter()
site_times = []
for i in range(1, 4):
    values = (root/f'site-{i}.out').read_text().split()
    site_times.append(float(values[1])*1000)
    for line in (root/f'site-{i}.err').read_text().splitlines():
        fields = line.split('\t')
        if fields[0] == 'SAMPLES':
            site_total += int(fields[1])
        elif fields[0] == 'BIN' and fields[4] != '<outside-or>':
            site[fields[4]] += int(fields[5])
        elif fields[0] == 'ORCOUNT':
            site_counts[fields[1]] += int(fields[2])
print('site timings',site_times,'median',median(site_times),site_total,'total samples')
for label,count in site.most_common(20):
    print(label,count,f'{count/site_total:.3%}',f'{count*baseline/site_total:.3f} ms',f'{site_counts[label]/165:.3f} expansions per evaluation')

grouped=Counter()
grouped_events=Counter()
for label,count in site.items():
    grouped[label.split()[1]]+=count
for label,count in site_counts.items():
    grouped_events[label.split()[1]]+=count
print('or call sites grouped by owner')
for name,count in grouped.most_common():
    print(name,count,f'{count/site_total:.3%}',f'{count*baseline/site_total:.3f} ms',f'{grouped_events[name]/165:.3f} expansions per evaluation')
