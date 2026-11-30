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
scanner. The [Bel reader](repl-reader.rbel.md) parses forms. The host
assembles their source spans and calls the user evaluator.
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
from the transcript.

```rbel code runtime
(def repl-example-result (source separator status detail)
  (let prefix (if (and separator (no (id (car source) \lf))) (list (list \lf)) nil)
    (if (id status 'generated)
        (let result (list "=> " detail)
          (list (append prefix (list source (list \lf)) result) result))
        (id status 'checked)
        (list (append prefix (list source)) (list "✓"))
        (id status 'mismatch)
        (list (append prefix (list source)) (list "err> " detail))
        (list prefix (list "err> " detail)))))
```

## Split the submission into sections

The host supplies text and tokens for possible fence lines. The shared
scanner recognizes opening and closing lines. The REPL keeps those
lines as Markdown and groups the intervening text by fence kind.

```rbel code runtime
; The scanner accumulates reversed text fragments and completed sections.
(def repl-section (kind fragments)
  (list kind (repl-host 'flatten (repl-host 'reverse fragments))))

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
              (repl-let (status result) (repl-host 'read kind source)
                (if (id status 'ok)
                    (list 'ok (join (list kind source result) sections))
                    (list status result))))))))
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

(def repl-push-all (base pieces)
  (repl-host 'fold repl-push base pieces))

(def repl-code-form (state form)
  (repl-let (status output) state
    (if (id status 'error) state
        (repl-let (status value) (rbel-evaluate-form 'code form nil)
          (let output (repl-push-all output (repl-host 'loaded-output))
            (list status
              (if (id status 'error) (join (list "err> " value) output)
                  (id status 'visible) (join (list (repl-host 'render value)) output)
                  output)))))))

(def repl-run-example (state entry)
  (repl-let (transcript output separator) state
    (repl-let (source form expectation) entry
      (repl-let (status value) (rbel-evaluate-form 'example form expectation)
        (let loaded (repl-host 'loaded-output)
          (repl-let (saved display)
               (repl-example-result source separator status
                 (if (id status 'generated) (repl-host 'render value) value))
            (list (repl-push-all transcript saved)
                  (join display (repl-push-all output loaded))
                  t)))))))

(def repl-run-section (state section)
  (repl-let (transcript output) state
    (repl-let (kind source parsed) section
      (if (id kind 'text) (list (join source transcript) output)
          (id kind 'code)
          (list (join source transcript)
                (cadr (repl-host 'fold repl-code-form (list 'ok output) (car parsed))))
          (repl-let (saved displayed separator)
               (repl-host 'fold repl-run-example (list transcript output nil) (car parsed))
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
       (repl-host 'fold repl-scan (list fence nil nil) (repl-host 'lines source))
    (repl-let (status result)
         (repl-host 'fold repl-validate (list 'ok nil)
           (repl-host 'reverse (join (repl-section (repl-fence-kind next) body) sections)))
      (if (id status 'ok)
          (repl-let (saved output)
               (repl-host 'fold repl-run-section (list transcript nil) (repl-host 'reverse result))
            (list t next saved (repl-host 'reverse output)))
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
  (if (repl-host 'same-text (car line) "err> ")
      (err (repl-host 'flatten line))))

(def repl-init (source)
  (repl-let (accepted fence transcript output) (repl-submit nil nil source)
    (if accepted
        (let checked (repl-host 'fold repl-init-check nil output)
          (list fence transcript nil nil nil nil))
        (err (repl-host 'flatten (car output))))))
```

## Turn input events into terminal actions

`repl-event` updates the active buffer or requests an action. Enter
submits document input or runs the current command. The `:clear` command
clears the screen and returns to the current document prompt. A write request
carries the destination, whether it can replace the last successful
save, the transcript, and the closing line. The adapter writes the
file and reports the outcome.

```rbel code runtime
; Session state holds fence, transcript, saved path, input, command mode,
; and command input. The event result carries a terminal action and output.
(def repl-event (state event data)
  (repl-let (fence transcript path input command editing) state
    (let buffer (if command editing input)
      (if (id event 'exit) (list state 'exit nil nil)
          (id event 'escape)
          (list (list fence transcript path input (no command) nil) 'draw nil nil)
          (and (id event 'enter) command)
          (repl-let (verb target) (repl-host 'command editing)
            (let next (list fence transcript path input nil nil)
              (if (id verb ':q) (list next 'quit nil nil)
                  (id verb ':clear) (list next 'clear nil nil)
                  (id verb ':w)
                  (let destination (or target path)
                    (if destination
                        (list next 'write
                              (list destination (repl-host 'same-text destination path)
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
                           (id event 'paste) (repl-host 'fold repl-push buffer data)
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
