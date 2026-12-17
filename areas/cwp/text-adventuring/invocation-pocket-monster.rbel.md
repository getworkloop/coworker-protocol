# Playing Pocket Monsters

So we've set up the [pack](./pack.rbel.md), set up the [runtime](./runtime-demo.rbel.md), set up a [graph](./instance-pocket-monster.rbel.md), and now we're finally ready to play! This file is runnable in an RBel REPL. If you want, you can copy / paste the whole thing, and then you'll be dropped in and can take on where we leave off.

You are @you, a coworker who will be playing a game where you can collect small monsters and have them join your army. @you controls how the story unfolds. The Game Master, who is a coworker named @gm, will be taking on the role of storyteller. They set the scene, and work to make the game fun. @gm works with other participants and a coworker called Rolly who is in charge of dice rolls that affect the random outcomes in the game.

## Initial setup

OK, let's go collect the graph and do any initial setup.

```rbel code=load-pocket-monster-fixture
(namespace nil)
(require "runtime-demo.rbel.md")
(require "instance-pocket-monster.rbel.md")
```

## Open @you’s session

OK, let's create a session that will be @you's graph session. Your coworker definition has an adapter that lets it connect with RBel instances, so we'll create a session in RBel that represents you working with RBel.

```rbel code=open-you-session
(set pocket-monster/@you/session
  (cwr/open--session pocket-monster/instance
    pocket-monster/@you/ref
    pocket-monster/@you/rbel-integration-ref))
```

## Open @gm's session
Now, we'll do the same thing for @gm. @gm is a coworker with three integrations, which means it can execute or communicate three separate ways. We'll start with the first one, where it's just @gm using a "person integration." Right now, that means you can use it in a rebl repl.

```rbel code=open-gm-person-session
(set pocket-monster/@gm/session
  (cwr/open--session pocket-monster/instance
    pocket-monster/@gm/ref
    pocket-monster/@gm/person-integration-ref))
```

## @you create a conversation

Now that we have both coworkers sessions ready, let's create the conversation where our game will happen.

By default, our graph already adds @gm as a default in our conversation.

```rbel code=create-opening-conversation
(set pocket-monster/@you/conversation-create-ref
  (cwr/invoke--action pocket-monster/@you/session pocket-monster/conversations-ref
    'create--conversation nil
    (list pocket-monster/@you/invocation-grant-ref)))

(set pocket-monster/@you/conversation-create-outcome-ref
  (cwr/await--outcome pocket-monster/@you/session pocket-monster/@you/conversation-create-ref))

(set pocket-monster/@you/conversation-create-outcome
  (record/get
    (cwr/read--resource-version pocket-monster/@you/session pocket-monster/@you/conversation-create-outcome-ref
      'latest (list pocket-monster/@you/invocation-grant-ref))
    'data))

(record/get pocket-monster/@you/conversation-create-outcome 'complete)
```

```rbel code=read-opening-conversation
(set pocket-monster/conversation-ref
  (record/get (record/get pocket-monster/@you/conversation-create-outcome 'result)
    'conversation_ref))

(set pocket-monster/@you/conversation-read
  (cwr/read--resource-version pocket-monster/@you/session pocket-monster/conversation-ref 'latest
    (list pocket-monster/@you/invocation-grant-ref)))
```

## @you say “Let’s play”

Let's send our first message to the conversation. We'll start by creating a message.

```rbel code=send-opening-message
(set pocket-monster/@you/opening-post-receipt
  (cwr/send--message
    pocket-monster/@you/session
    pocket-monster/conversation-ref
    (list
      (list 'send_id "pocket-monsters-opening-1")
      (list 'text "Let’s play"))
    (list pocket-monster/@you/invocation-grant-ref)))
```

```rbel example=send-opening-message
pocket-monster/@you/opening-post-receipt
=> ((message_ref (pocket-monsters message 2))
    (invocation_ref (pocket-monsters post 2))
    (checkpoint_ref 2))
```

```rbel code=keep-opening-message-ref
(set pocket-monster/opening-message-ref
  (record/get pocket-monster/@you/opening-post-receipt 'message_ref))
```

## @gm reads its inbox

Using @gm’s session, we can check their inbox for notifications and action requests. Joining the conversation subscribed @gm to new-message notifications, so the inbox tells us that @you sent “Let’s play.”

