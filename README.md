# Coworker Protocol

> By Randall Bennett, originally published 2026-12-14

AI agents are now good enough to do most computer tasks that a person can do, so it's time to organize them to work in a way where we can all trust, verify, and improve together.

Coworker Protocol is designed to make it so all coworkers, AI, people, or software, have a single source of truth about how something works. The aim of that source of truth is strategic precision, tactical ambiguity. To achieve this, we've created a programming language, framework, and runtime for building, aligning, and autonomously improving AI organizations.

Most of this repo has materialized over the last few weeks, but it's been a project we've been building for about three years. When we've built agents in the past, a few things keep happening:

1. Agents work really well 80-95% of the time, and then catastrophically fail 5%.
2. When we update prompts, other parts of the agent stop working.
3. We don't build any sort of evaluation because it's really hard.
4. We don't look at the code the agents write because it's sufficiently complex that we just merge yolo.

All of these issues stem from a single issue: Communication. AI has been notoriously terrible at writing, and we'd argue as a result, terrible at thinking. PG put us onto the idea that [thinking is writing](https://paulgraham.com/writes.html), and since AI can't write effectively, it can't really think effectively.

Until now.

Astra 6.3 and the latest Google series (Neon) have shown a marked improvement in writing, and we think this means their reasoning seems to have improved largely as well. That means the next step is truly ensuring that our coworkers are well aligned with us, and that we're all pushing toward the same destination.

We've created three elements that work together.

1. A programming language called RBel (pronounced "Rebel")
2. A framework for defining how work gets done. (CWP)
3. A runtime for executing that framework. (CWR)

We call all three of them Coworker Protocol, but when we talk about CWP, we usually mean the framework definition. We'll explain a bit about each.

## RBel is a programming language designed for strategic precision and tactical ambiguity

As I've been working with AI, I've found myself continuously frustrated that the process tends to be: Write something in English, translate it to code, ship the code. The problem with programming languages is that they collapse domains into things a computer can execute... and that means the computer defines how we write programming languages more than the ideas do.

Lisp, originally created in 1960(!), is not like other programming languages. Lisp doesn't actually define how you make it interact with a computer. The original version didn't even have numbers! Paul Graham's Bel, a Lisp dialect, is what we base our implementation on. We only have four data types: nil, character, symbol, and pair.

Lisp (and Bel) has no syntax other than parentheses, spaces, and a few "special forms" that help you conveniently use the language. As such, it doesn't look like any other programming language you've ever seen. There are no curly braces ({}), no brackets ([]), and all punctuation is valid syntax and variable names. We also share a global namespace for exports which means anyone using the language can redefine anything they like, including things like > or <.

When PG created Bel, he did two really interesting things, one on purpose, one on accident. First, he intentionally avoided creating an interpreter. He instead focused on how far he could go defining a language purely without thinking about a computer, even if it was slow. Second, and we think accidentally, he wrote a guide to the language at the same time, which was extremely easy to read and understand... that meant the language was written in both English and itself.

RBel, short for Readable Bel, pronounced "Rebel", takes one part Bel, adds in one part literate programming, and a dash of Ruby / modern programming idioms, and you get something that looks like this document. It's designed so in a single document you can explain what you mean (strategic precision) and leave the implementation details up to the coworker doing the actual job (tactical ambiguity).

Once you understand how the syntax feels, it's super easy to read. I promise. Also, the point of this is that you should be skimming it anyway and mostly reading the prose.

RBel uses a standard *.rbel.md filename, and has four kinds of blocks:

