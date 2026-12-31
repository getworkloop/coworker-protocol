# Bel reader

When someone types an example at the prompt, the REPL needs both
the expression to evaluate and the original text to save. The reader
uses the same rules for files and interactive input. It follows
[Bel’s reference reader](bel.rbel.md) and reads one form at a time.

A *cursor* is the part of the character list that remains to be read.
Each read returns a status, a value or diagnostic, and the next cursor.
The host can recover the text between the two cursors even when several
spellings would produce the same value.

## Unpack a reader result

`rbel/repl-let` evaluates a list expression once and names its fields in the
body. The reader and session both use it to unpack their state.

```rbel code runtime
; Build fresh binding syntax on each expansion from these fixed templates.
(set rbel/repl-bind-fields
  (let next-fields (bootstrap-template (fields) (cdr ,fields))
    (let bind-field
         (bootstrap-template (names fields body)
           (let ,(car names) (car ,fields)
             ,(rbel/repl-bind-fields (cdr names) (next-fields fields) body)))
      (fn (names fields body)
        (if names (bind-field names fields body) body)))))

(set rbel/repl-let
  (list 'lit 'mac
    (bootstrap-template (names value body)
      (let repl-fields ,value
        ,(rbel/repl-bind-fields names 'repl-fields body)))))
```

## Build text in reading order

The reader collects characters by adding each one to the front of a list.
Reverse that list once to recover the original order. A fold carries a
running result through a list. An iteration ends when its step returns
`done`.

```rbel code runtime
(def rbel/repl-reverse-onto (items tail)
  (rbel-branch items (rbel/repl-reverse-onto (cdr items) (join (car items) tail))
    tail))

(def repl-reverse (items)
  (rbel/repl-reverse-onto items nil))

(def repl-fold (function state items)
  (if items (repl-fold function (function state (car items)) (cdr items))
      state))

(def rbel/repl-iterate-result (step result)
  (let value (cadr result)
    (if (id (car result) 'done) value
        (rbel/repl-iterate-result step (step value)))))

(def rbel/repl-iterate (step state)
  (rbel/repl-iterate-result step (step state)))
```

The session uses these operations to assemble text from parts and compare
two spellings character by character.

```rbel code runtime
(def rbel/repl-prepend-text (reversed text)
  (rbel/repl-reverse-onto text reversed))

(def rbel/repl-flatten (parts)
  (repl-reverse (repl-fold rbel/repl-prepend-text nil parts)))

(def rbel/repl-same-text (left right)
  (if (id left right) t
      (and left right (id (car left) (car right)))
      (rbel/repl-same-text (cdr left) (cdr right))))
```

## Find the end of a word

As in `eatwhite` and `rdword`, a form begins after whitespace and comments.
A word continues until the next break character. The host recognizes
Unicode whitespace. Leave the delimiter for the next read.

```rbel code runtime
(def rbel/repl-space (c)
  (rbel/repl-host 'space c))

(def rbel/repl-skip-space (source)
  (rbel-branch (rbel/repl-space (car source))
    (rbel/repl-skip-space (cdr source))
    source))

; Classify a delimiter without walking a second list for each input character.
(def rbel/repl-break-character (c)
  (if (rbel/repl-space c) t
      (id c \() t
      (id c \)) t
      (id c \') t
      (id c \\) t
      (id c \") t
      (id c \;) t
      (id c \[) t
      (id c \]) t
      (id c \`) t
      (id c \,) t
      (id c \¦) t
      (id c \#) t
      nil))

(def rbel/repl-break (c)
  (if c (rbel/repl-break-character c) t))

(def rbel/repl-skip-while (predicate source)
  (if (and source (predicate (car source)))
      (rbel/repl-skip-while predicate (cdr source))
      source))

(def rbel/repl-comment-character (c)
  (no (id c \lf)))

(def rbel/repl-word-span (source reversed)
  (if (rbel/repl-break (car source))
      (join (repl-reverse reversed) (join source nil))
      (rbel/repl-word-span (cdr source) (join (car source) reversed))))

(def rbel/repl-named-character (word)
  (if (rbel/repl-same-text word "bel") \bel
      (rbel/repl-same-text word "tab") \tab
      (rbel/repl-same-text word "lf") \lf
      (rbel/repl-same-text word "cr") \cr
      (rbel/repl-same-text word "sp") \sp))
```

