# Playing Pocket Monsters

You™ are about to meet your first pocket monster. GM™ introduces the scene, uses a dice roll to decide whether a creature trusts you, and helps you choose what to do next. One coworker plays GM™ throughout: a person performs the opening turn, software performs the second, and AI performs the third.

This is a first interface sketch. All RBel blocks are `pending`: the runtime functions, action contracts, and record shapes below still need implementation. Results described here are proposed behavior, not captured execution. Once those definitions work, the same sequence should leave you with an adventure you can continue playing.

## Open You™’s session

Start with the [runtime](./runtime-demo.rbel.md) and [Pocket Monsters instance](./instance-pocket-monster.rbel.md) already created. The instance has one conversation with You™ and GM™ participating. Its scenario resource describes a creature-collecting adventure beginning at the edge of a meadow. The starting prompt belongs to this instance, separately from the conversation.

The host has established `you-session` as You™ and `gm-session` as GM™. Both are available in this one REPL. Their authenticated identities come from session authority; passing an actor ref to an action cannot change who is acting. The host’s session-opening interface remains to be defined.

Setup supplies these refs and grants. No value in this table is a credential.

| Binding | Meaning |
| --- | --- |
| `conversation-ref`, `scenario-ref` | This adventure’s conversation and scenario |
| `gm-ref`, `roller-ref`, `host-ref` | GM™, Roller, and the runtime’s host actor |
| `software-integration-ref`, `ai-integration-ref` | GM™’s alternative execution integrations |
| `you-read-grant-ref` | You™ may read this adventure’s conversation, messages, and execution records |
| `you-create-grant-ref` | You™ may create messages as You™ in this conversation |
| `you-request-grant-ref` | You™ may request GM™ responses using the example’s integrations |
| `gm-read-grant-ref` | GM™ may read its scenario, conversation, and relevant execution records |
| `gm-fulfill-grant-ref` | GM™ may fulfill its pending response requests by replying here |

These are capability grants, not permissions tied to function names. The runtime validates their parameters, session authority, and lifetimes. Instance creation also gives GM™ authority to request rolls and create replies; its execution integration uses those grants when doing that work. None of GM™’s grants permits onward delegation. The example uses stop and kill deadlines long enough for all three turns; renewal is outside this transcript.

For this sketch, records use lists of `(field value)` entries. Define one local function to extract a field; it only examines data already read into the REPL.

```rbel code pending
(def transcript-field (key entries)
  (if (no entries) nil
      (id key (car (car entries))) (cadr (car entries))
      (transcript-field key (cdr entries))))
```

`cwp-invoke` takes a session, target ref, action name, inputs, grant refs, and an optional execution integration ref. It returns an invocation ref without waiting for completion. `cwp-await-outcome` takes the session and invocation ref and returns the outcome ref. `cwp-read-resource` takes the session, resource ref, and grant refs. Waiting must honor read authority too; it cannot disclose an outcome ref that the session is not permitted to discover.

A completed outcome has `state`, `invocation_ref`, and `result` fields. Denied or failed work has a terminal state and details instead of a successful result. Continue to the next step only after confirming `state` is `completed`; the code below follows that successful path.

## You™ say “Let’s play”

Create the first message by requesting `create--message` on the conversation actor. You™ supply the recipients and text. The runtime derives authorship from `you-session`.

```rbel code pending
(set opening-post-ref
  (cwp-invoke you-session conversation-ref 'create--message
    (list
      (list 'recipients (list gm-ref))
      (list 'text "Let’s play"))
    (list you-create-grant-ref)))

(set opening-post-outcome-ref
  (cwp-await-outcome you-session opening-post-ref))

(set opening-post-outcome
  (cwp-read-resource you-session opening-post-outcome-ref
    (list you-read-grant-ref)))

(transcript-field 'state opening-post-outcome)
```

Successful completion creates one message and adds it to this conversation. The action may notify participants; it does not request a GM™ response. Its result contains `message_ref`.

```rbel code pending
(set opening-message-ref
  (transcript-field 'message_ref
    (transcript-field 'result opening-post-outcome)))

(cwp-read-resource you-session opening-message-ref
  (list you-read-grant-ref))
```

The message should show You™ as author, GM™ as recipient, and “Let’s play” as its text. Now request a response to that message. Omitting an execution integration selects GM™’s default, which is person-backed.

```rbel code pending
(set opening-response-ref
  (cwp-invoke you-session gm-ref 'respond_to--message
    (list (list 'source_message_ref opening-message-ref))
    (list you-request-grant-ref)))
```

The message and response request remain separately identifiable, even as we explore action requests as the underlying primitive for conversational messages.

## The person-backed GM™ replies

Use `gm-session` to ask the host actor for GM™’s pending work. `list--pending-invocations` derives the coworker from the session; its result contains an `invocation_refs` list. We use the same invocation mechanism rather than a special pending-work helper.

