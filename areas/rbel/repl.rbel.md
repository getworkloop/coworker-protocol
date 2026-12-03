# RBel document REPL

The REPL builds a Markdown document as you work. You can edit prose, run
code, check examples, and save the transcript. Each submission picks up
in the fence where the last one ended. String blocks and code blocks with
`bind=` collect text until their closing fence, then assign the block's value.
The transcript retains the original fence and body so saved blocks reload.

## From paste to save

The REPL starts in an example fence. Paste the first two lines and press
Enter. The unfinished form keeps both lines in the input buffer, so the
definition waits. Complete the form and press Enter again.

```text
rbel example> (set probe 'ready)
(list probe
Incomplete Bel form

[Type ) and press Enter]
=> ready
=> (ready)
```

Press Esc to enter command mode before each save. In this example,
`existing.rbel.md` already exists and `session.rbel.md` is a new path.

```text
rbel command> :w existing.rbel.md
[Write fails because the file already exists]
rbel command> :w session.rbel.md
Wrote session.rbel.md
rbel command> :w
Wrote session.rbel.md
```

The REPL remembers the destination after a successful write. If a fence
is open, the saved file includes its closing line and the live session
continues inside the fence.

## Read the session state and results

| List | Fields in order |
| --- | --- |
| Session state | Open fence, transcript fragments, last successful save path, pending input, command mode, command input |
| Submission result | Accepted flag, next fence, transcript fragments, display lines |
| Event result | Next session state, terminal action, action payload, echo flag |

The transcript and input buffers store their newest entries first.
Display lines come back in the order they should appear. The echo flag
asks the adapter to redraw submitted text without its prompt.

These helpers run in the host evaluator alongside the shared fence
scanner. The [Bel reader](repl-reader.rbel.md) parses forms and captures
their source spans. The host calls the user evaluator.
The terminal adapter decodes keys and performs redraws and writes.

## Classify the open fence

The shared scanner supplies the opening backticks and a descriptor.
The descriptor determines how to handle the body and which prompt to
show. The backticks supply the closing line when saving an open fence.

```rbel code runtime
(def rbel/repl-fence-kind (fence)
  (let kind (car (cdr fence))
    (if (or (id kind 'code) (id kind 'example) (id kind 'string)) kind 'text)))

(def rbel/repl-prompt (fence)
  (let kind (rbel/repl-fence-kind fence)
    (if (id kind 'example) "rbel example> "
        (id kind 'code) "rbel code> "
        (id kind 'string) "rbel string> "
        "rbel md> ")))

; The optional binding follows the existing descriptor fields. A string
; fence also keeps text from earlier submissions after its binding slot.
(def rbel/repl-fence-binding (fence)
  (if (id (rbel/repl-fence-kind fence) 'code) (car (cdr (cdr (cdr (cdr fence)))))
      (car (cdr (cdr (cdr fence))))))

(def rbel/repl-buffered-p (fence)
  (or (id (rbel/repl-fence-kind fence) 'string)
      (and (id (rbel/repl-fence-kind fence) 'code) (rbel/repl-fence-binding fence))))

(def rbel/repl-block-buffer (fence)
  (if (id (rbel/repl-fence-kind fence) 'code)
      (car (cdr (cdr (cdr (cdr (cdr fence))))))
      (car (cdr (cdr (cdr (cdr fence)))))))

(def rbel/repl-buffer-block (fence body)
  (if (rbel/repl-buffered-p fence)
      (let text (rbel/repl-flatten (join (rbel/repl-block-buffer fence) (repl-reverse body)))
        (if (id (rbel/repl-fence-kind fence) 'code)
            (list (car fence) 'code (car (cdr (cdr fence))) (car (cdr (cdr (cdr fence))))
                  (rbel/repl-fence-binding fence) text)
            (list (car fence) 'string (car (cdr (cdr fence))) (rbel/repl-fence-binding fence) text)))
      fence))

(def rbel/repl-closing-line (fence)
  (car fence))
```

## Decide what an example displays and saves

A successful example without an expectation gets a generated `=>` line.
An example with an expectation keeps its original source and displays
a check mark or diagnostic. If an example without an expectation fails
during evaluation, the REPL displays the error and omits the failed form
from the transcript. Add saved fragments directly to the reversed transcript.
Inside a multiline result, escape the first backtick when a line starts
with three or more. This also protects lines with leading whitespace.

