# An executable rbel document

[coworker.rbel](coworker.rbel) is a program you can build directly. Its first
function returns a review prompt. A later function, `document`, calls the
`section` and `paragraph` constructors to build an ordered list of blocks.
`(find-section (document) 'instructions)` retrieves the section by name.
Rendering it includes the literal first paragraph and the text returned by
`(review-guidance)` for the second paragraph.

From this directory, run the native compiler and give the filter an input chunk.

```sh
../../target/rbel-command/bin/rbel build coworker.rbel -o /tmp/review-coworker
echo review | /tmp/review-coworker
```

## Reading and checking the Markdown edition

[The Markdown edition](coworker.rbel.md) puts the paragraphs under a heading
marked `{#rbel prose=instructions}`. Literal paragraphs appear as prose.
A fence labeled `bel paragraph` holds the source of a computed paragraph.

````markdown
```bel paragraph
(paragraph (review-guidance))
```
````

Transpiling copies the expression. Calling `(document)` evaluates it.
The `(code-block)` value places the program's code in the
Markdown edition. An example constructor takes a name, a quoted expression,
and an expected value represented as data. The checker evaluates the
expression and compares the result with the value after `=>`.

```sh
python3 document.py transpile coworker.rbel
python3 document.py transpile coworker.rbel.md
python3 document.py check coworker.rbel
python3 document.py check coworker.rbel.md
```

The transpiler writes the other format to stdout. It uses a blank line
between blocks by default and records unusual spacing or fence spelling
where needed. For chapters with multiple code fences, a comment
after each code group identifies its boundary. Plain raw programs without
a document outline get a single code fence.

The experiment's `check` command gives the existing native checker a
literate source with the document value and its examples. Use `prepare`
to inspect that source. The generated raw file imports the constructors from `references.rbel`.
Keep converted files beside the originals so relative imports resolve. The frontend operates on the entry file.

Run `python3 test_document.py` to check both formats, exercise the native
raw executable, and round trip the module example.
