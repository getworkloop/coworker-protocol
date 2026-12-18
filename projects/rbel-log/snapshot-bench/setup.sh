set -eu
umask 077
ulimit -Ss 61440
export PATH="$PWD/deno-bin:$PATH"
export APP=$PWD/app
mkdir -p artifacts