```rbel code=read-gm-inbox
(set pocket-monster/@gm/opening-inbox-read
  (cwr/read--resource-version
    pocket-monster/@gm/session
    pocket-monster/@gm/inbox-ref
    'latest
    (list pocket-monster/@gm/read-grant-ref)))
```

```rbel example=read-gm-inbox
pocket-monster/@gm/opening-inbox-read
=> ((checkpoint_ref 2)
    (version_ref 2)
    (data
      ((items
        (((item_ref ((pocket-monsters message 2) gm))
          (reason subscription)
          (source_message_ref (pocket-monsters message 2))
          (source_checkpoint_ref 2)
          (state pending)))))))
```

## @gm reads and chooses to respond

OK, for this one, let's read the message and reply.

```rbel code=read-opening-source
(set pocket-monster/@gm/opening-inbox-item
  (first
    (record/get
      (record/get pocket-monster/@gm/opening-inbox-read 'data)
      'items)))

(set pocket-monster/@gm/opening-source-read
  (cwr/read--resource-version
    pocket-monster/@gm/session
    (record/get pocket-monster/@gm/opening-inbox-item 'source_message_ref)
    (record/get pocket-monster/@gm/opening-inbox-item 'source_checkpoint_ref)
    (list pocket-monster/@gm/read-grant-ref)))
```

```rbel example=read-opening-source
pocket-monster/@gm/opening-source-read
=> ((checkpoint_ref 2)
    (version_ref 2)
    (data
      ((author_ref you)
       (conversation_ref (pocket-monsters conversation 1))
       (text "Let’s play"))))
```

### @gm publishes a read receipt

Cool. Now we (@gm the human) know that @you is ready to play. We'll let them know we saw their message.

```rbel code=publish-opening-read-receipt
(set pocket-monster/@gm/opening-read-receipt
  (cwr/publish--read-receipt
    pocket-monster/@gm/session
    (record/get pocket-monster/@gm/opening-inbox-item 'source_message_ref)
    (list
      (list 'request_id "pocket-monsters-opening-read-1")
      (list 'source_version_ref
        (record/get pocket-monster/@gm/opening-source-read 'version_ref))
      (list 'audience_ref pocket-monster/conversation-ref))
    (list pocket-monster/@gm/read-receipt-grant-ref)))
```

```rbel example=publish-opening-read-receipt
pocket-monster/@gm/opening-read-receipt
=> ((read_receipt_ref (pocket-monsters read-receipt 3))
    (invocation_ref (pocket-monsters publish-read-receipt 3))
    (checkpoint_ref 3))
```

### @gm reacts to the message

Just like a normal conversation, @gm can acknowledge the message with an emoji reaction.

```rbel code=react-to-opening-message
(set pocket-monster/@gm/opening-reaction-receipt
  (cwr/add--reaction
    pocket-monster/@gm/session
    (record/get pocket-monster/@gm/opening-inbox-item 'source_message_ref)
    (list
      (list 'request_id "pocket-monsters-opening-reaction-1")
      (list 'reaction (list (list 'emoji "👍")))
      (list 'audience_ref pocket-monster/conversation-ref))
    (list pocket-monster/@gm/react-grant-ref)))
```

```rbel example=react-to-opening-message
pocket-monster/@gm/opening-reaction-receipt
=> ((reaction_ref (pocket-monsters reaction 4))
    (invocation_ref (pocket-monsters add-reaction 4))
    (checkpoint_ref 4))
```

### @gm starts responding

OK, we want to let everyone know we're about to respond, and we're responding to that individual message. Others might react to that by waiting to reply or other things.

```rbel code=start-opening-response
(set pocket-monster/@gm/opening-response-receipt
  (cwr/start--response
    pocket-monster/@gm/session
    pocket-monster/@gm/ref
    (list
      (list 'request_id "pocket-monsters-opening-response-1")
      (list 'source_message_ref
        (record/get pocket-monster/@gm/opening-inbox-item 'source_message_ref))
      (list 'acknowledge_inbox_item_ref
        (record/get pocket-monster/@gm/opening-inbox-item 'item_ref)))
    (list pocket-monster/@gm/respond-grant-ref
          pocket-monster/@gm/acknowledge-grant-ref)))
```

