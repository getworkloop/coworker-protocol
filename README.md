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

I guess I'm explaining this backwards. We originally wrote Coworker Protocol in Rust. The reason we ended up building RBel was that every time we wanted to change how something worked, we found ourselves saying the same thing in 3 places... configuration, code, and commentary.

So what were we trying to describe in the first place?

When you start a company, you and your cofounder do pretty much everything. Eventually there's more work than the two of you can do, so you hire somebody.

One of the weird things about hiring your first employee is that up until that point, you were doing their job. You have all sorts of opinions about how to do it. In fact, you could probably sit down and write out step by step exactly how you'd like them to do it.

There are a couple problems with this. 1/ You're still doing a pretty good chunk of their job. 2/ People generally hate being told what to do, and love being creative. You've managed to keep the fun part of their job for yourself.

You and your cofounder have spent the last 6 months talking about why you were building the company, who you were building it for, what you'd tried, what worked, what didn't work, etc. How much of that did you write down for the person you just hired?

That's what we mean by strategic precision, tactical ambiguity.

What's funny is that when we sit down to write a prompt for an AI agent, we tend to go straight to the part where we tell it exactly how to do its job.

[Coworker Protocol](areas/cwp/cwp.rbel.md) is our attempt to write down how an organization works in a way that's useful to everybody who works there. What are we trying to accomplish? What part of that am I responsible for? Who can I ask for help? What can I decide on my own?

We'd like a person, an AI, and a piece of software to be able to work together off the same answers.

## Coworker Runtime (CWR)

One of the nice side effects of writing all of this down in a programming language is that you can run it.

Let's say I hire somebody to take care of our customers. I can explain at great length why I think we should give a particular customer their money back. At some point somebody actually has to be able to issue a refund.

I might be perfectly happy letting our new hire issue refunds up to $100 on their own. If they ask a piece of software to issue the refund, I'd like the software to know about the $100 limit too. And if we change it to $200, I'd really like to only have to change it in one place.

[Coworker Runtime](areas/cwr/runtime.rbel.md) runs the code that describes who can do what. We call the permission to do something a grant. When one coworker asks another to do something, the runtime checks their grants and keeps a record of the request and the result.

## Autonomous AI organizations

Now let's say the first 10 people who ask for a refund all ran into the same bug.

How many refunds would you expect to issue before somebody went over and talked to the engineers?

It probably wouldn't have occurred to me to put "talk to the engineers" in the instructions for issuing a refund. It also wouldn't have occurred to me that I'd have to.

This is the part of building an AI organization I'm most interested in. How do we get better at doing our jobs as a result of doing our jobs?

Remember the problem we had earlier where we'd change a prompt and break something else? If we've kept the original requests, what our coworkers did, and what we thought of the results, we've got the beginnings of an evaluation. We can try the change on the same requests and [compare the results without knowing which version produced them](areas/cwr/scenarios/office/blind.rbel.md).

Today we're setting up those experiments ourselves. Eventually we'd like our AI coworkers to be able to figure out what's going wrong, propose a change, and run the experiment themselves.

## Try it yourself

We built a little organization called [The Office](areas/cwr/scenarios/office/README.md). In [this example](areas/cwr/scenarios/office/changes.rbel.md) I ask my assistant, Chief, to find a time to meet with Dan and Alice. Tuesday at 10 works, so I ask Chief to have Scheduler book it.

Look for `(change--calendars)` in the file. That's where Alice takes another meeting. Scheduler figures out on its own that Friday at 3 works for both of them. The grant Chief gave Scheduler was good for Tuesday at 10. Can Scheduler book Friday?

The whole Markdown file is an RBel program. If you have Git and Nix installed with flakes enabled, you can run it locally. The first build can take a few minutes. We scripted the conversation and made up the calendars, so you don't need a model account and nobody gets an invitation.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/changes.rbel.md
```

Look for `chief-waits-for-fresh-approval` and `chief-books-friday-after-approval` in the output. Scheduler was free to find another time. Chief came back to me for permission to book it.

The explanation, the code that changes Alice's calendar, and the checks you just ran are all in the same Markdown file.