```rbel code runtime
(def rbel/repl-escape-result-lines (text leading reversed)
  (if text
      (let first (car text)
        (if (and leading (id first \`) (id (cadr text) \`) (id (caddr text) \`))
            (rbel/repl-escape-result-lines (cdr text) nil (join first (join \\ reversed)))
            (rbel/repl-escape-result-lines (cdr text)
              (or (id first \lf) (and leading (rbel/repl-space first)))
              (join first reversed))))
      (repl-reverse reversed)))

(def rbel/repl-saved-result (text)
  (if (mem \lf text id) (rbel/repl-escape-result-lines text nil nil) text))

(def rbel/repl-example-result (transcript output source separator status detail)
  (let prefix (if (and separator (no (id (car source) \lf)))
                (join (list \lf) transcript)
                transcript)
    (if (id status 'generated)
        (let result (list "=> " detail)
          (list (rbel/repl-reverse-onto (list (car result) (rbel/repl-saved-result detail))
                  (join (list \lf) (join source prefix)))
                (join result output)
                t))
        (id status 'checked)
        (list (join source prefix) (join (list "✓") output) t)
        (id status 'mismatch)
        (list (join source prefix) (join (list "err> " detail) output) t)
        (list prefix (join (list "err> " detail) output) t))))
```

## Split the submission into sections

The shared scanner recognizes opening and closing lines. The REPL keeps those
lines as Markdown and groups the intervening text by fence kind.

```rbel code runtime
(def rbel/repl-line (first rest reversed)
  (rbel-branch (id first \lf) (join (join first reversed) (join rest nil))
    (rbel-branch rest
      (rbel/repl-line (car rest) (cdr rest) (join first reversed))
      (join (join first reversed) (join nil nil)))))

(def rbel/repl-text-chunk (reversed chunks)
  (if reversed (join (list (repl-reverse reversed) nil) chunks)
      chunks))

(def rbel/repl-text-word (source reversed)
  (rbel-branch source
    (rbel-branch (rbel/repl-space (car source))
      (join (repl-reverse reversed) (join source nil))
      (rbel/repl-text-word (cdr source) (join (car source) reversed)))
    (join (repl-reverse reversed) (join nil nil))))

(def rbel/repl-words (source words)
  (let start (rbel/repl-skip-space source)
    (rbel-branch start
      (let result (rbel/repl-text-word start nil)
        (rbel/repl-words (car (cdr result)) (join (car result) words)))
      (repl-reverse words))))

; Keep the beginning of the current line and the text before it until its
; first non-whitespace character tells us whether it might be a fence.
(def rbel/repl-plain-run (source line before reversed leading)
  (rbel-branch source
    (let head (car source)
      (let tail (cdr source)
        (rbel-branch (id head \lf)
          (let next (join head reversed)
            (rbel/repl-plain-run tail tail next next t))
          (rbel-branch leading
            (rbel-branch (id head \`)
              (join before (join line nil))
              (rbel/repl-plain-run tail line before (join head reversed)
                (rbel/repl-host 'space head)))
            (rbel/repl-plain-run tail line before (join head reversed) nil)))))
    (join reversed (join nil nil))))

(def rbel/repl-split-lines (source chunks)
  (rbel/repl-let (plain candidate) (rbel/repl-plain-run source source nil nil t)
    (if candidate
        (rbel/repl-let (line rest) (rbel/repl-line (car candidate) (cdr candidate) nil)
          (let text (repl-reverse line)
            (rbel/repl-split-lines rest
              (join (list text (rbel/repl-words text nil)) (rbel/repl-text-chunk plain chunks)))))
        (repl-reverse (rbel/repl-text-chunk plain chunks)))))

(def rbel/repl-lines (source)
  (rbel/repl-split-lines source nil))

; The scanner accumulates reversed text fragments and completed sections.
; A single captured fragment is already in source order.
(def rbel/repl-section (fence fragments)
  (let source (if (cdr fragments) (rbel/repl-flatten (repl-reverse fragments))
                 (car fragments))
    (list (rbel/repl-fence-kind fence) source nil
          (rbel/repl-fence-binding fence)
          (if (rbel/repl-buffered-p fence)
              (rbel/repl-flatten (list (rbel/repl-block-buffer fence) source))))))

(def rbel/repl-scan (state chunk)
  (rbel/repl-let (fence body sections) state
    (rbel/repl-let (text words) chunk
      (if fence
          (if (and words (rbel/fence-line words (car fence)))
              (list nil nil
                (join (list 'text text)
                      (join (rbel/repl-section fence body) sections)))
              (list fence (join text body) sections))
          (let opening (if words (rbel/fence-line words nil))
            (if opening
                (list opening nil (join (rbel/repl-section nil (join text body)) sections))
                (list nil (join text body) sections)))))))
```

