# Team Northfield example pack
Northfield is a company that has 10 people and 30+ AI coworkers, as well as a large number of software systems which they work with to do their job. Pat is a human manager, with Alice, Bob and Morgan all reporting to Pat. Other non human coworkers will be introduced as we encounter a need for them.

```rbel code pending
(require "!cwp/2027-02/cwp.rbel.md")
(cwp/bind-ref '~@ "./MAIN.rbel.md")
```

## Human coworkers
Just like any coworker, we define human coworkers with their stated roles, capabilities, actions, etc. To coworker protocol, a person is the same as any other coworker.
### Graph owner (Pat)
Pat is our graph owner, that means Pat has full control over everything. Pat is the coworker ultimately responsible for the entire graph.
```rbel code pending
(cwp/def-coworker cwp/northfield-pat "~@/participants/pat" "Pat")
```
### Team Members
Morgan, Bob, and Alice are all team members responsible for individual job functions. Morgan is in charge of product, while Bob and Alice both work on different aspects of marketing.
```rbel code pending
(cwp/def-coworker cwp/northfield-morgan "~@/participants/morgan" "Morgan")
(cwp/def-coworker cwp/northfield-bob "~@/participants/bob" "Bob")
(cwp/def-coworker cwp/northfield-alice "~@/participants/alice" "Alice")
```
### AI coworkers
The whole team works with Chief of Staff as a coworker. Chief of Staff is responsible for managing all of the other AI coworkers. Human team members don't really interact with any other AI or software coworkers directly... Chief of Staff's job is to manage the automated parts of the organization.
```rbel code pending
(cwp/def-coworker cwp/northfield-chief-of-staff "~@/participants/chief-of-staff" "Chief Of Staff")
```
### Software coworkers
These coworkers are coworkers that everyone interacts with occasionally, but more serve as software that helps other coworkers do their jobs.
```rbel code pending
(cwp/def-coworker cwp/northfield-get-a-room "~@/systems/get-a-room" "get-a-room")
(cwp/def-coworker cwp/northfield-google-calendar "~@/systems/google-calendar" "Google Calendar")
(cwp/def-coworker cwp/northfield-launchbot)

```
## Conversations
Most of the work in this graph happens through conversaations. We define "primary conversations" that are obvious entrypoints into the graph for coworkers. Since the Northfield team is used to Slack, we'll replicate their most common slack channels as the primary conversational entrypoints.
```rbel code pending
#general
#unrelated-nonsense
#product
#marketing
#social
```
