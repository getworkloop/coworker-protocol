# Workloop

Open a personal conversation before asking for credentials. The publishing
graph can serve the same application definition to every visitor. The host
passes only the current session's authorized transcript and linked intents
to the root, never the graph, grant handles or credential material.

## Application and standing intent

The application has a stable address. The publishing graph installs this
revision once. Personal graphs need only the conversation and intent packs.
The standing instruction is scoped to one personal conversation per graph.
It grants neither permission to disclose messages nor authority to spend.

```rbel code
(namespace workloop)
(bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
(require "~bfds")
(require "~@/areas/cwr/entity-index.rbel.md")
(set application
  '((address "cwp://01950000-0000-7000-8000-000000000100")
    (title "Workloop") (root ~personal) (participant coworker)
    (standing answer-personal-message)))
(export application)

(set participation
  '((ref answer-personal-message) (revision 1) (assigned coworker)
    (activate message-committed) (author visitor) (deduplicate message_ref)
    (purpose "Help the person decide what to do next.")
    (outcome "Answer the request directly with concrete advice grounded in the conversation.")
    (constraints "Record an open objective only when asked. Never claim to have performed outside work.")
    (verify "A relevant reply links to the original message. A saved message alone is insufficient.")))
(export participation)

(define-function activation (message)
  (when (and (= (record/get message 'author_ref) (record/get participation 'author))
             (record/get message 'message_ref))
    (record/create 'intent (record/get participation 'ref)
                   'revision (record/get participation 'revision)
                   'message_ref (record/get message 'message_ref))))
(export activation)

(set definition 'cwp://01950000-0000-7000-8000-000000000101@01950000-0000-7000-8000-000000000102)
(set pack
  (cwp/define--pack
    (record/create 'ref 'workloop 'applications (list application)
      'standing_intents (list participation)
      'entity_schema
      (record/create 'relationships nil 'types
        (record/create 'application
          (record/create 'publisher 'workloop
            'pin (record/create 'type_ref 'cwp://01950000-0000-7000-8000-000000000101
                                'definition_ref definition)
            'fields '((address text) (title text) (root symbol)
                      (participant symbol) (standing symbol))))))))
(export pack)

(define-function publish (session readers grants)
  (cwr/write--entity-revisions session
    (list (list 'cwp://01950000-0000-7000-8000-000000000100@01950000-0000-7000-8000-000000000103
                definition application readers)) grants))
(export publish)
```

## The first turn

The generic browser owns the draft until the send commits. It handles Enter,
pending controls, transport errors and the trusted passkey ceremony.
Show the disclosure before sending. Claim becomes useful once there is work
to keep. A returning visitor can sign in from the first frame.

```rbel code
(define-component ~header ((provisional boolean) (messages (many record)))
  <~bfds/Inline '((justify between))>
    <~bfds/Heading> (record/get application 'title) </~bfds/Heading>
    (if provisional
        <~bfds/Inline '((gap sm))>
          (when messages
            <~bfds/Button '((capability "passkey.create") (variant secondary))>
              "Save with a passkey"
            </~bfds/Button>)
          <~bfds/Button '((capability "passkey.get") (variant ghost))>
            "Sign in"
          </~bfds/Button>
        </~bfds/Inline>
        <~bfds/Badge> "Signed in" </~bfds/Badge>)
  </~bfds/Inline>)

(define-component ~composer ()
  <~bfds/Stack '((key "composer") (gap sm))>
    <~bfds/TextArea '((field "draft") (label "Message your coworker")
                     (autoFocus t) (onSubmit "send")
                     (placeholder "What would you like help with?")) />
    <~bfds/Inline '((justify between) (gap md))>
      <~bfds/Text '((variant muted))>
        "Lab only. Sending shares your message and recent turns with Gemini on Google Vertex AI. Use test data."
      </~bfds/Text>
      <~bfds/Button '((onClick "send") (field "draft") (variant primary)
                     (pendingLabel "Sending…"))> "Send" </~bfds/Button>
    </~bfds/Inline>
  </~bfds/Stack>)

(define-function feedback (status)
  (if (= status 'pending) "Message saved. Your coworker is thinking…"
      (= status 'exhausted) "Message saved. Sponsored replies have run out. You can still send messages and edit your work."
      (= status 'busy) "Message saved. Gemini is busy. Wait for the current reply before sending again."
      (= status 'failed) "Message saved. Your coworker couldn’t reply. Try asking again."
      (= status 'unavailable) "Message saved. Replies are unavailable. You can still send messages and edit your work."))
```

