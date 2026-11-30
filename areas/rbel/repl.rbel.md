# RBel document REPL

Each submission continues the previous fence. An opening or closing line is
saved as Markdown. Between those lines, the shared fence scanner's descriptor
determines whether the body is code, examples, or plain text.

The RBel session validates the entire submission before committing the new
fence or running any forms. Host operations tokenize fence lines, read and
evaluate forms, iterate over long lists, and write transcript fragments.

```rbel code runtime
(def repl-bind-fields (names fields body)
  (if names
      `(let ,(car names) (car ,fields)
         ,(repl-bind-fields (cdr names) `(cdr ,fields) body))
      body))

(mac repl-let (names value body)
  `(let repl-fields ,value
     ,(repl-bind-fields names 'repl-fields body)))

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

(def repl-validate (state section)
  (repl-let (status sections) state
    (if (no (id status 'ok)) state
        (repl-let (kind source) section
          (if (id kind 'text) (list 'ok (join section sections))
              (repl-let (status result) (repl-host 'read kind source)
                (if (id status 'ok)
                    (list 'ok (join (list kind source result) sections))
                    (list status result))))))))

(def repl-push (base item) (join item base))

(def repl-push-all (base pieces)
  (repl-host 'fold repl-push base pieces))

(def repl-code-form (state form)
  (repl-let (status output) state
    (if (id status 'error) state
        (repl-let (status detail) (repl-host 'code form)
          (list status (if (id status 'error)
                           (join (list "err> " detail) output)
                           (if detail (join detail output) output)))))))

(def repl-run-example (state entry)
  (repl-let (transcript output separator) state
    (repl-let (source form expectation) entry
      (repl-let (status detail) (repl-host 'example form expectation)
        (repl-let (saved display) (repl-example-result source separator status detail)
          (list (repl-push-all transcript saved) (join display output) t))))))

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

; Input buffers are reversed UTF-8 bytes. The terminal adapter decodes keys
; and normalizes paste line endings before emitting events.
(def repl-backspace (bytes)
  (if (and bytes (repl-host 'continuation-byte (car bytes)))
      (repl-backspace (cdr bytes))
      (cdr bytes)))

(def repl-init (scratch example-line)
  (list (rbel-fence-line example-line nil) (list scratch) nil nil nil nil))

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
                  (id verb ':w)
                  (let destination (or target path)
                    (if destination
                        (list next 'write
                              (list destination (repl-host 'same-text destination path)
                                    transcript (repl-closing-line fence))
                              nil)
                        (list next 'newline (list (list "err> write needs a file path")) nil)))
                  (list next 'newline (list (list "err> commands: :w [path], :q")) nil))))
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

## Planned build order

Move the remaining REPL behavior into RBel. Keep terminal access and file writes
behind host operations that the RBel session calls.

1. **Define the reader and evaluator boundary.** Give RBel reader results that
   distinguish a complete form, incomplete input, and invalid syntax. Return
   the consumed source span so the REPL can preserve whitespace and comments.
   Give the session a way to evaluate a user form and receive either a value or
   an error while keeping session bindings separate from user bindings.
2. **Build a terminal-free submission function.** Take session state and
   submitted text and return the next state and display actions. Move fence
   state, subdivision of submissions, evaluation order, and transcript updates
   into this function. Check the syntax of a submission before evaluating any
   of it. Once evaluation begins, retain definitions from forms that succeed
   before an evaluation error. Store transcript chunks so each submission
   can append without copying the full transcript.
3. **Verify with transcripts before wiring up the terminal.** Start with a
   multiline paste that defines a value and ends in an unfinished form.
   Confirm the definition waits until the form is completed, then check the
   resulting output and saved text. Cover a syntax error, an evaluation error
   after a successful definition, and a long paste for stack and text handling.
4. **Move the interactive loop and commands into RBel.** Let RBel interpret
   input events, manage the edit buffer, and decide when to submit, redraw,
   save, or quit. Let Rust handle terminal configuration, raw input decoding,
   drawing, and file writes. Return write success or failure to RBel so it
   remembers a path only after a successful save.
5. **Verify through the normal launcher.** Open a fence, define a value across
   submissions, close the fence, and save. Check the transcript, try a failed
   save followed by a successful one, and confirm quitting restores the
   terminal.
