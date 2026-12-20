# CWP Graph

A CWP graph contains the resources, relationships, and state of one adventure. The runtime creates it from the Text Adventuring pack. Checkpoints identify consistent versions of the graph; a participant-bound session lets a coworker act within it.

This graph holds the particular scenario that players will use.

## Runtime

This is meant to be an in-memory runtime. You would be unlikely to use this outside of our contrived example.

## Assembly

The [Pocket Monsters setup](./instance-pocket-monster.rbel.md) imports the
runtime and establishes @you as owner. Its `cwr/create--graph` call passes the
[executable pack](./pack.rbel.md), the owner, scenario parameters and initial grants, and
[local adapter bindings](./runtime-bindings.rbel.md). The runtime validates and
expands those inputs into fresh resources before returning checkpoint zero.

[Saved graph placeholder](./instances/pocket-monsters.rbel.md) · [In-memory setup](./instance-pocket-monster.rbel.md)



## What's next

[Invocation outline](./invocation-example.rbel.md) · [Prepared turns](./invocation-pocket-monster.rbel.md)
