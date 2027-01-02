# Save channel changes

The [host](cwr.rbel.md) saves the channel directory, message details
and read positions through the same checkpoint routine. When a log
writer is present, it must accept the change before readers see it.
If the write fails, readers still see the previous checkpoint.

```rbel code
(namespace room-store)
(define-function commit--checkpoint (instance checkpoint records sends)
  ; This host writes a three-field state and cannot preserve a publication index.
  (when (cwr/entity-plan (cwr/get--graph-state instance)) (error 'expected-desktop-graph))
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
         (ref version readers data) (cwr/find--application instance thread (first state)))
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
         (ref version readers data) (cwr/find--application instance target (first state)))
    (unless (contains? readers 'scheduler)
      (with (next (+ 1 (first state)) members (append readers '(scheduler)))
        (commit--checkpoint instance next
          (list (list ref next members (record/with data 'participants members)))
          (third state))))))
(export ensure--scheduler)
```

Updating the shared directory keeps its existing readers.

```rbel code
(define-function save--directory (instance ref directory (optional receipts) (optional moves))
  (with (state (cwr/get--graph-state instance)
          row (cwr/find--application instance ref (first state))
          next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (third row)
        (let data (record/with (third (rest row)) 'directory directory)
          (if moves (record/with data 'moves moves) receipts (record/with data 'branch_receipts receipts) data)))) (third state))))
(export save--directory)

; Immutable objectives and assertions use the creation checkpoint as a local key.
(define-function append--objective (graph kind readers data)
  (with (state (cwr/get--graph-state graph)
         next (+ 1 (first state))
         ref (cwr/create--ref graph kind next)
         row (list ref next readers data))
    (when (cwr/find--application graph ref next) (error 'duplicate-resource-ref))
    (commit--checkpoint graph next (list row) (third state))
    row))
(export append--objective)

```

Summary belongs to the conversation. Keep its readers, message references
and any older directory fields intact when the host commits an edit.

```rbel code
(define-function save--summary (instance ref text revision editor)
  (with (state (cwr/get--graph-state instance)
         (_ version readers data) (cwr/find--application instance ref (first state))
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
         (_ version readers data) (cwr/find--application instance target (first state))
         next (+ 1 (first state))
         counter (record/get data 'intent_counter 0)
         bullets (map edits (function (row)
                   (if (= (first row) 0)
                       (do (set counter (+ counter 1)) (prepend (rest row) counter))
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
The [log host](../rbel-log/src/room.rs) preserves the spelling older
hosts need for large timestamps. Readers restore integers before history
or scheduling uses a timestamp.

```rbel code
(define-function read-time (time)
  (if (or (not time) (integer? time)) time
      (rbel/integer/from-text (rbel/capability "room/time-digits" time))))

(define-function posted-time (message)
  (read-time (record/get message 'posted_ms)))
(export posted-time)

(define-function stamp (instance ref time (optional files) (optional work) (optional schedule) (optional parent))
  (when time
    (with (state (cwr/get--graph-state instance)
            row (cwr/find--application instance ref (first state))
            next (+ 1 (first state)))
      (commit--checkpoint instance next
        (list (list ref next (third row)
          (let data (record/with (third (rest row)) 'posted_ms (rbel/capability "room/saved-time" time))
            (if parent (record/with data 'parent_invocation_ref parent)
                schedule (record/with data 'schedule_ref schedule)
                work (record/with data 'work_updates work)
                files (record/with data 'files files) data)))) (third state)))))
(export stamp)

```

Older rooms marked lists of files and work updates before saving them.
The host reads both formats so a retry can compare the original values
without rewriting a saved message.

```rbel code
(define-function message-files (message)
  (let files (record/get message 'files)
    (when files (rbel/capability "room/message-files" files))))
(export message-files)

(define-function work-updates (message)
  (let work (record/get message 'work_updates)
    ; Older failed replies saved the empty collection from the worker.
    (when (and work (not (identical? work 'empty-list)))
      (rbel/capability "room/work-updates" work))))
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

(define-function save--delivery (instance ref data)
  (with (state (cwr/get--graph-state instance) next (+ 1 (first state)))
    (commit--checkpoint instance next
      (list (list ref next (list (first (third ref))) data)) (third state))
    data))
(export save--delivery)

(define-function save--schedule (instance ref data)
  (with (interval (record/get data 'interval)
         saved (record/with data 'due (rbel/capability "room/saved-time" (record/get data 'due))
                 'interval (when interval (rbel/capability "room/saved-interval" interval))))
    (save--delivery instance ref saved)
    data))
(export save--schedule)
```

## Find the scopes for a conversation

Walk the current directory from the conversation to its root. A missing
parent or a cycle invalidates the whole path. The host passes these IDs
to [CWP](../../areas/cwp/grants.rbel.md) when checking a grant.

```rbel code
(define-function ancestry (directory id)
  (let path nil
    (while (> id 0)
      (when (contains? path id) (error 'invalid-ancestry))
      (let row (or (get id directory) (error 'unknown-conversation))
        (set path (prepend path id) id (third row))))
    path))
(export ancestry)
```
