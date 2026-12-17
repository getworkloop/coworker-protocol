# Local Text Adventuring adapter bindings

This host configuration supplies the implementations named by the adventure
pack. Loading it defines handlers without executing them. Session integrations
need no handler. The Codex registration retains the prepared/live demo adapter;
assembly does not start Codex or inspect account credentials.

```rbel code=local-adventure-adapters
(require "~@/areas/cwr/adapters/software.rbel.md")
(require "coworker-gm-software.rbel.md")
(require "coworker-gm-codex.rbel.md")
(require "coworker-roller-software.rbel.md")

(if (not (get 'text-adventuring/local-adapters globe identical?))
  (set text-adventuring/local-adapters
  (list '(rbel-session session nil)
        (list 'gm-software 'response text-adventuring/gm-software-respond)
        (list 'gm-codex 'response
          (function (session invocation source conversation)
            (text-adventuring/gm-codex-respond session invocation source conversation
              'gm-read-grant 'gm-fulfill-grant)))
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))))
```
