# Team Workloop workspace pack

## Purpose

```rbel prose=workspace-purpose
Coordinate Team Workloop's work on Coworker Protocol and Workloop through a shared workspace where people, AI coworkers, and software can work together.
```

## End State

```rbel prose=workspace-end-state
Team members can find the right coworkers and packs, understand what each is responsible for, and bring them into work without losing the context, authority, or history needed to review and continue it. Packs provide an understandable company org chart while coworkers remain free to work across groups.
```

## Current State

```rbel prose=workspace-current-state
The workspace sketch includes the generic assistant. Its pack, variable, secret, and connection declarations are still being designed; the example child instance does not represent an installed Team Workloop pack.
```

## Constraints

```rbel prose=workspace-constraints
No consequential constraints identified.
```

## Judgment Guidance

```rbel prose=workspace-judgment-guidance
Prefer a small useful definition over premature organization.
```

## Risk Tolerance

```rbel prose=workspace-risk-tolerance
Not currently defined.
```

## Escalation Conditions

```rbel prose=workspace-escalation-conditions
None currently defined.
```

## Verification Steps

```rbel prose=workspace-verification-steps
Not currently defined.
```

## Revalidation

```rbel prose=workspace-revalidation
Not currently defined.
```

```rbel code=workspace-intent
(intent 'teamworkloop
  (purpose workspace-purpose)
  (end-state workspace-end-state)
  (current-state workspace-current-state)
  (constraints workspace-constraints)
  (judgment-guidance workspace-judgment-guidance)
  (risk-tolerance workspace-risk-tolerance)
  (escalation-conditions workspace-escalation-conditions)
  (verification-steps workspace-verification-steps)
  (revalidation workspace-revalidation))
```

```rbel code
(import "./assistant.rbel.md" as assistant)

(pack 'teamworkloop
  (intent workspace-intent)
  (coworkers assistant)
  (inputs)
  (packs))
```

```rbel example=child-instance
(import "./assistant.rbel.md" as assistant)
(import "./research.rbel.md" as research)

(pack 'teamworkloop
  (intent workspace-intent)
  (coworkers assistant)
  (inputs
    (input 'team-output (type 'string) (default "reports/"))
    (input 'research-key (type 'secret))
    (input 'team-mail (type 'connection)))
  (packs
    (instance 'research-a research
      (inputs
        (output-folder (input 'team-output))
        (api-key (input 'research-key))
        (mail (input 'team-mail))))))
```
