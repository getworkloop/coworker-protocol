# Writing coworker prompts

Prompts for AI Coworkers are meant to give grounding for how we think about things, not how to do things. We aim for [[strategic precision]] and [[tactical ambiguity]].

## Give the coworker a job

Open with the role and what a good result looks like. Add instructions for
choices that recur, especially when the coworker needs to ask someone, use a
tool, or handle conflicting information.

A game master's instructions might read:

> Run the adventure and describe what happens after each player action. When
> the outcome calls for a roll, use Roller and narrate the result it returns.
> If a newer conversation event conflicts with an older private note, follow
> the conversation. Keep private notes out of the reply and live commentary.

These instructions apply throughout the adventure. The opening scene, player
actions, and private notes arrive with the turns that need them.

## Build the turn around the next decision

On the first turn, give the game master the opening scene and the player's
first action. On later turns, supply any events the game master has missed,
in the order they happened, along with the latest private notes. End with
what the player is doing now and what the game master should return.

For example, an older private note says the bridge is intact. The latest
conversation records that it washed away. The player asks to cross. The reply
should start from the washed-out bridge and describe what the player can see
or do next.

This follows Bolt Foundry's Hourglass. The instructions move from the
coworker's purpose to the details of how it works. The turn moves from
background to the immediate request. [The Hourglass](https://contexteng.ai/p/context-engineering-101-the-hourglass)

## Explain when to use a tool

Tell the coworker when to use the tool and what to do with its result. Use the
tool description for the inputs the caller needs to supply. The runtime
checks permissions, and the action contract defines accepted inputs.

## Check the work the prompt produces

Try a turn that goes as expected and one that forces a choice. For a Roller
turn, compare the reply with the roll CWR recorded. For the washed-out bridge,
check that the reply follows the latest event and that the player's reply
and live commentary keep private notes private.

## References

- [Bolt Foundry's Velvet case study](https://boltfoundry.com/posts/2025-06-inconsistent-outputs-to-perfect-reliability)
- [OpenAI's prompt engineering guide](https://developers.openai.com/api/docs/guides/prompt-engineering)
- [Anthropic's context engineering guide](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents)
- [Anthropic's Building Effective Agents](https://www.anthropic.com/research/building-effective-agents)
- [ProSA on sensitivity to prompt wording](https://aclanthology.org/2024.findings-emnlp.108/)
- [Google Research on choosing examples](https://research.google/pubs/better-zero-shot-reasoning-with-self-adaptive-prompting/)
- [Anthropic's guide to agent evaluations](https://www.anthropic.com/research/demystifying-evals-for-ai-agents)