1. Prose (what you're reading now)
2. Strings (prose that needs to be interpreted at runtime)
3. Code (actual executable instructions and definitions)
4. Examples (illustrations of any of the above that only run at special times)

We define those blocks in Markdown fences, with optional directives accompanying them.

```RBel prose
This is actually a prose block, but it's unlikely you would ever use it practically.
```

### String block

String blocks, combined with binding, make it so you can use strings throughout a program. Most of the time, we expect string blocks to be used for things like LLM prompts or user displayable content.

```RBel string bind=bound-string-example
Be a helpful assistant.
```

### Code blocks

These are what you'd normally think of as code. Here's how to define a function called "square".

```RBel code
(def square (x) (* x x))
```

All code is written as `(function-to-execute and a space separated list of arguments or other things you want to use)`.

### Example blocks

In the above square example, you might want to illustrate how it works.

```RBel example
(square 3)
=> 9
```

The `=>` (fat arrow) shows what the output of the prior expression is.

## Coworker Protocol Framework (CWP)

We refer to the framework of data structures, algorithms, and (one day!) networking used to communicate between coworkers as CWP. CWP is defined in RBel, and lets you define a graph structure of people, AI, and software, custom data types that you can use, (one day!) views and graphical interfaces that users can use, and the trust and learning mechanics to have the graph be something aligned with your objectives.

Let's start with an example: A company.

[Editorial note, I'll let my LLM coworker take it from here.]

The founders let support issue refunds up to $100. Anything more requires a founder's approval. How does support decide whether a customer deserves a refund?

When a startup has two founders, the person answering that question may also be the person who wrote the billing code. By the time the founders hire someone to handle support, they've made that decision hundreds of times.

They could write down every reason they've ever issued a refund. The next customer will probably come up with a new one.

What the founders know, and the new hire needs to know, is why they issued those refunds. In this company, the founders decided early on that customers shouldn't pay for a service they couldn't use.

A customer paid $125 for a month of service. A bug locked them out for the entire month. The support coworker can investigate what happened, recommend a full refund, and ask a founder to approve it. The founders never had to anticipate that particular bug.

That's what we mean by strategic precision and tactical ambiguity. We want to give an AI coworker the same room to exercise judgment. We also want the same $100 limit to apply.

The founder is a person, support is an AI agent, and billing is software. In [Coworker Protocol](areas/cwp/cwp.rbel.md), all three are **coworkers**. The work each offers is an **action**.

A change to the agent's prompt might improve how it handles complaints. Should it also be able to change how much money the agent can spend?

Billing offers two ways to issue a refund. Each has a [contract](company.rbel.md#contracts) that specifies the permission it requires, which requests it accepts and what it promises in return.

```lisp
(set routine-contract
  (cwp/define--action-contract 'routine routine? receipt?))
(set approved-contract
  (cwp/define--action-contract 'approved refund? receipt?))
```

Support can try to use the first action for $125, but billing checks the [$100 limit](#whats-with-all-the-parentheses). The second action accepts the amount and requires a different permission.

A **pack** brings the coworkers and their actions together. The [company pack](company.rbel.md#putting-the-pack-together) lists the permissions, or capabilities, that the company can grant.

```lisp
(set company
  (cwp/define--pack
    (record/create 'ref 'company 'parameters nil 'resources nil
      'capabilities capabilities
      'coworkers (list founder support billing))))
```

## Coworker Runtime (CWR)

What happens if the agent tries to issue the $125 refund before the founder approves it?

[The company example](company.rbel.md#granting-permissions) gives support permission to issue routine refunds. We call that permission a **grant**. For a larger refund, the founder can give support a one-time grant for a specific payment and amount.

```lisp
(set permission (cwr/issue--grant founder-session 'approve task))
```

The founder grants support permission to complete one `task`, refunding $125 on payment 42. [Coworker Runtime](areas/cwr/runtime.rbel.md) checks the grant before billing gets the job. A request for $150 or a different payment fails even if the agent presents the same grant.

### Running the company

[Building a Coworker Protocol pack](company.rbel.md) is an executable walkthrough. It scripts the founder's and agent's decisions and records refunds in memory. [Run the company in a browser](https://coworkerprotocol.org/company/) to inspect the ledger and try the approval rule. With RBel installed, run `rbel company.rbel.md` from the directory containing the file. To build RBel from source, use Git and Nix with flakes enabled. The first build can take a few minutes. No model account or payment credentials are required.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=no-pgo nix develop -c ./coworkers/bin/rbel company.rbel.md
```

The ledger shows two refunds, newest first.

```text
(((payment 42) (amount 125)) ((payment 41) (amount 100)))
```

Support issued the $100 refund on its own. The $125 refund appears once, even though support [retried the request](company.rbel.md#what-if-the-reply-gets-lost). The [interactive examples](company.rbel.md#running-the-example) show which requests the runtime refused and why.

## Autonomous AI organizations

Now ten customers have asked for refunds because of the same bug. How many more paid for a month of service they couldn't use?

We'd expect a good support coworker to bring the cases to engineering and help find everyone affected. That's a consequence of the founders' decision about what customers should pay for. It applies just as much to the people who never asked for a refund.

In the [company walkthrough](company.rbel.md#feedback-and-improvement), the founder grades the reason support gave for the refund. How would we know whether a change to the agent's instructions helped? We could give both versions the same ten requests. Both might get every refund right. Only one might think to ask engineering who else got locked out.

Today we can give two versions of a coworker the same problem and [grade their decisions without knowing which version made them](areas/cwr/scenarios/office/blind.rbel.md). We still design and run those experiments. We'd like coworkers to notice patterns in their own work, propose changes, and test those changes against earlier cases before adopting them.

## Running The Office

[The Office](areas/cwr/scenarios/office/README.md) explores the same ideas with calendars. A meeting time disappears while approval is pending. [What can the scheduler do on its own?](areas/cwr/scenarios/office/changes.rbel.md)

Run the delegation example with simulated calendars.

```sh
git clone https://github.com/getworkloop/coworker-protocol.git
cd coworker-protocol
RBEL_BUILD_MODE=no-pgo nix develop -c ./coworkers/bin/rbel areas/cwr/scenarios/office/delegation.rbel.md
```

## Regenerate committed files

After editing [repository configuration](config/README.md) or the
[CWR chat host manifest](areas/cwr/infrastructure/README.md), run
`bin/codegen` from the repository root with Python 3 and `rbel` on your
`PATH`. Review the diff and commit the generated files with their sources.

Run `bin/codegen --check` to catch stale or missing files without writing.
`bin/codegen --paths` lists the registered sources and outputs, one path
per line, so you can see which changes need a check.

## FAQ

### What's with all the parentheses?

Even for experienced programmers, all those parentheses can make Lisp look intimidating at first.

One reason we chose Lisp is that we can give the ideas we use to run a company their own syntax. The parentheses group code into lists, and Lisp programs can read and write those lists. For example, we can teach Lisp what an approval rule means, then use it to express a customer support policy. Refunds over $100 need a manager’s approval.

In JavaScript, we could write the rule as a function.

```js
function refundNeedsApproval(amount) {
  return amount > 100
}

refundNeedsApproval(125)
```

Or we could make it a method on the refund itself.

```js
class Refund {
  constructor(amount) { this.amount = amount }
  needsApproval() { return this.amount > 100 }
}

const refund = new Refund(125)
refund.needsApproval()
```

In [RBel](areas/rbel/rbel.rbel.md), we can give the company a way to define approval rules.

```lisp
(define-approval-rule refund-needs-approval? 100)
(refund-needs-approval? 125)
```

All three agree that the $125 refund needs approval. Where does `define-approval-rule` come from? We wrote it for this example.

In Lisp, the parentheses group things into lists. The first list above describes a rule. The second calls a function. A Lisp macro can take the first list apart and build the function the second one calls.

```lisp
(mac define-approval-rule (name limit)
  `(def ,name (amount) (> amount ,limit)))
```

This macro goes before the refund rule. The backtick marks a template, and the commas mark where the rule's name and limit go. With those filled in, the refund rule expands to the same function we started with, written in RBel.

```lisp
(def refund-needs-approval? (amount) (> amount 100))
```

A refund of exactly $100 can go through without a manager’s approval. The `>` in the macro settles that question for every rule we define with it. If the company raises the limit to $150, only the number in the refund rule changes.

That's what drew us to Lisp. We can decide what an approval rule looks like, give it meaning in the same language, and use it alongside the words that explain why the company adopted it.

We originally built Coworker Protocol in Rust. We kept repeating ourselves in the configuration, the code, and the commentary. We built RBel so we could express all three in a single document.
