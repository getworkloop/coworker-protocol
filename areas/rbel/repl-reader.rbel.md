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
A word continues until the next break character. The host supplies character
classification and an iterative span operation for long runs of characters.

```rbel code runtime
(def repl-bind-fields (names fields body)
  (if names
      `(let ,(car names) (car ,fields)
         ,(repl-bind-fields (cdr names) `(cdr ,fields) body))
      body))

(mac repl-let (names value body)
  `(let repl-fields ,value
     ,(repl-bind-fields names 'repl-fields body)))

(def reader-ok (value rest) (list 'ok value rest))
(def reader-error (status detail) (list status detail nil))

(def reader-skip-step (source)
  (let rest (cadr (repl-host 'span 'space source))
    (if (id (car rest) \;)
        (list 'more (cadr (repl-host 'span 'comment (cdr rest))))
        (list 'done rest))))

(def reader-skip (source)
  (repl-host 'iterate reader-skip-step source))

(def reader-word (source)
  (repl-host 'span 'word source))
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
          (id c \") (list 'done (reader-ok (repl-host 'reverse chars) (cdr source)))
          (id c \\)
          (if (cdr source)
              (list 'more (list (cdr (cdr source)) (join (cadr source) chars)))
              (list 'done (reader-error 'incomplete "unterminated string escape")))
          (list 'more (list (cdr source) (join c chars)))))))

(def reader-character (source)
  (if (no source) (reader-error 'incomplete "expected a character after backslash")
      (repl-host 'break (car source)) (reader-ok (car source) (cdr source))
      (repl-let (word rest) (reader-word source)
        (if (no (cdr word)) (reader-ok (car word) rest)
            (let c (repl-host 'named-character word)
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
            (reader-more source (cdr frames) (join nil budget)
              (list (repl-host 'located (list (cadr frame) value))))
            (repl-let (kind end items bracket) frame
              (if (id kind 'dotted)
                  (let closing (reader-skip source)
                    (if (id (car closing) end)
                        (reader-close (cdr closing) frames budget frame
                          (repl-host 'reverse-onto items value))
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
          (reader-close (cdr source) frames budget frame (repl-host 'reverse items))
          (and (id c \.) (repl-host 'break (cadr source)))
          (if items
              (reader-more (cdr source) (join (list 'dotted end items bracket) (cdr frames))
                budget nil)
              (reader-done 'invalid "expected an element before dot"))
          (reader-dispatch source frames budget)))))
```

## Dispatch on the first character

Like `rdex`, the reader dispatches on the opening character and falls
back to reading a word. It uses the same syntax subset and nesting
limit as the bootstrap reader.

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
              (id c \") (reader-deliver (repl-host 'iterate reader-string-step (list tail nil)) frames budget)
              (repl-host 'break c) (reader-done 'invalid "syntax is outside the bootstrap reader subset")
              (and (id c \.) (repl-host 'break (car tail))) (reader-done 'invalid "unexpected dot")
              (repl-let (word end) (reader-word source)
                (reader-more end frames budget (list (repl-host 'symbol word)))))))))

(def reader-step (state)
  (repl-let (source frames budget value) state
    (if value (reader-accept source frames budget (car value))
        (let rest (reader-skip source)
          (let frame (car frames)
            (if (id (car frame) 'list) (reader-in-list rest frames budget frame)
                (reader-dispatch rest frames budget)))))))

(def reader-form (source budget)
  (repl-host 'iterate reader-step (list source nil budget nil)))
```
