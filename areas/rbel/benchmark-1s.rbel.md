# RBel benchmarks with a 1 s target

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1s` on a Unix host with Python 3 and Nix.

`startup` measures launch through Nix and the repository launcher to the first real PTY prompt. The runner primes the launcher cache. See the [workflow driver and timing boundaries](benchmark-workflows.md).
