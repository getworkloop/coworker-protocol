# Focused test transcript failure

Both attempts used `96415523b46a5fbcf2953cbdf698386d8c7a5f5d`. The checker stopped the first attempt before timing. Rust printed a warning on the same line as a successful result. The acceptance reader requires a complete, separate line for each passing test. Preserve the failed check and rerun without changing the commit, test selection or reader.

| Attempt | Check | Passing records | Harness passed | SHA-256 of transcript |
| --- | --- | ---: | ---: | --- |
| Stopped | preflight.log | 331 | 331 | `891816a27865c500e8b00675f9e78b9418522a25df2fd5179bee26c738994945` |
| Stopped | rust/focus.log | 93 | 94 | `2c1704e21825c526b9c127fc9b88eec79f87b2d9280c66a6798143394f3998fa` |
| Fresh | preflight.log | 331 | 331 | `cb92e6ba39d50ea7f346b958f9f6296e319666dcef02e358ab2ec1ab41a1bd2d` |
| Fresh | rust/focus.log | 94 | 94 | `4b5169037df46b66aa0e7e5b75d02ccfca226f41c444f59bdcfc2be63d1b1ad1` |
| Fresh | rust/disabled.log | 4 | 4 | `075b376c38a8b3be5740dc143b935bb55877bee5c06cd98b162e2bb4b5a17076` |

The affected line was

```text
test eval::library::tests::canonical_macro_sequence_builder_handles_long_inputs_with_tail_calls ... okwarning: with was first assigned in bel.rbel.md:2455 and overwritten from an unknown source
```
