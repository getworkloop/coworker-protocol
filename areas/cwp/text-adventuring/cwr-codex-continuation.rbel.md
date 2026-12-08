# Continue a coworker's work in one graph

This walkthrough sends two requests to a Codex coworker through one CWR graph.
The coworker calls Roller on the first request and uses the private tool result
on the second. The example blocks are for the walkthrough and do not run when
the document is loaded.

Run the examples with a signed-in Codex CLI:

```sh
nix develop -c ./coworkers/bin/rbel --check areas/cwp/text-adventuring/cwr-codex-continuation.rbel.md
```

## Set up the conversation

Load the [game master and Roller setup](cwr-codex-continuation-setup.rbel.md)
into the example. Both requests use the same CWR graph and Codex thread.

```rbel example=setup
(load "cwr-codex-continuation-setup.rbel.md")
```

The first request asks the game master to call Roller for a d20 roll with
seed 7. Its reply contains only `READY`; the roll stays in the coworker's
working conversation.

```rbel example=first-request
(cwr-codex-continuation/send "first" "Use Roller to roll a d20 with seed 7. Remember the returned value for a later turn. For this reply say exactly READY.")
=> "READY"
```

The second request asks for that roll without another tool call. Roller returns
8 for a d20 with seed 7.

```rbel example=second-request
(cwr-codex-continuation/send "second" "What number did Roller return when you rolled the die in your previous response? Reply with only that number. Do not call any tools.")
=> "8"
```

The [continuation check](codex-continuation-check.rbel.md) runs both requests
and checks the thread, shared history, and recorded Roller action. It also
shuts down the Codex process after the check.
