# Installed evaluator handler diagnostics

The baseline is merged main 0f24e23. The patch adds two diagnostic tests to a disposable archive. It preserves the installed evaluator functions.

Build the archive with the ordinary test build through direnv. Run the two diagnostic tests with one test thread and output capture disabled. The patch contains their exact inputs, warm checks, and loops. Each test takes five serial samples. Handler cases use 200 calls per sample and validators use 1,000. All arguments and environments are prepared before timing.

The handler matrix covers zero, one, two and four ordinary parameters with environments of zero, four and sixteen cells. Warm checks compare fresh public binding cells and the identity of the original environment tail. Writer cases invoke the same two-argument body through applyclo, the saved built-in applylit and the current applylit wrapper. Every timed writer case requires exactly one mutation per call.

Two-parameter pass measured about 0.080 ms. Environment validation measured 0.003–0.012 ms. The two-argument writer measured 0.430–0.432 ms through applyclo, 0.502–0.516 ms through the saved built-in handler and 0.554–0.566 ms through the current wrapper.

The second diagnostic uses one prepared destination and the value gm through the primitive and call layers. Raw mutation measured 0.000085 ms, primitive-result 0.000188 ms, applyprim 0.008958 ms, primitive applylit 0.078434 ms and evcall with quoted operands 0.293779 ms. Each case verified the expected result before timing and exactly 200 mutations per sample.

These are controlled comparisons between entry points. Their differences include the additional work and context of each entry point. They guide the next experiment and provide no production speedup claim.

The measurements defer environment-validator compilation and flat-binding shortcuts. Operator, operand and continuation preparation account for a larger measured difference. The next diagnostic isolates frame assembly while leaving the real workflow as the performance acceptance check.

The third diagnostic clones the actual call handlers and replaces only their final transfer with a diagnostic mev that returns the assembled stack. It checks expression, environment, future and tail identities while ensuring operands remain unexecuted. The installed handlers and global mev stay unchanged. Run add-prefix.py after the existing diagnostic patch to reproduce this addition. Five samples of 200 calls subtract a separately measured 0.002886 ms diagnostic transfer. Saved PG evcall and evcall2 prefixes measured 0.006973 and 0.030460 ms net; current wrapper prefixes measured 0.013218 and 0.065095 ms net.

These small prefixes do not justify a new compiler facility alone. Their combined cost also leaves a substantial part of the 0.294 ms quoted primitive call outside frame assembly and primitive applylit. The subsequent trial screens repeated private control-macro expansion across that path.
