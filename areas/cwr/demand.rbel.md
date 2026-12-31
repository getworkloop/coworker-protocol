# Live component demand

The trusted host opens one group per session, compiled plan and root ID.
A group owns a writer slot only while it has consumers. Each branch is a
projection of an ordered relationship, optionally filtered by a visible
column. The group shares identical branch windows across consumers.
All reads run on the serial writer. Diagnostics belong to trusted tests,
since even a count of inaccessible candidates can disclose information.

```rbel code
(namespace cwr)
(require "live-query.rbel.md")
(require "entity-expressions.rbel.md")

(define-function note--work (meter event)
  (when meter (bel/xar meter (prepend (first meter) event))))

; Never derive an unrelated column (in particular a relationship count).
; Filters on derived fields use the same visibility interpreter as queries.
(define-function demand-field (actor definition data key)
  (if (get key (record/get definition 'derived))
      (let fields (cwp/entity-columns definition)
        (get key (cwr/project--derived fields (record/get definition 'derived)
          (filter data (function ((name value)) (get name fields)))
          (function (name) (cwr/column-visible? actor definition data data name))
          nil key)))
      (and (get key (cwp/entity-columns definition))
           (cwr/column-visible? actor definition data data key))
      (list key (record/get data key))))

(define-function matches--demand (actor definition data predicate meter)
  (or (not predicate)
      (do (note--work meter 'predicate)
          (= predicate (demand-field actor definition data (first predicate))))))

; Offer update intents only for committed roles and operation grants.
; A picker still has to supply valid input. Unknown guards fail closed.
(define-function offer--update? (session grants actor data spec action)
  (and (= 'update (record/get spec 'mode))
       (identical? actor (record/get data (record/get spec 'allow)))
       (safe (cwr/authorize--operation session 'write-entities grants))
       (safe (cwr/authorize--operation session action grants))
       (let form (record/get spec 'require)
         (or (not form)
             (safe (cwr/evaluate--expression form data nil actor nil nil))
             (and (= 'and (first form)) (= 3 (length form))
                  (= 'participant? (first (third form)))
                  (= 'input (first (second (third form))))
                  (safe (cwr/evaluate--expression (second form) data nil actor nil nil)))))))

(define-function demand-data (session grants actor definition data fields meter)
  (let result nil
    (each key fields
      (note--work meter key)
      (let field
        (if (= key 'available)
            (list key (map (filter (record/get definition 'mutations)
                        (function ((action spec))
                          (offer--update? session grants actor data spec action))) first))
            (demand-field actor definition data key))
        ; Participant links expose the authorized local identity.
        ; Format that identity without a directory lookup.
        (when field
          (bel/push (if (and (get key (record/get definition 'relationships))
                             (second field) (symbol? (second field)))
                        (list key (record/create 'name (symbol-to-text (second field))))
                        field) result))))
    (reverse result)))
```

## Walk a window

Offset counts visible matches from the newest end. Prepending restores
posting order within the window. Keep dependencies on denied candidates
and skipped rows, since either can change which rows occupy a slot.
Reuse the endpoint entry for projection. Never build the whole posting.
An unselective filter or a deep offset can still require a long scan.

```rbel code
(define-function demand-window (session grants graph actor plan root entry branch window reads meter)
  (with ((alias revision fields predicate guard) branch
         (offset remaining) window
         link (or (cwr/pinned-link plan revision) (error 'unknown-relationship))
         target (record/get link 'target)
         definition (cwp/pinned-definition (cwr/compiled--schema plan) (record/get link 'to))
         rows nil revisions nil)
    (unless (and (= revision (cwp/revision-ref link))
                 (= (record/get link 'from) (cwr/row-pin (first entry)))
                 (= (second root) (record/get link 'source))
                 (record/get link 'ordered-many))
      (error 'incompatible-query-link))
    (when (cwr/visible-entry graph actor root (second root) link nil entry)
      (note--work meter 'relationship)
      (let pending (first (record/get (second entry) (record/get link 'ordered-many)))
        (while (and pending (> remaining 0))
          (note--work meter 'candidate)
          (with (key (bel/pop pending)
                 child (cwr/visible-entry graph actor key target link reads)
                 data (third (rest (first child))))
            (when (and child (= root (record/get (third child) (record/get link 'inverse-one)))
                       (matches--demand actor definition data predicate meter))
              (if (> offset 0) (set offset (- offset 1))
                  (do (note--work meter 'project)
                      (bel/push (list key (cwr/row-address (first child))) revisions)
                      (bel/push (prepend (demand-data session grants actor definition data fields meter)
                                         (list 'identity key)) rows)
                      (set remaining (- remaining 1))))))))
      (list (list alias rows) revisions))))
```

## Share active branches

A request is a record of `(alias (offset size))` pairs. An empty
request still watches the header. Cache entries belong to one group,
one parameter tuple and one uninterrupted sequence of writer commits.
Dropping a request also drops its watches. Revocation retires the group.
Read the root revision with `(lease 'revision)` and the current child
revision map with `(lease 'revisions)`. These metadata reads reauthorize
and reject a stale generation. A revision change alone does not cause
the renderer to receive a duplicate projection.

