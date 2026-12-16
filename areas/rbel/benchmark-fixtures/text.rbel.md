# Public text serialization benchmarks

The [benchmark](../benchmark-text.rbel.md) loads these inputs before timing begins.

```rbel code
(namespace bench)
(set text-conversation '(abracadabra-instance conversation 1))
(set text-first-message
  (list '(author_ref caller)
        (list 'conversation_ref text-conversation)
        (list 'text (append "**[00:00:03] me:** Please change the demo heading to Abracadabra Live. " (list \lf)))))
(set text-proposal-message
  (list '(author_ref proposer)
        (list 'conversation_ref text-conversation)
        '(reply_to_message_ref (abracadabra-instance message 2))
        '(fulfilled_invocation_ref (abracadabra-instance response 3))
        (list 'text "[{\"title\":\"Change the demo heading to Abracadabra Live\",\"timestamp\":\"00:00:03\",\"speaker\":\"me\",\"quote\":\"Please change the demo heading to Abracadabra Live.\",\"detail\":\"[ui_morph] Set the demo heading text to \\\"Abracadabra Live\\\".\",\"category\":\"ui_morph\",\"confidence\":1.0}]")))
(set text-next-message
  (list '(author_ref caller)
        (list 'conversation_ref text-conversation)
        (list 'text (append "**[00:00:08] me:** Also make that heading blue. " (list \lf)))))
(set text-history-one (list text-first-message)
     text-history-three
       (list text-first-message text-proposal-message text-next-message)
     text-thread-key
       (list 'abracadabra "/tmp/abracadabra-latency-fixture" text-conversation)
     text-64 "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
     text-256 "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")
(export text-history-one)
(export text-history-three)
(export text-thread-key)
(export text-64)
(export text-256)
```

```rbel code
(set text-nested-64 (list text-64)
     text-nested-256 (list text-256))
(export text-nested-64)
(export text-nested-256)
```
