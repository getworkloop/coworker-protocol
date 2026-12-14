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

One of the things we wanted to be able to write in RBel was an organization.

If I ask you to find a time for me to meet with Dan and Alice, I don't particularly care if you look at Dan's calendar first, or Alice's, or if you just ask them when they're free. In fact, if I have to explain to you how to go about finding a time, I've done a good portion of the work I was hoping you'd do for me.

I do care quite a bit about whether or not you can put something on my calendar.

The interesting thing about this is that I could be asking a person, an AI, or a piece of software to do exactly the same job. And whoever I ask is probably going to have to ask somebody else for help.

[The Office](areas/cwr/scenarios/office/README.md) is a little organization we wrote in RBel to play around with this idea. In The Office, I ask my assistant, Chief, to find a time. Chief can ask Scheduler to do the work, and Scheduler can ask Dan's and Alice's calendars when they're free. Even the calendars are coworkers.

[Coworker Protocol](areas/cwp/cwp.rbel.md) is the framework we use to describe how all of those coworkers work together. One of the things we can express pretty precisely is how much of my authority travels along with a request. For instance, I can give Chief permission to book meetings on my behalf, and Chief can [give Scheduler permission to book one specific meeting](areas/cwr/scenarios/office/delegation.rbel.md). We call that a grant.

## Coworker Runtime (CWR)

We can actually run that organization.

In [one of the examples](areas/cwr/scenarios/office/changes.rbel.md), Chief asks me if I want to book Tuesday at 10. By the time I get around to saying "Have Scheduler book it," Alice has already booked something else.

Scheduler checks both calendars again and figures out that Friday at 3 works. As far as I'm concerned, that's exactly the kind of thing I'd like Scheduler to figure out on its own. The grant Chief gave Scheduler was for Tuesday at 10, though, so Chief comes back to me and asks about Friday. I say "Book it" and Chief books it directly.

[Coworker Runtime](areas/cwr/runtime.rbel.md) is the software that runs the organization. It checks the grants when a coworker tries to do something and keeps track of who asked whom to do what. So if I end up with a meeting on my calendar on Friday and wonder how it got there, I can follow it all the way back to my own "Book it."

## Autonomous AI organizations

One of the more frustrating things about working on prompts is that it's generally pretty easy to fix the last thing the agent got wrong. It's really hard to remember all the things you fixed six months ago that you just broke in the process.

Let's say we're tired of walking halfway across the building for meetings, so we tell Chief to pick the closest conference room. This works great until the next time we need a whiteboard.

In [this experiment](areas/cwr/scenarios/office/experiments.rbel.md) we take a single recommendation Chief made and grade it twice. Chief gets a -1 for how far people have to walk and a +3 for picking a room with a whiteboard. We didn't even have to run Chief a second time to do that.

What's interesting to us is that as we go about doing our work, we're accumulating a bunch of examples of what we mean by doing a good job. Now when we change Chief's instructions we can go back and try both versions on the same problems. We can even [grade the results without knowing which version produced them](areas/cwr/scenarios/office/blind.rbel.md).

We're still setting up these experiments ourselves. Ultimately we'd like to be able to tell Chief "I'm tired of walking halfway across the building for meetings" and have Chief figure out what to change, try it, and come back to us with the handful of meetings where we'd have lost the whiteboard.

## Try it yourself

If you're curious what we mean by literate programming, open [What if the opening disappears?](areas/cwr/scenarios/office/changes.rbel.md) and look for `(change--calendars)`. That's where Alice takes the other meeting.

The whole Markdown file is an RBel program. If you have Git and Nix installed with flakes enabled, you can run it locally. The first build can take a few minutes. We scripted the conversation and made up the calendars, so you don't need a model account and nobody gets an invitation.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/changes.rbel.md
```

Look for `chief-waits-for-fresh-approval` and `chief-books-friday-after-approval` in the output. The only thing I said between those two checks was "Book it."
