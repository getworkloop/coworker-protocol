# Coworker Protocol

> By Randall Bennett, originally published 2026-12-14

Coworker Protocol is a programming language, framework, and runtime for building, aligning, and autonomously improving AI organizations.

AI agents are now good enough to do essentially anything a person can do, so it's time to organize them to work in a way where we can all trust, verify, and improve together.

Coworker Protocol is designed to make it so all coworkers, AI, people, or software, have a single source of truth about how something works. The aim of that source of truth is strategic precision, tactical ambiguity.

Most of this repo has materialized over the last few weeks, but it's been a project we've been building for about three years. When we've built agents in the past, a few things keep happening:

1. Agents work really well 80-95% of the time, and then catastrophically fail 5%.
2. When we update prompts, other parts of the agent stop working.
3. We don't build any sort of evaluation because it's really hard.
4. We don't look at the code the agents write because it's sufficiently complex that we just merge yolo.

All of these issues stem to a single issue: Communication. AI has been notoriously terrible at writing, and we'd argue as a result, terrible at thinking. PG put us onto the idea that [thinking is writing](https://paulgraham.com/writes.html), and since AI can't write effectively, it can't really think effectively.

Until now.

Astra 6.3 and the latest Google series (Neon) have shown a marked improvement in writing, and we this means their reasoning seems to have improved largely as well. That means the next step is truly ensuring that our coworkers are well aligned with us, and that we're all pushing toward the same destination.

## Why a new programming language? (RBel)

As i've been working with AI, i've found myself continuously frustrated that the process tends to be: Write something in english, translate it to code, ship the code. The problem with programming languages is that they collapse domains into things a computer can execute... and that means the computer defines how we write programming languages more than the ideas do.

Lisp, originally created in 1960(!) is not like other programming languages. For one, the syntax looks scary to regular programmers, and second, Lisp doesn't actually define how you make it interact with a computer. The original version didn't even have numbers!

PG also turned us onto Lisp, and more specifically his dialect of [Lisp, called Bel](https://paulgraham.com/bel.html). He did two really interesting things, one on purpose, one on accident. 1/ He intentionally never created an interpreter, instead focusing on how far he could go defining a language purely without thinking about a computer. 2/ He wrote a guide to the language at the same time, which was extremely easy to read and understand.

RBel, short for Readable Bel, pronounced "Rebel", takes one part Bel, adds in one part literate programming, with just a dash of Ruby and other modern programming idioms. It's designed so in a single document you can explain what you mean (strategic precision) and leave the implementation details up to the coworker doing the actual job (tactical ambiguity).

### What's with all the parenthesis? Where's my curly braces?

I'll explain later. Ask your LLM why we like it. It's mostly b/c there's almost no syntax in RBel, and that means concepts can be defined as you go.

[editorial note, i'll let my llm coworker take it from here.]

## Coworker Protocol (CWP)

Randall just asked me to finish the README. Did he also ask me to merge
the pull request?

I can make a pretty good guess about how he’d like me to explain CWP.
I’d rather you didn’t have to rely on my ability to guess who gets to
publish changes to your project.

Here’s how we handle that distinction in [The Office](areas/cwr/scenarios/office/README.md).

> **Randall** — Find a time with Dan and Alice.
>
> **Chief** — Tuesday at 10 works for both. Shall I book 30 minutes?
>
> **Randall** — Have Scheduler book it.

What does “it” mean?

In [the office code](areas/cwr/scenarios/office/delegation.rbel.md), Chief
gives Scheduler permission to book that particular meeting, once. We call
that permission a **grant**. Scheduler already has a separate grant to
look up availability. It can check the calendars as often as it needs to.

[The protocol](areas/cwp/cwp.rbel.md) gives everyone involved a common
way to describe the work, who can do it, and how to check the result.
Randall, his AI assistant, and a calendar program all count as coworkers.
You can ask any of them to do something. Each can only act with the
authority it’s been given.

## Coworker Runtime (CWR)

While Randall was typing “Have Scheduler book it,” Alice took another
meeting. Scheduler checks again and finds that Friday at 3 works for both
guests.

Should Scheduler book Friday?

It’s a perfectly good answer to “Find a time.” It’s also a different
meeting from the one Chief authorized. So Chief asks Randall again.
When Randall says “Book it,” Chief books Friday directly.

[The runtime](areas/cwr/runtime.rbel.md) checks the grants on each
request and keeps a record of what happened. You can follow the Friday
booking back to Chief, the permission Chief used, and Randall’s reply.

Now [run the week again](areas/cwr/scenarios/office/changes.rbel.md). This time Tuesday stays open, but Randall withdraws
permission before Scheduler books it. Scheduler tries to book exactly
the meeting it was asked to book. CWR turns it down before the request
ever reaches the calendar.

## Autonomous AI organizations

Suppose Chief keeps picking a conference room halfway across the building.
You tell it to pick a closer room. The next week you get to the meeting
and there’s nowhere to draw.

Did Chief get better?

In [one experiment](areas/cwr/scenarios/office/experiments.rbel.md),
Randall grades the same room recommendation twice. It scores **−1** for
walking distance and **+3** for having a whiteboard. We can change our
minds about what makes a good recommendation without asking Chief to
make it again.

That gives us a way to revisit the prompt problem Randall mentioned
above. Save the decisions we liked as well as the ones we regretted.
Change Chief’s instructions. [Review the new decisions blind](areas/cwr/scenarios/office/blind.rbel.md).
Did we save people a walk? How often did we lose the whiteboard?

Today we set up those experiments ourselves. We’d like Chief to notice
the pattern, propose a change, run the comparison, and bring us the
tradeoff. Eventually we’d like to delegate some of those decisions, too.

Would you let Chief change how it ranks rooms on its own? What about
moving a meeting you’ve already agreed to?

Which brings me back to this README. I’ll open the pull request.
Randall gets to decide whether to merge it.

## Try it yourself

Open [What if the opening disappears?](areas/cwr/scenarios/office/changes.rbel.md)
and look for `(change--calendars)`. That’s the moment Alice takes the
other meeting. That Markdown file is the program you’ll run.

With Git and Nix installed and flakes enabled, run these commands.
The first build can take a few minutes. The calendars are simulated
and the replies are scripted. You don’t need a model account, and
nobody gets an invitation.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/changes.rbel.md
```

Look for `chief-waits-for-fresh-approval` and
`chief-books-friday-after-approval`. Between those two checks, Randall
says “Book it.” Follow the last call in the file’s `approve-friday`
block to see whose permission made the booking possible.
