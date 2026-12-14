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

We originally wrote Coworker Protocol in Rust. Every time we changed how something worked, we ended up saying the same thing in three places... configuration, code, and commentary. Keeping all three in agreement was enough of a pain that we built RBel.

Some of the hardest things to write down are the things two people who've worked together for a long time take for granted.

Take a startup. Initially the two founders do pretty much everything. By the time they hire their first employee, they've spent hundreds of hours talking about the company. They've talked to the same customers, tried a bunch of things that didn't work, and changed their minds about what to build.

The new hire missed all of those conversations.

It's relatively easy for the founders to write down exactly how they've been doing the job. The problem is that every time something new comes up, the founders still have to figure out what to do. And figuring out what to do was probably the part of the job the new hire was most excited about.

We do this all the time with AI agents. We spend hours working out why something matters, then write a prompt that tells the agent which buttons to click.

Suppose a customer paid for a month of service and a bug kept them from using it. A founder might tell the person handling support to refund the customer. It's worth writing down the reason, too. We don't want to charge people for a service we couldn't deliver.

Now the person handling support has a pretty good idea what to do for the other customers who ran into the same bug, including the ones who haven't complained.

That's what we mean by strategic precision, tactical ambiguity.

[Coworker Protocol](areas/cwp/cwp.rbel.md) gives people, AI, and software a common way to describe the work they're responsible for, who they can ask for help, and what they're authorized to do on someone else's behalf.

## Coworker Runtime (CWR)

The founders might give everyone in support permission to issue refunds up to $100. We call that permission a **grant**.

A customer who paid $150 has just as good a reason to get their money back as one who paid $50. The support coworker can recommend both refunds. Someone with more authority has to approve the $150 one.

[Coworker Runtime](areas/cwr/runtime.rbel.md) checks grants before a coworker acts. In this example it would record who requested the refund, which grant they used, and what the billing software did. The same limit applies whether a person or an AI handles the request.

## Autonomous AI organizations

Suppose the bug affected 300 customers. How long should it take for the company to figure that out? Who's going to find the other 299?

An AI coworker could ask engineering which accounts the bug affected, compare that list with the refunds already issued, and suggest a change to the way the team handles the next report.

A change to a prompt can fix the last case and break three others. How would the coworker know?

The work itself gives us a place to start. Save the requests, the decisions, and the feedback people gave on those decisions. Try both versions of the prompt on the same requests. In the refund example, we'd want to know which customers the new version caught, who it missed, and whether it recommended refunding anybody twice.

Today we set up the experiments and [grade the decisions without knowing which version produced them](areas/cwr/scenarios/office/blind.rbel.md). The next step is for the coworker proposing a change to run the experiment and show the team where the change helped and where it made things worse.

## Try it yourself

In [The Office](areas/cwr/scenarios/office/README.md), Scheduler can find another time for a meeting on its own. Whether it can book that time depends on what Randall approved.

Randall asks Chief to have Scheduler book Tuesday at 10 with Dan and Alice. Open [the walkthrough](areas/cwr/scenarios/office/changes.rbel.md) and look for `(change--calendars)`. That's where Alice takes another meeting. Scheduler checks both calendars again and finds an opening on Friday at 3.

Chief gave Scheduler a grant for Tuesday at 10. To see what happens when that time disappears, run the Markdown file itself.

You'll need Git and Nix with flakes enabled. The first build can take a few minutes. The example uses simulated calendars and scripted replies, so you don't need a model account and nobody gets an invitation.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/changes.rbel.md
```

Look for `chief-waits-for-fresh-approval` and `chief-books-friday-after-approval` in the output. Between those two checks, Randall approves Friday. Chief then books the meeting using its own grant.
