# Replaying the warmed public-call profile

Run from a repository checkout with the project's direnv environment enabled. The benchmark and RBel sources for the measured revision are available through [PR #3](https://github.com/getworkloop/coworker-protocol/pull/3). The stock and diagnostic binaries share the same compiler flags, public evaluator, form and result check. This fixture increases the batch from ten to 100 evaluations. The result check finishes before the benchmark enters that batch.

## Build the three binaries

```sh
artifacts="$PWD/projects/rbel-performance/results/public-call-profile"
work=$(mktemp -d)
revision=3c70a962b6a4f71bf1cc86488a7a67911b071288
for variant in stock owner site; do
    mkdir "$work/$variant"
    git archive "$revision" | tar -x -C "$work/$variant"
    if [ "$variant" != stock ]; then
        git -C "$work/$variant" apply "$artifacts/$variant-sampler.patch"
    fi
    direnv exec . rustc --edition=2021 -O "$work/$variant/coworkers/rbel-bootstrap/bootstrap.rs" -o "$work/$variant/rbel"
done
```

## Collect paired timings, then separate site samples

```sh
for run in 1 2 3 4 5; do
    case "$run" in
        2|4) set -- owner stock ;;
        *)   set -- stock owner ;;
    esac
    for variant in "$@"; do
        direnv exec . env RBEL_SAMPLE_SEED=$((100003 + 7919 * run)) \
            "$work/$variant/rbel" --benchmark "$artifacts/public-call.rbel.md" \
            >"$work/$run-$variant.out" 2>"$work/$run-$variant.samples"
    done
done
for run in 1 2 3 4 5; do
    direnv exec . env RBEL_SAMPLE_SEED=$((12739 * run + 4801)) \
        "$work/site/rbel" --benchmark "$artifacts/public-call.rbel.md" \
        >"$work/$run-site.out" 2>"$work/$run-site.samples"
done
```

Stdout reports seconds per evaluation. The diagnostic binaries also emit tab-separated sample counts to stderr. Divide each phase's count by the total number of observed samples for that pass. For pooled shares, add counts across processes before dividing. The recorded [stock and owner timings](timings.tsv) and [site timings](site-timings.tsv) use milliseconds. [Toolchain and build hashes](owner-run.json) · [Site probe commands and hashes](site-commands.txt)

The owner sampler reads a single atomic label at jittered wall-clock intervals. The VM maintains the nearest named closure, labeled evaluator phase and transformer context across calls and returns. Anonymous closures and host work inherit their current context. Each dimension partitions the same samples. A sample attributed to `literal` can also be attributed to the `or` transformer. The site probe separately counts and labels transformations initiated by the original forms and by generated expressions for the remaining operands. The VM restores the previous label before evaluating the expansion. These fractions estimate elapsed time in each context.

## Cross-check native stacks on macOS

```sh
mkdir "$work/native"
git archive "$revision" | tar -x -C "$work/native"
cp "$artifacts/native/profile.patch" "$artifacts/native/profile.py" "$artifacts/native/public-call.rbel.md" "$work/native/"
git -C "$work/native" apply "$work/native/profile.patch"
direnv exec . python3 "$work/native/profile.py"
```

The driver builds an optimized binary with debug symbols. It starts macOS `sample` after the loop-entry marker and checks that capture completes before the exit marker. It profiles its own disposable benchmark process. The recorded [timestamps](native/run.json) and [compressed stack report](native/stacks.txt.gz) cover a five-second slice of 1,200 evaluations. The main-thread stack counts corroborate costs at the native level. The Bel samplers identify the source-level contexts.
