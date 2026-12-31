# Local pack names

Edit names and display text in `pack.rbel.md`. Commit the accompanying
`identities.generated.rbel.md` so that normal RBel loads only read it.
The two example packs already have their original identities. A lost
mapping is an error. Restore it from Git before continuing.

From the protocol root, verify the existing Workloop declarations.

```sh
python3 resources/packs/identities.py resources/packs/workloop
python3 -B resources/packs/test_identities.py
```

The tool supports the literal forms in these examples. It checks both
the authored names and the previous committed allocations. Use Python
3.14+ to allocate new UUIDv7s. An ordinary display edit needs no allocation.
For an installation in another checkout, run these commands there.

```sh
tool="$WORKLOOP_RBEL_SOURCE/resources/packs/identities.py"
team=resources/packs/teamworkloop
python3 "$tool" "$team"
```

After adding a new person such as `(~lee "Lee")`, run
`python3 "$tool" "$team" --add '~lee'`. The new UUID is allocated
once. Subsequent checks use the checked-in UUID. To rename the symbol,
change its declarations and references together, then run
`python3 "$tool" "$team" --rename '~lee' '~lee-smith'`. This moves
the existing ID and reserves the former name. Deleting an allocation,
reassigning an old ID, reusing an old name or silently treating a rename
as a new person fails. Check against a specific prior release with
`--base REVISION`. The default comparison is with HEAD.

## Workloop publication

Workloop allocates the concrete schema pins, including the endpoint
bindings for [CWP grants](../../areas/cwp/entities/grant.rbel.md).
The demo keeps fixed revision slots. It does not implement general
schema evolution. The generated file records the old relationship
names that became authority and scope. Each capability and the history
query also have independent IDs.

Rebuild the [i2 selections](workloop/views.rbel.md) after changing the
views. Review the diff and commit the generated plans. The native
runner needs only these plans at runtime.

```sh
export PATH="$PWD/coworkers/bin:$PATH" RBEL_BUILD_MODE=planner
sh resources/packs/workloop/build-views.sh
coworkers/bin/rbel test --dir resources/packs/workloop
```

The query ceiling is enforced at the named read entry point. As with
other CWR examples, the host keeps raw graph access private. Existing
resource APIs enforce row, field and link policies independently.
