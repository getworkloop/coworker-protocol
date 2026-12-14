# Shared person/AI game master

Both adventures use the same game master to answer a player’s message.
CWR submits the reply under `@gm` in the original conversation. Loading
this document defines the responder without starting a provider.

## Give the game master standing instructions

The text-only game master gets its role and response rules when Codex opens a
thread. The first turn carries the scenario and opening state. Later turns
carry conversation messages that arrived since the previous turn.

```rbel code
(namespace nil)
```

```rbel string bind=text-adventuring/gm-text-instructions
You are @gm. Run this adventure using its scenario and conversation. Describe consequences without choosing the player's actions.
Reply with brief narration and a question.

The opening game state below is scenario setup only; private GM notes supplied by the game master summarize major changes from earlier play.
Later conversation events take precedence over outdated notes. Do not use tools.
```

## Build a turn from CWR messages

CWR keeps the conversation. The game master remembers the last message it
sent to each Codex thread and skips the reply Codex generated itself. If the
adapter opens a new thread, the game master sends the opening context and
replays the recorded conversation, including replies from other game masters.

```rbel code=gm-prompt
(if (no (get 'text-adventuring/gm-seen globe id))
    (set text-adventuring/gm-seen nil))

(def text-adventuring/gm-opening (session graph grants)
  (let state (record/get (cwr/read--resource session (cwr/get--graph-resource-ref graph 'game-state)
                            'latest grants) 'data)
    (append "Scenario: " (record/get (text-adventuring/scenario session grants) 'text)
            (list \lf) "Opening game state: " (prs state) (list \lf))))

(def text-adventuring/gm-events (session refs previous-response grants)
  (apply append
    (map refs
         (fn (ref)
           (let message (record/get (cwr/read--resource session ref 'latest grants) 'data)
             (if (or (no previous-response)
                     (no (= previous-response (record/get message 'fulfilled_invocation_ref))))
                 (append "@" (prs (record/get message 'author_ref)) ": "
                         (record/get message 'text) (list \lf))))))))

(def text-adventuring/gm-live-reply (live session invocation conversation grants)
  (let (actor graph) (cwr/resolve--session session)
    (withs (key (prs (list (record/get (car graph) 'runtime_ref) conversation))
            record (record/get (cwr/read--resource session conversation 'latest grants) 'data)
            refs (record/get record 'message_refs)
            seen (record/get text-adventuring/gm-seen key)
            used-thread nil
            reply (live key
                    (fn (thread fresh)
                      (set used-thread thread)
                      (let known (and (no fresh) (= thread (car seen))
                                      (mem (cadr seen) refs))
                        (append (if (no known) (text-adventuring/gm-opening session graph grants))
                                "Conversation:" (list \lf)
                                (text-adventuring/gm-events session (if known (cdr known) refs)
                                  (if known (caddr seen)) grants))))
                    nil nil text-adventuring/gm-text-instructions))
      (set text-adventuring/gm-seen
        (put key (list (list used-thread (last refs) invocation)) text-adventuring/gm-seen))
      reply)))
```

## Choose a response path

The responder first uses the installed tool-enabled hook. That hook gets
the invocation and source message directly, as shown in the
[live Roller walkthrough](live-roller-tool.rbel.md). If only the text-only
hook is installed, the responder builds its input for the active Codex thread. If neither hook is installed, it uses the scenario’s
prepared reply. Each path must return nonempty text before CWR submits it.

```rbel code=gm-codex-respond
(def text-adventuring/gm-codex-respond (session invocation source conversation read-grant reply-grant)
  (with (live (cdr (get 'text-adventuring/codex-live-text globe id))
         tool-turn (cdr (get 'text-adventuring/codex-tool-turn globe id)))
    (let text (if tool-turn
                  (tool-turn session invocation source conversation)
                  live
                  (text-adventuring/gm-live-reply live session invocation conversation (list read-grant))
                  (record/get (text-adventuring/scenario session (list read-grant)) 'prepared_reply))
      (if (and text (string text))
          (text-adventuring/submit-reply session invocation conversation text nil (list reply-grant))
          (err 'missing-codex-reply)))))
```

## Try the prepared reply offline

In a fresh evaluator, load the Pocket Monsters graph and the shared play
functions. These loads leave both Codex hooks unset. A player’s first move
then gets the prepared reply from the scenario.

```rbel example=prepared-gm-reply
(do
  (load "instance-pocket-monster.rbel.md")
  (load "play-session.rbel.md")
  (= (text-adventuring/move (text-adventuring/open-play pocket-monster/graph)
                            "Let’s play.")
     text-adventuring/pocket-monsters/prepared))
=> t
```
