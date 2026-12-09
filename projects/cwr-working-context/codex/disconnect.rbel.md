# Interrupt Codex delivery

Run from the repository root.

```sh
nix develop -c python3 projects/cwr-working-context/codex/disconnect.py
```

The fixture substitutes a local app-server process and cuts the connection
before a turn starts or after a delegated action completes. It uses the real
CWR graph, Codex adapter, and vault action for both cases.

```rbel code=disconnect-check
(load "fixture.rbel.md")

(def context-check/disconnect ()
  (withs (mode (rbel/getenv "CWR_FIXTURE_DISCONNECT")
          source (context-check/post "interrupted-source" "Open the parcel, then reply STORED.")
          response (context-check/respond 'reader "interrupted-response" source)
          record (context-check/read context-check/reader response 'reader-grant)
          outcome (context-check/outcome context-check/player response 'player-grant)
          reason (std/field (std/field outcome 'result) 'reason)
          children (std/field record 'delegated_invocation_refs)
          duplicate (context-check/respond 'reader "interrupted-response" source))
    (context-check/require
      (and (= 500 (std/field outcome 'status_code)) (= duplicate response))
      'interrupted-response-replayed)
    (if (= mode "before-turn")
        (do
          (context-check/require
            (and (id reason 'software-response-failed)
                 (= 0 context-check/vault-reads) (no children))
            'action-dispatched-before-turn)
          "Verified disconnect before the turn with no delegated action")
        (do
          (context-check/require
            (and (id reason 'delivery-outcome-unknown)
                 (= 1 context-check/vault-reads) (= 1 (len children)))
            'unknown-delivery-replayed-action)
          (let child-outcome (context-check/outcome context-check/reader (car children) 'reader-grant)
            (context-check/require
              (and (= 200 (std/field child-outcome 'status_code))
                   (= context-check/private-code (std/field (std/field child-outcome 'result) 'code)))
              'completed-action-outcome-lost))
          (withs (following (context-check/post "following-source" "Continue the earlier work.")
                  wake (context-check/respond 'reader "following-response" following)
                  final (context-check/outcome context-check/player wake 'player-grant))
            (context-check/require
              (and (id 'working-context-unavailable
                       (std/field (std/field final 'result) 'reason))
                   (= 1 context-check/vault-reads))
              'missing-private-history-was-replaced))
          "Verified unknown delivery retains its completed action without replay"))))

(eif checked (context-check/disconnect)
  (do (codex-app-server/shutdown) (err checked))
  (do (pr checked (list \lf)) (codex-app-server/shutdown)))
```
