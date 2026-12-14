# Rehearse the blind comparison offline

Use a fresh temporary database. The answers here are scripted test
fixtures. They carry a test identity, never Randall's.

```rbel code=blind-check
(namespace scenarios)
(load "blind.rbel.md")
(def pretend (role evidence instructions model)
  (if (id role 'scheduler) '(("reason" "Maple minimizes walking."))
      (id role 'dan-person) '(("preference" "Whiteboard"))
      (id role 'alice-person) '(("preference" "Virtual"))
      (id role 'chief) '(("index" 2) ("reason" "Cedar has the whiteboard."))
      (id role 'reviewer)
        (do (if (or (record/get evidence 'model) (record/get evidence 'origin)
                    (record/get evidence 'policy) (record/get evidence 'plan))
                (err 'unexpected-evidence))
            '(("score" 2) ("reason" "Good choice.") ("preferences" "yes") ("explanation" "yes")))
      (err 'unknown-role)))
(def office/test--batch (path)
  (scenarios/office/save--comparison path '("test") 1 pretend)
  (let item (cwr/next--case path t)
    (scenarios/office/check--result 'blind-until-finished
      (list (= item (cwr/next--case path)) (len item)
            (safe (cwr/read--experiment path))
            (safe (cwr/answer--case path item 'test-human 4))) '(t 2 nil nil))
    (cwr/answer--case path item 'test-human -3 "Would regret this.")
    (scenarios/office/check--result 'cannot-reuse-reply
      (safe (cwr/answer--case path item 'test-human 1)) nil))
  (cwr/answer--case path (cwr/next--case path) 'test-human 0)
  (cwr/answer--case path (cwr/next--case path) 'test-human nil)
  (cwr/regrade--experiment path 'test-grader 'second-v1
    (fn (packet) (record/create 'score (if (record/get packet 'decision) -1 0))))
  (withs (archive (cwr/read--experiment path)
          cases (record/get archive 'cases)
          report (cwr/compare--reviews archive)
          total (fn (key) (len (append (record/get (record/get report 'ordinary) key)
                                        (record/get (record/get report 'flawed) key)))))
    (scenarios/office/check--result 'misses-and-skips-stay-distinct
      (list (cwr/next--case path)
        (len (record/get (record/get report 'ordinary) 'scores))
        (len (record/get (record/get report 'flawed) 'scores))
        (total 'missed) (total 'severe) (total 'ungradable) (total 'missing)
        (map cases (fn (item) (map (record/get item 'reviews) (fn (g) (record/get g 'score))))))
      '(nil 2 1 1 1 1 1 ((2 -1) (2 -1) (2 -1))))))
(export office/test--batch)
```

```sh
dir=$(mktemp -d)
./coworkers/bin/rbel --eval-with areas/cwr/scenarios/office/blind-check.rbel.md \
  "(scenarios/office/test--batch \"$dir/review.sqlite\")"
```
