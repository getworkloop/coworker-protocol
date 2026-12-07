# CWP style guide

## Action names

Use `verb_with_snake_case--object_with_snake_case` for action identifiers. Separate the verb phrase and object with `--`, and use underscores within each part:

- `respond_to--message`
- `reply_to--message`
- `create--conversation`
- `read--conversation_messages`

Supply the target participant separately from the action name.

This convention applies to CWP action identifiers across implementations. Language bindings follow their language conventions; for example, `cwp/request-invocation` is an RBel function name.

For prose and walkthroughs, follow the [shared writing style](../../memos/guidance/writing-style.md). For RBel code and executable documents, follow the [RBel style guide](../rbel/style-guide.rbel.md).
