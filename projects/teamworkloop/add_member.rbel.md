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

The SQLite log stores the original tagged JSON records. Match that
format for the new revision so existing readers can replay both versions.

```rbel code
(define-function tag (name) (list 'array "symbol" name))
(define-function number-tag (n) (list 'array "integer" (rbel/integer/to-text n)))
(define-function packed values (append '(array "list") values))
(set current nil version nil)
(define-function scan (change)
  (let (_ kind op stamp rows sends) change
    (unless (= op (tag "commit")) (error 'unexpected-log-entry))
    (set version stamp)
    (unless (identical? rows 'null)
      (map (drop rows 2) (function (row) (let ref (third row)
        (when (= (fourth ref) (tag "conversation"))
          (set current (put ref (list row) current)))))))))
(define-function inspect-log (db revision)
  (let header (decode (field (first (sql db "SELECT entry FROM log WHERE position=1")) "entry"))
    (unless (= header (packed (tag "cwr-log-v1") (tag "launch") revision))
      (error 'unexpected-log-revision)))
  (map (list-values (sql db "SELECT entry FROM log WHERE position>1 ORDER BY position"))
    (function (item)
      (let entry (decode (field item "entry"))
        (if (= (third entry) (tag "batch")) (map (rest (drop entry 2)) scan) (scan entry))))))
(define-function upgrade-row (people name row)
  (let (_ kind ref old readers data) row
    (let base (apply packed (map (append people '("assistant")) tag))
      (unless (= (take readers (length base)) base) (error 'unexpected-membership))
      (with (stamp (number-tag (+ 1 (rbel/integer/from-text (third version))))
            roster (append (apply packed (map (append people (list name "assistant")) tag))
                           (drop readers (length base)))
            fields (map (drop data 2) (function (item)
                     (if (= (third item) (tag "participants"))
                         (packed (tag "participants") roster) item)))
            body (apply packed (append fields (list (packed (tag (append name "-joined")) stamp)))))
      (packed ref stamp roster body)))))
(define-function upgrade (people name)
  (let rows (map current (function (entry) (upgrade-row people name (second entry))))
    (packed (tag "commit") (fourth (first rows)) (apply packed rows) 'null)))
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
          (encode (packed (tag "cwr-log-v1") (tag "launch") (second target))))
        (sql stage "INSERT INTO log(entry) VALUES (?)" (encode change)))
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
