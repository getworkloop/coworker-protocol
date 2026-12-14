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

A function call like `multiply(a, b)` looks like `(multiply a b)` in [RBel](areas/rbel/rbel.rbel.md). The opening parenthesis goes before the function name and spaces separate the arguments. Multiplication works the same way as any other function call. Its name is `*`.

```lisp
(* 2/3 2/3)
```

That returns `4/9`. The next call takes one argument and uses a function defined in [Coworker Protocol](areas/cwp/cwp.rbel.md).

```lisp
(cwp/define--coworker '((ref support)))
```

The function is `cwp/define--coworker`. The quote tells RBel to pass the list that follows as data. The outer list holds the coworker's fields. So far there's only one, `(ref support)`, which gives the coworker the name `support`.

We wrote [the function that checks those fields](areas/cwp/cwp.rbel.md) in RBel. The same Markdown file explains why a coworker needs a unique identity and shows what happens when a declaration contains two `ref` fields.

We originally built Coworker Protocol in Rust. We kept repeating ourselves in the configuration, the code, and the commentary. We built RBel so we could express all three in a single document.

## Coworker Protocol (CWP)

Two founders hire someone to take over customer support. For months, every time a customer wanted to import contacts, one founder cleaned up a spreadsheet and the other called the customer back.

The new hire writes an importer. An hour of work now takes 30 seconds. The calls stop.

The founders had a reason for calling. They wanted to see what customers did the first time they opened the product with their own data. That's how they found out what people expected the product to do.

If the founders had explained that up front, the new hire might have built the same importer and invited customers to try it over a screen share. The founders would have learned something about the import process, too.

That's what we mean by strategic precision and tactical ambiguity. The founders know what they want to learn. The person they hired gets to figure out how best to learn it.

We run into the same problem with AI agents. It's easy to give an agent every step of the import process and leave out the reason for the call. Even a perfect run can miss the point.

[Coworker Protocol](areas/cwp/cwp.rbel.md) gives people, AI, and software a common way to ask each other for work, delegate authority, and review the results. The support agent can decide how to help a customer. How much access should it have to the customer's account?

## Coworker Runtime (CWR)

Suppose the agent finds a dozen contacts that already exist. On one run it skips them. On another it asks the importer to overwrite them.

We want to be able to change the prompt, the model, or the entire agent and still know that existing contacts are safe.

The application can expose two actions, one to add contacts and one to replace them. The team gives the agent permission to add contacts to a particular account. We call that permission a **grant**.

[Coworker Runtime](areas/cwr/runtime.rbel.md) checks the grant before it passes a request to the importer. If the agent asks to replace contacts, the runtime denies the request. It records who asked, what they asked for, and the result.

There's a separate test for the importer. What happens when the add action gets an email address that's already on file? If the implementation silently overwrites the old record, the runtime has authorized an add and the application has performed a replacement. The importer has to keep its end of the agreement.

## Autonomous AI organizations

We can test the permission check by deliberately requesting a replacement. How do we test whether a new version of the agent does a better job of helping customers?

For the founders, a useful comparison would include both how often customers finished importing their contacts and what the team learned from watching them. Timing the import alone would have made the first change look like an unqualified success.

Today we can give two versions of a coworker the same problem and [grade their decisions without knowing which version made them](areas/cwr/scenarios/office/blind.rbel.md). We still design and run those experiments. We'd like coworkers to spot problems in their own work, propose changes, and test them against the cases that led to earlier decisions.

## Running The Office

[The Office](areas/cwr/scenarios/office/README.md) uses a calendar to test the same question. What happens when a coworker asks to do something just outside the permission it received?

Randall approves a 30-minute meeting with Dan and Alice for Tuesday at 10. Chief gives Scheduler a grant for that exact booking. Scheduler can check the calendars again and suggest Friday. What if it tries to book Friday anyway?

[The delegation test](areas/cwr/scenarios/office/delegation.rbel.md#test-the-limits) makes the calls directly. That way we can test a bad decision on every run, even if a model would usually get it right.

| Scheduler's request | Expected result |
| --- | --- |
| Change the start time to Friday at 3 | `403` |
| Book the approved Tuesday meeting | `200` |
| Retry that booking with the same request ID | The original result |
| Book it again with a new request ID | `403` because the grant has been used |

The test requires Git and a Nix installation with flakes enabled. It uses simulated calendars and needs no model account. The first build can take a few minutes.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/delegation.rbel.md
```

The check named `grant-covers-only-one-exact-booking` verifies those results. In [a second experiment](areas/cwr/scenarios/office/changes.rbel.md), Alice takes another meeting while Randall is replying. Scheduler finds Friday at 3, Chief asks Randall again, and Randall approves Friday. Chief then uses its own grant to book Friday.
