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

## Coworker Protocol (CWP)

(tbd)

## Coworker runtime (CWR)

(tbd)

## Autonomous AI organizations

## Try it yourself

coworkerprotocol.org

office example
