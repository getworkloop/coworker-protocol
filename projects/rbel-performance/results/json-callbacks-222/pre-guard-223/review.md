# Initial candidate on #222

This measurement was rejected. The standard checks passed, then a new
Rust test shared the private conditional descriptor between evaluators
and changed the peer registry. At matching expansion revisions the
projected callback returned a pair. Ordinary evaluation raised
`bad-clo`. See the exact reproducer in
`projection_same_revision_static_descriptor_peer` in activation.rs.
The successful performance results here cannot qualify any other build.

I checked 21 repeated callers and four additional public sort and closure callers against both #222 and frozen #213 with 5 A/A pairs, 5 screening pairs and 10 fresh location-swapped pairs per set. None lost a target or crossed both material thresholds. All timings below are median paired changes.

On #222 the document repeat found bel-sort-integers +229 ns (+10.26%). Replaying 8,000 identical public sorts saved 424 µs (3.04%) against #222 and added 44 µs (0.34%) against #213. The original map signal fell to −2.76% against #222 and +2.91% against #213. Replaying 1,000 two-list maps added 206 µs (2.76%) and 147.5 µs (1.99%) respectively.

Against #213, public-get-first-id added 208 ns in the document. At 8,000 calls it saved 424 µs against #213 and 8 µs against #222. Private branch, fixed capture and variadic binding changes of +8 to +20.5 ns per operation were checked with 1,000 public maps using a capture and conditional, and 1,000 combining captures, a conditional and variadic parameters. They saved 3.099 ms and 19.659 ms against #213, and 264.5 µs and 204.5 µs against #222. The 8,000-call captured rest replay added 36 µs (+3.94%) against #213 and saved 24 µs against #222. The public notification, full response and plain control saved 5.92%, 11.26% and 11.08% respectively. All nine original cases were retained. No material harm was found in the measured callers.