## Read all forms before evaluating any

Plain text and string bodies need no Bel reader. Binding targets must be
symbols. For code and examples, the reader returns
parsed forms or a diagnostic. Validation stops at the first incomplete
or invalid form, before any section can change the user's bindings.

```rbel code runtime
(def rbel/repl-validate (state section)
  (rbel/repl-let (status sections) state
    (if (no (id status 'ok)) state
        (rbel/repl-let (kind source parsed binding literal) section
          (if (and binding (no (or (id kind 'code) (id kind 'string))))
              (list 'error "bind is supported on string and ordinary code blocks")
              (let validation (if binding (rbel/repl-host 'binding-name (cdr binding)) (list 'ok nil))
                (if (no (id (car validation) 'ok)) validation
                    (id kind 'text) (list 'ok (join section sections))
                    (id kind 'string) (list 'ok (join (list kind source literal binding) sections))
                    (rbel/repl-let (status result) (rbel/repl-read kind (if binding literal source))
                      (if (id status 'ok)
                          (list 'ok (join (list kind source result binding) sections))
                          (list status result))))))))))

(def rbel/repl-validate-sections (state sections)
  (if sections
      (rbel/repl-validate-sections (rbel/repl-validate state (car sections)) (cdr sections))
      state))
```

## Run the validated sections

Code keeps its submitted source and evaluates forms in order. An
evaluation error stops the remaining forms in that code section.
Definitions that already succeeded stay available, and later sections
can still run.

Examples use their original source spans so comments and whitespace
stay with the right form. The REPL collects saved fragments and display
lines as each example runs. The Bel printer supplies the value text.
For long lists, the REPL finds item boundaries in that text and inserts
line breaks between items.

