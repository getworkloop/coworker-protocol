# Team Northfield example pack

Morgan wants to bring two more people to a launch meeting. Who can
move the booking? The [launch sketch](sketch-notes.rbel.md#self-serve-trial-launch)
follows the request from Morgan to the Chief of Staff and back to Pat
for approval.

Northfield has ten people and more than thirty AI coworkers. This
example introduces the ones involved in the launch. The declarations
are pending design sketches. Loading this file skips them.

```rbel code pending
(require "!cwp/2027-02/cwp.rbel.md")
(cwp/bind-ref '~@ "./MAIN.rbel.md")
```

## Human coworkers

Pat manages Alice, Bob and Morgan. The pack gives each person a
coworker identity so the team can tell who requested a change and
who approved it.

### Graph owner (Pat)

In this design Pat owns the graph and makes the launch decision.

```rbel code pending
(cwp/def-coworker cwp/northfield-pat "~@/participants/pat" "Pat")
```

### Team members

Morgan leads product. Bob and Alice work on marketing. Adding Bob and Alice
to the review means the original two-person room is too small.

```rbel code pending
(cwp/def-coworker cwp/northfield-morgan "~@/participants/morgan" "Morgan")
(cwp/def-coworker cwp/northfield-bob "~@/participants/bob" "Bob")
(cwp/def-coworker cwp/northfield-alice "~@/participants/alice" "Alice")
```

## AI coworkers

People ask the Chief of Staff to coordinate the other AI coworkers.
For the launch meeting, the Chief of Staff finds a larger room and
asks Pat to approve the change.

```rbel code pending
(cwp/def-coworker cwp/northfield-chief-of-staff "~@/participants/chief-of-staff" "Chief Of Staff")
```

## Software coworkers

The Chief of Staff checks availability with get-a-room and updates
Google Calendar after the booking succeeds. The pack also lists
Launchbot.

```rbel code pending
(cwp/def-coworker cwp/northfield-get-a-room "~@/systems/get-a-room" "get-a-room")
(cwp/def-coworker cwp/northfield-google-calendar "~@/systems/google-calendar" "Google Calendar")
(cwp/def-coworker cwp/northfield-launchbot)

```

## Conversations

The team already uses Slack. The proposed starting conversations
keep the channel names people know, so they can find the product
and marketing discussions.

```rbel code pending
#general
#unrelated-nonsense
#product
#marketing
#social
```
