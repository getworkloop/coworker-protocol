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

[editorial note, i'll let my llm coworker take it from here.]

### What's with all the parentheses?

If you're used to writing `multiply(a, b)`, move the opening parenthesis one word to the left and drop the comma. That's how we call a function in [RBel](areas/rbel/rbel.rbel.md). The function that multiplies two numbers is called `*`.

```lisp
(* 2/3 2/3)
```

That gives us `4/9`. Once you've [loaded the protocol](areas/cwp/cwp.rbel.md), you can use the same syntax to define a coworker named `support`.

```lisp
(cwp/define--coworker '((ref support)))
```

The single quote tells RBel to treat the list that follows as data. So far all we've given this coworker is a name.

The part we like about Lisp is how little the language has to know about our particular problem. We got to decide what a coworker is, what makes a valid definition, and what happens when somebody gives a coworker two different names. We wrote those rules in RBel right alongside the explanation of why they exist.

We originally built Coworker Protocol in Rust. We kept repeating ourselves in three places, once in the configuration, once in the code, and once in the commentary. We built RBel so we could express all three in a single document.

## Coworker Protocol (CWP)

When two people start a company they do everything. By the time they hire somebody to take over customer support, they've probably answered hundreds of questions themselves. They've also spent months talking to each other about what they learned from those conversations.

The questions and answers are easy to hand off. A lot of what the founders learned is still in their heads.

Suppose the most common question is "How do we import our contacts?" The founders have been asking customers to send them a spreadsheet. One of them spends an hour cleaning it up and importing it, and the other calls the customer back.

It would be fairly easy to teach somebody else to do that. It would also be fairly easy to leave out the reason for the phone call. The founders want to be on the phone the first time a customer tries to use the product with their own data. That's when they find out what the customer expected it to do.

The new hire might figure out how to do the import in 30 seconds. Now everybody can spend the rest of the hour talking to customers.

People like figuring these things out. It's a big part of the reason to hire them. And yet when we give the same job to an AI agent, we tend to write down every step the founders took and leave out the reason for the call.

That's where strategic precision and tactical ambiguity come in. Be very specific about what we want to learn from customers. Give the coworker doing the work room to come up with a better way to learn it.

[Coworker Protocol](areas/cwp/cwp.rbel.md) lets us describe an organization in those terms. People, AI, and software can all be coworkers. Each can ask others for help, delegate some of their authority, and review the work that comes back.

## Coworker Runtime (CWR)

Suppose the support coworker asks a program to import a spreadsheet. Which customer's account can the program write to? Can it replace contacts that are already there?

Those are decisions we can make once and have software enforce every time. We call the permission to perform an action a **grant**. In this case we could give the importer permission to add contacts to one account. Replacing existing contacts would require a separate grant.

[Coworker Runtime](areas/cwr/runtime.rbel.md) checks the permission when a coworker asks another to act. It keeps the request, the grant used, and the result together so the team can trace a change in a customer's account back to the request that authorized it.

## Autonomous AI organizations

Suppose we automate the import and the phone calls stop.

If we grade the support coworker on how quickly contacts show up in the product, that's a great result. How would we know we'd lost the most useful conversation we have with a new customer?

This is one reason we're interested in letting coworkers grade each other's work. Support can tell us whether the import succeeded. The founders can tell us what they learned. A month from now, when somebody proposes a change to the way we handle imports, we can go back to those same cases and see which of those results we'd keep.

Today we can run two versions of a coworker on the same problem and [grade the decisions without knowing which version made them](areas/cwr/scenarios/office/blind.rbel.md). We still design and run the experiments. We'd like the coworkers doing the work to propose improvements, test them against past decisions, and use the results to decide which changes to keep.

## Try it yourself

[The Office](areas/cwr/scenarios/office/README.md) is a small organization written in RBel. Here's one decision its coworkers face. If Randall approves a meeting for Tuesday and that time disappears, how much can they figure out without asking him again?

In [the walkthrough](areas/cwr/scenarios/office/changes.rbel.md), Chief suggests Tuesday at 10. Look for `(change--calendars)`. While Randall is replying, Alice takes another meeting and Dan frees up Friday afternoon. Randall asks Chief to have Scheduler book Tuesday. Chief gives Scheduler a grant for that meeting.

Run the walkthrough from a fresh checkout with Git and Nix installed and flakes enabled. The first build can take a few minutes. The conversation is scripted and the calendars are simulated. You don't need a model account, and nobody gets an invitation.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/changes.rbel.md
```

Look for `chief-waits-for-fresh-approval` and `chief-books-friday-after-approval`. Scheduler checks both calendars again and finds Friday at 3 on its own. Its grant only covers Tuesday. Once Randall approves Friday, Chief books it directly.

Open the same Markdown file you just ran. The conversation, the code that changes the calendars, and the checks on who booked the meeting are all there.
