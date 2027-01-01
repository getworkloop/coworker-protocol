#!/bin/bash
# Compute Engine runs this as root on a fresh Debian 12 lab worker.
set -euo pipefail
exec >>/var/log/rbel-setup.log 2>&1
trap 'echo "setup error at $LINENO" >/var/tmp/rbel-failure' ERR

export DEBIAN_FRONTEND=noninteractive
apt-get -o Acquire::Retries=4 update
apt-get -o Acquire::Retries=4 -o DPkg::Lock::Timeout=180 install -y --no-install-recommends \
  build-essential curl ca-certificates git python3 pkg-config libssl-dev time xz-utils

export RUSTUP_HOME=/opt/rbel/rustup CARGO_HOME=/opt/rbel/cargo
mkdir -p /opt/rbel
curl -fsSL --retry 4 https://sh.rustup.rs -o /opt/rbel/install.sh
sh /opt/rbel/install.sh -y --no-modify-path --profile minimal --default-toolchain 1.95.0
chmod -R a+rX /opt/rbel
cat > /etc/profile.d/rbel.sh <<'ENV'
export RUSTUP_HOME=/opt/rbel/rustup
export PATH=/opt/rbel/cargo/bin:$PATH
ENV
# shellcheck source=/dev/null
source /etc/profile.d/rbel.sh
rustc -V
cargo -V
cc --version
touch /var/tmp/rbel-ready

rustup component add llvm-tools-preview
chmod -R a+rX /opt/rbel
profdata="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata"
"$profdata" --version
ln -sfn "$profdata" /usr/local/bin/llvm-profdata
touch /var/tmp/pgo-ready
