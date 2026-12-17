# Explore RBel

RBel (short for *Readable Bel*, pronounced “rebel”) is a programming language built for people, AI agents, and software to work together. It combines Paul Graham’s Bel, a dialect of Lisp, with literate programming.

This page is an RBel program. The file you’re reading defines a function, tests it, and explains how it works. Open **Page tools → Source** to see the Markdown the interpreter reads.

## Why is 42 a pair?

Bel starts with four basic types.

- A **symbol** is a name, like `square`. The symbol `nil` also represents false and the empty list.
- A **character** is a single character, written with a backslash, like `\a`.
- A **pair** holds two values, like `(a . b)`. Chain pairs together and end with `nil` to make a list.
- A **stream** lets a program read or write data.

Where are the strings and numbers? A string is a list of characters. Bel represents numbers with tagged lists that describe their value. That’s why asking about the underlying type of a number gives you a different answer from asking whether it’s an integer.

```rbel example=types
(type 42)
=> pair

(integer? 42)
=> t

(type nil)
=> symbol
```

Here `t` means true. You can do arithmetic directly, including with exact fractions.

```rbel example=fractions
(+ 1/3 1/6)
=> 1/2
```

## Do I need to learn Lisp?

You can start with one convention. Put the function first, then its arguments. Where Python uses `square(2 + 3)`, RBel uses `(square (+ 2 3))`.

Here’s the definition this page loads.

```rbel code=square
(namespace tour)
(define-function square (x) (* x x))
(export square)
```

The first line selects the `tour` namespace and the last makes `tour/square` available in the page’s interactive session. In the middle, `def` names the function, `(x)` lists its parameters, and `(* x x)` multiplies the input by itself. RBel evaluates the inner call first, so the next example passes 5 to `square`.

```rbel example=square-test
(tour/square (+ 2 3))
=> 25
```

Now add a single quote. The same expression becomes data you can inspect.

```rbel example=quote
'(+ 2 3)
=> (+ 2 3)
```

That’s a useful property of Lisp. The call itself is a list, so a program can build and transform code with the same tools it uses to work with lists.

## Why build a language around Markdown?

Imagine changing how a function works. Its tests pass, but the example in the guide still shows the old result. How would you catch that?

In RBel, the example in the guide **is the test**. Change the definition of `square` above to `(+ x x)` and the example will report 10 where the document promises 25.

Python’s `doctest` also checks examples in documentation. RBel takes literate programming a step further by using the Markdown document as the source file. In a `.rbel.md` file, each block has a job.

- **Prose** explains the design to readers.
- **String blocks** supply text the program can use, such as instructions for an AI agent.
- **Code blocks** run when the document loads.
- **Example blocks** run in example mode and check expected results after `=>`. Ordinary loads skip them.

We call the design goal **strategic precision, tactical ambiguity**. You can specify exactly what a function must deliver while leaving the person or agent implementing it free to choose how.

[Coworker Protocol](/framework/) is a framework written in RBel. It adds concepts like coworkers, permissions, and contracts. You can use RBel on its own, as this page does.

[Read the RBel language guide →](/rbel/)
