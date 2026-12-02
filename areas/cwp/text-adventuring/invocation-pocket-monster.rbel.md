# Playing Pocket Monsters

So we've set up the [pack](./pack.rbel.md), set up the [runtime](./runtime-demo.rbel.md), set up an [instance](./instance-pocket-monster.rbel.md), and now we're finally ready to play! This file is runnable in an RBel REPL. If you want, you can copy / paste the whole thing, and then you'll be dropped in and can take on where we leave off.

You are You™, a coworker who will be playing a game where you can collect small monsters and have them join your army. You™ controls how the story unfolds. The Game Master, who is a coworker named GM™, will be taking on the role of storyteller. They set the scene, and work to make the game fun. GM™ works with other participants and a coworker called Rolly who is in charge of dice rolls that affect the random outcomes in the game.

## Initial setup

OK, let's go collect the instance and do any initial setup.

```rbel code pending
(load "instance-pocket-monster.rbel.md")
```

```rbel code pending
(load "rbel.rbel.md")
```

## Open You™’s session

OK, let's create a session that will be You™'s graph session. Your coworker definition has an adapter that lets it connect with RBel instances, so we'll create a session in RBel that represents you working with RBel.

To do this, we'll emulate a private key that signs an attestiation saying that You are logging in to this session, and that creates a policy execution and delegation grant to this session. You're working with the RBel adapter, who will "participate" on your behalf.. they'll take the messages you send and adapt them so they get distributed correctly.

```rbel code pending
(set session-key (demo-create-session-key))

(set session-challenge-ref
  (cwp-begin-session runtime instance-ref you-ref
    you-rbel-integration-ref
    (demo-public-key session-key)))
```

```rbel code pending
(set session-attestation
  (demo-sign-session-delegation demo-you-identity-key
    session-challenge-ref
    (list
      (list 'invocation_grant_refs
        (list you-invocation-grant-ref))
      (list 'delegation_grant_refs
        (list you-delegation-grant-ref))
      (list 'stop_ttl_seconds 3600)
      (list 'kill_ttl_seconds 3900))))

(set you-session
  (cwp-open-session runtime session-challenge-ref
    session-attestation session-key))
```

Now, we'll do the same thing for GM™. GM™ has three adapters, with three integrations. We'll start with the first one, where it's just GM™ backed by a person.

## You™ create a conversation

First thing to do is create a new conversation, and add coworkers who you need to talk to. By default, our instance already adds GM™ as a default in our conversation.

```rbel code pending
(set conversation-create-ref
  (cwp-invoke you-session conversations-ref
    'create--conversation nil
    (list you-invocation-grant-ref)))

(set conversation-create-outcome-ref
  (cwp-await-outcome you-session conversation-create-ref))

(set conversation-create-outcome
  (cwp-read-resource you-session conversation-create-outcome-ref
    (list you-invocation-grant-ref)))

(field conversation-create-outcome 'state)
```

```rbel code pending
(set conversation-ref
  (field (field conversation-create-outcome 'result)
    'conversation_ref))

(cwp-read-resource you-session conversation-ref
  (list you-invocation-grant-ref))
```

## You™ say “Let’s play”

Let's send our first message to the conversation. We'll start by creating a message.

```rbel code pending
(set opening-message
  (list
    (list 'recipients (list gm-ref))
    (list 'text "Let’s play")))
```

Now, we're going to call an action which is asking the runtime to deliver a message to a conversation. The action may notify participants; it does not request a GM™ response.

```rbel code pending
(set opening-post-ref
  (cwp-invoke you-session conversation-ref 'create--message
    opening-message
    (list you-invocation-grant-ref)))

(set opening-post-outcome-ref
  (cwp-await-outcome you-session opening-post-ref))

(set opening-post-outcome
  (cwp-read-resource you-session opening-post-outcome-ref
    (list you-invocation-grant-ref)))

(field opening-post-outcome 'state)
```

```rbel code pending
(set opening-message-ref
  (field (field opening-post-outcome 'result)
    'message_ref))

(cwp-read-resource you-session opening-message-ref
  (list you-invocation-grant-ref))

(cwp-read-resource you-session conversation-ref
  (list you-invocation-grant-ref))
```

The message should show You™ as author, GM™ as recipient, and “Let’s play” as its text. Now request a response to that message. Omitting an execution integration selects GM™’s default, which is the person session we set up earlier.

The message and response request remain separately identifiable, even as we explore action requests as the underlying primitive for conversational messages.

## The person-backed GM™ replies

Using GM™’s session, we can check their inbox for notifications and action requests. Joining the conversation subscribed GM™ to new-message notifications, so the inbox tells us that You™ sent “Let’s play.” 

We can reply, acknowledge, or ignore the notification. Reply sends a message linked to the original; here, we’ll use that reply to fulfill the direct response request too. Acknowledge tells others we received the message without replying, like a read receipt. Ignore removes the notification from our queue. Acknowledging or ignoring the notification does not complete the response request.

```rbel code pending

```

OK, for this one, let's read the message and reply.

```rbel code pending

```

