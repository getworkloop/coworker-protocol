# Stuck-door proof

The first proof follows one turn in an original tabletop-fantasy scene. A player tries to open a stuck door. A scripted game master calls a dice-roller coworker and narrates the outcome.

## One turn

1. The player posts “I push the door open” in the scene conversation.
2. The game master receives the message and invokes the dice roller, linking the invocation to the player’s message.
3. The roller returns a fixed result of 4. CWP records the outcome and links it to the invocation.
4. The game master uses the result to reply in the same conversation. “The door sticks for a moment, then swings open.”

## What the proof verifies

CWP handles message delivery, action dispatch, and the links between records. The final reply links to both the player’s message and the dice outcome. From the outcome, a reader can follow the link to the invocation that produced it and back to the player’s message.

The first runnable proof uses a scripted game master and a repeatable dice outcome of 4. The GM receives the player message, invokes Roller, and uses the returned outcome to produce its reply. The Codex app server integration comes later, through the same action contract.

## RBel REPL

One expression submits the player's message and displays the game master's reply. A separate expression inspects the completed turn and shows the links between the player message, Roller invocation, outcome, and reply. Inspecting the turn reads the existing records without replaying it.

For the first proof, the conversation and its linked records live in memory for the current REPL session. A new session starts with an empty conversation.
