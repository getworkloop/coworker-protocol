# Local Text Adventuring adapter bindings

This host configuration supplies the implementations named by the adventure
pack. Loading it defines handlers without executing them. Session integrations
need no handler. The Codex registration retains the prepared/live demo adapter;
assembly does not start Codex or inspect account credentials.

```rbel code=local-adventure-adapters
(load "rbel.rbel.md")
(load "coworker-gm-software.rbel.md")
(load "coworker-gm-codex.rbel.md")
(load "coworker-roller-software.rbel.md")

(set text-adventuring/local-adapters
  (list '(rbel-session session nil)
        (list 'gm-software 'response
          (fn (session invocation source conversation)
            (text-adventuring/gm-software-respond session invocation conversation
              'roller 'gm-roll-grant 'gm-read-grant 'gm-fulfill-grant)))
        (list 'gm-codex 'response
          (fn (session invocation source conversation)
            (text-adventuring/gm-codex-respond session invocation source conversation
              'gm-read-grant 'gm-fulfill-grant)))
        (list 'roller-software 'action text-adventuring/roll-action)))
```
