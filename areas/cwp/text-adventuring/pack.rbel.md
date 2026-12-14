# Text Adventuring

The Text Adventuring pack brings together the player `@you`, the game
master `@gm`, and Roller for dice rolls. The player’s choices advance the
story. The game master describes what happens, and can ask Roller to help
decide the outcome. Adventures can add their own coworkers after setup.

Load the supporting pack definitions, which also load the core coworker declaration.

```rbel code=load-pack-definitions
(namespace nil)
(load "~@/areas/cwp/cwp.rbel.md")
(load "~@/areas/cwp/roller/pack.rbel.md")
```

## Actions

The game master’s `respond_to--message` action takes a source message
reference and returns a reply message reference.

```rbel code=respond-to-message-action
(set text-adventuring/respond-to-message-action
  (list '(capability respond_to--message)
        (list 'input_valid (fn (input) (record/get input 'source_message_ref)))
        (list 'output_valid (fn (input output) (record/get output 'reply_message_ref)))))
```

## Coworkers

Use these references to address the player, game master, and Roller.

```rbel code=you-coworker
(set text-adventuring/@you/coworker 'you)
(set text-adventuring/@gm/coworker 'gm)
(set text-adventuring/roller/coworker 'roller/coworker)
```

## Integrations

The player uses an RBel session. The game master can respond through a
person, software, or Codex. Each coworker declares its integrations and
default route, and the host supplies the adapters they name.

Roller supports random rolls and repeatable rolls with a seed. The
`native_tools` entry selects Roller’s `roll--die` action for `@gm`’s Codex
integration. CWR checks `@gm`’s grant when the model calls the tool.

```rbel code=adventure-coworkers
(set text-adventuring/you-definition
  (cwp/define--coworker
    '((ref you) (integrations ((you-rbel-session rbel-session session)))
      (default_integration you-rbel-session))))
(set text-adventuring/gm-definition
  (cwp/define--coworker
    (list '(ref gm)
          '(native_tools
            ((gm-codex-integration
              ((name "roller--roll--die") (target roller/coworker)
               (action roll--die) (integration roller/coworker/integration/software)))))
          (list 'actions
            (list (list 'respond_to--message text-adventuring/respond-to-message-action)))
          '(integrations ((gm-person-integration rbel-session session)
                          (gm-software-integration gm-software response)
                          (gm-codex-integration gm-codex response)))
          '(default_integration gm-person-integration))))
```

## Resources and scenario parameters

Every graph gets its own conversation collection, game-master inbox, scenario,
and opening state. The pack treats the scenario as a record of adventure data.
Adventure setup may add coworkers and give them access before play begins.

```rbel code=adventure-resources
(set text-adventuring/resources
  '((conversations
      ((data ((action create--conversation)
              (participants ((cwp/ref you) (cwp/ref gm)))
              (inboxes (((cwp/ref gm) (cwr/resource gm-inbox))))))
       (readers (you))))
    (gm-inbox ((data ((items nil))) (readers (gm))))
    (scenario ((data (cwr/parameter scenario))
               (readers (gm))))
    (game-state ((data ((scene (cwr/parameter scenario opening_scene))))
                 (readers (gm))))))
```

## Pack assembly

Text Adventuring includes `roller/pack` under the name `roller` for the
Roller coworker, dice action, and software integration. It adds the player, game master, and adventure
resources. The adventure owner supplies grants for all three coworkers.

The declarations below describe the reusable adventure. Initial grants are
supplied explicitly by the graph owner in setup. Required grants describe what
the example needs, and do not grant authority merely by loading the pack.
The runtime currently supplies the conversation operations through its existing
entry points; their migration to the generic executor remains separate work.

```rbel code=text-adventuring-pack
(set text-adventuring/required-grants
  '((roller-execute-grant roller/coworker (execute--invocation complete--invocation))
    (you-invocation-grant you (create--conversation send-message read-resource))
    (you-read-grant you (read-resource))
    (you-request-response-grant you (respond_to--message))
    (gm-read-grant gm (read-resource))
    (gm-read-receipt-grant gm (publish-read-receipt))
    (gm-react-grant gm (add-reaction))
    (gm-respond-grant gm (start-response))
    (gm-acknowledge-grant gm (acknowledge-inbox-item))
    (gm-publish-progress-grant gm (publish-progress))
    (gm-fulfill-grant gm (reply_to--message))
    (gm-roll-grant gm (roll--die))))

(set text-adventuring/pack
  (cwp/define--pack
    (list '(ref text-adventuring)
          (list 'includes (list (list 'roller roller/pack)))
          (list 'coworkers (list text-adventuring/you-definition text-adventuring/gm-definition))
          '(parameters ((scenario record)))
          (list 'resources text-adventuring/resources)
          '(capabilities (create--conversation send-message read-resource respond_to--message
                         publish-read-receipt add-reaction start-response acknowledge-inbox-item
                         publish-progress reply_to--message roll--die))
          (list 'required_grants text-adventuring/required-grants))))
```

## Inspect the composed pack

Compose the pack to inspect the tool declared for the game master’s Codex
integration. The result names the tool, the Roller coworker, and its action.

```rbel example=adventure-codex-tool
(let pack (cwp/compose--pack text-adventuring/pack)
  (let gm (record/get (record/get pack 'coworker_resources) 'gm)
    (let tool (record/get (record/get gm 'native_tools) 'gm-codex-integration)
      (list (record/get tool 'name) (record/get tool 'target)
            (record/get tool 'action)))))
=> ("roller--roll--die" roller/coworker roll--die)
```

See [Assembling an adventure graph](runtime-demo.rbel.md) for how the host
uses the pack, or follow the [live Roller walkthrough](live-roller-tool.rbel.md)
to see Codex call the tool.
