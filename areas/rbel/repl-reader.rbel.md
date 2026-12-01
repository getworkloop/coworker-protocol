# Bel reader

The reader shared by file loading and interactive submissions follows the dispatch in [Bel's reference reader](bel.rbel.md).
A cursor is the unread tail of the input character list. Each read returns a
status, a value or diagnostic, and the cursor after the form. The host uses
that cursor to recover the original text for saved examples. File loading
reads and evaluates one form at a time.

`repl-let` evaluates a list expression once and names its fields in the
body. The reader and session both use it to unpack their state.

## Skip trivia and read words

As in `eatwhite` and `rdword`, a form begins after whitespace and comments.
A word continues until the next break character. The reader shares its text
operations with the session and uses the host Unicode whitespace predicate.

In an example, `=>` and `~=>` are expectation markers when they end at
the same boundaries as ordinary words. A longer word beginning with either
marker remains a Bel form.

```rbel code runtime
; Build fresh binding syntax on each expansion from these fixed templates.
(set repl-bind-fields
  (let next-fields (bootstrap-template (fields) (cdr ,fields))
    (let bind-field
         (bootstrap-template (names fields body)
           (let ,(car names) (car ,fields)
             ,(repl-bind-fields (cdr names) (next-fields fields) body)))
      (fn (names fields body)
        (if names (bind-field names fields body) body)))))

(set repl-let
  (list 'lit 'mac
    (bootstrap-template (names value body)
      (let repl-fields ,value
        ,(repl-bind-fields names 'repl-fields body)))))

(def repl-reverse-onto (items tail)
  (rbel-branch items (repl-reverse-onto (cdr items) (join (car items) tail))
    tail))

(def repl-reverse (items)
  (repl-reverse-onto items nil))

(def repl-fold (function state items)
  (if items (repl-fold function (function state (car items)) (cdr items))
      state))

(def repl-iterate-result (step result)
  (let value (cadr result)
    (if (id (car result) 'done) value
        (repl-iterate-result step (step value)))))

(def repl-iterate (step state)
  (repl-iterate-result step (step state)))

(def repl-prepend-text (reversed text)
  (repl-reverse-onto text reversed))

(def repl-flatten (parts)
  (repl-reverse (repl-fold repl-prepend-text nil parts)))

(def repl-same-text (left right)
  (if (id left right) t
      (and left right (id (car left) (car right)))
      (repl-same-text (cdr left) (cdr right))))

(def repl-space (c)
  (repl-host 'space c))

(def repl-skip-space (source)
  (rbel-branch (repl-space (car source))
    (repl-skip-space (cdr source))
    source))

; Classify a delimiter without walking a second list for each input character.
(def repl-break-character (c)
  (if (repl-space c) t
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

(def repl-break (c)
  (if c (repl-break-character c) t))

(def repl-skip-while (predicate source)
  (if (and source (predicate (car source)))
      (repl-skip-while predicate (cdr source))
      source))

(def repl-comment-character (c)
  (no (id c \lf)))

(def repl-word-span (source reversed)
  (if (repl-break (car source))
      (join (repl-reverse reversed) (join source nil))
      (repl-word-span (cdr source) (join (car source) reversed))))

(def repl-named-character (word)
  (if (repl-same-text word "bel") \bel
      (repl-same-text word "tab") \tab
      (repl-same-text word "lf") \lf
      (repl-same-text word "cr") \cr
      (repl-same-text word "sp") \sp))

(def repl-printable-text (remaining seen step)
  (if (no remaining) t
      (no (repl-host 'printable-head remaining))
      nil
      ; Advance the cycle detector at half the traversal speed.
      (let next (cdr remaining)
        (and (no (id next seen))
             (repl-printable-text next (if step (cdr seen) seen) (no step))))))

(def repl-single-line-string (value)
  (if (repl-printable-text value value nil) value))

(def repl-consumed-text (start end reversed)
  (if (id start end) (repl-reverse reversed)
      (repl-consumed-text (cdr start) end (join (car start) reversed))))

; Return the comparison and the unread tail as a pair.
(def repl-expectation-marker (start)
  (let first (car start)
    (let marker (if (id first \~) (cdr start) start)
      (let arrow (cdr marker)
        (let end (cdr arrow)
          (if (and (id (car marker) \=)
                   (id (car arrow) \>)
                   (repl-break (car end)))
              (join (if (id first \~) 'different 'equal) end)))))))

(def repl-read-example (cursor budget form rest)
  (let marker (repl-expectation-marker (reader-skip rest))
    (if marker
        (repl-let (status value end) (reader-form (cdr marker) budget)
          (if (id status 'ok)
              (list 'ok (list (repl-consumed-text cursor end nil) form
                              (list (car marker) value)) end)
              (id status 'eof) (list 'incomplete "expected a Bel expression")
              (list status value)))
        (list 'ok (list (repl-consumed-text cursor rest nil) form nil) rest))))

(def repl-read-forms (kind cursor budget forms)
  (repl-let (status value rest) (reader-form cursor budget)
    (if (id status 'eof)
        (list 'ok (list (repl-reverse forms) (if (id kind 'example) cursor)))
        (no (id status 'ok)) (list status value)
        (id kind 'example)
        (repl-let (status entry end) (repl-read-example cursor budget value rest)
          (if (id status 'ok) (repl-read-forms kind end budget (join entry forms))
              (list status entry)))
        (repl-read-forms kind rest budget (join value forms)))))

(def repl-read (kind source)
  (repl-read-forms kind source (repl-host 'reader-budget) nil))

(def reader-ok (value rest) (list 'ok value rest))
(def reader-error (status detail) (list status detail nil))

(def reader-skip-comment (source)
  (if (and source (no (id (car source) \lf)))
      (reader-skip-comment (cdr source))
      source))

(def reader-skip (source)
  (let rest (repl-skip-space source)
    (if (id (car rest) \;)
        (reader-skip (reader-skip-comment (cdr rest)))
        rest)))

(def reader-word (source)
  (repl-word-span source nil))
```

## Read delimited text and character literals

Like the reference reader's `rddelim`, the string reader treats the character
after a backslash literally. A trailing backslash and an open quote both
require more input. Character literals also accept the bootstrap's named
characters.

```rbel code runtime
(def reader-string-step (state)
  (repl-let (source chars) state
    (let c (car source)
      (if (no c) (list 'done (reader-error 'incomplete "unterminated string"))
          (id c \") (list 'done (reader-ok (repl-reverse chars) (cdr source)))
          (id c \\)
          (if (cdr source)
              (list 'more (list (cdr (cdr source)) (join (cadr source) chars)))
              (list 'done (reader-error 'incomplete "unterminated string escape")))
          (list 'more (list (cdr source) (join c chars)))))))

(def reader-string (source)
  (repl-iterate reader-string-step (list source nil)))

(def reader-character (source)
  (if (no source) (reader-error 'incomplete "expected a character after backslash")
      (repl-break (car source)) (reader-ok (car source) (cdr source))
      (repl-let (word rest) (reader-word source)
        (if (no (cdr word)) (reader-ok (car word) rest)
            (let c (repl-named-character word)
              (if c (reader-ok c rest)
                  (reader-error 'invalid "unknown named character")))))))
```

## Keep open forms on an explicit stack

Lists, bracket functions, quotes, and dotted tails put a frame on the
reader stack. Scanning the next form and delivering a completed value
are separate steps, so deeply nested forms use the same host call stack
as shallow ones.

```rbel code runtime
(def reader-more (source frames budget value)
  (list 'more (list source frames budget value)))

(def reader-done (status detail)
  (list 'done (reader-error status detail)))

(def reader-deliver (parsed frames budget)
  (repl-let (status value rest) parsed
    (if (id status 'ok)
        (reader-more rest frames budget (list (repl-host 'located value)))
        (list 'done parsed))))

(def reader-close (source frames budget frame value)
  (reader-more source (cdr frames) (join nil budget)
    (list (repl-host 'located
            (if (car (cdr (cdr (cdr frame)))) (list 'fn '(_) value) value)))))

(def reader-accept (source frames budget value)
  (if (no frames) (list 'done (reader-ok value source))
      (let frame (car frames)
        (if (id (car frame) 'wrap)
            (reader-accept source (cdr frames) (join nil budget)
              (repl-host 'located (list (cadr frame) value)))
            (repl-let (kind end items bracket) frame
              (if (id kind 'dotted)
                  (let closing (reader-skip source)
                    (if (id (car closing) end)
                        (reader-close (cdr closing) frames budget frame
                          (repl-reverse-onto items value))
                        (reader-done 'invalid "expected closing parenthesis after dotted tail")))
                  (reader-more source
                    (join (list kind end (join value items) bracket) (cdr frames))
                    budget nil)))))))

(def reader-open (source frames budget frame)
  (reader-more source (join frame frames) (cdr budget) nil))

(def reader-in-list (source frames budget frame)
  (repl-let (kind end items bracket) frame
    (let c (car source)
      (if (no c) (reader-done 'incomplete "unterminated list")
          (id c end)
          (reader-close (cdr source) frames budget frame (repl-reverse items))
          (and (id c \.) (repl-break (cadr source)))
          (if items
              (reader-more (cdr source) (join (list 'dotted end items bracket) (cdr frames))
                budget nil)
              (reader-done 'invalid "expected an element before dot"))
          (reader-dispatch source frames budget)))))
```

## Dispatch on the first character

Like `rdex`, the reader dispatches on the opening character and falls
back to reading a word. It uses the same syntax subset and nesting
limit as the bootstrap reader. A word can be delivered as soon as its end
cursor is known.

```rbel code runtime
(def reader-dispatch (source frames budget)
  (if (no budget)
      (reader-done 'invalid "expression nesting exceeds the bootstrap reader limit")
      (let c (car source)
        (let tail (cdr source)
          (if (no c)
              (if frames (reader-done 'incomplete "expected a Bel expression")
                  (list 'done (list 'eof nil nil)))
              (id c \() (reader-open tail frames budget (list 'list \) nil nil))
              (id c \[) (reader-open tail frames budget (list 'list \] nil t))
              (id c \)) (reader-done 'invalid "unexpected closing parenthesis")
              (id c \') (reader-open tail frames budget (list 'wrap 'quote))
              (id c \`) (reader-open tail frames budget (list 'wrap 'quasiquote))
              (id c \,) (reader-open tail frames budget (list 'wrap 'unquote))
              (id c \\) (reader-deliver (reader-character tail) frames budget)
              (id c \") (reader-deliver (reader-string tail) frames budget)
              (repl-break c) (reader-done 'invalid "syntax is outside the bootstrap reader subset")
              (and (id c \.) (repl-break (car tail))) (reader-done 'invalid "unexpected dot")
              (repl-let (word end) (repl-word-span tail (join c nil))
                (reader-accept end frames budget (repl-host 'symbol word))))))))

(def reader-step (state)
  (repl-let (source frames budget value) state
    (if value (reader-accept source frames budget (car value))
        (let rest (reader-skip source)
          (let frame (car frames)
            (if (id (car frame) 'list) (reader-in-list rest frames budget frame)
                (reader-dispatch rest frames budget)))))))

(def reader-iterate (state)
  (repl-let (status value) (reader-step state)
    (if (id status 'done) value (reader-iterate value))))

(def reader-form (source budget)
  (reader-iterate (list source nil budget nil)))
```
