# Public text serialization benchmarks

These prepared, provider-free cases cover `prs` on strings, a recording's
thread key, and conversation records containing transcript and JSON text.
They reproduce the shapes missing from the short printer benchmarks after
the [Abracadabra latency investigation](../../projects/rbel-performance/results/proposal-printing/README.md).
Every case targets 1 ms, with the tier's existing 1 ms reporting buffer.
A slow result retains this target; its observed duration does not select its bucket.

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1ms` from the repository root.
To run only this document, use `./coworkers/bin/rbel --benchmark areas/rbel/benchmark-text.rbel.md`.

## Prepared inputs

The one-message and three-message records were reconstructed from a two-batch
provider-free run of the supplied proposal graph. The model reply is frozen
synthetic JSON; no model, adapter, graph operation, filesystem write, or input
construction occurs in the timed expression. All three records share the same
conversation reference, as in the graph. The earlier message is reused in both
histories. The session path is fixed rather than machine-specific.

The expectations below are literal output captured from that graph run.
The runner checks the complete result before timing; it does not time a length
or boolean proxy. Quotes, backslashes, trailing spaces, and actual line breaks
are intentional. The first history has one message; after the first reply and
second transcript batch the next history has three.

```rbel code
(namespace nil)
(set bench/text-conversation '(abracadabra-instance conversation 1))
(set bench/text-first-message
  (list '(author_ref caller)
        (list 'conversation_ref bench/text-conversation)
        (list 'text "**[00:00:03] me:** Please change the demo heading to Abracadabra Live. 
")))
(set bench/text-proposal-message
  (list '(author_ref proposer)
        (list 'conversation_ref bench/text-conversation)
        '(reply_to_message_ref (abracadabra-instance message 2))
        '(fulfilled_invocation_ref (abracadabra-instance response 3))
        (list 'text "[{\"title\":\"Change the demo heading to Abracadabra Live\",\"timestamp\":\"00:00:03\",\"speaker\":\"me\",\"quote\":\"Please change the demo heading to Abracadabra Live.\",\"detail\":\"[ui_morph] Set the demo heading text to \\\"Abracadabra Live\\\".\",\"category\":\"ui_morph\",\"confidence\":1.0}]")))
(set bench/text-next-message
  (list '(author_ref caller)
        (list 'conversation_ref bench/text-conversation)
        (list 'text "**[00:00:08] me:** Also make that heading blue. 
")))
(set bench/text-history-one (list bench/text-first-message)
     bench/text-history-three
       (list bench/text-first-message bench/text-proposal-message bench/text-next-message)
     bench/text-thread-key
       (list 'abracadabra "/tmp/abracadabra-latency-fixture" bench/text-conversation)
     bench/text-64 "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
     bench/text-256 "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")
```

```rbel code
(set bench/text-nested-64 (list bench/text-64)
     bench/text-nested-256 (list bench/text-256))
```

## String growth controls

`prs` displays a top-level string without quotes and quotes a string inside a
list. Compare 64 and 256 nested characters to expose growth in the general
printing path. Input and expected output are prepared outside the timer.

```rbel id=prs-string-64 example
(prs bench/text-64)
=> "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
```

```rbel id=prs-nested-string-64 example
(prs bench/text-nested-64)
=> "(\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\")"
```

```rbel id=prs-nested-string-256 example
(prs bench/text-nested-256)
=> "(\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\")"
```

## Standalone formatter control

The CLI/REPL formatter has a separate fast path for a standalone string.
This control isolates `format_value` through the existing `timing=format` mode;
its expected result includes the string's surrounding quotes. It should not be
used as a substitute for the public `prs` cases.

```rbel id=format-string-256 example timing=format
bench/text-256
=> "\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\""
```

## Proposal thread key and history

Time the same public `prs` entry point called before the adapter in the
proposal graph. The key includes a string-valued session identity and a
numeric CWR conversation reference. Each history includes the actual record
fields, not just its text payload.

```rbel id=prs-proposal-thread-key example
(prs bench/text-thread-key)
=> "(abracadabra \"/tmp/abracadabra-latency-fixture\" (abracadabra-instance conversation 1))"
```

```rbel id=prs-proposal-history-one example
(prs bench/text-history-one)
=> "(((author_ref caller) (conversation_ref (abracadabra-instance conversation 1)) (text \"**[00:00:03] me:** Please change the demo heading to Abracadabra Live. 
\")))"
```

```rbel id=prs-proposal-history-three example
(prs bench/text-history-three)
=> "(((author_ref caller) (conversation_ref (abracadabra-instance conversation 1)) (text \"**[00:00:03] me:** Please change the demo heading to Abracadabra Live. 
\")) ((author_ref proposer) (conversation_ref (abracadabra-instance conversation 1)) (reply_to_message_ref (abracadabra-instance message 2)) (fulfilled_invocation_ref (abracadabra-instance response 3)) (text \"[{\\\"title\\\":\\\"Change the demo heading to Abracadabra Live\\\",\\\"timestamp\\\":\\\"00:00:03\\\",\\\"speaker\\\":\\\"me\\\",\\\"quote\\\":\\\"Please change the demo heading to Abracadabra Live.\\\",\\\"detail\\\":\\\"[ui_morph] Set the demo heading text to \\\\\\\"Abracadabra Live\\\\\\\".\\\",\\\"category\\\":\\\"ui_morph\\\",\\\"confidence\\\":1.0}]\")) ((author_ref caller) (conversation_ref (abracadabra-instance conversation 1)) (text \"**[00:00:08] me:** Also make that heading blue. 
\")))"
```

