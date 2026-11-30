# Team Workspace Pack

TeamWorkspace is where we work together on the Coworker Protocol, RBel, and the tools that put them into use. The pack brings together the Chief of Staff, Randall, Dan, Justin, and Jose, and subpacks for engineering, design, and project management.

The named blocks define the coworkers and subpack references used by the final declaration. Load the CWP constructors into this document's environment first.

```rbel code=cwp
(load "./areas/cwp/cwp.rbel.md")
```

## Chief of Staff

The Chief of Staff helps us understand the current state of the work, decide what to do next, and carry out the work we ask it to do. When a task calls for a specialty, the Chief of Staff brings in the relevant coworkers with the request, the context they need, and what a good result would look like. It brings their findings and open questions back to the conversation.

The Chief of Staff uses the `workloop-agent` adapter binding to receive messages and reply in the conversation. It needs a workspace file reader for tasks that depend on workspace documents.

```rbel code=chief-of-staff
(set chief-of-staff
  (coworker 'chief-of-staff 'workloop-agent
    (requires 'workspace-files 'read)))
```

## Coworkers

TeamWorkspace declares the Chief of Staff, Randall, Dan, Justin, and Jose as coworkers in the same way. A coworker can declare an adapter when the runtime needs one to deliver work.

Human coworkers work alongside the Chief of Staff and the subpacks. They bring context about what matters, set priorities, and make decisions that need their judgment. They can work directly with a specialist or ask the Chief of Staff to coordinate work that spans specialties.

When Randall sends a message through Workloop, the host associates the authenticated sender with the Randall coworker in this pack.

```rbel code=randall
(set randall
  (coworker 'randall))
```

```rbel code=dan
(set dan
  (coworker 'dan))
```

```rbel code=justin
(set justin
  (coworker 'justin))
```

```rbel code=jose
(set jose
  (coworker 'jose))
```

## Subpacks

Each subpack defines its own team of coworkers for the work it is responsible for.

### Engineering

Investigates technical questions, implements changes, and verifies that they work.

```rbel code=engineering
(set engineering
  (subpack 'engineering "./coworkers/packs/engineering/"))
```

### Design

Works out how people should use and understand what we build. It develops proposals and reviews the experience against the work people need to do.

```rbel code=design
(set design
  (subpack 'design "./coworkers/packs/design/"))
```

### Project management

Keeps track of commitments, dependencies, and open decisions so coworkers know what is ready to move and what needs attention.

```rbel code=project-management
(set project-management
  (subpack 'project-management "./coworkers/packs/project-management/"))
```

## Engineering mount

TeamWorkspace's entry point declares the `engineering` subpack and binds `~engineering` to `./coworkers/packs/engineering/`, relative to this document. To mount Engineering, `cwr` selects `./coworkers/packs/engineering/MAIN.rbel.md` and checks read authority for the resolved source.

Before evaluating the entry point, `cwr` sets `~@` to Engineering's graph and `~parent` to TeamWorkspace's graph. From Engineering, `~parent/MAIN.rbel.md` resolves to this document. RBel evaluates Engineering's entry point in its own environment, and the final value describes Engineering's team.

## Pack declaration

The final block assembles the named values into the pack table.

```rbel code
(pack 'teamworkspace
  (list chief-of-staff randall dan justin jose)
  (list engineering design project-management))
```
