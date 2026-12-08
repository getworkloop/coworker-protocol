#!/usr/bin/env python3
"""Compare matched memory receipts; limits are opt-in until baselines exist."""
import argparse
import json
import math
from pathlib import Path
import statistics


def compare(base, candidate, max_peak_pct, max_slope_bytes, max_alloc_pct, max_proposal_pct=None):
    if any(x is not None and (not math.isfinite(x) or x < 0) for x in (max_peak_pct, max_slope_bytes, max_alloc_pct, max_proposal_pct)):
        raise ValueError('limits must be finite and non-negative')
    if not base or len(base)!=len(candidate): raise ValueError('equal nonempty baseline and candidate samples required')
    first = base[0]
    if first.get('kind') not in ('rbel-memory-session-v1', 'rbel-memory-document-v1', 'rbel-memory-proposal-v1'):
        raise ValueError('unsupported receipt kind')
    kind = first['kind']
    signature = (('kind','platform','fixture_sha256','mode') if kind=='rbel-memory-session-v1' else
                 ('kind','platform','graph_sha256','worker_sha256','fake_sha256','prompt_sha256','turns','warmup') if kind=='rbel-memory-proposal-v1' else
                 ('kind','platform','document_sha256','heap_probe'))
    for item in base+candidate:
        if any(item.get(k)!=first.get(k) for k in signature): raise ValueError('incompatible workload or environment')
        if kind=='rbel-memory-session-v1':
            if [(x['batch'],x['warmup']) for x in item['samples']] != [(x['batch'],x['warmup']) for x in first['samples']]:
                raise ValueError('incompatible session sampling')
        elif kind=='rbel-memory-document-v1' and set(item['seconds_per_op'])!=set(first['seconds_per_op']): raise ValueError('different benchmark IDs')
    if kind=='rbel-memory-proposal-v1':
        if max_peak_pct is not None or max_slope_bytes is not None or max_alloc_pct is not None:
            raise ValueError('proposal receipts require their own median RSS limit')
        changes=[100*(c['median_rss_bytes']-b['median_rss_bytes'])/b['median_rss_bytes'] for b,c in zip(base,candidate)]
        slopes=[c['median_slope_bytes_per_turn']-b['median_slope_bytes_per_turn'] for b,c in zip(base,candidate)]
        violations=['proposal_median_rss'] if max_proposal_pct is not None and statistics.median(changes)>max_proposal_pct else []
        limits={} if max_proposal_pct is None else {'max_proposal_median_rss_increase_percent':max_proposal_pct}
        return {'kind':kind,'pairs':len(base),'median_rss_change_percent':changes,'median_change_percent':statistics.median(changes),'growth_slope_delta_bytes_per_turn':slopes,'limits':limits,'violations':violations,'decision':'observe' if not limits else ('fail' if violations else 'pass')}
    if max_proposal_pct is not None: raise ValueError('proposal limit needs proposal receipts')
    peaks = [100*(c['peak_rss_bytes']-b['peak_rss_bytes'])/b['peak_rss_bytes'] for b,c in zip(base,candidate)]
    result = {'kind':kind,'pairs':len(base),'peak_rss_change_percent':peaks,
              'median_peak_rss_change_percent':statistics.median(peaks),'violations':[],'limits':{}}
    if max_peak_pct is not None:
        result['limits']['max_peak_rss_increase_percent']=max_peak_pct
        if result['median_peak_rss_change_percent']>max_peak_pct: result['violations'].append('peak_rss')
    if kind=='rbel-memory-session-v1':
        slopes=[c['median_slope_bytes_per_batch']-b['median_slope_bytes_per_batch'] for b,c in zip(base,candidate)]
        result['growth_slope_delta_bytes_per_batch']=slopes
        result['median_growth_slope_delta_bytes_per_batch']=statistics.median(slopes)
        if max_slope_bytes is not None:
            if first['mode']!='bounded': raise ValueError('growth limit applies only to bounded mode')
            result['limits']['max_bounded_slope_increase_bytes_per_batch']=max_slope_bytes
            if statistics.median(slopes)>max_slope_bytes: result['violations'].append('bounded_growth')
    elif max_slope_bytes is not None: raise ValueError('slope limit needs session receipts')
    if kind=='rbel-memory-document-v1' and first['heap_probe']:
        ids=set(first['allocations'])
        if not ids or any(set(x['allocations'])!=ids for x in base+candidate): raise ValueError('missing allocation IDs')
        if any(x['allocations'][i]['calls']<=0 or x['allocations'][i]['requested_bytes']<=0 for x in base for i in ids):
            raise ValueError('invalid allocation baseline')
        changes={}
        for i in sorted(ids):
            changes[i]={key:statistics.median([100*(c['allocations'][i][key]-b['allocations'][i][key])/b['allocations'][i][key] for b,c in zip(base,candidate)]) for key in ('calls','requested_bytes')}
            if max_alloc_pct is not None and any(v>max_alloc_pct for v in changes[i].values()): result['violations'].append('allocations:'+i)
        result['median_allocation_change_percent']=changes
        if max_alloc_pct is not None: result['limits']['max_allocation_increase_percent']=max_alloc_pct
    elif max_alloc_pct is not None: raise ValueError('allocation limit needs heap-probe document receipts')
    result['decision']='observe' if not result['limits'] else ('fail' if result['violations'] else 'pass')
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--baseline', type=Path, action='append', required=True)
    p.add_argument('--candidate', type=Path, action='append', required=True)
    p.add_argument('--max-peak-pct', type=float)
    p.add_argument('--max-bounded-slope-bytes', type=float)
    p.add_argument('--max-alloc-pct', type=float)
    p.add_argument('--max-proposal-median-pct', type=float)
    p.add_argument('--out', type=Path, required=True)
    a=p.parse_args()
    if a.out.exists(): p.error('output already exists')
    try:
        result=compare([json.loads(x.read_text()) for x in a.baseline], [json.loads(x.read_text()) for x in a.candidate], a.max_peak_pct, a.max_bounded_slope_bytes, a.max_alloc_pct, a.max_proposal_median_pct)
    except (ValueError, KeyError, ZeroDivisionError) as e: p.error(str(e))
    a.out.parent.mkdir(parents=True,exist_ok=True)
    a.out.write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))
    if result['decision']=='fail': raise SystemExit(1)

if __name__=='__main__': main()