```rbel code
(define-function refresh--demand (session grants compiled root actor graph requests previous records before meter)
  (with ((pin fields branches) compiled
         state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         definition (cwp/pinned-definition (cwr/compiled--schema plan) pin)
         (old config header cached) (or previous (list nil nil nil nil))
         stable (and old (identical? config (first graph))
                     (identical? plan (cwr/entity-plan old))
                     (or (identical? state old) (and records (identical? old before))))
         reuse (and stable (not (cwr/affected? state (list root) records)))
         entry (if reuse (first header)
                   (do (note--work meter 'root)
                       (cwr/visible-entry graph actor root (second root))))
         visible (and entry definition (= pin (cwr/row-pin (first entry))))
         data (third (rest (first entry)))
         base (if reuse (second header)
                  (when visible (demand-data session grants actor definition data fields meter)))
         next nil)
    (when visible
      (each request requests
        (with ((alias window) request branch (get alias branches)
               prior (when reuse (get request cached)))
          (if (and prior (not (cwr/affected? state (second prior) records)))
              (bel/push prior next)
              (when (matches--demand actor definition data (first (drop branch 4)) meter)
                (with (reads (list nil)
                       pair (demand-window session grants graph actor plan root entry branch window reads meter))
                  (when pair (bel/push (list request (first reads) (first pair) (second pair)) next))))))))
    (list state (first graph) (list (when visible entry) base) next)))

(define-function open--demand (session grants compiled id (optional meter))
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         schema (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph)))
         root (cwr/create--ref graph (cwp/definition-kind schema (first compiled)) id)
         consumers nil previous nil cancel nil closed nil generation 0
         authorize (function ()
                     (let (reader instance) (cwr/authorize--operation session 'read-resource grants)
                       (unless (and (identical? reader actor) (identical? graph instance))
                         (error 'invalid-session))))
         stop (function ()
                (when cancel (cancel) (note--work meter 'unsubscribe))
                (set cancel nil previous nil))
         refresh
         (function (records before)
           (set generation (+ generation 1))
           (if (not consumers) (stop)
               (try reason
                 (do (authorize)
                     (let requests nil
                       (each (windows receive last) consumers
                         (each request windows
                           (unless (contains? requests request) (bel/push request requests))))
                       (set previous (refresh--demand session grants compiled root actor graph
                                       requests previous records before meter)))
                     (with ((state config header cache) previous token generation)
                       (each consumer consumers
                         (when (= generation token)
                           (with ((windows receive last) consumer
                                  value (append (second header)
                                          (filter (map windows
                                            (function (request) (third (get request cache))))
                                            (function (pair) pair))))
                             (unless (= last (list value))
                               (authorize)
                               (bel/xar (rest (rest consumer)) (list value))
                               (safe (receive 'ok (first state) value))))))))
                 (let retired consumers
                   (set consumers nil closed t)
                   (stop)
                   (each (windows receive last) retired
                     (safe (receive 'unavailable (first (cwr/get--graph-state graph)) nil))))
                 nil))))
    (function (receive)
      (when closed (error 'unavailable))
      (let consumer (list nil receive nil)
        (function (windows)
          (if (contains? '(revision revisions) windows)
              (when (and previous (second consumer) (not closed))
                (authorize)
                (unless (and (identical? (first previous) (cwr/get--graph-state graph))
                             (identical? (second previous) (first graph)))
                  (error 'stale-entity-index))
                (if (= windows 'revision)
                    (cwr/row-address (first (first (third previous))))
                    (map (first consumer)
                      (function (request)
                        (list (first request)
                              (first (drop (get request (first (drop previous 3))) 3)))))))
              (= windows 'release)
              (when (second consumer)
                (bel/xar (rest consumer) nil)
                (set consumers (filter consumers (function (c) (not (identical? c consumer)))))
                (refresh nil nil))
              (when (and (second consumer) (not closed))
                (unless (and (record? windows)
                             (all? windows (function ((alias window))
                               (and (get alias (third compiled)) (= 2 (length window))
                                    (all? window (function (n) (and (integer? n) (>= n 0))))))))
                  (error 'invalid-demand-window))
                (unless (find consumers (function (c) (identical? c consumer)))
                  (bel/push consumer consumers))
                (bel/xar consumer windows)
                (unless cancel (note--work meter 'subscribe) (set cancel (cwr/watch--writer graph refresh)))
                (refresh nil nil))))))))
(export open--demand)
```

## Share demand between hosts

A scope belongs to one session and grant set. Use the same scope for
independent mounted consumers of the same plan. Only leases keep an
entry in this table. Never put a scope in presentation state.

```rbel code
(define-function demand-scope (session grants meter)
  (let active nil
    (function (plan id receive)
      (with (key (list plan id)
             prior (get key active)
             group (or (second prior) (open--demand session grants plan id meter))
             slot (or prior (list key group 0))
             lease (group receive)
             released nil)
        (unless prior (bel/push slot active))
        (bel/xar (rest (rest slot)) (+ 1 (third slot)))
        (function (request)
          (unless released
            (when (= request 'release)
              (set released t)
              (bel/xar (rest (rest slot)) (- (third slot) 1))
              (when (= 0 (third slot))
                (set active (filter active (function (item) (not (identical? item slot)))))))
            (lease request)))))))
(export demand-scope)
```