```rbel example=start-opening-response
pocket-monster/@gm/opening-response-receipt
=> ((invocation_ref (pocket-monsters response 5))
    (checkpoint_ref 5)
    (execution_integration_ref gm-person-integration))
```

```rbel code=publish-opening-responding
(set pocket-monster/@gm/opening-responding-receipt
  (cwr/publish--progress
    pocket-monster/@gm/session
    (record/get pocket-monster/@gm/opening-response-receipt 'invocation_ref)
    (list
      (list 'submission_id "pocket-monsters-opening-responding-1")
      (list 'activity 'responding)
      (list 'audience_ref pocket-monster/conversation-ref))
    (list pocket-monster/@gm/publish-progress-grant-ref)))
```

```rbel example=publish-opening-responding
pocket-monster/@gm/opening-responding-receipt
=> ((status_code 200)
    (complete nil)
    (invocation_ref (pocket-monsters response 5))
    (outcome_ref (pocket-monsters progress-outcome 6))
    (checkpoint_ref 6)
    (result ((activity responding))))
```

```rbel code=derive-responding-indicator
(define-function text-adventuring/responding? (state published-activity)
  (and (identical? state 'pending)
       (identical? published-activity 'responding)))
```

```rbel example=derive-responding-indicator
(text-adventuring/responding? 'pending 'responding)
=> t

(text-adventuring/responding? 'completed 'responding)
=> nil

(text-adventuring/responding? 'failed 'responding)
=> nil

(text-adventuring/responding? 'cancelled 'responding)
=> nil
```

```rbel code=inspect-opening-activity
(set pocket-monster/@you/opening-activity
  (with (session pocket-monster/@you/session
          grants (list pocket-monster/@you/read-grant-ref)
          read (cwr/read--resource-version session pocket-monster/conversation-ref 'latest grants)
          checkpoint (record/get read 'checkpoint_ref)
          thread (record/get read 'data)
          activity (function (field)
                     (record/get (cwr/read--resource-version session
                                  (first (record/get thread field)) checkpoint grants)
                       'data))
          receipt (activity 'read_receipt_refs)
          reaction (activity 'reaction_refs)
          progress (activity 'progress_outcome_refs)
          response (record/get
                     (cwr/read--resource-version session (record/get progress 'invocation_ref) checkpoint grants)
                     'data))
    (list (list 'read_receipt receipt)
          (list 'reaction reaction)
          (list 'responding
            (text-adventuring/responding? (record/get response 'state)
              (record/get (record/get progress 'result) 'activity))))))
```

```rbel example=inspect-opening-activity
(record/get pocket-monster/@you/opening-activity 'read_receipt)
=> ((author_ref gm)
    (audience_ref (pocket-monsters conversation 1))
    (source_message_ref (pocket-monsters message 2))
    (source_version_ref 2))

(record/get pocket-monster/@you/opening-activity 'reaction)
=> ((author_ref gm)
    (audience_ref (pocket-monsters conversation 1))
    (source_message_ref (pocket-monsters message 2))
    (reaction ((emoji "👍"))))

(record/get pocket-monster/@you/opening-activity 'responding)
=> t
```

### @gm reads the adventure context

Now @gm (the human) will read through the graph's brief so we know how to plan out our game.

```rbel code=read-opening-context
(set pocket-monster/@gm/opening-response-ref
  (record/get pocket-monster/@gm/opening-response-receipt 'invocation_ref))

(set pocket-monster/@gm/opening-context-checkpoint
  (record/get pocket-monster/@gm/opening-response-receipt 'checkpoint_ref))

(set pocket-monster/@gm/opening-scenario-read
  (cwr/read--resource-version
    pocket-monster/@gm/session
    pocket-monster/scenario-ref
    pocket-monster/@gm/opening-context-checkpoint
    (list pocket-monster/@gm/read-grant-ref)))

(set pocket-monster/@gm/opening-game-state-read
  (cwr/read--resource-version
    pocket-monster/@gm/session
    pocket-monster/game-state-ref
    pocket-monster/@gm/opening-context-checkpoint
    (list pocket-monster/@gm/read-grant-ref)))
```

```rbel example=read-opening-context
(record/get
  (record/get pocket-monster/@gm/opening-scenario-read 'data)
  'text)
=> "For this game, we want to play Pocket Monsters, a pokemon inspired game where you can live out pokemon but as a real person."

(record/get
  (record/get pocket-monster/@gm/opening-game-state-read 'data)
  'scene)
=> "The player is at the edge of a sunny meadow, with no monster companions yet. Something small rustles in the tall grass. A narrow trail leads toward a ruined watchtower. The adventure is waiting for the player's first move."
```

