# BFDS browser components

The browser supplies the React implementation of each export. The pack
gives RBel callers names for those components. A rendered tree carries
the implementation identifier, the configuration and the selected children.

Bind `~bfds` to `cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d` and require it before using
these exports. The host chooses this document for that resource.
Another implementation can export different values under the same names.

```rbel code
(namespace ~bfds)
```

## Layout

```rbel code
(set Page 'bfds/Page)
(export Page)
(set Stack 'bfds/Stack)
(export Stack)
(set Inline 'bfds/Inline)
(export Inline)
(set Card 'bfds/Card)
(export Card)
(set List 'bfds/List)
(export List)
(set ListItem 'bfds/ListItem)
(export ListItem)
```

## Content

```rbel code
(set Heading 'bfds/Heading)
(export Heading)
(set Text 'bfds/Text)
(export Text)
(set TextStack 'bfds/TextStack)
(export TextStack)
(set Badge 'bfds/Badge)
(export Badge)
```

## Controls

```rbel code
(set Button 'bfds/Button)
(export Button)
(set Input 'bfds/Input)
(export Input)
(set TextArea 'bfds/TextArea)
(export TextArea)
(set Disclosure 'bfds/Disclosure)
(export Disclosure)
```
