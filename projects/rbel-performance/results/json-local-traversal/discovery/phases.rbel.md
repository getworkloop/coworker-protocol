# Decode a sanitized thread/start response with the response schema

The 1,785-byte fixture includes its final newline. Prepare the input and
adapter definitions before timing. Check the entire result, including the
compact timestamps. No app server runs. The schema case targets 1 ms.

```rbel code=setup
(load "../../../../../areas/cwr/adapters/codex-app-server.rbel.md")
(set bench/codex-response (std/io/read-text "projects/rbel-performance/benchmarks/codex-thread-start-sanitized.json"))
(set phase/raw (std/json/reader/node bench/codex-response))
(set phase/nodes (car phase/raw))
```

```rbel id=verify-complete-node example
(std/json/reader/node-value phase/nodes codex-app-server/response-schema)
=> (("id" "xxxxxxxxxxxx") ("result" (("thread" (("id" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("environments" ((("environmentId" "xxxxx") ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("runtimeWorkspaceRoots" ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"))))) ("extra" nil) ("sessionId" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("forkedFromId" nil) ("attachedToThreadId" nil) ("parentThreadId" nil) ("preview" "") ("ephemeral" nil) ("section" nil) ("sectionEnteredAt" nil) ("projectId" nil) ("historyMode" "xxxxxxxxx") ("modelProvider" "xxxxxx") ("model" "xxxxxxxxxxxxx") ("reasoningEffort" "xxxx") ("createdAt" (lit num foreign integer (foreign-integer "1796998502"))) ("updatedAt" (lit num foreign integer (foreign-integer "1796998502"))) ("recencyAt" (lit num foreign integer (foreign-integer "1796998502"))) ("status" (("type" "xxxx"))) ("path" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("cliVersion" "xxxxxxx") ("originator" "xxxxxxxxxx") ("source" "xxxxxx") ("canAcceptDirectInput" t) ("threadSource" nil) ("agentNickname" nil) ("agentRole" nil) ("gitInfo" nil) ("name" nil) ("daybreakEnabled" nil) ("daybreakProgramPropagationEnrolled" nil) ("turns" ()))) ("model" "xxxxxxxxxxxxx") ("modelProvider" "xxxxxx") ("serviceTier" "xxxxxxx") ("disabledPluginIds" ()) ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("runtimeWorkspaceRoots" ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")) ("instructionSources" ()) ("approvalPolicy" "xxxxxxxxxx") ("approvalsReviewer" "xxxx") ("sandbox" (("type" "xxxxxxxxxxxxxx") ("writableRoots" ()) ("networkAccess" nil) ("excludeTmpdirEnvVar" nil) ("excludeSlashTmp" nil))) ("activePermissionProfile" (("id" "xxxxxxxxxx") ("extends" nil))) ("reasoningEffort" "xxxx") ("multiAgentMode" "xxxxxxxxxxxxxxxxxxx"))))
```

```rbel id=parse-only example
(let (node remaining) (std/json/reader/node bench/codex-response)
  (list (car node) (car (car (cadr node))) (id (car remaining) \lf) (cdr remaining)))
=> ("object" "id" t nil)
```

```rbel id=complete example
(std/json/decode bench/codex-response codex-app-server/response-schema)
=> (("id" "xxxxxxxxxxxx") ("result" (("thread" (("id" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("environments" ((("environmentId" "xxxxx") ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("runtimeWorkspaceRoots" ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"))))) ("extra" nil) ("sessionId" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("forkedFromId" nil) ("attachedToThreadId" nil) ("parentThreadId" nil) ("preview" "") ("ephemeral" nil) ("section" nil) ("sectionEnteredAt" nil) ("projectId" nil) ("historyMode" "xxxxxxxxx") ("modelProvider" "xxxxxx") ("model" "xxxxxxxxxxxxx") ("reasoningEffort" "xxxx") ("createdAt" (lit num foreign integer (foreign-integer "1796998502"))) ("updatedAt" (lit num foreign integer (foreign-integer "1796998502"))) ("recencyAt" (lit num foreign integer (foreign-integer "1796998502"))) ("status" (("type" "xxxx"))) ("path" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("cliVersion" "xxxxxxx") ("originator" "xxxxxxxxxx") ("source" "xxxxxx") ("canAcceptDirectInput" t) ("threadSource" nil) ("agentNickname" nil) ("agentRole" nil) ("gitInfo" nil) ("name" nil) ("daybreakEnabled" nil) ("daybreakProgramPropagationEnrolled" nil) ("turns" ()))) ("model" "xxxxxxxxxxxxx") ("modelProvider" "xxxxxx") ("serviceTier" "xxxxxxx") ("disabledPluginIds" ()) ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("runtimeWorkspaceRoots" ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")) ("instructionSources" ()) ("approvalPolicy" "xxxxxxxxxx") ("approvalsReviewer" "xxxx") ("sandbox" (("type" "xxxxxxxxxxxxxx") ("writableRoots" ()) ("networkAccess" nil) ("excludeTmpdirEnvVar" nil) ("excludeSlashTmp" nil))) ("activePermissionProfile" (("id" "xxxxxxxxxx") ("extends" nil))) ("reasoningEffort" "xxxx") ("multiAgentMode" "xxxxxxxxxxxxxxxxxxx"))))
```