```rbel code runtime
(def rbel/repl-push (base item) (join item base))

(def rbel/repl-render-columns (text columns)
  (if (no text) (list columns)
      (or (no columns) (id (car text) \lf)) nil
      (rbel/repl-render-columns (cdr text) (cdr columns))))

(def rbel/repl-render-fits (items columns)
  (if (no items) t
      (no columns) nil
      (let remaining (rbel/repl-render-columns (car items) (cdr columns))
        (and remaining (rbel/repl-render-fits (cdr items) (car remaining))))))

(def rbel/repl-render-join (items separator reversed)
  (let next (rbel/repl-reverse-onto (car items) reversed)
    (if (cdr items)
        (rbel/repl-render-join (cdr items) separator (rbel/repl-reverse-onto separator next))
        (rbel/repl-reverse-onto (join \) next) nil))))

(def rbel/repl-render-items (source indent columns budget items)
  (let start (rbel/reader-skip source)
    (if (id (car start) \)) (repl-reverse items)
        (let dot (and (id (car start) \.) (rbel/repl-break (car (cdr start))))
          (let item (if dot (rbel/reader-skip (cdr start)) start)
            (rbel/repl-let (status value rest) (rbel/reader-form item budget)
              (if (id status 'ok)
                  (let text (rbel/repl-consumed-text item rest nil)
                    (if dot (repl-reverse (join (join \. (join \sp text)) items))
                        (rbel/repl-render-items rest indent columns budget
                          (join (rbel/repl-render-value text indent columns budget) items)))))))))))

(def rbel/repl-render-value (text indent columns budget)
  (if (and (id (car text) \() (no (rbel/repl-render-columns text columns)))
      (let inner (join \sp indent)
        (let items (rbel/repl-render-items (cdr text) inner (cdr columns) budget nil)
          (if items
              (rbel/repl-render-join items
                (if (rbel/repl-render-fits items (cdr columns))
                    " " (join \lf inner))
                (list \())
              text)))
      text))

(def rbel/repl-render (value)
  ; The result marker and a margin leave 76 columns for the value.
  (rbel/repl-render-value (rbel/print-text value) nil
    "                                                                            "
    (rbel/repl-host 'reader-budget)))

(def rbel/repl-render-loaded (values output)
  (if values
      (rbel/repl-render-loaded (cdr values) (join (list (rbel/repl-render (car values))) output))
      output))

(def rbel/repl-code-form (state form)
  (rbel/repl-let (status output show-code last) state
    (if (id status 'error) state
        (rbel/repl-let (status value) (rbel/evaluate-form 'code form nil)
          (let loaded (rbel/repl-host 'loaded-output)
            (let output (if show-code (rbel/repl-render-loaded loaded output) output)
            (list status
              (if (id status 'error) (join (list "err> " value) output)
                  (and show-code (id status 'visible))
                  (join (list (rbel/repl-render value)) output)
                  output)
              show-code value)))))))

(def rbel/repl-finish-example (state source outcome)
  (rbel/repl-let (transcript output separator) state
    (rbel/repl-let (status value) outcome
      (let loaded (rbel/repl-render-loaded (rbel/repl-host 'loaded-output) output)
        (rbel/repl-example-result transcript loaded source separator status
          (if (id status 'generated) (rbel/repl-render value) value))))))

; The compiler only uses this region with the original evaluator and
; primitive bindings. Nil asks the caller to evaluate through the VM.
(def rbel/constant-result (kind form expectation)
  (if (and (id kind 'example)
           (rbel/repl-host 'pair form)
           (id (car form) 'quote))
      (let operands (cdr form)
        (if (and (rbel/repl-host 'pair operands) (no (cdr operands)))
            (let value (car operands)
              (if (no expectation)
                  (list 'generated value)
                  (let expected (cadr expectation)
                    (if (and (no (id (type value) 'pair))
                             (no (id (type expected) 'pair))
                             (id (if (id value expected) t nil)
                                 (if (id (car expectation) 'equal) t nil)))
                        (list 'checked value)))))))))

(def rbel/repl-run-example (state entry)
  (rbel/repl-let (source form expectation) entry
    (let outcome (rbel/evaluate-form 'example form expectation)
      (rbel/repl-finish-example state source outcome))))

(def rbel/repl-run-section (state section)
  (rbel/repl-let (transcript output show-code) state
    (rbel/repl-let (kind source parsed binding) section
      (if (id kind 'text) (list (join source transcript) output show-code)
          (id kind 'string)
          (let outcome (if binding (rbel/repl-host 'bind-block (cdr binding) parsed) (list 'ok nil))
            (list (join source transcript)
                  (if (id (car outcome) 'error) (join (list "err> " (cadr outcome)) output) output)
                  show-code))
          (id kind 'code)
          (let executed (repl-fold rbel/repl-code-form (list 'ok output show-code nil) (car parsed))
            (let outcome (if (and binding (no (id (car executed) 'error)))
                            (rbel/repl-host 'bind-block (cdr binding) (car (cdr (cdr (cdr executed)))))
                            (list 'ok nil))
              (list (join source transcript)
                    (if (id (car outcome) 'error)
                        (join (list "err> " (cadr outcome)) (cadr executed)) (cadr executed))
                    show-code)))
          (rbel/repl-let (saved displayed separator)
               (repl-fold rbel/repl-run-example (list transcript output nil) (car parsed))
            (list (join (cadr parsed) saved) displayed show-code))))))
```

## Return the result of one submission

`rbel/repl-submit` scans, validates, and evaluates a submitted chunk without
requiring a terminal. A validation failure returns the previous fence
and transcript with a diagnostic. An accepted submission returns the
updated fence and transcript with its display lines.

```rbel code runtime
(def rbel/repl-submit-mode (fence transcript source show-code)
  (rbel/repl-let (next body sections)
       (repl-fold rbel/repl-scan (list fence nil nil) (rbel/repl-lines source))
    (rbel/repl-let (status result)
         (let ordered (repl-reverse
                (join (if (rbel/repl-buffered-p next)
                          (list 'text (rbel/repl-flatten (repl-reverse body)))
                          (rbel/repl-section next body)) sections))
           (rbel/repl-validate-sections (list 'ok nil) ordered))
      (if (id status 'ok)
          (rbel/repl-let (saved output)
               (repl-fold rbel/repl-run-section (list transcript nil show-code) (repl-reverse result))
            (list t (rbel/repl-buffer-block next body) saved (repl-reverse output)))
          (list nil fence transcript
            (list (if (id status 'incomplete) (list "Incomplete Bel form")
                      (list "err> " result))))))))

(def rbel/repl-submit (fence transcript source)
  (rbel/repl-submit-mode fence transcript source t))
```

## Start a session and edit input

