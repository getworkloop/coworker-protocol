# From passages to trial criteria

A round replays the host’s ordered marks against its frozen excerpts. The
sample index and Unicode offsets identify the exact passage within that round.
The same mark index always names the same passage when the log grows.
Offsets use decimal text so pack expansion avoids traversing large Bel numbers.

```rbel code=atlas-passages
(namespace nil)
(load "~@/areas/cwr/runtime.rbel.md")

(def atlas/passages (excerpts marks index)
  (if marks
      (let (sample start end quote score comment feature) (car marks)
        (if (no (= quote (car excerpts)))
            (err 'passage-changed))
        (cons
          (list (sym (append "passage-" (rbel/integer/to-text index)))
            (record/create 'readers '(randall)
              'data (record/create 'sample sample 'index index 'quote quote
                                   'start start
                                   'end end)))
          (atlas/passages (cdr excerpts) (cdr marks) (+ 1 index))))))

(def atlas/record-grades (excerpts marks)
  (withs (passages (atlas/passages excerpts marks 0)
          reader (cwp/define--coworker
                   '((ref randall) (integrations ((room rbel-session session)))
                     (default_integration room)))
          pack (cwp/define--pack
                 (record/create 'ref 'atlas 'parameters nil 'resources passages
                                'capabilities '(read-resource) 'coworkers (list reader)))
          graph (cwr/create--graph pack 'randall
                  '((ref round) (runtime_ref local) (parameters nil)
                    (grants ((read randall (read-resource)))))
                  '((rbel-session session nil)))
          session (cwr/open--session graph 'randall))
    (bel/map (fn ((slot template) (sample start end quote score comment feature))
           (let subject (cwr/get--graph-resource-ref graph slot)
             (let ref (cwr/grade--resource session subject score comment feature)
               (record/with (cwr/read--resource session ref)
                            'grade_ref ref 'passage (cwr/read--resource session subject)))))
         passages marks)))
```

The feature is the reader’s label, not an inference about the words. Suggest
a question only when the same judgment recurs across different takes. Include
every opposing example. The reader can revise or reject any question.

```rbel code=atlas-criteria
(def atlas/mark-indices (grades)
  (map grades (fn (grade) (record/get (record/get grade 'passage) 'index))))

(def atlas/repeats? (grades)
  (> (len (dedup (map grades (fn (grade) (record/get (record/get grade 'passage) 'sample))))) 1))

(def atlas/propose (grades criterion)
  (let (feature question) criterion
    (withs (matches (filter grades (fn (grade) (= feature (record/get grade 'rubric_ref))))
            likes (filter matches (fn (grade) (> (record/get grade 'score) 0)))
            dislikes (filter matches (fn (grade) (< (record/get grade 'score) 0))))
      (if (atlas/repeats? likes)
          (list feature question (atlas/mark-indices likes) (atlas/mark-indices dislikes))
          (atlas/repeats? dislikes)
          (list feature question (atlas/mark-indices dislikes) (atlas/mark-indices likes))))))

(def atlas/assess (excerpts marks)
  (if marks
      (let grades (atlas/record-grades excerpts marks)
        (filter
          (map '(("Opening" "Does the opening give readers a reason to care about this organization?")
                 ("Explanation" "Can readers explain how a decision produced a result?")
                 ("Detail" "Does a specific detail make the organization easier to understand?")
                 ("Ending" "Does the ending leave readers with a question worth pursuing?"))
               (fn (criterion) (atlas/propose grades criterion)))
          (fn (item) item)))))
```
