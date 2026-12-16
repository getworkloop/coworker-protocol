# Nested JSON reply printer benchmark

The [benchmark](../benchmark-print-json-reply.rbel.md) loads these inputs before timing begins.

```rbel code
(namespace bench)
(set nested-json-reply
  (deprecated/json/decode "{\"thread\":{\"id\":\"fixture-thread\",\"cwd\":\"/work/project\",\"preview\":\"A local synthetic response for the receive loop.\",\"turns\":[],\"modelProvider\":\"fixture\",\"status\":{\"type\":\"idle\"},\"gitInfo\":{\"branch\":\"main\",\"originUrl\":\"fixture\",\"sha\":\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"}},\"approvalPolicy\":\"never\",\"sandbox\":{\"type\":\"workspaceWrite\",\"writableRoots\":[\"/work/project\"],\"networkAccess\":false,\"excludeTmpdirEnvVar\":false},\"model\":\"fixture\",\"reasoningEffort\":\"medium\",\"cwd\":\"/work/project\",\"sessionInfo\":{\"label\":\"fixture\",\"details\":[\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\"]}}"))
(export nested-json-reply)
```
