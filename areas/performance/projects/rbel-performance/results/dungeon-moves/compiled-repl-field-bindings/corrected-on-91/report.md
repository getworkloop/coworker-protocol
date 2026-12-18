# Corrected Trial O on merged #91

The comparison built merged N at `f9595a7e00b630c429210bf3ce6a54904750414d` and corrected O at `120b2a2d3b8aa78bdf7ff3d32c42bd54e8d7f87f` from the supplied local clone. Corrected N emits byte-identical Rust on the bundled source. Corrected O lets the VM execute ordinary closure construction for any final body that could observe compilation or marking. The original #90 runs remain separate evidence. [Source and tree identities](source-provenance.json) · [Release binaries](executables.sha256)

| Workload | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Checked 256-example submission | 24.158 ms | 13.295 ms | 11.160 ms |
| Checked single example | 0.539 ms | 0.382 ms | 0.190 ms |
| Reader-only paste | 0.754 ms | 0.676 ms | 0.078 ms |
| Examine bell | 122 ms | 117 ms | 5 ms |
| Leave crypt | 134 ms | 130 ms | 4 ms |
| Load adventure | 10.884 s | 10.540 s | 128 ms |
| Direct-binary initial prompt | 22 ms | 23 ms | −1 ms |

All 12 provider-free Dungeon transcripts matched the archive, including the excluded prime for each arm. The five warm pairs measured submission through the next prompt. Bell saved 4, 11, 5, 6 and 4 ms in the matched pairs. Exit saved 3, 10, 4, 13 and 1 ms. Both moves remain above 20 ms. [Paired measurements and official checked-batch samples](paired-savings.json)

The separate admission observer matched the original admission counts. It recorded 776 direct bindings in the checked batch, 148 on bell and 119 on exit. All 260 native tests passed. The focused WASI checks passed all 32 tests in each AOT mode, including the marking and depth regressions. [Admission details](admission-summary.json) · [Native suite](native-full.log) · [WASI enabled](wasi-focused.log) · [WASI disabled](wasi-focused-disabled.log)

Five wider pairs passed 830 expectations. Both arms met 73 of 83 targets, with no new target misses or regression flags above 10%. The checked batch went 24.887 → 13.402 ms in the wider sweep. The original checked rejoin repeat changed −0.07% and its 4,000-call repeat changed +2.51%. The previously flagged eight-item append, prefix append and fraction addition changed +1.01%, −4.85% and +6.36% in the corrected wider sweep. [Wider sweep](wider-summary.json) · [Rejoin repeat](rejoin-recheck/summary.json)

Two additional controls were slower in all five wider pairs. Traversing a 16-item list went from 8.347 to 9.028 µs (+8.16%), and tokenizing words from 68.625 to 70.458 µs (+2.67%). Both sample ranges overlapped.

The cached Nix launcher reached the identical prompt in 0.908 → 0.935 s. Both medians met the 1 s target. Baseline samples ranged from 0.899 to 0.947 s. Candidate samples ranged from 0.901 to 1.320 s. [Launcher samples](launcher/startup-samples.json)
