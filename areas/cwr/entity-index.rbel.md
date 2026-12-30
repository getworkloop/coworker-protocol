# Entity indexes

A graph takes a CWP schema as the second argument to
`cwr/initialize--graph`. Each type owns a tree of current versions.
A relationship names an ordered field on the source and a single
parent on the target. Use the first element of its pin as the name.

```rbel code
(namespace cwr)
(require "~cwr")
(require "~@/areas/cwp/entity.rbel.md")
```

## Read a page

The trusted writer calls `(cwr/commit--entities graph rows)` with
`(ref data readers)` triples. A complete list replaces an ordered field.
The value `(append-link ref)` adds one reference to the previous list.

Open a view with `(cwr/open--entity-index session grants)`. Call
`(view 'read ref)` for projected fields, `(view 'incoming ref name)`
for the parent or `(view 'outgoing ref name)` for all children.
`(view 'latest ref name 32)` returns up to 32 visible children in
posting order. A commit expires earlier views.