### @gm sends its reply

Great. @gm (the human) sends the first reply.

```rbel code=request-opening-reply
(set pocket-monster/@gm/opening-reply-invocation-ref
  (cwr/request--invocation
    pocket-monster/@gm/session
    pocket-monster/conversation-ref
    'reply_to--message
    (list
      (list 'request_id "pocket-monsters-(pocket-monsters message 7)")
      (list 'fulfills_invocation_ref
        pocket-monster/@gm/opening-response-ref)
      (list 'reply
        (list
          (list 'text
            "You stand at the edge of a meadow. Something small rustles in the tall grass. What do you do?")))
      (list 'game_state_edits nil)
      (list 'resource_version_dependencies
        (list
          (list pocket-monster/scenario-ref
            (record/get pocket-monster/@gm/opening-scenario-read 'version_ref))
          (list pocket-monster/game-state-ref
            (record/get pocket-monster/@gm/opening-game-state-read 'version_ref)))))
    (list pocket-monster/@gm/fulfill-grant-ref)))
```

```rbel example=request-opening-reply
pocket-monster/@gm/opening-reply-invocation-ref
=> (pocket-monsters reply-action 7)
```

```rbel code=inspect-opening-reply-invocation
(set pocket-monster/@gm/opening-reply-invocation-read
  (cwr/read--resource-version
    pocket-monster/@gm/session
    pocket-monster/@gm/opening-reply-invocation-ref
    'latest
    (list pocket-monster/@gm/read-grant-ref)))
```

```rbel example=inspect-opening-reply-invocation
(record/get pocket-monster/@gm/opening-reply-invocation-read 'data)
=> ((state completed)
    (final_outcome_ref (pocket-monsters reply-action-outcome 7)))
```

```rbel code=inspect-opening-reply-action-outcome
(set pocket-monster/@gm/opening-reply-action-outcome-read
  (cwr/read--resource-version
    pocket-monster/@gm/session
    (record/get
      (record/get pocket-monster/@gm/opening-reply-invocation-read 'data)
      'final_outcome_ref)
    (record/get pocket-monster/@gm/opening-reply-invocation-read 'checkpoint_ref)
    (list pocket-monster/@gm/read-grant-ref)))
```

```rbel example=inspect-opening-reply-action-outcome
(record/get pocket-monster/@gm/opening-reply-action-outcome-read 'data)
=> ((status_code 200)
    (complete t)
    (invocation_ref (pocket-monsters reply-action 7))
    (checkpoint_ref 7)
    (result
      ((reply_message_ref (pocket-monsters message 7))
       (fulfilled_invocation_ref (pocket-monsters response 5))
       (response_outcome_ref (pocket-monsters response-outcome 7)))))
```

### @you reads the reply

```rbel code=inspect-opening-completion
(set pocket-monster/@you/conversation-after-reply
  (cwr/read--resource-version
    pocket-monster/@you/session pocket-monster/conversation-ref 'latest
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/opening-reply-ref
  (second
    (record/get
      (record/get pocket-monster/@you/conversation-after-reply 'data)
      'message_refs)))

(set pocket-monster/@you/opening-reply-read
  (cwr/read--resource-version
    pocket-monster/@you/session
    pocket-monster/opening-reply-ref
    (record/get pocket-monster/@you/conversation-after-reply 'checkpoint_ref)
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/@you/opening-source-read
  (cwr/read--resource-version
    pocket-monster/@you/session
    (record/get (record/get pocket-monster/@you/opening-reply-read 'data)
      'reply_to_message_ref)
    (record/get pocket-monster/@you/opening-reply-read 'checkpoint_ref)
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/@you/opening-response-read
  (cwr/read--resource-version
    pocket-monster/@you/session
    (record/get (record/get pocket-monster/@you/opening-reply-read 'data)
      'fulfilled_invocation_ref)
    (record/get pocket-monster/@you/opening-reply-read 'checkpoint_ref)
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/@you/opening-response-outcome-read
  (cwr/read--resource-version
    pocket-monster/@you/session
    (record/get
      (record/get pocket-monster/@you/opening-response-read 'data)
      'final_outcome_ref)
    (record/get pocket-monster/@you/opening-response-read 'checkpoint_ref)
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/@you/opening-progress-after-reply
  (cwr/read--resource-version
    pocket-monster/@you/session
    (record/get (record/get pocket-monster/@you/opening-response-read 'data)
      'progress_outcome_ref)
    (record/get pocket-monster/@you/opening-response-read 'checkpoint_ref)
    (list pocket-monster/@you/read-grant-ref)))
```