## Linked work

Resolve embeds by full identity against the current projection. Missing
or revoked targets disappear. The list uses the same records as the cards.
Load the intents views before rendering linked work.

```rbel code
(define-function row-id (ref) (rbel/integer/to-text (third ref)))

(define-function sidebar (intents)
  (when intents
    (render/tree
      <~bfds/Stack '((gap sm))>
        <~bfds/Heading '((variant secondary))> "Your work" </~bfds/Heading>
        (map intents (function (intent)
          (let id (row-id (record/get intent 'ref))
            <~bfds/Button `((key ,id) (variant ghost)
                           (onClick ,(append "open-intent/" id)))>
              (record/get intent 'objective)
            </~bfds/Button>)))
      </~bfds/Stack>)))

(define-function message-row (message intents)
  (with (author (record/get message 'author_ref)
         ref (record/get message 'embed_ref)
         intent (when ref (first (filter intents (function (item) (= ref (record/get item 'ref)))))))
    <~bfds/Stack `((gap sm) (key ,(row-id (record/get message 'message_ref))))>
      <~bfds/Text '((variant muted))>
        (if (= author 'visitor) "You" "Your coworker")
      </~bfds/Text>
      <~bfds/Text> (record/get message 'text) </~bfds/Text>
      (when intent (intents/~intent-card (record/create 'intent intent)))
    </~bfds/Stack>))

(define-component ~personal
  ((messages (many record)) (intents (many ~intent))
   (provisional boolean) (status (optional symbol)))
  (with (visible (unique (filter intents
                         (function (item) (record/get item 'ref))))
         notice (feedback status))
    <~bfds/Page `((sidebar ,(sidebar visible)))>
      <~header `((messages ,messages) (provisional ,provisional)) />
      (if messages
          (map messages (function (message) (message-row message visible)))
          <~bfds/Stack '((gap sm))>
            <~bfds/Heading> "What are we working on?" </~bfds/Heading>
            <~bfds/Text> "I’m your personal coworker. Tell me what’s coming up and we’ll plan the next step together." </~bfds/Text>
          </~bfds/Stack>)
      (when notice <~bfds/Text '((variant muted))> notice </~bfds/Text>)
      <~composer />
    </~bfds/Page>))

(define-function root (messages intents provisional status)
  (let context (record/create 'messages messages 'intents intents
                              'provisional provisional 'status status)
    (render/tree <~personal context />)))
(export root)

(define-function detail (intent)
  (render/tree
    <~bfds/Page>
      <~bfds/Heading> (record/get application 'title) </~bfds/Heading>
      (intents/~intent-detail (record/create 'intent intent))
    </~bfds/Page>))
(export detail)
```

## Browser transport

A tag's children can include empty branches or lists returned by a map.
Flatten those groups only in child position. Preserve records as pairs,
including a named subtree such as the sidebar. All text goes through
the standard JSON string encoder.

```rbel code
(set string-schema (list (json/schema/types/string)))
(define-function quoted (value)
  (json/encode (if (symbol? value) (to-text value) value) string-schema))

(define-function array-text (parts)
  (if parts
      (append "[" (first parts)
              (apply append (map (rest parts) (function (part) (append "," part)))) "]")
      "[]"))

(define-function leaves (children)
  (apply append
    (map children (function (child)
      (if (not child) nil
          (or (string? child) (symbol? (first child))) (list child)
          (leaves child))))))

(define-function json (tree)
  (define-function prop ((key value))
    (array-text
      (list (quoted key)
            (if (not value) "null"
                (identical? value t) "true"
                (number? value) (json/encode value (list (json/schema/types/integer)))
                (or (symbol? value) (string? value)) (quoted value)
                (json value)))))
  (if (not tree) "null"
      (or (string? tree) (symbol? tree)) (quoted tree)
      (array-text (list (quoted (first tree))
                        (array-text (map (second tree) prop))
                        (array-text (map (leaves (third tree)) json))))))
(export json)
```