```rbel code pending
(set pending-list-ref
  (cwp-invoke gm-session host-ref 'list--pending-invocations
    nil (list gm-read-grant-ref)))

(set pending-list-outcome-ref
  (cwp-await-outcome gm-session pending-list-ref))

(set pending-list-outcome
  (cwp-read-resource gm-session pending-list-outcome-ref
    (list gm-read-grant-ref)))

(transcript-field 'invocation_refs
  (transcript-field 'result pending-list-outcome))
```

The list should include `opening-response-ref`. Select that known request, then read its source message and this instance’s scenario. Reading does not accept, repeat, or complete work.

```rbel code pending
(cwp-read-resource gm-session opening-response-ref
  (list gm-read-grant-ref))

(cwp-read-resource gm-session opening-message-ref
  (list gm-read-grant-ref))

(cwp-read-resource gm-session scenario-ref
  (list gm-read-grant-ref))
```

The person supplies a fixed opening reply. `fulfill--response` is a proposed host action for completing GM™’s pending response request. The runtime checks that this session may fulfill that invocation. In one operation, it stores a GM™-authored reply in the source conversation, links it to the player’s message, and completes the original invocation with `reply_message_ref`. It must not create a second reply if the original invocation is already complete.

```rbel code pending
(set opening-fulfillment-ref
  (cwp-invoke gm-session host-ref 'fulfill--response
    (list
      (list 'invocation_ref opening-response-ref)
      (list 'text
        "You stand beside a sunlit meadow. A small moss-backed creature peeks from the tall grass. It watches the berry pouch at your belt. What do you do?"))
    (list gm-fulfill-grant-ref)))

(cwp-await-outcome gm-session opening-fulfillment-ref)
```

Return to You™’s session. Read the conversation for the story, then inspect the original response outcome for the work’s completion.

```rbel code pending
(cwp-read-resource you-session conversation-ref
  (list you-read-grant-ref))

(set opening-response-outcome-ref
  (cwp-await-outcome you-session opening-response-ref))

(set opening-response-outcome
  (cwp-read-resource you-session opening-response-outcome-ref
    (list you-read-grant-ref)))

(set opening-reply-ref
  (transcript-field 'reply_message_ref
    (transcript-field 'result opening-response-outcome)))

(cwp-read-resource you-session opening-reply-ref
  (list you-read-grant-ref))
```

For this draft, the conversation record contains ordered `message_refs`. Following those refs reads the messages; the outcome identifies the exact reply that fulfilled the request.

## You™ explore the tall grass

The creature is close enough to approach. The next turn combines exploring the grass with offering it a berry, so the software-backed response has one concrete decision to make.

## You™ try to befriend a creature

Create the next player message with the same conversation action and capability grant.

```rbel code pending
(set berry-post-ref
  (cwp-invoke you-session conversation-ref 'create--message
    (list
      (list 'recipients (list gm-ref))
      (list 'text
        "I step into the tall grass, crouch down, and offer the creature a berry."))
    (list you-create-grant-ref)))

(set berry-post-outcome-ref
  (cwp-await-outcome you-session berry-post-ref))

(set berry-post-outcome
  (cwp-read-resource you-session berry-post-outcome-ref
    (list you-read-grant-ref)))

(set berry-message-ref
  (transcript-field 'message_ref
    (transcript-field 'result berry-post-outcome)))
```

## The software-backed GM™ asks Roller and replies

Request the same response action, this time explicitly selecting the software execution integration. This selection applies to this invocation; it does not change GM™’s default or identity.

```rbel code pending
(set berry-response-ref
  (cwp-invoke you-session gm-ref 'respond_to--message
    (list (list 'source_message_ref berry-message-ref))
    (list you-request-grant-ref)
    software-integration-ref))

(set berry-response-outcome-ref
  (cwp-await-outcome you-session berry-response-ref))

(set berry-response-outcome
  (cwp-read-resource you-session berry-response-outcome-ref
    (list you-read-grant-ref)))

(set berry-reply-ref
  (transcript-field 'reply_message_ref
    (transcript-field 'result berry-response-outcome)))

(cwp-read-resource you-session berry-reply-ref
  (list you-read-grant-ref))
```

The software integration implements a small, fixed procedure in the pack: request one roll from Roller, then choose one of two prepared replies. For this first draft, propose `roll--die` inputs `sides = 20` and `seed = 7`, with the deterministic result defined as `1 + (seed modulo sides)`, giving **8**. This deliberately simple rule is an example contract to implement and verify, not a claim about an existing random generator.

A result of 8 or higher selects: “The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower.” A lower result selects: “The creature sniffs the berry, then retreats into the grass. You can wait quietly or follow the trail toward the ruined watchtower.”

GM™ uses its own applicable roll grant to invoke Roller. Roller is an independent coworker; this is new coworker work, not an internal host operation. The roll request, result, and reply’s use of that result must remain visible. They are produced by executing this response request; You™ do not invoke Roller again to inspect them.

## You™ continue the adventure

With the proposed roll of 8, the creature has joined you. Send the next message, leaving the shared conversation and scenario intact.

