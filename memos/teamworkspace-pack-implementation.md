# TeamWorkspace Pack Implementation Notes

The TeamWorkspace pack sketches use the final value of an RBel document as its interface. The first milestone is for `cwr` to start at the TeamWorkspace entry point and mount Engineering from its own entry point. [TeamWorkspace sketch](../MAIN.rbel.md) · [Chief of Staff sketch](../coworkers/chief-of-staff.rbel.md)

## Loading CWP definitions

Pack entry points use `load` to evaluate `cwp.rbel.md` in their own environment. The CWP document defines `pack`, `coworker`, `subpack`, and `requires`. Relative paths resolve from the document that calls `load`. [RBel file conventions](../areas/rbel/rbel.rbel.md#file-conventions)

## CWP pack assembly

- Use tables as the default shape for structured CWP definitions. A pack's `MAIN.rbel.md` returns a pack table with named fields such as `name`, `coworkers`, and `subpacks`. `cwr` validates those fields by name, independent of their order.
- The `pack` function builds the pack table that describes a particular team. Action results follow their own contracts and can return other values, such as text from a file read.
- The root declares coworkers uniformly and points to their definitions under `coworkers/`. Each coworker's adapter determines how they interact. The Chief of Staff's file-read dependency lives in its definition. The installation supplies the reader and grants access to specific files.
- The root names Engineering, Design, and Project Management under `coworkers/packs/`. Each subpack defines its own team. Implement the Engineering mount first.
- Have `cwr` resolve the Engineering binding relative to the declaring document, select the child entry point, and check read authority before supplying source to RBel. Before evaluating the child, set `~@` to Engineering's graph and bind `~parent` to TeamWorkspace's graph. Use the child's final value as its pack declaration. [CWP bindings](../areas/cwp/cwp.rbel.md#bindings) · [CWP Pack](../areas/cwp/cwp.rbel.md#cwp-pack)

## Verification

- Evaluate TeamWorkspace and Engineering separately and confirm each entry point returns its own pack table.
- Run `cwr` from the TeamWorkspace entry point. Verify that Engineering resolves `~parent/MAIN.rbel.md` back to TeamWorkspace and returns its own pack declaration. Verify that a denied source read stops evaluation.

Run `rbel MAIN.rbel.md` to evaluate the root pack table. Engineering's entry point currently returns an empty roster. The runtime should establish the declared subpack bindings when it loads TeamWorkspace and evaluate a subpack when needed.
