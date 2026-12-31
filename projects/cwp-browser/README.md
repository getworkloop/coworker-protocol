# CWP browser

Build from the repository root with the BFDS checkout pinned in
[build.sh](build.sh). Set WLP to the checkout root if needed. The script
uses the same Deno npm cache as the Metal web example.

```sh
projects/cwp-browser/build.sh
projects/cwp-browser/check-pack.sh
```

The [BFDS pack](../../resources/packs/bfds/pack.rbel.md) exports the
component names used by Workloop. The check renders the Workloop root
with RBel, delivers the resulting tree to the browser and checks the
heading and BFDS button in the DOM. The [React registry](registry.tsx)
supplies the implementations for the exported symbols. A view can only
select registered components. No JavaScript travels in the pack.

The loopback test starts a temporary headless Chrome profile. Set CHROME
to the browser executable on other platforms. To exercise actual WebAuthn
with a virtual resident credential and a second isolated context, include
the provisional controller implementation from 8caed764 and run

```sh
deno run --cached-only -A projects/cwp-browser/check.mjs "$PWD/areas/cwr/graph-server/controllers"
```

An optional second argument names a JSON file containing a pack's initial
tree with a heading and a single text field. A third names a screenshot
destination. The test uses synthetic event streams and checks browser
demand signals. Server subscription counts, graph persistence and physical
devices require separate integration tests.

## Transport

Serve tmp/cwp-browser/index.html, client.js, style.css and the controller's
browser.js under one directory with a trailing slash. All routes are relative.
After resume, GET entrypoint returns address, title and an opaque entry token.
Each history activation generates a fresh mount UUID. The authenticated
events stream takes address, entry and mount as query parameters and sends
full JSON frames with version, title and tree. Closing the page aborts the
stream and posts the same three values to release. Hosts must also retire
demand on disconnect. A stream failure removes the projection.

Version 1 trees are triples of BFDS name, properties (record pairs or
object) and ordered children. Only [registered controls](registry.tsx)
and explicit properties reach React. Give repeated children stable keys,
each input a unique field within the page, and revision-bound inputs
their source revision. Disclosure needs key, label and onClick. Its action
receives open or closed. Restore replays open after a fresh authorized
frame. The host owns branch selection and authorization.

POST invoke adds id, value, version, requestId and optional revision.
The host checks the action against the authorized mount and current graph.
Return a successful status on commit. JSON responses can provide address
to open a new entry or back set to true to return. The browser retains
drafts, expansion, focus and scroll in memory for up to 32 entries.
Passkey buttons invoke only the trusted adapter and reopen the application
after the session changes.