```rbel example=inspect-opening-completion
(record/get (record/get pocket-monster/@you/opening-reply-read 'data) 'text)
=> "You stand at the edge of a meadow. Something small rustles in the tall grass. What do you do?"

(record/get (record/get pocket-monster/@you/opening-source-read 'data) 'text)
=> "Let’s play"

(record/get (record/get pocket-monster/@you/opening-response-read 'data) 'state)
=> completed

(record/get (record/get pocket-monster/@you/opening-response-outcome-read 'data) 'result)
=> ((reply_message_ref (pocket-monsters message 7)))
```

```rbel example=completed-response-stops-indicator
(record/get
  (record/get pocket-monster/@you/opening-response-read 'data)
  'state)
=> completed

(text-adventuring/responding?
  (record/get
    (record/get pocket-monster/@you/opening-response-read 'data)
    'state)
  (record/get
    (record/get (record/get pocket-monster/@you/opening-progress-after-reply 'data) 'result)
    'activity))
=> nil

(record/get pocket-monster/@you/opening-progress-after-reply 'data)
=> ((status_code 200)
    (complete nil)
    (invocation_ref (pocket-monsters response 5))
    (outcome_ref (pocket-monsters progress-outcome 6))
    (checkpoint_ref 6)
    (result ((activity responding))))
```

## The private @monsterGM software turn

### @you offers the creature a berry

```rbel code=send-berry-offer
(set pocket-monster/@you/berry-post-receipt
  (cwr/send--message
    pocket-monster/@you/session
    pocket-monster/conversation-ref
    (list
      (list 'send_id "pocket-monsters-berry-offer-1")
      (list 'text "I step into the tall grass, crouch down, and offer the creature a berry."))
    (list pocket-monster/@you/invocation-grant-ref)))

(set pocket-monster/berry-message-ref
  (record/get pocket-monster/@you/berry-post-receipt 'message_ref))
```

### @you requests a response from @monsterGM

```rbel code=request-software-response
(set pocket-monster/@you/berry-response-ref
  (cwr/request--invocation
    pocket-monster/@you/session
    pocket-monster/software-gm-ref
    'respond_to--message
    (list
      (list 'request_id "pocket-monsters-berry-response-1")
      (list 'source_message_ref pocket-monster/berry-message-ref)
      (list 'required_execution_integration_ref pocket-monster/software-gm-integration-ref))
    (list pocket-monster/@you/request-response-grant-ref)))

(set pocket-monster/@you/berry-response-outcome-ref
  (cwr/await--outcome pocket-monster/@you/session pocket-monster/@you/berry-response-ref))
```

### @you reads @gm’s reply and checks which integration ran

```rbel code=inspect-software-response
(set pocket-monster/@you/berry-response-outcome-read
  (cwr/read--resource-version
    pocket-monster/@you/session pocket-monster/@you/berry-response-outcome-ref
    'latest (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/@you/berry-checkpoint
  (record/get pocket-monster/@you/berry-response-outcome-read 'checkpoint_ref))

(set pocket-monster/@you/berry-response
  (record/get
    (cwr/read--resource-version
      pocket-monster/@you/session pocket-monster/@you/berry-response-ref
      pocket-monster/@you/berry-checkpoint (list pocket-monster/@you/read-grant-ref))
    'data))

(set pocket-monster/berry-reply-ref
  (record/get
    (record/get (record/get pocket-monster/@you/berry-response-outcome-read 'data) 'result)
    'reply_message_ref))

(set pocket-monster/@you/berry-reply
  (record/get
    (cwr/read--resource-version
      pocket-monster/@you/session pocket-monster/berry-reply-ref
      pocket-monster/@you/berry-checkpoint (list pocket-monster/@you/read-grant-ref))
    'data))
```

