import argparse
import json
from pathlib import Path

root=Path(__file__).resolve().parent
args=argparse.ArgumentParser()
args.add_argument('--prepared',type=Path,default=root/'main88-paired/summary.json')
args.add_argument('--counts',type=Path,default=root/'main88-census.json')
args.add_argument('--moves',type=Path,default=root/'main88-exact-baseline/summary.json')
args.add_argument('--out',type=Path)
options=args.parse_args()
prepared=json.loads(options.prepared.read_text())
census=json.loads(options.counts.read_text())["fixed_result_allocations"]
moves=json.loads(options.moves.read_text())
def savings(case):
    arms=prepared[case]
    return arms["main88-merged"]["median_ns"]-arms["main88-symbol-candidate"]["median_ns"]
changes={case:savings(case) for case in prepared}
estimates={}
for phase,counts in census.items():
    assert counts["direct_type"]==sum(counts["symbol_"+key] for key in ("pair","symbol","char","stream"))
    work={
        "primitive-type-pair":counts["symbol_pair"],
        "primitive-type-symbol":counts["symbol_symbol"],
        "primitive-id-true":counts["direct_id_true"],
        "primitive-id-false":counts["direct_id_false"],
    }
    weighted={case:n*changes[case] for case,n in work.items()}
    estimate_ns=sum(weighted.values())
    baseline_ms=moves[phase]["median_ms"]
    estimates[phase]={"baseline_ms":baseline_ms,
                      "eligible_measured_counts":work,
                      "contributions_ns":weighted,
                      "estimated_move_saving_ms":estimate_ns/1e6,
                      "estimated_move_saving_percent":100*(estimate_ns/1e6)/baseline_ms}
report={"runtime":"d694d9f4ae37dbe48d3875feb3b90792acce71ff",
        "description":"Prepared per-call median differences weighted by independent exact counts. Type classifications of char/stream have no prepared estimate.",
        "prepared_ns_saved":changes,"move_projections":estimates}
text=json.dumps(report,indent=2)+'\n'
if options.out: options.out.write_text(text)
print(text,end="")
