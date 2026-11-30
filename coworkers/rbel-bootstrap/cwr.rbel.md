# Standalone CWR conversation

CWR owns each message's author and reply link. The adapter receives the
conversation through the current incoming message and returns reply text.

```rbel code
(load "rbel.rbel.md")
```
```rbel code
(def field (key record)
  (cdr (get key record)))

(def require-coworker (name pack)
  (or (find [= (field 'name _) name] (field 'coworkers pack))
      (err (list 'missing-coworker name))))

(def message (id conversation author reply-to text)
  (list (join 'id id)
        (join 'conversation conversation)
        (join 'author author)
        (join 'reply-to reply-to)
        (join 'text text)))

(def conversation-turn (conversation history sender recipient adapter (incoming-id reply-id text))
  (let pending (append history (list (message incoming-id conversation sender nil text)))
    (append pending
      (list (message reply-id conversation recipient incoming-id (adapter pending))))))

(def run-turns (conversation history sender recipient adapter turns)
  (if turns
      (run-turns conversation
        (conversation-turn conversation history sender recipient adapter (car turns))
        sender recipient adapter (cdr turns))
      history))
```

The fixture adapter acknowledges the first message and returns that message's
text on the follow-up. An empty registry exercises the binding error before
any turn runs.

```rbel code
(def fixture-reply (messages)
  (if (cdr messages) (field 'text (car messages)) '"Received."))

(def start-pack-chat (sender recipient registry turns)
  (let binding (field 'adapter recipient)
    (let adapter (or (field binding registry) (err (list 'unavailable-adapter binding)))
      (run-turns 'fixture-conversation nil (field 'name sender) (field 'name recipient) adapter turns))))

(def run-chat-fixture (pack turns adapter-enabled)
  (if (= (field 'type pack) 'pack)
      (start-pack-chat
        (require-coworker 'randall pack)
        (require-coworker 'chief-of-staff pack)
        (if adapter-enabled (list (join 'workloop-agent fixture-reply)) nil)
        turns)
      (err 'expected-pack)))
```
