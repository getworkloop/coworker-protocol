# Text Adventuring

Packs are how you create graphs of Coworker Protocol resources. Each pack can be made up of a variety of resources, including other packs. We intend for this to be a simplistic introduction to packs that should be simple to follow for anyone, especially anyone who's never used Coworker Protocol (CWP) before.

## Prelude

This pack supplies you, a game master, and a software coworker dedicated to dice rolling for text adventures. The goal is for this to be the simplest pack we can describe and use. You will play as the coworker named "@you" and your actions will drive the story forward. The coworker named @gm will use dice rolls to decide the outcome of your actions, and tell you the setting and implications of your actions. We'll start with a person backing the @gm, then introduce software, and finally AI. People, software, and AI use @gm. An adventure can add its own coworkers
after the stock pack is instantiated.

Load the supporting pack definitions, which also load the core coworker declaration.

```rbel code=load-pack-definitions
(load "../proposals.rbel.md")
(load "../roller/pack.rbel.md")
```

## Actions

There's a few actions we have to define for each coworker... the first is the most basic: `respond_to--message`. This action is the building block of coworker protocol... it's the action that any coworker that can reply to a chat message can respond to.

```rbel code=respond-to-message-action
(set text-adventuring/respond-to-message-action
  (list '(capability respond_to--message)
        (list 'input_valid (fn (input) (std/field input 'source_message_ref)))
        (list 'output_valid (fn (input output) (std/field output 'reply_message_ref)))))
```


## Roles

## Coworkers

All coworkers are treated equally, and only vary in their integrations with adapters.

### Graph owner (@you)

You get to play. Pick your character and scenario.

```rbel code=you-coworker
(set text-adventuring/@you/coworker 'you)
(set text-adventuring/@gm/coworker 'gm)
(set text-adventuring/roller/coworker 'roller/coworker)
```


### Team members

Our coworker @gm runs the game. A person will back the @gm first, followed by a software script, and then AI through OpenAI's Codex app server.

Our coworker Rolly is our dice roller who can roll various dice to fulfill needs. For this scenario, we're going to have a seed that we can rely on to produce deterministic dice rolls. They will be a software script

## Integrations

Each coworker declares its actions, integrations, and default route. The host
supplies the adapter implementations named by those integrations.

```rbel code=adventure-coworkers
(set text-adventuring/you-definition
  (cwp/define-coworker
    '((ref you) (integrations ((you-rbel-session rbel-session session)))
      (default_integration you-rbel-session))))
(set text-adventuring/gm-definition
  (cwp/define-coworker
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
  (cwp/define-pack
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


## What's next

Look at [runtime-demo.rbel.md](./runtime-demo.rbel.md) for how a runtime works with a host, and how it takes the pack definition and makes it real.
