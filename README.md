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

Even for experienced programmers, all those parentheses can make Lisp look intimidating at first.

One reason we chose Lisp is that we can give the ideas we use to run a company their own syntax. The parentheses group code into lists, and Lisp programs can read and write those lists. For example, we can teach Lisp what an approval rule means, then write new rules by naming the expense and setting a limit.

In JavaScript, we could write the rule as a function.

```js
function travelNeedsApproval(amount) {
  return amount > 100
}

travelNeedsApproval(125)
```

Or we could make it a method on the expense itself.

```js
class TravelExpense {
  constructor(amount) { this.amount = amount }
  needsApproval() { return this.amount > 100 }
}

const ticket = new TravelExpense(125)
ticket.needsApproval()
```

In [RBel](areas/rbel/rbel.rbel.md), we can give the company a way to define approval rules.

```lisp
(define-approval-rule travel-needs-approval? 100)
(travel-needs-approval? 125)
```

All three agree that the $125 expense needs approval. Where does `define-approval-rule` come from? We wrote it for this example.

In Lisp, the parentheses group things into lists. The first list above describes a rule. The second calls a function. A Lisp macro can take the first list apart and build the function the second one calls.

```lisp
(mac define-approval-rule (name limit)
  `(def ,name (amount) (> amount ,limit)))
```

This macro goes before the travel rule. The backtick marks a template, and the commas mark where the rule's name and limit go. With those filled in, the travel rule expands to the same function we started with, written in RBel.

```lisp
(def travel-needs-approval? (amount) (> amount 100))
```

The distinction between “over $100” and “$100 or more” matters to the person submitting a $100 receipt. The `>` in the macro settles that question for every rule we define with it. If the company raises the travel limit to $150, only the travel rule changes.

That's what drew us to Lisp. We can decide what an approval rule looks like, give it meaning in the same language, and use it alongside the words that explain why the company adopted it.

We originally built Coworker Protocol in Rust. We kept repeating ourselves in the configuration, the code, and the commentary. We built RBel so we could express all three in a single document.

## Coworker Protocol (CWP)

The travel rule tells us when a trip needs approval. Who can approve it? What would make the trip worth taking?

We built Coworker Protocol to describe how we delegate work. Some decisions we can write down as rules. Others we leave to a coworker's judgment. What does that coworker need to know to make a good decision?

Two founders hire someone to take over customer support. For months, every time a customer wanted to import contacts, one founder cleaned up a spreadsheet and the other called the customer back.

The new hire writes an importer. An hour of work now takes 30 seconds. The calls stop.

The founders had a reason for calling. They wanted to see what customers did the first time they opened the product with their own data. That's how they found out what people expected the product to do.

If the founders had explained that up front, the new hire might have built the same importer and invited customers to try it over a screen share. The founders would have learned something about the import process, too.

That's what we mean by strategic precision and tactical ambiguity. The founders know what they want to learn. The person they hired gets to figure out how best to learn it.

We run into the same problem with AI agents. It's easy to give an agent every step of the import process and leave out the reason for the call. Even a perfect run can miss the point.

[Coworker Protocol](areas/cwp/cwp.rbel.md) gives people, AI, and software a common way to ask each other for work, delegate authority, and review the results. The support agent can decide how to help a customer. How much access should it have to the customer's account?

## Coworker Runtime (CWR)

The spreadsheet contains a dozen contacts already on file. We could put "Never overwrite an existing contact" in the agent's prompt. We could also limit the agent's permissions to adding contacts.

On a run where the agent skips the duplicates, both approaches look identical. The difference shows up the first time the agent tries to replace one.

The application can expose two actions, one to add contacts and one to replace them. The team gives the agent permission to add contacts to a particular account. We call that permission a **grant**.

[Coworker Runtime](areas/cwr/runtime.rbel.md) checks the grant before it passes a request to the importer. If the agent asks to replace contacts, the runtime denies the request. It records who asked, what they asked for, and the result.

There's a separate test for the importer. What happens when the add action gets an email address that's already on file? If the implementation silently overwrites the old record, the runtime has authorized an add and the application has performed a replacement. The importer has to keep its end of the agreement.

## Autonomous AI organizations

We can test the permission check by deliberately requesting a replacement. How do we test whether a new version of the agent does a better job of helping customers?

Consider two versions of the support agent. One emails a confirmation when the import finishes. The other invites the customer to share their screen for the first few minutes. Both import the same contacts in 30 seconds.

By the clock, they tie. From the screen share, the founders might learn that the first thing every customer does is look for a way to undo the import. How much is that worth?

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