The startup document supplies the setup blocks and any open fence. The
REPL runs setup through the submission path, collecting its diagnostics
and transcript without rendering code results that would be discarded.
The edit buffers hold UTF-8 bytes in reverse order, so backspace skips
continuation bytes before removing the leading byte of the last character.

```rbel code runtime
; Input buffers are reversed UTF-8 bytes. The terminal adapter decodes keys
; and normalizes paste line endings before emitting events.
(def rbel/repl-backspace (bytes)
  (if (and bytes (rbel/repl-host 'continuation-byte (car bytes)))
      (rbel/repl-backspace (cdr bytes))
      (cdr bytes)))

(def rbel/repl-init-check (ignored line)
  (if (rbel/repl-same-text (car line) "err> ")
      (err (rbel/repl-flatten line))))

(def rbel/repl-init (source)
  (rbel/repl-let (accepted fence transcript output) (rbel/repl-submit-mode nil nil source nil)
    (if accepted
        (let checked (repl-fold rbel/repl-init-check nil output)
          (list fence transcript nil nil nil nil))
        (err (rbel/repl-flatten (car output))))))
```

## Turn input events into terminal actions

`rbel/repl-event` updates the active buffer or requests an action. Enter
submits document input or runs the current command. The `:clear` command
clears the screen and returns to the current document prompt. A write request
carries the destination, whether it can replace the last successful
save, the transcript, and the closing line. The adapter writes the
file and reports the outcome.

```rbel code runtime
(def rbel/repl-trim (text)
  (repl-reverse (rbel/repl-skip-while rbel/repl-space
    (repl-reverse (rbel/repl-skip-while rbel/repl-space text)))))

(def rbel/repl-command (bytes)
  (rbel/repl-let (verb path) (rbel/repl-text-word (rbel/repl-trim (rbel/repl-host 'bytes-text bytes)) nil)
    (list verb (rbel/repl-skip-while rbel/repl-space path))))

; Session state holds fence, transcript, saved path, input, command mode,
; and command input. The event result carries a terminal action and output.
(def rbel/repl-event (state event data)
  (rbel/repl-let (fence transcript path input command editing) state
    (let buffer (if command editing input)
      (if (id event 'exit) (list state 'exit nil nil)
          (id event 'escape)
          (list (list fence transcript path input (no command) nil) 'draw nil nil)
          (and (id event 'enter) command)
          (rbel/repl-let (verb target) (rbel/repl-command editing)
            (let next (list fence transcript path input nil nil)
              (if (rbel/repl-same-text verb ":q") (list next 'quit nil nil)
                  (rbel/repl-same-text verb ":clear") (list next 'clear nil nil)
                  (rbel/repl-same-text verb ":w")
                  (let destination (or target path)
                    (if destination
                        (list next 'write
                              (list destination (rbel/repl-same-text destination path)
                                    transcript (rbel/repl-closing-line fence))
                              nil)
                        (list next 'newline (list (list "err> write needs a file path")) nil)))
                  (list next 'newline (list (list "err> commands: :w [path], :clear, :q")) nil))))
          (id event 'enter)
          (rbel/repl-let (accepted next saved output)
               (rbel/repl-submit fence transcript
                 (rbel/repl-host 'bytes-text (join \lf input)))
            (list (list next saved path (if accepted nil input) nil nil)
                  'newline output (id (rbel/repl-fence-kind fence) 'example)))
          (and command (or (id event 'paste) (id event 'newline))) (list state 'ignore nil nil)
          (let updated (if (id event 'backspace) (rbel/repl-backspace buffer)
                           (id event 'paste) (repl-fold rbel/repl-push buffer data)
                           (id event 'newline) (join \lf buffer)
                           (join data buffer))
            (list (if command (list fence transcript path input command updated)
                      (list fence transcript path updated nil nil))
                  'draw nil nil))))))
```

## Handle the write result and show the prompt

A successful write updates the remembered path. A failed write reports
the error and keeps the prior path. The view pairs the active buffer
with the prompt for command mode or the current document fence.

```rbel code runtime
(def rbel/repl-write-result (state destination status message)
  (rbel/repl-let (fence transcript path input command editing) state
    (if (id status 'ok)
        (list (list fence transcript destination input command editing) (list message))
        (list state (list "err> " message)))))

(def rbel/repl-view (state)
  (rbel/repl-let (fence transcript path input command editing) state
    (if command (list "rbel command> " editing)
        (list (rbel/repl-prompt fence) input))))
```