## Print a string on one line

The Bel reference printer calls `repl-fold`, `repl-reverse`, and
`repl-single-line-string` in the private runtime. These names match that source.

The printer needs a finite list of printable characters. A second cursor
moves half as fast to detect a cycle.

```rbel code runtime
(def rbel/repl-printable-text (remaining seen step)
  (if (no remaining) t
      (no (rbel/repl-host 'printable-head remaining))
      nil
      ; Advance the cycle detector at half the traversal speed.
      (let next (cdr remaining)
        (and (no (id next seen))
             (rbel/repl-printable-text next (if step (cdr seen) seen) (no step))))))

(def repl-single-line-string (value)
  (if (rbel/repl-printable-text value value nil) value))
```

## Match an example with its expected result

Keep the text from the original cursor up to the end of the example.
That preserves the spelling the author chose when the REPL saves it.

In `(id t t) => t`, the reader needs to distinguish the expression from
the expected result. Follow `repl-break-character` to see where a word
ends. Then `repl-expectation-marker` checks whether `=>` or `~=>` ends
at a word boundary. A longer word beginning with either marker remains
a Bel form.

```rbel code runtime
(def rbel/repl-consumed-text (start end reversed)
  (if (id start end) (repl-reverse reversed)
      (rbel/repl-consumed-text (cdr start) end (join (car start) reversed))))

; Return the comparison and the unread tail as a pair.
(def rbel/repl-expectation-marker (start)
  (let first (car start)
    (let marker (if (id first \~) (cdr start) start)
      (let arrow (cdr marker)
        (let end (cdr arrow)
          (if (and (id (car marker) \=)
                   (id (car arrow) \>)
                   (rbel/repl-break (car end)))
              (join (if (id first \~) 'different 'equal) end)))))))

(def rbel/repl-read-example (cursor budget form rest)
  (let marker (rbel/repl-expectation-marker (rbel/reader-skip rest))
    (if marker
        (rbel/repl-let (status value end) (rbel/reader-form (cdr marker) budget)
          (if (id status 'ok)
              (list 'ok (list (rbel/repl-consumed-text cursor end nil) form
                              (list (car marker) value)) end)
              (id status 'eof) (list 'incomplete "expected a Bel expression")
              (list status value)))
        (list 'ok (list (rbel/repl-consumed-text cursor rest nil) form nil) rest))))
```

## Read the rest of the section

Code sections collect forms alone. Example sections also retain each
form’s source and comparison, plus any trailing whitespace or comments.
Both stop at the first error.

```rbel code runtime
(def rbel/repl-read-forms (kind cursor budget forms)
  (rbel/repl-let (status value rest) (rbel/reader-form cursor budget)
    (if (id status 'eof)
        (list 'ok (list (repl-reverse forms) (if (id kind 'example) cursor)))
        (no (id status 'ok)) (list status value)
        (id kind 'example)
        (rbel/repl-let (status entry end) (rbel/repl-read-example cursor budget value rest)
          (if (id status 'ok) (rbel/repl-read-forms kind end budget (join entry forms))
              (list status entry)))
        (rbel/repl-read-forms kind rest budget (join value forms)))))

(def rbel/repl-read (kind source)
  (rbel/repl-read-forms kind source (rbel/repl-host 'reader-budget) nil))
```

The result includes the original text, the unevaluated form and the
comparison. If the input stops after the marker, the prompt waits for
the missing expression.

```rbel example=reader-expectations
(rbel/repl-read 'example "(id t t) => t")
=> (ok ((("(id t t) => t" (id t t) (equal t))) nil))

(rbel/repl-read 'example "(id t t) =>")
=> (incomplete "expected a Bel expression")
```

## Skip comments before reading the next form

A semicolon starts a comment through the end of the line. Skip any
following whitespace and comments before reading a word.

```rbel code runtime
(def rbel/reader-ok (value rest) (list 'ok value rest))
(def rbel/reader-error (status detail) (list status detail nil))

(def rbel/reader-skip-comment (source)
  (if (and source (no (id (car source) \lf)))
      (rbel/reader-skip-comment (cdr source))
      source))

(def rbel/reader-skip (source)
  (let rest (rbel/repl-skip-space source)
    (if (id (car rest) \;)
        (rbel/reader-skip (rbel/reader-skip-comment (cdr rest)))
        rest)))

(def rbel/reader-word (source)
  (rbel/repl-word-span source nil))
```

