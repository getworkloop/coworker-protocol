# A personal conversation

The host selects the graph from a verified session. Its journal records only
accepted commands, in order. The private worker holds disposable CWR sessions.
A cold worker runs exactly the same mutations as the live one. A reply names
its committed source, even if a second send arrived while inference ran.

```rbel code
(namespace first-app)
(require "~@/projects/conversations/pack.rbel.md")
(require "~@/projects/intents/views.rbel.md")
(require "~@/projects/workloop/app.rbel.md")

; Share a live projection until the last mount of this surface leaves.
; The callback holds only CWR-authorized data, never an input from the browser.
(define-function demand (user)
  (let slots nil
    (function (surface ref)
      (if ref
          (with (name (if surface '~intent-detail '~intent-card)
                 key (list surface ref)
                 old (find slots (function (slot) (= key (first slot)))))
            (unless old
              (with (latest nil
                     cancel (intents/subscribe user ref name
                       (function (status at value)
                         (set latest (when (= status 'ok) value)))))
                (set old (list key (function () latest) cancel))
                (bel/push old slots)))
            ((second old)))
          (do
            (each slot slots
              (when (= surface (first (first slot))) ((third slot))))
            (set slots (filter slots (function (slot) (not (= surface (first (first slot))))))))))))

(define-function fresh (space)
  (with (graph (conversations/fresh space intents/schema)
         user (cwr/open--session graph 'visitor)
         worker (cwr/open--session graph 'coworker))
    (intents/initialize user)
    (list user worker (list space 'conversation 0) (demand user))))

(define-function apply-event (state event)
  (with ((user worker room project) state
         space (first room)
         (op key text source objective deadline criteria) event)
    (if (= op "send")
        (record/get (conversations/send user room
          (record/create 'send_id key 'text text) '(visitor)) 'message_ref)
        (= op "reply")
        (with (ref (list space 'message (rbel/integer/from-text source))
               intent (when objective
                 (intents/establish user ref
                   (record/create 'objective objective 'deadline deadline 'criteria criteria) 'coworker)))
          (conversations/send worker room
            (record/create 'send_id key 'text text 'reply_to ref 'embed_ref intent) '(coworker))
          nil)
        (= op "edit")
        (do (intents/edit-deadline user (list space 'intent (rbel/integer/from-text source))
                                   (rbel/integer/from-text key) text)
            nil)
        (error 'unknown-event))))
```

## Render a fresh authorized selection

The standing intent can act on a committed visitor message only. A private
worker may disclose visitor messages to Gemini through Google Vertex AI. Only
previously answered turns under this grant in the same personal
conversation can accompany a follow-up.

```rbel code
(define-function screen (state view)
  (with ((user worker room project) state
         (detail provisional status) view
         messages (conversations/transcript user room '(visitor))
         refs (filter (map messages (function (row) (record/get row 'embed_ref)))
                      (function (ref) ref)))
    (if detail
        (let target (list (first room) 'intent (rbel/integer/from-text detail))
          (unless (contains? refs target) (error 'missing-intent))
          (workloop/detail (project detail target)))
        (workloop/root messages
          (map refs (function (ref) (project nil ref)))
          provisional
          (if (= status "pending") 'pending (= status "busy") 'busy (= status "failed") 'failed
              (= status "exhausted") 'exhausted (= status "unavailable") 'unavailable)))))

(define-function run (space previous events view)
  (with (state (or previous (fresh space)) sent nil)
    (each event events (set sent (apply-event state event)))
    (list state (if (= "release" (first view))
                    (do ((third (rest state)) (second view) nil) "")
                    view (rbel/capability "transport" (screen state view)) "")
          (if sent (rbel/integer/to-text (third sent)) "")
          (if (and sent
              (workloop/activation
                (record/with (cwr/read--resource (second state) sent) 'message_ref sent)))
              "vertex-gemini" "")
          (record/get workloop/application 'address) (record/get workloop/application 'title))))
(export run)
```
