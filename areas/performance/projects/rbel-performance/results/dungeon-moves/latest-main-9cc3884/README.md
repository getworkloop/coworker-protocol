# Fresh main baseline after the pack/runtime refactor

The native binary was built from an unmodified archive of 9cc3884 using the checkout development environment: `direnv exec . /tmp/rbel-main-9cc3884/coworkers/rbel-bootstrap/build.sh /tmp/rbel-main-9cc3884/rbel`.

Run driver.py from the matching repository root with `direnv exec . python3 PATH/driver.py OUTPUT.json BINARY`. This stock reproducer copy changes only the selected binary and repository root. Original submissions, output capture, checks and zero-provider workflow remain intact. It saves rendered output after ANSI and carriage-return normalization.

One initial screen completed with load 26.724 s, examine bell 258 ms and leave crypt 369 ms. Startup was 137 ms. These are single-run observations, not warm confirmation medians. Both move output checks passed. Main changed the prepared narration and graph configuration, so compare later candidates against this baseline rather than earlier main outputs.

The JSON head records checkout 2c0f2bc, a diagnostic-documentation commit on top of 9cc3884. The executable itself is the clean 9cc3884 build. JSON dirty state refers to ongoing experiment files, not the archived binary build. PTY EOF did not exit within ten seconds; the driver terminated it after all measurements and checks.
