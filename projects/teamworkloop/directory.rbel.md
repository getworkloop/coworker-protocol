# Save channel changes

The [host](cwr.rbel.md) saves the channel directory, message details
and read positions through the same checkpoint routine. When a log
writer is present, it must accept the change before readers see it.
If the write fails, readers still see the previous checkpoint.

```rbel code
(namespace launch-store)
(define-function commit--checkpoint (instance checkpoint records sends)
  (with (cell (second instance)
          before (bel/car cell)
          after (list checkpoint (append records (second before)) sends))
    (when (bel/cdr cell) ((second cell) checkpoint records sends (third before)))
    (bel/xar cell after)))


```

Older rooms store the channel directory on the first conversation.
Before inviting a responder there, move the directory to a resource
with its original readers. Both changes share the invitation transaction.
The new participant cannot read other channel names or creation receipts.

```rbel code
(define-function separate--directory (instance thread)
  (with (state (cwr/get--graph-state instance)
         (ref version readers data) (cwr/find--record instance thread (first state)))
    (unless (record/get data 'directory_ref)
      (with (next (+ 1 (first state))
             directory (cwr/create--ref instance 'directory next))
        (commit--checkpoint instance next
          (list (list directory next readers (record/create 'directory (record/get data 'directory)))
                (list thread next readers (record/with data 'directory nil 'directory_ref directory)))
          (third state))))))
(export separate--directory)

; Join on first delivery, including rooms created before Scheduler existed.
; Leave earlier messages and their readers intact.
(define-function ensure--scheduler (instance target)
  (with (state (cwr/get--graph-state instance)
         (ref version readers data) (cwr/find--record instance target (first state)))
    (unless (contains? readers 'scheduler)
      (with (next (+ 1 (first state)) members (append readers '(scheduler)))
        (commit--checkpoint instance next
          (list (list ref next members (record/with data 'participants members)))
          (third state))))))
(export ensure--scheduler)
```

Updating the shared directory keeps its existing readers.

```rbel code
(define-function save--directory (instance ref directory)
  (with (state (cwr/get--graph-state instance)
          row (cwr/find--record instance ref (first state))
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (record/with (third (rest row)) 'directory directory))) (third state))))
(export save--directory)

```

Summary belongs to the conversation. Keep its readers, message references
and any older directory fields intact when the host commits an edit.

```rbel code
(define-function save--summary (instance ref text revision editor)
  (with (state (cwr/get--graph-state instance)
         (_ version readers data) (cwr/find--record instance ref (first state))
         next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next readers
        (record/with data 'summary text 'summary_revision revision 'summary_editor editor)))
      (third state))))
(export save--summary)
```

Save a snapshot with its original readers at the same checkpoint as the
current intent. The checkpoint number is the revision in a citation.
The counter survives clearing all bullets.

```rbel code
(define-function save--intent (instance target edits editor)
  (with (state (cwr/get--graph-state instance)
         (_ version readers data) (cwr/find--record instance target (first state))
         next (+ 1 (first state))
         counter (record/get data 'intent_counter 0)
         bullets (map edits (function (row)
                   (if (= (first row) 0)
                       (do (set counter (+ counter 1)) (append (list counter) (rest row)))
                       row)))
         snapshot (record/create 'conversation_ref target 'revision next 'editor editor 'bullets bullets)
         ref (cwr/create--ref instance 'intent next))
    (commit--checkpoint instance next
      (list (list ref next readers snapshot)
            (list target next readers (record/with data 'intent snapshot 'intent_counter counter)))
      (third state))
    snapshot))
(export save--intent)
```

A post keeps its timestamp and any attached files with the message.
Older hosts replay large millisecond values as a symbol and decimal text.
Keep that spelling in saved records so a room can move back to an older
host. Readers restore integers before history or scheduling uses a timestamp.

```rbel code
(define-function read-time (time)
  (if (or (not time) (integer? time)) time
      (and (pair? time) (identical? (first time) 'number))
      (rbel/integer/from-text (second time))
      (error 'invalid-saved-time)))

(define-function posted-time (message)
  (read-time (record/get message 'posted_ms)))
(export posted-time)

(set last-unary (rbel/integer/from-text "65535"))
(define-function saved-time (time)
  (if (and (integer? time) (or (> time last-unary) (< time (- 0 last-unary))))
      (list 'number (rbel/integer/to-text time))
      time))

(define-function stamp (instance ref time (optional files) (optional work) (optional schedule))
  (when time
    (with (state (cwr/get--graph-state instance)
            row (cwr/find--record instance ref (first state))
            next (+ 1 (first state)))
      (commit--checkpoint instance next
        (list (list ref next (third row)
          (let data (record/with (third (rest row)) 'posted_ms (saved-time time))
            (if schedule (record/with data 'schedule_ref schedule)
                work (record/with data 'work_updates work)
                files (record/with data 'files files) data)))) (third state)))))
(export stamp)

```

Current messages store a list of files. Older logs marked both the list
and each row with `array`. Remove those markers on read so a retry can
compare the original files without rewriting the saved message.

```rbel code
(define-function message-files (message)
  (let files (record/get message 'files)
    (if (and files (identical? (first files) 'array))
        (map (rest files) rest)
        files)))
(export message-files)
```

Older logs marked the work update list with `array`. Remove just that
marker so clients see the same `work-v1` list for old and new messages.

```rbel code
(define-function work-updates (message)
  (let work (record/get message 'work_updates)
    (if (and (pair? work) (identical? (first work) 'array)) (rest work) work)))
(export work-updates)
```

Only the reader who advanced a read position can see that position.

```rbel code
(define-function save--position (instance ref actor through)
  (with (state (cwr/get--graph-state instance)
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (list actor) (record/create 'through through))) (third state))))
(export save--position)
```

A schedule belongs to its requester. Only its labeled source and reply
become shared with conversation readers when it runs. The log carries
intervals as decimal text with a number marker even for short intervals.
Read both times together so updates and retries use the same units.

```rbel code
(define-function read--schedule (data)
  (record/with data 'due (read-time (record/get data 'due))
                    'interval (read-time (record/get data 'interval))))
(export read--schedule)

(define-function save--schedule (instance ref data)
  (with (state (cwr/get--graph-state instance) next (+ 1 (first state))
         interval (record/get data 'interval)
         saved (record/with data 'due (saved-time (record/get data 'due))
                 'interval (when interval (list 'number (rbel/integer/to-text interval)))))
    (commit--checkpoint instance next
      (list (list ref next (list (first (third ref))) saved)) (third state))
    data))
(export save--schedule)
```

The host resolves schedule requests without a provider turn. Mark the
source in the same batch as its confirmation or clarification.

```rbel code
(define-function handled (instance ref)
  (with (state (cwr/get--graph-state instance)
         row (cwr/find--record instance ref (first state))
         next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (record/with (third (rest row)) 'handled_locally t))) (third state))))
(export handled)
```
