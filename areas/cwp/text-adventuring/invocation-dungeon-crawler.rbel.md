# Play Dungeon Crawler

Enter a chapel crypt, inspect a person-backed opening, and ask the software
@gm to resolve a door check through Roller. The opening comes from @gm and the door reply from @gm.
Both use the same response contract. The [setup](./instance-dungeon-crawler.rbel.md)
uses the same pack and runtime as Pocket Monsters.

From the repository root:

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md
```

Normal execution runs a prepared two-turn demonstration without calling a
provider. Example checks run separately. In the REPL, load it and inspect `dungeon-crawler/last-reply`.
The final section shows how a person can continue the conversation.

To check the examples, start the RBel REPL and enter the following in its
`rbel example>` prompt. RBel checks the loaded document's expectations in
order, including one person-backed continuation.

```lisp
(load "areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")
=> nil
```


## Create the conversation

Open separate sessions for the player and the person-backed @gm. The pack's
conversation collection adds both coworkers and subscribes @gm's inbox.

```rbel code=open-dungeon
(namespace nil)
(load "instance-dungeon-crawler.rbel.md")
(set dungeon-crawler/you
  (cwr/open--session dungeon-crawler/runtime dungeon-crawler/graph 'you 'you-rbel-session))
(set dungeon-crawler/gm
  (cwr/open--session dungeon-crawler/runtime dungeon-crawler/graph 'gm 'gm-person-integration))

