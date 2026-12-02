# Text Adventuring

Packs are how you create graphs of Coworker Protocol resources. Each pack can be made up of a variety of resources, including other packs. We intend for this to be a simplistic introduction to packs that should be simple to follow for anyone, especially anyone who's never used Coworker Protocol (CWP) before.

## Prelude

This pack is a Dungeons and Dragons style adventure with you, a game master, and a software coworker dedicated to dice rolling. The goal is for this to be the simplest pack we can describe and use. You will play as the coworker named "@you" and your actions will drive the story forward. The coworker named @gm will use dice rolls to decide the outcome of your actions, and tell you the setting and implications of your actions. We'll start with a person backing the @gm, then introduce software, and finally AI. Each uses the same @gm identity and action contract; its integration selects how the work is carried out.

The first thing we do is load the CWP definitions. This makes it so we can define the various resources used by the pack.

```rbel code pending
(load "../cwp.rbel.md")
```

## Actions

There's a few actions we have to define for each coworker... the first is the most basic: `respond_to--message`. This action is the building block of coworker protocol... it's the action that any coworker that can reply to a chat message can respond to.

```rbel code=respond-to-message-action pending
(set text-adventuring/respond-to-message-action
  '((name respond_to--message)
    (input
      ((source_message_ref (ref message) required)))
    (output
      ((reply_message_ref (ref message) required)))))
```

## Roles

## Coworkers

All coworkers are treated equally, and only vary in their integrations with adapters.

### Graph owner (@you)

You get to play. Pick your character and scenario.

```rbel code=you-coworker pending
(set text-adventuring/@you/coworker
  '((ref ~@/coworkers/you)
    (name "@you")))
```

### Team members

Our coworker @gm runs the game. A person will back the @gm first, followed by a software script, and then AI through OpenAI's Codex app server.

Our coworker Rolly is our dice roller who can roll various dice to fulfill needs. For this scenario, we're going to have a seed that we can rely on to produce deterministic dice rolls. They will be a software script

## Adapters

```rbel code=rbel-session-adapter pending
(set text-adventuring/rbel-session-adapter
  '((ref ~@/adapters/rbel-session)
    (name "RBel session")
    (binding rbel-session)))
```

## Integrations

```rbel code=you-rbel-session-integration pending
(set text-adventuring/@you/rbel-session-integration
  '((ref ~@/integrations/you-rbel-session)
    (coworker_ref ~@/coworkers/you)
    (adapter_ref ~@/adapters/rbel-session)))
```

## Pack assembly

```rbel code=text-adventuring-pack pending
(set text-adventuring/pack
  (list
    (list 'ref '~@/packs/text-adventuring)
    (list 'name "Text Adventuring")
    (list 'actions (list text-adventuring/respond-to-message-action))
    (list 'coworkers (list text-adventuring/@you/coworker))
    (list 'adapters (list text-adventuring/rbel-session-adapter))
    (list 'integrations (list text-adventuring/@you/rbel-session-integration))))
```

## What's next

Look at [runtime-demo.rbel.md](./runtime-demo.rbel.md) for how a runtime works with a host, and how it takes the pack definition and makes it real.
