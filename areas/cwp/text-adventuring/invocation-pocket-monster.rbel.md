# Playing Pocket Monsters

So we've set up the [pack](./pack.rbel.md), set up the [runtime](./runtime-demo.rbel.md), set up an [instance](./instance-pocket-monster.rbel.md), and now we're finally ready to play! This file is runnable in an RBel REPL. If you want, you can copy / paste the whole thing, and then you'll be dropped in and can take on where we leave off.

You are @you, a coworker who will be playing a game where you can collect small monsters and have them join your army. @you controls how the story unfolds. The Game Master, who is a coworker named @gm, will be taking on the role of storyteller. They set the scene, and work to make the game fun. @gm works with other participants and a coworker called Rolly who is in charge of dice rolls that affect the random outcomes in the game.

## Initial setup

OK, let's go collect the instance and do any initial setup.

```rbel code pending
(load "instance-pocket-monster.rbel.md")
```

## Open @you’s session

OK, let's create a session that will be @you's graph session. Your coworker definition has an adapter that lets it connect with RBel instances, so we'll create a session in RBel that represents you working with RBel.

```rbel code=open-you-session pending
(set text-adventuring/you-session
  (cwp/open-session
    text-adventuring/runtime
    text-adventuring/instance-pocket-monster-ref
    text-adventuring/you-ref
    text-adventuring/you-rbel-integration-ref))
```

## Open @gm's session
Now, we'll do the same thing for @gm. @gm has three adapters, with three integrations. We'll start with the first one, where it's just @gm backed by a person.

```rbel code=open-gm-person-session pending
(set text-adventuring/gm-session
  (cwp/open-session
    text-adventuring/runtime
    text-adventuring/instance-pocket-monster-ref
    text-adventuring/gm-ref
    text-adventuring/gm-person-integration-ref))
```

## @you create a conversation

First thing to do is create a new conversation, and add coworkers who you need to talk to. By default, our instance already adds @gm as a default in our conversation.

```rbel code pending
(set text-adventuring/conversation-create-ref
  (cwp/invoke text-adventuring/you-session text-adventuring/conversations-ref
    'create--conversation nil
    (list text-adventuring/you-invocation-grant-ref)))

(set text-adventuring/conversation-create-outcome-ref
  (cwp/await-outcome text-adventuring/you-session text-adventuring/conversation-create-ref))

(set text-adventuring/conversation-create-outcome
  (cwp/read-resource text-adventuring/you-session text-adventuring/conversation-create-outcome-ref
    (list text-adventuring/you-invocation-grant-ref)))

(std/field text-adventuring/conversation-create-outcome 'state)
```

```rbel code pending
(set text-adventuring/conversation-ref
  (std/field (std/field text-adventuring/conversation-create-outcome 'result)
    'conversation_ref))

(cwp/read-resource text-adventuring/you-session text-adventuring/conversation-ref
  (list text-adventuring/you-invocation-grant-ref))
```

## @you say “Let’s play”

Let's send our first message to the conversation. We'll start by creating a message.

```rbel code pending
(set text-adventuring/opening-message
  (list
    (list 'recipients (list text-adventuring/gm-ref))
    (list 'text "Let’s play")))
```

Now, we're going to call an action which is asking the runtime to deliver a message to a conversation. The action may notify participants; it does not request a @gm response.

```rbel code pending
(set text-adventuring/opening-post-ref
  (cwp/invoke text-adventuring/you-session text-adventuring/conversation-ref 'create--message
    text-adventuring/opening-message
    (list text-adventuring/you-invocation-grant-ref)))

(set text-adventuring/opening-post-outcome-ref
  (cwp/await-outcome text-adventuring/you-session text-adventuring/opening-post-ref))

(set text-adventuring/opening-post-outcome
  (cwp/read-resource text-adventuring/you-session text-adventuring/opening-post-outcome-ref
    (list text-adventuring/you-invocation-grant-ref)))

(std/field text-adventuring/opening-post-outcome 'state)
```

```rbel code pending
(set text-adventuring/opening-message-ref
  (std/field (std/field text-adventuring/opening-post-outcome 'result)
    'message_ref))

(cwp/read-resource text-adventuring/you-session text-adventuring/opening-message-ref
  (list text-adventuring/you-invocation-grant-ref))

(cwp/read-resource text-adventuring/you-session text-adventuring/conversation-ref
  (list text-adventuring/you-invocation-grant-ref))
```

The message should show @you as author, @gm as recipient, and “Let’s play” as its text. Now request a response to that message. Omitting an execution integration selects @gm’s default, which is the person session we set up earlier.

The message and response request remain separately identifiable, even as we explore action requests as the underlying primitive for conversational messages.

## The person-backed @gm replies

Using @gm’s session, we can check their inbox for notifications and action requests. Joining the conversation subscribed @gm to new-message notifications, so the inbox tells us that @you sent “Let’s play.”

We can reply, acknowledge, or ignore the notification. Reply sends a message linked to the original; here, we’ll use that reply to fulfill the direct response request too. Acknowledge tells others we received the message without replying, like a read receipt. Ignore removes the notification from our queue. Acknowledging or ignoring the notification does not complete the response request.

```rbel code pending

```

OK, for this one, let's read the message and reply.

```rbel code pending

```
