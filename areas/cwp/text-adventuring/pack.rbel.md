# Text Adventuring

Packs are how you create graphs of Coworker Protocol resources. Each pack can be made up of a variety of resources, including other packs. We intend for this to be a simplistic introduction to packs that should be simple to follow for anyone, especially anyone who's never used Coworker Protocol (CWP) before.

## Prelude

This pack is a Dungeons and Dragons style adventure with you, a game master, and a software coworker dedicated to dice rolling. The goal is for this to be the simplest pack we can describe and use. You will play as the coworker named "@you" and your actions will drive the story forward. The coworker named @gm will use dice rolls to decide the outcome of your actions, and tell you the setting and implications of your actions. We'll start with a person backing the @gm, then introduce software, and finally AI. Each uses the same @gm identity and action contract; its integration selects how the work is carried out.

The first thing we do is load the CWP definitions. This makes it so we can define the various resources used by the pack.

```rbel code=load-pack-definitions
(load "rbel.rbel.md")
(load "../cwp.rbel.md")
(load "coworker-roller-software.rbel.md")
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
(set text-adventuring/roller/coworker 'roller)
```


### Team members

Our coworker @gm runs the game. A person will back the @gm first, followed by a software script, and then AI through OpenAI's Codex app server.

Our coworker Rolly is our dice roller who can roll various dice to fulfill needs. For this scenario, we're going to have a seed that we can rely on to produce deterministic dice rolls. They will be a software script

## Adapters

The pack names the adapters it requires. The host supplies their implementations
separately; loading this pack never starts an adapter or an adventure.

```rbel code=adventure-integrations
(set text-adventuring/integrations
  '((you-rbel-session you rbel-session session)
    (gm-person-integration gm rbel-session session)
    (gm-software-integration gm gm-software response)
    (gm-codex-integration gm gm-codex response)
    (roller-software-integration roller roller-software action)))
```

## Resources and scenario parameters

Every graph gets its own conversation collection and game-master inbox. The
scenario and game state come from setup parameters. Resource markers are
resolved by the runtime when the graph is assembled.

```rbel code=adventure-resources
(set text-adventuring/resources
  '((conversations
      ((data ((action create--conversation)
              (participants (you gm))
              (inboxes ((gm (cwr/resource gm-inbox))))))
       (readers (you))))
    (gm-inbox ((data ((items nil))) (readers (gm))))
    (scenario ((data ((text (cwr/parameter scenario)))) (readers (gm))))
    (game-state ((data (cwr/parameter game_state)) (readers (gm))))))
```

## Pack assembly

The declarations below describe the reusable adventure. Initial grants are
supplied explicitly by the graph owner in setup. Required grants describe what
the example needs, and do not grant authority merely by loading the pack.
The runtime currently supplies the conversation operations through its existing
entry points; their migration to the generic executor remains separate work.

```rbel code=text-adventuring-pack
(set text-adventuring/required-grants
  '((roller-execute-grant roller (execute--invocation complete--invocation))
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
  (list '(ref text-adventuring)
        '(coworkers (you gm roller))
        (list 'integrations text-adventuring/integrations)
        '(bindings ((you you-rbel-session) (gm gm-person-integration)
                    (roller roller-software-integration)))
        '(parameters ((scenario text) (game_state ((scene text)))))
        (list 'resources text-adventuring/resources)
        (list 'actions
          (list (list '(roller roll--die) text-adventuring/roll-contract)
                (list '(gm respond_to--message) text-adventuring/respond-to-message-action)))
        '(action_bindings ((roller roller-software-integration roll--die)))
        '(capabilities (create--conversation send-message read-resource respond_to--message
                       publish-read-receipt add-reaction start-response acknowledge-inbox-item
                       publish-progress reply_to--message roll--die execute--invocation complete--invocation))
        (list 'required_grants text-adventuring/required-grants)))
```


## What's next

Look at [runtime-demo.rbel.md](./runtime-demo.rbel.md) for how a runtime works with a host, and how it takes the pack definition and makes it real.