## Read delimited text and character literals

Like the reference reader's `rddelim`, the string reader treats the character
after a backslash literally. A trailing backslash and an open quote both
require more input. Character literals also accept the bootstrap's named
characters.

```rbel code runtime
(def rbel/reader-string-step (state)
  (rbel/repl-let (source chars) state
    (let c (car source)
      (if (no c) (list 'done (rbel/reader-error 'incomplete "unterminated string"))
          (id c \") (list 'done (rbel/reader-ok (repl-reverse chars) (cdr source)))
          (id c \\)
          (if (cdr source)
              (list 'more (list (cdr (cdr source)) (join (cadr source) chars)))
              (list 'done (rbel/reader-error 'incomplete "unterminated string escape")))
          (list 'more (list (cdr source) (join c chars)))))))

(def rbel/reader-string (source)
  (rbel/repl-iterate rbel/reader-string-step (list source nil)))

(def rbel/reader-character (source)
  (if (no source) (rbel/reader-error 'incomplete "expected a character after backslash")
      (rbel/repl-break (car source)) (rbel/reader-ok (car source) (cdr source))
      (rbel/repl-let (word rest) (rbel/reader-word source)
        (if (no (cdr word)) (rbel/reader-ok (car word) rest)
            (let c (rbel/repl-named-character word)
              (if c (rbel/reader-ok c rest)
                  (rbel/reader-error 'invalid "unknown named character")))))))
```

## Keep open forms on an explicit stack

Lists, bracket functions, quotes, and dotted tails put a frame on the
reader stack. Scanning the next form and delivering a completed value
are separate steps, so deeply nested forms use the same host call stack
as shallow ones.

```rbel code runtime
(def rbel/reader-more (source frames budget value)
  (list 'more (list source frames budget value)))

(def rbel/reader-done (status detail)
  (list 'done (rbel/reader-error status detail)))

(def rbel/reader-deliver (parsed frames budget site)
  (rbel/repl-let (status value rest) parsed
    (if (id status 'ok)
        (rbel/reader-more rest frames budget (list (rbel/repl-host 'located value site)))
        (list 'done parsed))))

(def rbel/reader-close (source frames budget frame value)
  (rbel/repl-let (kind end items bracket site) frame
    (let body (rbel/repl-host 'located value site)
      (rbel/reader-more source (cdr frames) (join nil budget)
        (list (if bracket (rbel/repl-host 'located (list 'fn (or (caddr (rbel/reader-root frames)) '(_)) body) site) body))))))

(def rbel/reader-accept (source frames budget value)
  (if (no frames) (list 'done (rbel/reader-ok value source))
      (let frame (car frames)
        (if (id (car frame) 'root) (list 'done (rbel/reader-ok value source))
            (or (id (car frame) 'header) (id (car frame) 'children))
            (rbel/tag-accept source frames budget value)
            (id (car frame) 'target) (rbel/reader-target source frames budget value)
            (id (car frame) 'wrap)
            (rbel/reader-accept source (cdr frames) (join nil budget)
              (rbel/repl-host 'located (list (cadr frame) value) (car (cdr (cdr frame)))))
            (rbel/repl-let (kind end items bracket site) frame
              (if (id kind 'dotted)
                  (let closing (rbel/reader-skip source)
                    (if (id (car closing) end)
                        (rbel/reader-close (cdr closing) frames budget frame
                          (rbel/repl-reverse-onto items value))
                        (rbel/reader-done 'invalid "expected closing parenthesis after dotted tail")))
                  (rbel/reader-more source
                    (join (list kind end (join value items) bracket site) (cdr frames))
                    budget nil)))))))

(def rbel/reader-open (source frames budget frame)
  (rbel/reader-more source (join frame frames) (cdr budget) nil))

(def rbel/reader-in-list (source frames budget frame)
  (rbel/repl-let (kind end items bracket site) frame
    (let c (car source)
      (if (no c) (rbel/reader-done 'incomplete "unterminated list")
          (id c end)
          (rbel/reader-close (cdr source) frames budget frame (repl-reverse items))
          (and (id c \.) (rbel/repl-break (cadr source)))
          (if items
              (rbel/reader-more (cdr source) (join (list 'dotted end items bracket site) (cdr frames))
                budget nil)
              (rbel/reader-done 'invalid "expected an element before dot"))
          (rbel/reader-dispatch source frames budget)))))
```

