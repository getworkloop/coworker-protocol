# Codex adapter fixture

@gm’s Codex integration uses this adapter for the watchtower turn. The
walkthrough supplies prepared text. The [live REPL demo](./play-pocket-monsters.rbel.md)
reads the player’s message and obtains a Codex reply. Both submit the text
through the same CWR reply action.

```rbel code=gm-codex-respond
(load "rbel.rbel.md")

(set text-adventuring/gm-codex-prepared-text
  "Your companion stops at the foot of the ruined watchtower. Fresh tracks lead around the fallen doorway, and a faint light flickers in an upstairs window. What do you do?")

(def text-adventuring/gm-codex-respond (session invocation source conversation read-grant reply-grant)
  (let live (cdr (get 'pocket-monster/codex-live-text globe id))
    (let text (if live
                  (let message (std/field (cwr/read-resource session source 'latest (list read-grant)) 'data)
                    (live (std/field message 'text)))
                  text-adventuring/gm-codex-prepared-text)
      (if (and text (string text))
          (cwr/request-invocation session conversation 'reply_to--message
            (list
              (list 'request_id (prs invocation))
              (list 'fulfills_invocation_ref invocation)
              (list 'reply (list (list 'text text))))
            (list reply-grant))
          (err 'missing-codex-reply)))))
```
