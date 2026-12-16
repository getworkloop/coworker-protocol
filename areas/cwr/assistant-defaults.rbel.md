# Local assistant defaults

These helpers supply the ordinary setup for a local person and one assistant.
The graph owner explicitly chooses this setup when creating the graph; loading
the helpers or a pack grants no authority. The returned grant records are
ordinary values that a host can inspect or replace. They authorize only the
conversation and execution operations listed here; resource readers and CWR's
normal session and invocation checks still apply.

The caller supplies the graph and runtime names, the person, the assistant,
and the assistant's integration. The names of the grants are stable so the
provider can use them when reading and replying.

```rbel code=assistant-setup
(namespace cwr)
(define-function create--local-assistant-setup (graph runtime person assistant integration)
  (list (list 'ref graph) (list 'runtime_ref runtime) (list 'owner_ref person)
        '(parameters nil)
        (list 'grants
          (list (list 'coworker-access person
                      '(create--conversation send-message read-resource respond_to--message))
                (list 'assistant-read assistant '(read-resource))
                (list 'assistant-reply assistant '(reply_to--message))
                (list 'assistant-execute assistant '(execute--invocation complete--invocation))))
        (list 'execution_grants
          (list (list (list assistant integration) '(assistant-execute))))))
(export create--local-assistant-setup)
```

```rbel example=assistant-grants
(record/get (cwr/create--local-assistant-setup 'graph 'runtime 'you 'assistant 'assistant/codex) 'grants)
=> ((coworker-access you (create--conversation send-message read-resource respond_to--message)) (assistant-read assistant (read-resource)) (assistant-reply assistant (reply_to--message)) (assistant-execute assistant (execute--invocation complete--invocation)))
```

The host supplies the model function and instructions. These bindings connect
the RBel session and a named provider to CWR's existing model response handler.
The provider's read and reply grants match the setup above.

```rbel code=assistant-adapters
(require "adapters/model-response.rbel.md")
(define-function trace--assistant-stage (stage) nil)
(define-function create--local-assistant-adapters (provider model-turn session-id instructions)
  (list '(rbel-session session nil)
        (list provider 'provider
          (cwr/create--model-provider model-turn session-id instructions
            '(assistant-read) '(assistant-reply) trace--assistant-stage))))
(export create--local-assistant-adapters)
```