```rbel example=inspect-software-response
(= (record/get pocket-monster/@you/berry-response 'execution_integration_ref)
   pocket-monster/software-gm-integration-ref)
=> t

(record/get pocket-monster/@you/berry-reply 'author_ref)
=> monsterGM

(= (record/get pocket-monster/@you/berry-reply 'reply_to_message_ref)
   pocket-monster/berry-message-ref)
=> t

(record/get pocket-monster/@you/berry-reply 'text)
=> "The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower."
```

### @you follows the reply to Roller’s outcome

```rbel code=inspect-berry-roll
(set pocket-monster/@you/berry-roll-outcome
  (record/get
    (cwr/read--resource-version
      pocket-monster/@you/session
      (first (record/get pocket-monster/@you/berry-reply 'evidence_refs))
      pocket-monster/@you/berry-checkpoint (list pocket-monster/@you/read-grant-ref))
    'data))

(set pocket-monster/@you/berry-roll-invocation
  (record/get
    (cwr/read--resource-version
      pocket-monster/@you/session
      (record/get pocket-monster/@you/berry-roll-outcome 'invocation_ref)
      pocket-monster/@you/berry-checkpoint (list pocket-monster/@you/read-grant-ref))
    'data))
```

```rbel example=inspect-berry-roll
(record/get (record/get pocket-monster/@you/berry-roll-outcome 'result) 'value)
=> 8

(record/get pocket-monster/@you/berry-roll-invocation 'action)
=> roll--die

(record/get pocket-monster/@you/berry-roll-invocation 'caller_ref)
=> monsterGM

(record/get pocket-monster/@you/berry-roll-invocation 'executor_ref)
=> roller/coworker

(record/get pocket-monster/@you/berry-roll-invocation 'input)
=> ((sides 20) (seed 7))

(= (record/get pocket-monster/@you/berry-roll-invocation 'source_message_ref)
   pocket-monster/berry-message-ref)
=> t

(= (record/get pocket-monster/@you/berry-roll-invocation 'parent_invocation_ref)
   pocket-monster/@you/berry-response-ref)
=> t
```

## The Codex integration with a software adapter

### @you follows the trail to the watchtower

```rbel code=send-trail-message
(set pocket-monster/@you/trail-post-receipt
  (cwr/send--message
    pocket-monster/@you/session
    pocket-monster/conversation-ref
    (list
      (list 'send_id "pocket-monsters-trail-1")
      (list 'text "I follow the trail toward the ruined watchtower with my new companion. What do we notice?"))
    (list pocket-monster/@you/invocation-grant-ref)))

(set pocket-monster/trail-message-ref
  (record/get pocket-monster/@you/trail-post-receipt 'message_ref))
```

### @you requests a response from @gm’s Codex integration

```rbel code=request-codex-response
(set pocket-monster/@you/trail-response-ref
  (cwr/request--invocation
    pocket-monster/@you/session
    pocket-monster/@gm/ref
    'respond_to--message
    (list
      (list 'request_id "pocket-monsters-trail-response-1")
      (list 'source_message_ref pocket-monster/trail-message-ref)
      (list 'required_execution_integration_ref pocket-monster/@gm/codex-integration-ref))
    (list pocket-monster/@you/request-response-grant-ref)))

(set pocket-monster/@you/trail-response-outcome-read
  (cwr/read--resource-version
    pocket-monster/@you/session
    (cwr/await--outcome pocket-monster/@you/session pocket-monster/@you/trail-response-ref)
    'latest (list pocket-monster/@you/read-grant-ref)))
```

### @you reads the watchtower reply and checks which integration ran

```rbel code=inspect-codex-response
(set pocket-monster/@you/trail-checkpoint
  (record/get pocket-monster/@you/trail-response-outcome-read 'checkpoint_ref))

(set pocket-monster/@you/trail-response
  (record/get
    (cwr/read--resource-version
      pocket-monster/@you/session pocket-monster/@you/trail-response-ref
      pocket-monster/@you/trail-checkpoint (list pocket-monster/@you/read-grant-ref))
    'data))

(set pocket-monster/trail-reply-ref
  (record/get
    (record/get (record/get pocket-monster/@you/trail-response-outcome-read 'data) 'result)
    'reply_message_ref))

(set pocket-monster/@you/trail-reply
  (record/get
    (cwr/read--resource-version
      pocket-monster/@you/session pocket-monster/trail-reply-ref
      pocket-monster/@you/trail-checkpoint (list pocket-monster/@you/read-grant-ref))
    'data))
```

