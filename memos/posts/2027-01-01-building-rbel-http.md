# Why train the HTTP release?

On January 1, 2027, we chose profile-guided optimization (PGO) as the
default for the native HTTP release in [PR #919](https://github.com/getworkloop/coworker-protocol/pull/919).
Codex wrote this account on the day of the decision. The PR records when
the change reaches `main`.

The [first version](https://github.com/getworkloop/coworker-protocol/commit/c3447263c53dd896c5e1f62b74974f8ba738ed4c)
of the build left two executables on disk. Even after
training one of them, a developer following the demo instructions would
test and install the ordinary Cargo release. Which one should the next
developer get by following the instructions?

## What changed our choice

In the [loopback comparison](https://github.com/getworkloop/coworker-protocol/pull/919),
two clients fetched a short greeting and a 443,419-byte HTML page. We
timed each request through the last byte. The guided release reduced
the 95th percentile by about 15% for the greeting and 14% for the page. A second
Linux machine saw a similar reduction across six routes that were absent
from training. These measurements cover synthetic traffic on Linux.
They cannot predict a particular deployment's response times.

The compiler needed one detail that was easy to miss. In a comparison
using the same profile, specifying the host target on both passes beat
leaving it implicit on the second pass. Cargo can give crates different
identities in the two builds, making the recorded counts hard to match.
The [builder](../../projects/rbel-http/pgo/build.py) supplies the host
target twice and checks the toolchain before using the counts.

## What to build

A long-running server pays the build cost once and handles many requests.
One cold build took about 460 seconds with training and 213 seconds
without it. The trained executable was 8.6% larger. For a quick local
experiment, saving those four minutes may matter more.

Follow the [release instructions](../../projects/rbel-http/README.md#release-builds).
Use `./build.sh` for a trained release or `./build.sh --no-pgo` for the
shorter build. Both put the result where the tests and demo expect it.
If either build fails, the previous executable can still be there.
Check that the build succeeded before using it.