```rbel code pending
(set trail-post-ref
  (cwp-invoke you-session conversation-ref 'create--message
    (list
      (list 'recipients (list gm-ref))
      (list 'text
        "I follow the trail toward the ruined watchtower with my new companion. What do we notice?"))
    (list you-create-grant-ref)))

(set trail-post-outcome-ref
  (cwp-await-outcome you-session trail-post-ref))

(set trail-post-outcome
  (cwp-read-resource you-session trail-post-outcome-ref
    (list you-read-grant-ref)))

(set trail-message-ref
  (transcript-field 'message_ref
    (transcript-field 'result trail-post-outcome)))
```

## The AI-backed GM™ replies

Select the AI integration for the same response action. It receives the scenario and conversation so far, including the person’s opening and the software turn. It can decide whether to request Roller within its granted authority.

```rbel code pending
(set trail-response-ref
  (cwp-invoke you-session gm-ref 'respond_to--message
    (list (list 'source_message_ref trail-message-ref))
    (list you-request-grant-ref)
    ai-integration-ref))

(set trail-response-outcome-ref
  (cwp-await-outcome you-session trail-response-ref))

(set trail-response-outcome
  (cwp-read-resource you-session trail-response-outcome-ref
    (list you-read-grant-ref)))

(set trail-reply-ref
  (transcript-field 'reply_message_ref
    (transcript-field 'result trail-response-outcome)))

(cwp-read-resource you-session trail-reply-ref
  (list you-read-grant-ref))
```

The wording can vary. Check that the reply continues this adventure, answers the trail message, and is authored by GM™. A valid reply completes the same contract as the person and software replies.

The runtime uses the integration’s bound provider credential only for an authorized provider request. The secret’s value does not enter the prompt or conversation. A disclosure or use denial ends this invocation with a recorded denial; the instance and earlier turns remain available. Read that outcome before extracting a reply ref. There is no automatic retry or fallback to another integration.

## Inspect the completed turns

The runtime records the target, caller, selected execution integration, grant refs, and outcome for each invocation. Read those records without resubmitting their actions.

```rbel code pending
(cwp-read-resource you-session opening-response-ref
  (list you-read-grant-ref))

(set berry-response
  (cwp-read-resource you-session berry-response-ref
    (list you-read-grant-ref)))

(cwp-read-resource you-session trail-response-ref
  (list you-read-grant-ref))
```

For the software turn, propose that an invocation exposes `child_invocation_refs`, in creation order. Its sole coworker child in this fixed procedure is the Roller request. The record shape must distinguish coworker children from host operations if those are also recorded as children; this sketch uses the list for coworker children only.

```rbel code pending
(set roll-invocation-ref
  (car (transcript-field 'child_invocation_refs berry-response)))

(set roll-invocation
  (cwp-read-resource you-session roll-invocation-ref
    (list you-read-grant-ref)))

(set roll-outcome-ref
  (transcript-field 'outcome_ref roll-invocation))

(cwp-read-resource you-session roll-outcome-ref
  (list you-read-grant-ref))

(cwp-read-resource you-session berry-reply-ref
  (list you-read-grant-ref))
```

Check that the child targets `roller-ref`, its caller is GM™, its inputs specify the proposed die and seed, and its outcome contains 8. The parent link should lead back to `berry-response-ref`. For this draft, the reply message’s `evidence_refs` includes the roll outcome ref, and its `reply_to_message_ref` identifies `berry-message-ref`. The GM™ response outcome identifies that reply. These links explain the decision without repeating the roll.

Reading the conversation should now expose six messages in order: three from You™ and three from GM™. Internal roll work is linked evidence, not an extra player-facing story message. Repeat these reads and confirm the message and invocation lists have not grown.

## Your turn

The adventure is still running. Replace the text below with your next move, then submit a new response request using the AI integration. This creates new work in the same instance; it does not recreate the scenario or replay the preceding turns.

```rbel code pending
(set next-post-ref
  (cwp-invoke you-session conversation-ref 'create--message
    (list
      (list 'recipients (list gm-ref))
      (list 'text "I ask my companion to help me inspect the watchtower entrance."))
    (list you-create-grant-ref)))

(set next-post-outcome-ref
  (cwp-await-outcome you-session next-post-ref))

(set next-post-outcome
  (cwp-read-resource you-session next-post-outcome-ref
    (list you-read-grant-ref)))

(set next-message-ref
  (transcript-field 'message_ref
    (transcript-field 'result next-post-outcome)))

(set next-response-ref
  (cwp-invoke you-session gm-ref 'respond_to--message
    (list (list 'source_message_ref next-message-ref))
    (list you-request-grant-ref)
    ai-integration-ref))

(set next-response-outcome-ref
  (cwp-await-outcome you-session next-response-ref))

(set next-response-outcome
  (cwp-read-resource you-session next-response-outcome-ref
    (list you-read-grant-ref)))

(cwp-read-resource you-session
  (transcript-field 'reply_message_ref
    (transcript-field 'result next-response-outcome))
  (list you-read-grant-ref))
```

Continue while the instance is running and your grants remain valid. This first runtime stores state in memory; stopping it loses the adventure. Once the proposed contracts are implemented, copying the code blocks in order should take you from the opening request to your own next turn.