## Read a component

The reader expands `<~ui/Badge options>status</~ui/Badge>` to
`(render ~ui/Badge options status)`. The tag name is an expression.
A slash has the same meaning here as in any variable lookup.
Both `<row task />` and `<~task-row task />` look up the component
in the surrounding scope.

[Render](rbel.rbel.md#render-a-component) checks the record after
evaluation. Each slash-separated name segment starts with a letter or
underscore and may also contain digits and hyphens. A leading tilde
is part of the name.

A component contributes one ordinary call to the surrounding expression.
Its frame holds the spelling for matching the close tag, the optional
configuration form, the children in reverse order and the opening site.
Only the opening tag and its direct children need extra word boundaries.
Lists inside either position still read comparisons as usual.

The public Bel queue reader supplies bracket parameters on its root frame.
Leave that reader and Bel source files on the original word grammar.

```rbel code runtime
(def rbel/tag-start (tail frames)
  (and (or (rbel/alphabetic-character (car tail)) (id (car tail) \~)
           (id (car tail) \/))
       (no (caddr (rbel/reader-root frames)))
       (no (rbel/repl-host 'bel-source?))))

(def rbel/tag-end (source)
  (and (id (car source) \/) (id (cadr source) \>)))

(def rbel/tag-span (source reversed header)
  (let c (car source)
    (if (or (rbel/repl-break c) (id c \<)
            (and header (or (id c \>) (rbel/tag-end source))))
        (list (repl-reverse reversed) source)
        (rbel/tag-span (cdr source) (join c reversed) header))))

; Prefixes like 'ready leave the word at the same delimiter depth.
(def rbel/reader-expression-word (source reversed frames)
  (let kind (car (car frames))
    (if (id kind 'header) (rbel/tag-span source reversed t)
        (id kind 'children) (rbel/tag-span source reversed nil)
        (in kind 'wrap 'target)
        (rbel/reader-expression-word source reversed (cdr frames))
        (rbel/repl-word-span source reversed))))

(def rbel/tag-name (name)
  (and (rbel/alphabetic-character (car name))
       (rbel/tag-tail (cdr name))))

(def rbel/tag-tail (tail)
  (if (no tail) t
      (id (car tail) \/) (rbel/tag-name (cdr tail))
      (or (rbel/alphabetic-character (car tail)) (mem (car tail) "0123456789-"))
      (rbel/tag-tail (cdr tail))))

(def rbel/tag-attribute (word)
  (and (rbel/alphabetic-character (car word)) (mem \= word)))

(def rbel/tag-open (source frames budget)
  (if (id (cadr source) \/) (rbel/reader-done 'invalid "unexpected closing tag")
      (rbel/repl-let (name rest) (rbel/tag-span (cdr source) nil t)
        (if (rbel/tag-name (if (id (car name) \~) (cdr name) name))
            (rbel/reader-open rest frames budget (list 'header name nil nil source))
            (rbel/reader-done 'invalid "invalid component name")))))

(def rbel/tag-finish (rest frames budget)
  (rbel/repl-let (kind name config children site) (car frames)
    (let call (join 'render
                (join (sym name) (join config (repl-reverse children))))
      (rbel/reader-more rest (cdr frames) (join nil budget)
        (list (rbel/repl-host 'located call site))))))

(def rbel/tag-step (source frames budget)
  (rbel/repl-let (kind name config children site) (car frames)
    (if (no source) (rbel/reader-done 'incomplete (append "unterminated component " name))
        (id kind 'children)
        (if (and (id (car source) \<) (id (cadr source) \/))
            (rbel/repl-let (closing tail) (rbel/tag-span (cddr source) nil t)
              (let end (rbel/reader-skip tail)
                (if (no end) (rbel/reader-done 'incomplete "unterminated closing tag")
                    (no (id (car end) \>)) (rbel/reader-done 'invalid "invalid closing tag")
                    (no (rbel/repl-same-text name closing))
                    (rbel/reader-done 'invalid (append "expected </" name ">, got </" closing ">"))
                    (rbel/tag-finish (cdr end) frames budget))))
            (rbel/reader-dispatch source frames budget))
        (rbel/tag-end source) (rbel/tag-finish (cddr source) frames budget)
        (id (car source) \>)
        (rbel/reader-more (cdr source)
          (join (list 'children name config nil site) (cdr frames)) budget nil)
        (id kind 'configured)
        (rbel/reader-done 'invalid "expected > or /> after component configuration")
        (rbel/reader-dispatch source frames budget))))

(def rbel/tag-accept (source frames budget value)
  (rbel/repl-let (kind name config children site) (car frames)
    (let next (if (id kind 'header) (list 'configured name value nil site)
                  (list 'children name config (join value children) site))
      (rbel/reader-more source (join next (cdr frames)) budget nil))))
```

## Dispatch on the first character

Like `rdex`, the reader dispatches on the opening character and falls
back to reading a word. It extends the bootstrap syntax with component
tags and keeps the same nesting limit. A word can be delivered as soon as its end
cursor is known.

```rbel code runtime
(def rbel/reader-dispatch (source frames budget)
  (if (no budget)
      (rbel/reader-done 'invalid "expression nesting exceeds the bootstrap reader limit")
      (let c (car source)
        (let tail (cdr source)
          (if (no c)
              (if (and frames (no (id (car (car frames)) 'root))) (rbel/reader-done 'incomplete "expected a Bel expression")
                  (list 'done (list 'eof nil nil)))
              (id c \() (rbel/reader-open tail frames budget (list 'list \) nil nil source))
              (id c \[) (rbel/reader-open tail frames budget (list 'list \] nil t source))
              (id c \)) (rbel/reader-done 'invalid "unexpected closing parenthesis")
              (id c \') (rbel/reader-open tail frames budget (list 'wrap 'quote source))
              (id c \`) (rbel/reader-open tail frames budget (list 'wrap 'bquote source))
              (id c \,)
              (if (id (car tail) \@)
                  (rbel/reader-open (cdr tail) frames budget (list 'wrap 'comma-at source))
                  (rbel/reader-open tail frames budget (list 'wrap 'comma source)))
              (id c \\) (rbel/reader-deliver (rbel/reader-character tail) frames budget source)
              (id c \") (rbel/reader-deliver (rbel/reader-string tail) frames budget source)
              (id c \¦) (rbel/reader-deliver (rbel/reader-escaped-symbol tail nil) frames budget source)
              (id c \#) (rbel/reader-shared tail source frames budget)
              (and (id c \<) (rbel/tag-start tail frames)) (rbel/tag-open source frames budget)
              (rbel/repl-break c) (rbel/reader-done 'invalid "syntax is outside the bootstrap reader subset")
              (and (id c \.) (rbel/repl-break (car tail))) (rbel/reader-done 'invalid "unexpected dot")
              (rbel/repl-let (word end)
                (rbel/reader-expression-word tail (join c nil) frames)
                (if (and (id (car (car frames)) 'header) (rbel/tag-attribute word))
                    (rbel/reader-done 'invalid "component attributes are not supported")
                    (let value (rbel/reader-word-value word)
                      (rbel/reader-accept end frames budget
                        (rbel/repl-host 'located value source))))))))))

(def rbel/reader-step (state)
  (rbel/repl-let (source frames budget value) state
    (if value (rbel/reader-accept source frames budget (car value))
        (let rest (rbel/reader-skip source)
          (let frame (car frames)
            (if (id (car frame) 'list) (rbel/reader-in-list rest frames budget frame)
                (in (car frame) 'header 'configured 'children) (rbel/tag-step rest frames budget)
                (rbel/reader-dispatch rest frames budget)))))))

(def rbel/reader-iterate (state)
  (rbel/repl-let (status value) (rbel/reader-step state)
    (if (id status 'done) value (rbel/reader-iterate value))))

(def rbel/reader-form (source budget)
  (rbel/reader-iterate (list source (list (list 'root (join nil nil))) budget nil)))
```
