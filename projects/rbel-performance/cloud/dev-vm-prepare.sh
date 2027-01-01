#!/bin/bash
# Run over IAP as the OS Login user after creating the worker.
set -euo pipefail
rev=${1:?Supply the full public Coworker Protocol commit ID}
[[ $rev =~ ^[0-9a-f]{40}$ ]] || { echo "Expected a full Git commit ID" >&2; exit 1; }

deadline=$((SECONDS + 180))
until [[ -f /var/tmp/pgo-ready && ! -f /var/tmp/rbel-failure ]]; do
  if [[ -f /var/tmp/rbel-failure || $SECONDS -ge $deadline ]]; then
    echo "Worker setup failed or timed out. Check /var/log/rbel-setup.log" >&2
    tail -n 20 /var/log/rbel-setup.log >&2
    exit 1
  fi
  sleep 3
done

# shellcheck source=/dev/null
source /etc/profile.d/rbel.sh
rustc -V
cargo -V
llvm-profdata --version
mkdir -p "$HOME/rbel-dev/results"
cd "$HOME/rbel-dev"
printf '%s\n' 'fn main() { println!("Rust smoke test passed") }' | rustc - -o smoke
./smoke

repo=https://github.com/getworkloop/coworker-protocol.git
if [[ ! -e control ]]; then
  git init -q control
  git -C control remote add origin "$repo"
fi
cd control
[[ $(git remote get-url origin) == "$repo" ]]
if git rev-parse --verify --quiet HEAD >/dev/null; then
  if [[ $(git rev-parse HEAD) != "$rev" || -n $(git status --porcelain) ]]; then
    echo "Existing control checkout differs. Leaving it untouched." >&2
    exit 1
  fi
else
  GIT_TERMINAL_PROMPT=0 git fetch --quiet --depth=1 origin "$rev"
  git checkout --quiet --detach "$rev"
fi
[[ $(git rev-parse HEAD) == "$rev" ]]

for manifest in projects/rbel-http/Cargo.toml coworkers/rbel-host/Cargo.toml projects/rbel-log/Cargo.toml; do
  cargo fetch --locked --quiet --manifest-path "$manifest"
  cargo metadata --locked --offline --format-version=1 --manifest-path "$manifest" >/dev/null
  echo "Offline dependencies ready for $manifest"
done

python3 -I coworkers/rbel-bootstrap/compile_bel.py ../compiled.rs
grep -F 'const CANONICAL_PRS_IMAGE_SOURCES: bool = true;' ../compiled.rs
grep -F 'const PUBLIC_PLAN: Option<PublicLowerer> = Some(public_plan_root);' ../compiled.rs
sha256sum ../compiled.rs
[[ -z $(git status --porcelain) ]]
df -h .
echo "Worker ready at $rev"
