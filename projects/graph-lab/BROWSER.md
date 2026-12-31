# Workloop lab browser

Use synthetic accounts only at https://graph-34-41-225-201.sslip.io.
You need Deno 2.9 or later on macOS or Linux and Playwright's matching Chromium.
Run from the protocol checkout. Install Chromium once if missing.

```sh
deno run --no-config -A npm:playwright@1.60.0 install chromium
export PATH="$PWD/bin:$PATH"
workloop-lab browser --identity alice
```

On first use, enter a fresh synthetic enrollment code at the hidden terminal
prompt. The launcher clicks **Create an account** and supplies it to the lab's
one-time prompt. Obtain a separate code for Bob from the lab operator. Codes
expire in 15 minutes. Never supply one in arguments, a URL or shell history.
In another terminal run `bin/workloop-lab browser --identity bob`.
Keep each session in its original tab. Close the window to finish.

Every launch starts a fresh Chromium process and temporary profile. On later
launches the launcher imports the resident virtual passkey, clicks **Sign in
with a passkey** and checks the graph returned by `/personal/ensure` against
the saved reference. It rejects a graph or credential shared with the other
identity. Wait for **graph recorded** or **graph matched** before interacting.
One process can hold each identity at a time.

## Automated checks

For unattended first enrollment only, redirect a private operator-provided
file. The launcher leaves that file in place. Dispose of it securely after use.

```sh
bin/workloop-lab browser --identity alice --headless --enroll-stdin < "$HOME/.private/alice-enrollment"
```

Once enrolled, close any open window for that identity and run the following
to check a clean login. A failed check exits nonzero. No messages or team
changes are automated.

```sh
bin/workloop-lab browser --identity alice --headless --diagnostics --screenshot
bin/workloop-lab browser --identity bob --headless --require-team
```

Use `--require-team` after team admission. It checks for at least one membership
on the new login. To verify a particular shared team, open each identity
interactively, reload, sign back in if prompted and check that the same
synthetic team opens for both users. The count alone cannot establish this.

## Privacy and recovery

- `~/.workloop-lab/{alice,bob}/` must be private (0700). Treat `state.json`
  (0600) as a plaintext private key. Keep it outside version control and
  cloud sync. It also contains the signature counter and graph reference.
  No cookies or browser profile are restored. Losing state can lose access.
- If registration was interrupted, retry sign-in first. The key is saved
  immediately and might predate server confirmation. If unusable, close the
  browser, preserve the identity directory privately and consult the operator
  before starting over with a new account.
- Diagnostics print console severity, request status and elapsed milliseconds.
  Browser errors omit details. Avoid debug tracing, HAR and session recordings.
  The optional timestamped PNG (0600) captures the initial signed-in layout
  with text and form controls hidden. Treat all screenshots as private.
- Use only the lab tab. External requests are filtered, service workers and
  WebSockets blocked, and normal TLS verification stays enabled. The launcher
  runs trusted Playwright code with full local Deno permissions.

## Offline regression test

```sh
(umask 077 && deno test --no-config -A projects/graph-lab/browser_test.ts)
```

Playwright intercepts the lab pages locally. Real Chromium creates and uses
resident credentials across processes. Fixture responses associate credential
IDs with synthetic graphs and supply membership data. This checks the client
and storage logic only. It does not verify server signatures, live enrollment,
team persistence or the deployed UI.

## First conversation sessions

Mount the opt-in controller with `createIdentity({dataDir, origin, provisional: true})`.
Use the existing controller directory and exact RP origin. Only one controller
can hold the directory lock at a time. Forward `/first/identity/*` to
`identity.handle` as `/identity/*`, preserving the trusted origin, method,
headers and body. Serve the controller's `browser.js` as a module alongside
the entrypoint. Call `resume()` before mounting and use `authorizedFetch`
for requests including streams. The browser uses a separate HttpOnly cookie
and a tab binding in sessionStorage. Refresh the same tab within 15 minutes.
A tab lacking the binding cannot resume an active cookie.

For personal graph operations use `identity.authenticatePersonal(request)`.
Resolve the journal from the returned principal, never an address supplied
by the caller. Apply graph authorization on every operation. Abort outstanding
work and release subscriptions on the returned signal. Guests are rejected by
`authenticate` and `proveJoin`. Keep team, enrollment management and other
privileged operations behind their existing checks.

`claim()` uses one synthetic enrollment code on HTTPS, as for classic
registration. It requires resident registration and a verified assertion
before committing the existing principal, controller and code consumption
in one transaction. The browser must remount with the rotated session.
`signIn()` uses a discoverable assertion without a local identity hint.
Signing in switches sessions and does not merge provisional work. Unclaimed
access ends on logout, expiry or host restart. Journal retention is separate.

Run the offline identity and launcher checks with synthetic credentials only.

```sh
(umask 077 && deno test --no-config -A projects/graph-lab/identity_test.ts projects/graph-lab/browser_test.ts)
```

The identity test routes intercepted Chromium requests to the real controller
and a temporary SQLite database. It tests session boundaries, claim races,
replay, legacy enrollment and clean browser recovery after controller restart.
The integrated walkthrough separately checks graph contents and revisions.