```rbel example=inspect-codex-response
(record/get pocket-monster/@you/trail-response 'action)
=> respond_to--message

(record/get pocket-monster/@you/trail-response 'execution_integration_ref)
=> gm-codex-integration

(record/get pocket-monster/@you/trail-response 'state)
=> completed

(record/get pocket-monster/@you/trail-reply 'author_ref)
=> gm

(= (record/get pocket-monster/@you/trail-reply 'reply_to_message_ref)
   pocket-monster/trail-message-ref)
=> t

(let text (record/get pocket-monster/@you/trail-reply 'text)
  (if (get 'text-adventuring/codex-live-text globe identical?)
      (and text (string? text))
      (= text (record/get text-adventuring/pocket-monsters/scenario 'prepared_reply))))
=> t
```

## Take another turn (pending)

Call `(send-next-message "I ask my companion to inspect the entrance.")` in
this REPL to continue the same adventure. Each call assigns fresh IDs, posts
your message, asks @gm to respond through the live Codex hook, and reads the
outcome and reply. The first call installs the hook if one is not already
defined. Use the adapter build and environment setup in
[Play Pocket Monsters with Codex](./play-pocket-monsters.rbel.md) before calling it.

The function returns the records below so you can inspect how the turn worked.
It also keeps them in `pocket-monster/last-turn`. Defining the function does not
send a message.

```rbel code=send-next-message pending
(set pocket-monster/next-turn-number 0)

(def send-next-message (text)
  (if (and text (string? text))
      (do
        (if (not (get 'text-adventuring/codex-live-text globe identical?))
            (require "private-gm-notes.rbel.md"))
        (let number
             (set pocket-monster/next-turn-number
               (+ pocket-monster/next-turn-number 1))
          (with (session pocket-monster/@you/session
                 conversation pocket-monster/conversation-ref
                 read-grants (list pocket-monster/@you/read-grant-ref))
            (let receipt
                 (cwr/send--message session conversation
                   (list
                     (list 'send_id (append "next-message-" (to-text number)))
                     (list 'text text))
                   (list pocket-monster/@you/invocation-grant-ref))
              (let message-ref (record/get receipt 'message_ref)
                (let invocation-ref
                     (cwr/request--invocation session pocket-monster/@gm/ref
                       'respond_to--message
                       (list
                         (list 'request_id (append "next-response-" (to-text number)))
                         (list 'source_message_ref message-ref)
                         (list 'required_execution_integration_ref
                           pocket-monster/@gm/codex-integration-ref))
                       (list pocket-monster/@you/request-response-grant-ref))
                  (let outcome-read
                       (cwr/read--resource-version session
                         (cwr/await--outcome session invocation-ref)
                         'latest read-grants)
                    (let outcome (record/get outcome-read 'data)
                      (let reply-ref
                           (record/get (record/get outcome 'result) 'reply_message_ref)
                        (let reply
                             (if reply-ref
                                 (record/get
                                   (cwr/read--resource-version session reply-ref
                                     (record/get outcome-read 'checkpoint_ref)
                                     read-grants)
                                   'data))
                          (set pocket-monster/last-turn
                            (list
                              (list 'post_receipt receipt)
                              (list 'message_ref message-ref)
                              (list 'response_invocation_ref invocation-ref)
                              (list 'outcome_read outcome-read)
                              (list 'reply_message_ref reply-ref)
                              (list 'reply reply)))))))))))))
      (err 'expected-message-text)))
```

After loading the walkthrough, try this in the REPL. These examples are shown
as Lisp so loading the walkthrough does not send an extra turn.

```lisp
(send-next-message "hi")

; Read just the narration from the latest turn.
(record/get (record/get pocket-monster/last-turn 'reply) 'text)

; Inspect the posting receipt and response outcome.
(record/get pocket-monster/last-turn 'post_receipt)
(record/get pocket-monster/last-turn 'outcome_read)
```

Call the function again with your next move; the counter supplies new IDs even
when you repeat the same text. Keep the existing session and counter while
playing. Each call uses `text-adventuring/codex-live-text`; an existing custom
hook is preserved. The walkthrough’s opening remains prepared, so loading it
does not start Codex. Calling `send-next-message` starts live play.
