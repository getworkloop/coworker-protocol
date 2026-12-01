# Text Adventuring

Packs are how you create graphs of Coworker Protocol resources. Each pack can be made up of a variety of resources, including other packs. We intend for this to be a simplistic introduction to packs that should be simple to follow for anyone, especially anyone who's never used Coworker Protocol (CWP) before.

## Prelude

This pack is a Dungeons and Dragons style adventure with you, a game master, and a software coworker dedicated to dice rolling. The goal is for this to be the simplest pack we can describe and use. You will play as the coworker named "You" and your actions will drive the story forward. The Game Master (GM) will use dice rolls to decide the outcome of your actions, and tell you the setting and implications of your actions. We'll start with a person backing the GM, then introduce software, and finally AI. Each uses the same GM identity and action contract; its integration selects how the work is carried out.

The first thing we do is load the CWP definitions. This makes it so we can define the various resources used by the pack.

```rbel code pending
(load "../cwp.rbel.md")
```

## Actions

## Roles

## Coworkers

All coworkers are treated equally, and only vary in their integrations with adapters.

### Graph owner (You)

You get to play. Pick your character and scenario.

### Team members

Our Game Master (GM) runs the game. A person will back the GM first, followed by a software script, and then AI through OpenAI's Codex app server.

Our Roller is our dice roller who can roll various dice to fulfill needs. For this scenario, we're going to have a seed that we can rely on to produce deterministic dice rolls. They will be a software script

## Adapters

## Integrations

## Pack assembly

## What's next

Look at [instance.rbel.md](./instance.rbel.md) for how to create and run a graph instance from this pack.
