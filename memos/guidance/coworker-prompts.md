# Writing coworker prompts

These references cover standing instructions, context supplied with the work,
tool descriptions, and ways to check whether a prompt change helped.

## Bolt Foundry’s Hourglass

- Randall Bennett describes an inverted pyramid for standing instructions, then puts changing context in user turns that lead up to the requested output. [Context engineering 101 — The hourglass](https://contexteng.ai/p/context-engineering-101-the-hourglass)
- Dan Sisco describes how Velvet moved variables and output formatting into synthetic user turns to improve citation formatting. [Velvet case study](https://boltfoundry.com/posts/2025-06-inconsistent-outputs-to-perfect-reliability)

## Other references

- OpenAI covers roles, instructions, examples, and context. [Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
- Anthropic discusses choosing what context an agent needs and adding instructions or examples in response to observed failures. [Effective context engineering for AI agents](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents)
- Anthropic gives examples of improving how agents use tools by clarifying their interfaces. [Building effective AI agents](https://www.anthropic.com/research/building-effective-agents)
- The ProSA paper examines sensitivity to prompt wording and how examples can affect it. [ProSA](https://aclanthology.org/2024.findings-emnlp.108/)
- Google Research discusses how the choice of examples can affect performance. [Better Zero-Shot Reasoning with Self-Adaptive Prompting](https://research.google/pubs/better-zero-shot-reasoning-with-self-adaptive-prompting/)
- Anthropic explains how to evaluate both what an agent did and what happened in the environment. [Demystifying evals for AI agents](https://www.anthropic.com/research/demystifying-evals-for-ai-agents)
