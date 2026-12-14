# Nested JSON reply printer benchmark

Measure the Bel printer on the synthetic nested thread reply used to reproduce
the post-load REPL delay reported in [PR #145](https://github.com/getworkloop/coworker-protocol/pull/145).
The benchmark decodes the exact reply before timing and checks all 893 bytes
of the flat printed value. The timer covers the standard formatter and its
text conversion. Run with tracing off. It excludes JSON decoding, REPL
indentation, and terminal writes.

The target is 1 ms, as for the other [public text serialization cases](benchmark-text.rbel.md).
Run this case directly while its current cost makes routine runs expensive.

```sh
./coworkers/bin/rbel --benchmark areas/rbel/benchmark-print-json-reply.rbel.md
```

```rbel code
(namespace nil)
(set bench/nested-json-reply
  (deprecated/json/decode "{\"thread\":{\"id\":\"fixture-thread\",\"cwd\":\"/work/project\",\"preview\":\"A local synthetic response for the receive loop.\",\"turns\":[],\"modelProvider\":\"fixture\",\"status\":{\"type\":\"idle\"},\"gitInfo\":{\"branch\":\"main\",\"originUrl\":\"fixture\",\"sha\":\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"}},\"approvalPolicy\":\"never\",\"sandbox\":{\"type\":\"workspaceWrite\",\"writableRoots\":[\"/work/project\"],\"networkAccess\":false,\"excludeTmpdirEnvVar\":false},\"model\":\"fixture\",\"reasoningEffort\":\"medium\",\"cwd\":\"/work/project\",\"sessionInfo\":{\"label\":\"fixture\",\"details\":[\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\",\"local response content\"]}}"))
```

```rbel id=format-nested-json-reply example timing=format
bench/nested-json-reply
=> "(object (\"approvalPolicy\" \"never\") (\"cwd\" \"/work/project\") (\"model\" \"fixture\") (\"reasoningEffort\" \"medium\") (\"sandbox\" (object (\"excludeTmpdirEnvVar\" false) (\"networkAccess\" false) (\"type\" \"workspaceWrite\") (\"writableRoots\" (array \"/work/project\")))) (\"sessionInfo\" (object (\"details\" (array \"local response content\" \"local response content\" \"local response content\" \"local response content\" \"local response content\" \"local response content\" \"local response content\" \"local response content\" \"local response content\" \"local response content\")) (\"label\" \"fixture\"))) (\"thread\" (object (\"cwd\" \"/work/project\") (\"gitInfo\" (object (\"branch\" \"main\") (\"originUrl\" \"fixture\") (\"sha\" \"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"))) (\"id\" \"fixture-thread\") (\"modelProvider\" \"fixture\") (\"preview\" \"A local synthetic response for the receive loop.\") (\"status\" (object (\"type\" \"idle\"))) (\"turns\" (array)))))"
```
