# RBel document REPL

The REPL builds a Markdown document as you work. You can edit prose, run
code, check examples, and save the transcript. Each submission picks up
in the fence where the last one ended.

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
(def repl-fence-kind (fence)
  (let kind (car (cdr fence))
    (if (or (id kind 'code) (id kind 'example)) kind 'text)))

(def repl-prompt (fence)
  (let kind (repl-fence-kind fence)
    (if (id kind 'example) "rbel example> "
        (id kind 'code) "rbel code> "
        "rbel md> ")))

(def repl-closing-line (fence)
  (car fence))
```

## Decide what an example displays and saves

A successful example without an expectation gets a generated `=>` line.
An example with an expectation keeps its original source and displays
a check mark or diagnostic. If an example without an expectation fails
during evaluation, the REPL displays the error and omits the failed form
from the transcript. Add saved fragments directly to the reversed transcript.

```rbel code runtime
(def repl-example-result (transcript output source separator status detail)
  (let prefix (if (and separator (no (id (car source) \lf)))
                (join (list \lf) transcript)
                transcript)
    (if (id status 'generated)
        (let result (list "=> " detail)
          (list (repl-reverse-onto result (join (list \lf) (join source prefix)))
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
(def repl-line (first rest reversed)
  (rbel-branch (id first \lf) (join (join first reversed) (join rest nil))
    (rbel-branch rest
      (repl-line (car rest) (cdr rest) (join first reversed))
      (join (join first reversed) (join nil nil)))))

(def repl-text-chunk (reversed chunks)
  (if reversed (join (list (repl-reverse reversed) nil) chunks)
      chunks))

(def repl-text-word (source reversed)
  (rbel-branch source
    (rbel-branch (repl-space (car source))
      (join (repl-reverse reversed) (join source nil))
      (repl-text-word (cdr source) (join (car source) reversed)))
    (join (repl-reverse reversed) (join nil nil))))

(def repl-words (source words)
  (let start (repl-skip-space source)
    (rbel-branch start
      (let result (repl-text-word start nil)
        (repl-words (car (cdr result)) (join (car result) words)))
      (repl-reverse words))))

; Keep the beginning of the current line and the text before it until its
; first non-whitespace character tells us whether it might be a fence.
(def repl-plain-run (source line before reversed leading)
  (rbel-branch source
    (let head (car source)
      (let tail (cdr source)
        (rbel-branch (id head \lf)
          (let next (join head reversed)
            (repl-plain-run tail tail next next t))
          (rbel-branch leading
            (rbel-branch (id head \`)
              (join before (join line nil))
              (repl-plain-run tail line before (join head reversed)
                (repl-host 'space head)))
            (repl-plain-run tail line before (join head reversed) nil)))))
    (join reversed (join nil nil))))

(def repl-split-lines (source chunks)
  (repl-let (plain candidate) (repl-plain-run source source nil nil t)
    (if candidate
        (repl-let (line rest) (repl-line (car candidate) (cdr candidate) nil)
          (let text (repl-reverse line)
            (repl-split-lines rest
              (join (list text (repl-words text nil)) (repl-text-chunk plain chunks)))))
        (repl-reverse (repl-text-chunk plain chunks)))))

(def repl-lines (source)
  (repl-split-lines source nil))

; The scanner accumulates reversed text fragments and completed sections.
; A single captured fragment is already in source order.
(def repl-section (kind fragments)
  (list kind (if (cdr fragments) (repl-flatten (repl-reverse fragments))
                 (car fragments))))

(def repl-scan (state chunk)
  (repl-let (fence body sections) state
    (repl-let (text words) chunk
      (if fence
          (if (and words (rbel-fence-line words (car fence)))
              (list nil nil
                (join (list 'text text)
                      (join (repl-section (repl-fence-kind fence) body) sections)))
              (list fence (join text body) sections))
          (let opening (if words (rbel-fence-line words nil))
            (if opening
                (list opening nil (join (repl-section 'text (join text body)) sections))
                (list nil (join text body) sections)))))))
```

## Read all forms before evaluating any

Plain text needs no reader. For code and examples, the reader returns
parsed forms or a diagnostic. Validation stops at the first incomplete
or invalid form, before any section can change the user's bindings.

```rbel code runtime
(def repl-validate (state section)
  (repl-let (status sections) state
    (if (no (id status 'ok)) state
        (repl-let (kind source) section
          (if (id kind 'text) (list 'ok (join section sections))
              (repl-let (status result) (repl-read kind source)
                (if (id status 'ok)
                    (list 'ok (join (list kind source result) sections))
                    (list status result))))))))

(def repl-validate-sections (state sections)
  (if sections
      (repl-validate-sections (repl-validate state (car sections)) (cdr sections))
      state))
```

## Run the validated sections

Code keeps its submitted source and evaluates forms in order. An
evaluation error stops the remaining forms in that code section.
Definitions that already succeeded stay available, and later sections
can still run.

Examples use their original source spans so comments and whitespace
stay with the right form. The REPL collects saved fragments and display
lines as each example runs.

```rbel code runtime
(def repl-push (base item) (join item base))

(def repl-render-columns (text columns)
  (if (no text) (list columns)
      (or (no columns) (id (car text) \lf)) nil
      (repl-render-columns (cdr text) (cdr columns))))

(def repl-render-fits (items columns)
  (if (no items) t
      (no columns) nil
      (let remaining (repl-render-columns (car items) (cdr columns))
        (and remaining (repl-render-fits (cdr items) (car remaining))))))

(def repl-render-join (items separator reversed)
  (let next (repl-reverse-onto (car items) reversed)
    (if (cdr items)
        (repl-render-join (cdr items) separator (repl-reverse-onto separator next))
        (repl-reverse-onto (join \) next) nil))))

(def repl-render-items (value indent columns items)
  (let head (repl-render-value (car value) indent columns)
    (let items (join head items)
      (let tail (cdr value)
        (if (no tail) (repl-reverse items)
            (repl-host 'pair tail)
            (let quoted (prstring-text tail)
              (if quoted (repl-reverse (join (join \. (join \sp quoted)) items))
                  (repl-render-items tail indent columns items)))
            (repl-reverse (join (join \. (join \sp (repl-host 'display-text tail))) items)))))))

(def repl-render-value (value indent columns)
  (let quoted (prstring-text value)
    (if quoted quoted
        (repl-host 'pair value)
        (let inner (join \sp indent)
          (let items (repl-render-items value inner (cdr columns) nil)
            (repl-render-join items
              (if (repl-render-fits items (cdr columns))
                  " " (join \lf inner))
              (list \())))
        (repl-host 'display-text value))))

(def repl-render (value)
  ; The result marker and a margin leave 76 columns for the value.
  (repl-render-value value nil
    "                                                                            "))

(def repl-render-loaded (values output)
  (if values
      (repl-render-loaded (cdr values) (join (list (repl-render (car values))) output))
      output))

(def repl-code-form (state form)
  (repl-let (status output) state
    (if (id status 'error) state
        (repl-let (status value) (rbel-evaluate-form 'code form nil)
          (let output (repl-render-loaded (repl-host 'loaded-output) output)
            (list status
              (if (id status 'error) (join (list "err> " value) output)
                  (id status 'visible) (join (list (repl-render value)) output)
                  output)))))))

(def repl-finish-example (state source outcome)
  (repl-let (transcript output separator) state
    (repl-let (status value) outcome
      (let loaded (repl-render-loaded (repl-host 'loaded-output) output)
        (repl-example-result transcript loaded source separator status
          (if (id status 'generated) (repl-render value) value))))))

; The compiler only uses this region with the original evaluator and
; primitive bindings. Nil asks the caller to evaluate through the VM.
(def rbel-constant-result (kind form expectation)
  (if (and (id kind 'example)
           (repl-host 'pair form)
           (id (car form) 'quote))
      (let operands (cdr form)
        (if (and (repl-host 'pair operands) (no (cdr operands)))
            (let value (car operands)
              (if (no expectation)
                  (list 'generated value)
                  (let expected (cadr expectation)
                    (if (and (no (id (type value) 'pair))
                             (no (id (type expected) 'pair))
                             (id (if (id value expected) t nil)
                                 (if (id (car expectation) 'equal) t nil)))
                        (list 'checked value)))))))))

(def repl-run-example (state entry)
  (repl-let (source form expectation) entry
    (let outcome (rbel-evaluate-form 'example form expectation)
      (repl-finish-example state source outcome))))

(def repl-run-section (state section)
  (repl-let (transcript output) state
    (repl-let (kind source parsed) section
      (if (id kind 'text) (list (join source transcript) output)
          (id kind 'code)
          (list (join source transcript)
                (cadr (repl-fold repl-code-form (list 'ok output) (car parsed))))
          (repl-let (saved displayed separator)
               (repl-fold repl-run-example (list transcript output nil) (car parsed))
            (list (join (cadr parsed) saved) displayed))))))
```

## Return the result of one submission

`repl-submit` scans, validates, and evaluates a submitted chunk without
requiring a terminal. A validation failure returns the previous fence
and transcript with a diagnostic. An accepted submission returns the
updated fence and transcript with its display lines.

```rbel code runtime
(def repl-submit (fence transcript source)
  (repl-let (next body sections)
       (repl-fold repl-scan (list fence nil nil) (repl-lines source))
    (repl-let (status result)
         (let ordered (repl-reverse (join (repl-section (repl-fence-kind next) body) sections))
           (repl-validate-sections (list 'ok nil) ordered))
      (if (id status 'ok)
          (repl-let (saved output)
               (repl-fold repl-run-section (list transcript nil) (repl-reverse result))
            (list t next saved (repl-reverse output)))
          (list nil fence transcript
            (list (if (id status 'incomplete) (list "Incomplete Bel form")
                      (list "err> " result))))))))
```

## Start a session and edit input

The startup document supplies the setup blocks and any open fence. The
REPL runs the setup through the same submission path used at the prompt.
The edit buffers hold UTF-8 bytes in reverse order, so backspace skips
continuation bytes before removing the leading byte of the last character.

```rbel code runtime
; Input buffers are reversed UTF-8 bytes. The terminal adapter decodes keys
; and normalizes paste line endings before emitting events.
(def repl-backspace (bytes)
  (if (and bytes (repl-host 'continuation-byte (car bytes)))
      (repl-backspace (cdr bytes))
      (cdr bytes)))

(def repl-init-check (ignored line)
  (if (repl-same-text (car line) "err> ")
      (err (repl-flatten line))))

(def repl-init (source)
  (repl-let (accepted fence transcript output) (repl-submit nil nil source)
    (if accepted
        (let checked (repl-fold repl-init-check nil output)
          (list fence transcript nil nil nil nil))
        (err (repl-flatten (car output))))))
```

## Turn input events into terminal actions

`repl-event` updates the active buffer or requests an action. Enter
submits document input or runs the current command. The `:clear` command
clears the screen and returns to the current document prompt. A write request
carries the destination, whether it can replace the last successful
save, the transcript, and the closing line. The adapter writes the
file and reports the outcome.

```rbel code runtime
(def repl-trim (text)
  (repl-reverse (repl-skip-while repl-space
    (repl-reverse (repl-skip-while repl-space text)))))

(def repl-command (bytes)
  (repl-let (verb path) (repl-text-word (repl-trim (repl-host 'bytes-text bytes)) nil)
    (list (repl-host 'symbol verb) (repl-skip-while repl-space path))))

; Session state holds fence, transcript, saved path, input, command mode,
; and command input. The event result carries a terminal action and output.
(def repl-event (state event data)
  (repl-let (fence transcript path input command editing) state
    (let buffer (if command editing input)
      (if (id event 'exit) (list state 'exit nil nil)
          (id event 'escape)
          (list (list fence transcript path input (no command) nil) 'draw nil nil)
          (and (id event 'enter) command)
          (repl-let (verb target) (repl-command editing)
            (let next (list fence transcript path input nil nil)
              (if (id verb ':q) (list next 'quit nil nil)
                  (id verb ':clear) (list next 'clear nil nil)
                  (id verb ':w)
                  (let destination (or target path)
                    (if destination
                        (list next 'write
                              (list destination (repl-same-text destination path)
                                    transcript (repl-closing-line fence))
                              nil)
                        (list next 'newline (list (list "err> write needs a file path")) nil)))
                  (list next 'newline (list (list "err> commands: :w [path], :clear, :q")) nil))))
          (id event 'enter)
          (repl-let (accepted next saved output)
               (repl-submit fence transcript
                 (repl-host 'bytes-text (join \lf input)))
            (list (list next saved path (if accepted nil input) nil nil)
                  'newline output (id (repl-fence-kind fence) 'example)))
          (and command (or (id event 'paste) (id event 'newline))) (list state 'ignore nil nil)
          (let updated (if (id event 'backspace) (repl-backspace buffer)
                           (id event 'paste) (repl-fold repl-push buffer data)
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
(def repl-write-result (state destination status message)
  (repl-let (fence transcript path input command editing) state
    (if (id status 'ok)
        (list (list fence transcript destination input command editing) (list message))
        (list state (list "err> " message)))))

(def repl-view (state)
  (repl-let (fence transcript path input command editing) state
    (if command (list "rbel command> " editing)
        (list (repl-prompt fence) input))))
```