(def dungeon-crawler/read (session ref grants)
  (record/get (cwr/read--resource session ref 'latest grants) 'data))

```

The player asks the conversation collection to create a conversation. The
outcome contains its resource reference, which later messages use as their
target.

```rbel code=create-dungeon-conversation
(set dungeon-crawler/create-ref
  (cwr/invoke--action dungeon-crawler/you dungeon-crawler/conversations-ref
    'create--conversation nil '(you-invocation-grant)))
(set dungeon-crawler/conversation-ref
  (record/get
    (record/get (dungeon-crawler/read dungeon-crawler/you
      (cwr/await--outcome dungeon-crawler/you dungeon-crawler/create-ref) '(you-read-grant)) 'result)
    'conversation_ref))
```

## A person opens the adventure

The player posts a message. @gm reads its inbox and the scenario, chooses to
respond, and supplies the opening narration. Reading the inbox leaves the item
intact; starting the response acknowledges that item in the admission commit.

```rbel code=person-opens-dungeon
(set dungeon-crawler/opening-post
  (cwr/send--message dungeon-crawler/you dungeon-crawler/conversation-ref
    '((send_id "dungeon-opening") (text "Let's explore the crypt.")) '(you-invocation-grant)))
(set dungeon-crawler/opening-message (record/get dungeon-crawler/opening-post 'message_ref))
(set dungeon-crawler/inbox
  (dungeon-crawler/read dungeon-crawler/gm dungeon-crawler/inbox-ref '(gm-read-grant)))
(set dungeon-crawler/scenario
  (dungeon-crawler/read dungeon-crawler/gm dungeon-crawler/scenario-ref '(gm-read-grant)))
(set dungeon-crawler/initial-state
  (dungeon-crawler/read dungeon-crawler/gm dungeon-crawler/game-state-ref '(gm-read-grant)))
```

The person backing @gm starts a response to the player's message. Supplying
the inbox item acknowledges it in the same commit. The reply then fulfills
that response invocation with the opening scene.

```rbel code=reply-with-dungeon-opening
(set dungeon-crawler/opening-response
  (record/get
    (cwr/start--response dungeon-crawler/gm 'gm
      (list '(request_id "dungeon-opening-response")
            (list 'source_message_ref dungeon-crawler/opening-message)
            (list 'acknowledge_inbox_item_ref
              (record/get (car (record/get dungeon-crawler/inbox 'items)) 'item_ref)))
      '(gm-respond-grant gm-acknowledge-grant))
    'invocation_ref))
(set dungeon-crawler/opening-reply-action
  (text-adventuring/submit-reply dungeon-crawler/gm dungeon-crawler/opening-response
    dungeon-crawler/conversation-ref
    (append (record/get dungeon-crawler/initial-state 'scene) "What do you do?") nil '(gm-fulfill-grant)))
```

## Software resolves a door check

The player pushes the stone door. This response explicitly requires @gm's
software integration. It requests a d20 roll with seed 7, gets 8, and publishes
an opening-door reply with the stored roll outcome as evidence.

```rbel code=software-door-turn
(set dungeon-crawler/door-post
  (cwr/send--message dungeon-crawler/you dungeon-crawler/conversation-ref
    '((send_id "dungeon-door") (text "I push the stone door open.")) '(you-invocation-grant)))
(set dungeon-crawler/door-message (record/get dungeon-crawler/door-post 'message_ref))
(set dungeon-crawler/door-response
  (cwr/request--invocation dungeon-crawler/you 'gm 'respond_to--message
    (list '(request_id "dungeon-door-response")
          (list 'source_message_ref dungeon-crawler/door-message)
          '(required_execution_integration_ref gm-software-integration))
    '(you-request-response-grant)))
(set dungeon-crawler/door-outcome
  (dungeon-crawler/read dungeon-crawler/you
    (cwr/await--outcome dungeon-crawler/you dungeon-crawler/door-response) '(you-read-grant)))
(set dungeon-crawler/last-reply
  (dungeon-crawler/read dungeon-crawler/you
    (record/get (record/get dungeon-crawler/door-outcome 'result) 'reply_message_ref) '(you-read-grant)))
(set dungeon-crawler/roll-outcome
  (dungeon-crawler/read dungeon-crawler/you
    (car (record/get dungeon-crawler/last-reply 'evidence_refs)) '(you-read-grant)))
```

```rbel example=inspect-dungeon
(record/get dungeon-crawler/last-reply 'author_ref)
=> gm

(record/get (record/get dungeon-crawler/roll-outcome 'result) 'value)
=> 8

(= (record/get dungeon-crawler/last-reply 'reply_to_message_ref) dungeon-crawler/door-message)
=> t
```

## Follow the evidence

The reply cites Roller's outcome. Read the invocation behind that outcome to
find which @gm response requested it.

```rbel code=read-dungeon-roll-invocation
(set dungeon-crawler/roll-invocation
  (dungeon-crawler/read dungeon-crawler/you
    (record/get dungeon-crawler/roll-outcome 'invocation_ref) '(you-read-grant)))
```

The response succeeded, and Roller performed the child invocation. The
conversation contains the player's two messages and the two game-master replies.

```rbel example=dungeon-recorded-turn
(record/get dungeon-crawler/door-outcome 'status_code)
=> 200

(= dungeon-crawler/door-response
   (record/get dungeon-crawler/roll-invocation 'parent_invocation_ref))
=> t

(record/get dungeon-crawler/roll-invocation 'executor_ref)
=> roller/coworker

(len (record/get
  (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant))
  'message_refs))
=> 4
```

Inspecting the invocation again leaves the graph's checkpoint unchanged. The
read retrieves stored work without executing the door check again.

```rbel example=inspect-dungeon-without-replay
(let checkpoint (car (cwr/get--graph-state dungeon-crawler/graph))
  (dungeon-crawler/read dungeon-crawler/you
    (record/get dungeon-crawler/roll-outcome 'invocation_ref) '(you-read-grant))
  (= checkpoint (car (cwr/get--graph-state dungeon-crawler/graph))))
=> t
```

## Continue as a person

This helper posts another player move and lets the person backing @gm provide
narration. It retains the existing conversation. It does not invoke a live AI.
The software door check above is a small scripted example; combat, inventory
rules, and automatic game-state edits are outside this demonstration. Later
narration remains in the conversation, while the setup resource records the
initial scene.

```rbel code=continue-dungeon
(set dungeon-crawler/next-turn 0)
(def dungeon-crawler/person-turn (move narration)
  (if (no (and move (string move) narration (string narration)))
      (err 'expected-player-move-and-gm-narration))
  (let number (set dungeon-crawler/next-turn (+ 1 dungeon-crawler/next-turn))
    (let post (cwr/send--message dungeon-crawler/you dungeon-crawler/conversation-ref
                (list (list 'send_id (append "dungeon-move-" (prs number))) (list 'text move))
                '(you-invocation-grant))
      (let response
           (record/get
             (cwr/start--response dungeon-crawler/gm 'gm
               (list (list 'request_id (append "dungeon-person-" (prs number)))
                     (list 'source_message_ref (record/get post 'message_ref)))
               '(gm-respond-grant)) 'invocation_ref)
        (text-adventuring/submit-reply dungeon-crawler/gm response
          dungeon-crawler/conversation-ref narration nil '(gm-fulfill-grant))
        (dungeon-crawler/read dungeon-crawler/you
          (cwr/await--outcome dungeon-crawler/you response) '(you-read-grant))))))
```

The person supplies narration for a third player move. The outcome reports
success, and both new messages remain in the same conversation. This example
runs when checking examples; loading the walkthrough keeps the adventure at
the door turn.

```rbel example=continue-dungeon-as-person
(record/get
  (dungeon-crawler/person-turn
    "I inspect the bronze bell."
    "A thin cord runs from the bell into a crack in the ceiling. What do you do?")
  'status_code)
=> 200

(len (record/get
  (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant))
  'message_refs))
=> 6
```
