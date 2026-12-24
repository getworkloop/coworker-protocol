# TeamWorkloop for iPhone

This client joins a TeamWorkloop room running the Desktop v2 protocol. Use
a host name and port reachable from the phone. A loopback address on
the Mac only works in Simulator. Choose your personal `.workloopgraph` file in
Files to connect using the address it contains. For an older `.invite` file,
enter the host and port, then tap Connect. Keep that file private. It grants access as you.
The phone needs a route to the host. After a successful connection, the app
saves the invitation, host and port together in the device Keychain. On the
next launch it connects automatically. Use the account menu in Channels
to disconnect and forget the room. This leaves the original file in Files.

On first connection, the phone loads the channel list and full history. Sending
becomes available after history and the stop subscription, when supported, are ready. If the connection
drops, the thread stays readable and drafts stay editable in memory. The
app retries five times with increasing delays. You can retry sooner. Ordinary invitations request in-memory resume on reconnect. Check history before
resending a message that lost its receipt. The app never retries sends.

Open a channel or its indented thread, read the history and send a message.
Use the threads menu inside a channel to switch to a branch. The @ menu
lists room members. A leading `@assistant` reaches the assistant when
enabled. Messages display inline Markdown, links and highlighted mentions. After the
host acknowledges the message the composer clears. This first version reads
existing channels and threads. Create and manage them on Desktop.

## Run locally

Use Xcode with iOS 18 or newer, XcodeGen, and Rust with the Apple targets.
The Simulator build targets Apple silicon. From this directory run

```sh
rustup target add aarch64-apple-ios-sim aarch64-apple-ios
xcodegen generate
open TeamWorkloop.xcodeproj
```

Select an iPhone simulator and Run. The first build generates RBel startup
images locally and can take several minutes per target.

Swift decodes each Desktop v2 frame once and routes posts by conversation ID.
For directory edits it passes the ID, parent ID and open status through the
Rust bridge. [RBel](../mobile.rbel.md) returns visible IDs in display order
and checks send permission. During resume the app publishes the directory
once at ready. Titles, posts and receipts stay in Swift, which encodes each
approved message once and checks its byte length before sending.
The room's
self-signed leaf must match the invitation exactly. No room credentials
belong in this repository or the app bundle.

## Verify with a disposable room

Build the [room host](../README.md#start-the-host) first. Use Deno 2.9+
and run the following with a booted iPhone simulator. The test compiles a
separate bundle ID. Only the simulator test build has automation for
loopback. The two names in the sample conversation are fixture accounts.

```sh
(cd ../../.. && projects/rbel-log/target/debug/rbel-log :memory: projects/teamworkloop/test_mobile.rbel.md)
xcrun simctl list devices booted
./verify.sh <simulator-udid>
```

Before connecting, the smoke app replays a directory with a large thread
ID, checks the resume cursor and verifies messages with and without a
timestamp. Desktop's remote client starts a thread and sends the first message. The
phone checks history, posts to the thread and receives the reply. The test simulates
a dropped connection and checks draft recovery. Relaunch uses the Keychain
after removing the imported file, then checks replay and deletes the entry. Find both screenshots in `target/`. The test removes its
app and temporary room on exit.

## Try in-memory resume

Use a disposable room with fixed membership and append-only messages.
The host and ordinary invitations now support resume by default. Start the
host with `--no-resume-prototype` to disable it for everyone, or set
`"resumeV1": false` in an invitation to opt out on the phone.
Messages and cursors stay in memory. After relaunch the phone asks for
full history. A clean close before welcome triggers a fresh Desktop v2
sign-in for that session.

With a dedicated booted simulator, set DEVICE to its UDID and CWR to an
absolute checkout path with the built host that supports the opt-out flag. Use the smoke
build from verify.sh. Each run installs and removes the smoke app.

```sh
APP="$PWD/target/test/Build/Products/Debug-iphonesimulator/TeamWorkloop.app"
for mode in full delta fallback; do
  deno run -A test_resume.ts "$DEVICE" "$APP" "$CWR" "$mode" || exit 1
done
```

The test opens a 20-post thread, scrolls up, fills the composer and forces
a disconnect. The peer adds two posts. The app checks the first visible
post, draft, unique message IDs and replay count. It times the SwiftUI Send
button becoming enabled, then sends the draft and checks its receipt.
The fallback run uses a host without resume enabled. For slower fixtures,
append `--hold` to wait for both posts before reconnecting. The time since
disconnect then includes that deliberate wait.

For a device check, use a test host reachable on both networks, leave a
draft in an open thread and turn off Wi-Fi. Add two replies from a second
client while the phone is offline. Check the same visible post and draft,
then send once and verify the receipt. Keep the simulator result separate
from the time observed on cellular.

## Internal TestFlight

The app uses Apple’s TLS and Keychain APIs. The release Info.plist carries
the export declaration approved for build 5. Reassess it before shipping
changes to encryption or linked libraries.

Run `./testflight.sh --check` to check API access without uploading.
Set `BUILD_NUMBER_TO_CHECK` to inspect a specific build. Run
`./testflight.sh --next` to see the next number based on uploads, including builds still processing.
Wait for the previous upload to appear before starting another release.

Run `./testflight.sh` to archive and upload an internal build. With local
credentials, Xcode signs the archive using its signed-in account and
`altool` uploads the IPA using the API key. This lets a Developer key
upload without cloud signing permission. Set `BUILD_NUMBER` to override
automatic numbering for version 0.1.

The Workloop internal group
automatically distributes eligible Xcode builds after processing. Each tester
controls automatic installation in TestFlight. The external group needs a
separate release and review.

On a release Mac, keep `team`, `issuer`, `key-id` and `AuthKey_<key-id>.p8`
in `~/.config/teamworkloop/testflight/` with owner-only access. Keep the key
outside the checkout. Without a key, set `TEAM` and sign in to Xcode to upload.

GitHub-hosted releases require a key with cloud signing access. A key
that can read builds and upload signed IPAs may lack this permission.
The workflow requires the app and workflow on main. It runs on manual dispatch. Restrict
the `ios-release` environment to main and configure `WORKLOOP_APPLE_TEAM_ID`,
`APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` and
`APP_STORE_CONNECT_PRIVATE_KEY` (PEM) as environment secrets.

## Simulator measurements on December 21

On an iPhone 17 simulator running iOS 27.3, a local TLS host at
`745a244f` started from the synthetic 1,600-entry workload. Each trial
added a new 20-post thread, two missed replies and one acknowledged send.
The large trials ran sequentially on the same growing room. The harness
waited for both replies before allowing a reconnect. It measured from
connect until the SwiftUI Send button's disabled condition cleared with
a nonempty draft. The timer excludes the offline hold and the subsequent
send receipt.

| Same simulator build | Time to Send | Incoming message frames |
|---|---:|---:|
| In-memory resume | 1.547 s | 2 |
| Ordinary full join | 33.409 s | 1,633 |

Before batching the catalog, resuming took 19.835 s with two message
frames. The host and simulator shared a busy Mac, so single runs do not
isolate the effect of each change. Both final trials kept the first visible
post and draft, displayed each missed reply once, and received a receipt
after sending. In a separate small room with normal automatic retry,
resume took 694 ms from connect and 1.791 s including the initial retry
delay. These runs did not exercise a physical cellular handoff.
