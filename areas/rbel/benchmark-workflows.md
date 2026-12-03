# RBel workflows expected to exceed 20 ms

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh over-20ms` from the repository root on a Unix host with Python 3 and Nix. The runner primes the launcher cache, then takes five samples with the [provider-free Dungeon REPL driver](../../projects/cwp-launch/repro-dungeon-repl.py).

| Phase | Timed interval |
| --- | --- |
| `startup` | Launch through Nix and the repository launcher to the first real PTY prompt |
| `load_prepared_adventure` | Submit the adventure document through the next prompt with the graph loaded |

These integration workloads have separate clocks. Their historical warm medians were 886 ms and 5,568 ms on the [guard and list milestone](../../projects/rbel-performance/results/dungeon-moves/guard-list-final-official.tsv). Each move in that same session retains its [20 ms target](benchmark-slow.rbel.md).
