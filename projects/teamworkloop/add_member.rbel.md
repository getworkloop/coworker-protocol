# Expand a stopped assistant room

Lock the old log, make a consistent SQLite copy and append new versions
of all shared conversations. Keep prior readers and messages untouched. Only
publish the new file after CWR verifies every reader's history.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/common.rbel.md")
(define-function histories (db role people)
  (let p (store/open db role)
    (when (store/query p "next") (error 'pending-response))
    (let rows (map people (function (person)
                (apply append
                  (map (store/query p "directory") (function (room)
                    (store/query-fields p "history" "member" person "conversation" (first room)))))))
      (io "stop" p)
      rows)))
```

## Find the latest version of each conversation

A log entry can hold one commit or a batch of commits. Read them in
order so each conversation keeps its latest row. A commit that only
saves a retry receipt has no rows. A coworker can have a symbol such
as `builder` for a reference. Only structured references have a resource
kind in the second position.

```rbel code
(set current nil version nil suffix "")
(define-function scan (change)
  (let (op stamp rows sends) change
    (unless (identical? op 'commit) (error 'unexpected-log-entry))
    (set version stamp)
    (map rows (function (row)
      (let ref (first row)
        (when (and (pair? ref) (identical? (second ref) 'conversation))
          (set current (put ref (list row) current))))))))
(define-function inspect-log (db revision)
  (let header (log/decode--entry (record/get (first (sql db "SELECT entry FROM log WHERE position=1")) "entry"))
    (when (= (third header) (append revision "-coordination-v1"))
      (set suffix "-coordination-v1"))
    (unless (= header (list 'cwr-log-v1 'launch (append revision suffix)))
      (error 'unexpected-log-revision)))
  (map (list-values (sql db "SELECT entry FROM log WHERE position>1 ORDER BY position"))
    (function (item)
      (let entry (log/decode--entry (record/get item "entry"))
        (if (identical? (first entry) 'batch) (map (rest entry) scan) (scan entry))))))
```

## Add the member to future messages

Each conversation starts with the room members and Assistant. Insert
the new member before Assistant and keep any invited coworkers after it.
Use one version for all conversations so the join takes effect together.
Older messages keep their original readers.

```rbel code
(define-function upgrade-row (row base members joined stamp)
  (let (ref old readers data) row
    (unless (= (take readers (length base)) base) (error 'unexpected-membership))
    (with (roster (append members (drop readers (length base)))
           fields (map data (function (item)
                    (if (identical? (first item) 'participants)
                        (list 'participants roster) item))))
      (list ref stamp roster (append fields (list (list joined stamp)))))))
(define-function upgrade (people name)
  (with (original (map people text-to-symbol)
         base (append original '(assistant))
         members (append original (list (text-to-symbol name) 'assistant))
         joined (text-to-symbol (append name "-joined"))
         stamp (+ 1 version)
         rows (map current (function (entry)
                (upgrade-row (second entry) base members joined stamp))))
    (list 'commit stamp rows nil)))
```

## Verify the copy before publishing it

Use the [log codec](../rbel-log/log.rbel.md) for the new header and
commit. Reopen the staged database as the expanded room and compare
each member’s history before issuing the invitation.

```rbel code
(define-function migrate (previous target name)
  (with (old (path (third previous))
          dest (path (third target))
          stage (append dest ".staging")
          people (fourth previous))
    (when (or (path/exists? dest) (path/exists? stage) (path/exists? (invite name)) (not (path/exists? old)))
      (error 'unexpected-room-files))
    (let before (histories old (first previous) people)
      (io "backup" old stage)
      (inspect-log stage (second previous))
      (let change (upgrade people name)
        (sql stage "UPDATE log SET entry=? WHERE position=1"
          (log/encode--entry (list 'cwr-log-v1 'launch (append (second target) suffix))))
        (sql stage "INSERT INTO log(entry) VALUES (?)" (log/encode--entry change)))
      (unless (= (histories stage (first target) (fourth target)) (append before (list nil)))
        (error 'history-mismatch))
      (issue--invitation name)
      (io "rename" stage dest)
      (say "Verified original histories and empty initial history for the new member"))))
(let (directory name) arguments
  (set folder (io "resolve" directory))
  (io "lock" (path "host.lock"))
  (if (= name "justin") (migrate (first rooms) (second rooms) name)
      (= name "jose") (migrate (second rooms) (third rooms) name)
      (error 'expected-justin-or-jose)))
```
