# Workloop's first conversation

**Proposed acceptance test for review.** The [decision record](design-decisions.md)
defines the agreed behavior. This walkthrough proposes where to start the
rebuild. The dialogue illustrates one possible interaction.

## What the visitor experiences

1. Open `app.getworkloop.com`. A personal coworker greets you. You can
   type immediately, before creating an account or joining a team.
2. Send “I’m showing Acme our product on Friday. What should I prepare?”
   The message appears in the conversation as soon as the graph saves it.
3. Receive a response that addresses the Acme demo. For example, the
   coworker might suggest choosing a customer problem and rehearsing
   a short walkthrough. A confirmation that the message was saved
   is insufficient evidence of a reply.
4. Ask “Remember this objective for me. Have a five-minute Acme demo
   ready by Friday.” The coworker establishes an intent linked to the
   conversation. Recording the objective leaves the work open.
5. Open the embedded intent card. Check the objective and deadline.
   Change the deadline to Thursday. The card updates in place and
   agrees with the full view of the same intent.
6. Choose to save your work. Create a passkey and claim the provisional
   graph. Keep the same conversation, messages and intent.
7. On a second device with access to that passkey, open Workloop in a
   fresh browser profile and sign in. Resume the conversation with the
   Thursday deadline intact. Send a follow-up in the same thread.

## What to verify

| Boundary | Evidence |
| --- | --- |
| Browser and pack | A generic CWP browser loads the application entrypoint. The Workloop pack supplies branding, onboarding, composer and intent card through RBel and BFDS. |
| Messaging and inference | Capture separate events for the committed user message, sponsored inference execution and coworker reply. Grade whether the reply addresses the request. |
| Authorization | Verify the sponsor's grant and budget reservation. Check authority to disclose the prompt separately. A second anonymous visitor cannot read the conversation. |
| Live views | i2 derives the card's data requirements. CWR delivers the authorized change without a reload and releases demand when the last consumer leaves. |
| Persistence | Compare graph, conversation and intent identities before claim and after sign-in. Confirm the current revision includes the edit and the messages appear once. |

Record time to a usable composer, message commit, first useful reply and
restored conversation separately. A browser test with a virtual passkey
can exercise the flow. Record physical cross-device testing separately.

## Repeat without inference

Exhaust the test sponsorship allowance with no alternative provider
authorized. Confirm that the next message persists, the product explains
the limitation without a model call, and existing work remains accessible.
Verify that no unapproved provider receives the conversation.

## Proposed scope

Defer team creation, organizational graphs and external integrations to
later tests. The first walkthrough should stand on its own without them.
