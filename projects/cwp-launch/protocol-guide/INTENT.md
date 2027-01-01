# Ask about Coworker Protocol on coworkerprotocol.org

## Purpose

Help technically curious visitors decide whether Coworker Protocol solves
a problem they have. A visitor might discover the GitHub repository
and follow a link to the site.
Give them a working coworker they can question, inspect, and adapt.

## Desired outcome

On the coworkerprotocol.org homepage, visitors see a question box and a
few suggested questions. They can type their own question or choose a
suggestion to start chatting with Guide, an AI coworker, without signing
in. Guide answers in plain language, follows the conversation, and links
to the public passage or example that supports its answer.

Guide itself is the GitHub quickstart. A “See how I’m built” link beside
the chat opens one runnable `.rbel.md` document on GitHub. Visitors can
follow a question from receipt to reply. RBel puts the explanation
alongside the executable definitions.
The CWP pack defines Guide’s role, intent, and authority. The document
shows how CWR runs the pack to answer the question.

Visitors can run that same document locally and change Guide’s behavior
by editing its intent without touching JavaScript.

> **Visitor** — What’s an intent?
>
> **Guide** — An intent tells a coworker what outcome you want and why it
> matters. It leaves room for them to decide how to get there.
>
> **Visitor** — How would that change what my support team does?
>
> **Guide** — Suppose an outage kept customers from joining a paid workshop.
> If the task is to refund one ticket, support can stop after that refund.
> If the intent is to make everyone affected whole, support has a reason to
> ask who else lost access, including people who never filed a ticket.
> [See the workshop example.](https://coworkerprotocol.org/framework)

## Context

This advances the [workspace intent](../../../INTENT.protected.rbel.md)
by helping visitors see how people, AI, and software can coordinate in
their own work and check the explanation for themselves.

## Constraints

- Run Guide on Coworker Protocol and use Google Gemini for model responses.
- Define Guide’s behavior and choice of public sources in RBel. Keep
  browser and Gemini communication in the host.
- Use a Node.js-compatible host. With Node.js installed, a checkout of the
  repository and a Gemini API key are enough to start Guide locally with
  one command. Cloudflare is an option for the public deployment.
- Launch the pack with Guide as its only coworker. Guide answers questions
  and takes no actions on a visitor’s behalf.
- At launch, give Gemini the [README](../../../README.md), the
  [framework overview](../../../site/framework.md), and key sections of the
  [RBel](../../../areas/rbel/rbel.rbel.md), [CWP](../../../areas/cwp/cwp.rbel.md),
  and [CWR](../../../areas/cwr/runtime.rbel.md) docs directly in context.
  Skip search and retrieval infrastructure for this release.
- Ground answers in those public sources. Distinguish working features
  from proposals. When the sources leave a question open, say what’s unknown.
- Keep conversations separate. Give Guide no access to private team
  material. Keep the docs available when chat is unavailable.
- Save public-site conversations privately for 30 days so the team can
  improve Guide and the docs, then delete them automatically. Show one
  quiet line beneath the chat box before the first message is sent.
  “Chats are stored for 30 days”

## Values

Give visitors room for extended conversations. Guard against automated
abuse and runaway spending while accommodating a surge of new visitors.

Start with the voice of a friendly, technically knowledgeable teammate.
Keep answers concise, welcome skepticism, and explain the reasoning and
tradeoffs behind design choices. Be candid about unfinished work and let
visitors decide whether the protocol fits their needs.

Use visitors’ questions to guide improvements. Defer a separate Docs
coworker for retrieval and delegation until after the first graders.

Use the simplest storage the host offers. Reviewing saved conversations
directly is enough for launch. Keep storage setup out of the local quickstart.

## Risk Tolerance

Try different explanations and follow-up questions using public examples.
Keep private conversations separate and protect the promised retention period.

## Escalation Conditions

The [workspace escalation conditions](../../../INTENT.protected.rbel.md#escalation-conditions)
apply to changes in access or shared guarantees.

## Measures

### Phase 1 — Launch Guide

Launch when the checks below pass.

- Watch a newcomer follow the link from the live chat to GitHub. Can they
  get a local reply in under five minutes? Ask them to point out where the
  pack defines Guide and where CWR runs it, then edit the intent and
  explain what changed when they repeat their question.
- Invite a first-time visitor to bring a real question and ask a follow-up.
  Can they explain the answer in their own words and find the supporting
  passage without help? Ask what remains unclear.
- Check answers against the linked passages. Include a question the public
  docs leave unanswered and verify that Guide acknowledges the gap.
- Ask Guide how it works and compare its answer with the runnable source.
- Verify that a test conversation is saved privately with a 30-day expiry
  and that abuse controls curb repeated automated requests while another
  visitor can continue chatting.

### Phase 2 — Add graders

Immediately after launch, add graders to the same public quickstart.
Visitors can run a sample question locally, inspect how the graders
evaluate Guide’s answer against its intent, and see why it earned each
grade. They can then edit Guide, run the same example again, and compare
the results. Use public examples so anyone can follow along without
access to private conversations.

## Activation

Use this intent for Guide’s launch and the first public grading examples.

## Revalidation

Recheck when a change to the public documents, host or model affects what Guide can answer or retain.

## Deactivation

This launch effort ends when visitors can run, inspect and grade the quickstart.

## Appendix

[Guide source](guide.rbel.md) · [Local setup](README.md)
