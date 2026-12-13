# Decode a sanitized thread/start response with the response schema

The 1,785-byte fixture includes its final newline. Prepare the input and
adapter definitions before timing. Check the entire result, including the
compact timestamps. No app server runs. The schema case targets 1 ms.

```rbel code=setup
(load "../../../../../areas/cwr/adapters/codex-app-server.rbel.md")
(set bench/codex-response (std/io/read-text "projects/rbel-performance/benchmarks/codex-thread-start-sanitized.json"))
(set phase/root (cadr (car (std/json/reader/node bench/codex-response))))
(def phase/values (key fields) (cadr (cadr (get key fields))))
(set phase/result (phase/values "result" phase/root))
(set phase/thread (phase/values "thread" phase/result))
(set phase/tables (list phase/root phase/result phase/thread
                   (cadr (car (phase/values "environments" phase/thread)))
                   (phase/values "status" phase/thread)
                   (phase/values "sandbox" phase/result)
                   (phase/values "activePermissionProfile" phase/result)))
(def phase/keys (table) (map car table))
```

```rbel id=fields-names-only example
(map phase/keys (map idfn phase/tables))
=> (("id" "result") ("thread" "model" "modelProvider" "serviceTier" "disabledPluginIds" "cwd" "runtimeWorkspaceRoots" "instructionSources" "approvalPolicy" "approvalsReviewer" "sandbox" "activePermissionProfile" "reasoningEffort" "multiAgentMode") ("id" "environments" "extra" "sessionId" "forkedFromId" "attachedToThreadId" "parentThreadId" "preview" "ephemeral" "section" "sectionEnteredAt" "projectId" "historyMode" "modelProvider" "model" "reasoningEffort" "createdAt" "updatedAt" "recencyAt" "status" "path" "cwd" "cliVersion" "originator" "source" "canAcceptDirectInput" "threadSource" "agentNickname" "agentRole" "gitInfo" "name" "daybreakEnabled" "daybreakProgramPropagationEnrolled" "turns") ("environmentId" "cwd" "runtimeWorkspaceRoots") ("type") ("type" "writableRoots" "networkAccess" "excludeTmpdirEnvVar" "excludeSlashTmp") ("id" "extends"))
```

```rbel id=fields-first example
(map phase/keys (map std/json/first-fields phase/tables))
=> (("id" "result") ("thread" "model" "modelProvider" "serviceTier" "disabledPluginIds" "cwd" "runtimeWorkspaceRoots" "instructionSources" "approvalPolicy" "approvalsReviewer" "sandbox" "activePermissionProfile" "reasoningEffort" "multiAgentMode") ("id" "environments" "extra" "sessionId" "forkedFromId" "attachedToThreadId" "parentThreadId" "preview" "ephemeral" "section" "sectionEnteredAt" "projectId" "historyMode" "modelProvider" "model" "reasoningEffort" "createdAt" "updatedAt" "recencyAt" "status" "path" "cwd" "cliVersion" "originator" "source" "canAcceptDirectInput" "threadSource" "agentNickname" "agentRole" "gitInfo" "name" "daybreakEnabled" "daybreakProgramPropagationEnrolled" "turns") ("environmentId" "cwd" "runtimeWorkspaceRoots") ("type") ("type" "writableRoots" "networkAccess" "excludeTmpdirEnvVar" "excludeSlashTmp") ("id" "extends"))
```

```rbel id=fields-last example
(map phase/keys (map std/json/last-fields phase/tables))
=> (("id" "result") ("thread" "model" "modelProvider" "serviceTier" "disabledPluginIds" "cwd" "runtimeWorkspaceRoots" "instructionSources" "approvalPolicy" "approvalsReviewer" "sandbox" "activePermissionProfile" "reasoningEffort" "multiAgentMode") ("id" "environments" "extra" "sessionId" "forkedFromId" "attachedToThreadId" "parentThreadId" "preview" "ephemeral" "section" "sectionEnteredAt" "projectId" "historyMode" "modelProvider" "model" "reasoningEffort" "createdAt" "updatedAt" "recencyAt" "status" "path" "cwd" "cliVersion" "originator" "source" "canAcceptDirectInput" "threadSource" "agentNickname" "agentRole" "gitInfo" "name" "daybreakEnabled" "daybreakProgramPropagationEnrolled" "turns") ("environmentId" "cwd" "runtimeWorkspaceRoots") ("type") ("type" "writableRoots" "networkAccess" "excludeTmpdirEnvVar" "excludeSlashTmp") ("id" "extends"))
```

```rbel id=full-response example
(std/json/decode bench/codex-response codex-app-server/response-schema)
=> (("id" "xxxxxxxxxxxx") ("result" (("thread" (("id" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("environments" ((("environmentId" "xxxxx") ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("runtimeWorkspaceRoots" ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"))))) ("extra" nil) ("sessionId" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("forkedFromId" nil) ("attachedToThreadId" nil) ("parentThreadId" nil) ("preview" "") ("ephemeral" nil) ("section" nil) ("sectionEnteredAt" nil) ("projectId" nil) ("historyMode" "xxxxxxxxx") ("modelProvider" "xxxxxx") ("model" "xxxxxxxxxxxxx") ("reasoningEffort" "xxxx") ("createdAt" (lit num foreign integer (foreign-integer "1796998502"))) ("updatedAt" (lit num foreign integer (foreign-integer "1796998502"))) ("recencyAt" (lit num foreign integer (foreign-integer "1796998502"))) ("status" (("type" "xxxx"))) ("path" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("cliVersion" "xxxxxxx") ("originator" "xxxxxxxxxx") ("source" "xxxxxx") ("canAcceptDirectInput" t) ("threadSource" nil) ("agentNickname" nil) ("agentRole" nil) ("gitInfo" nil) ("name" nil) ("daybreakEnabled" nil) ("daybreakProgramPropagationEnrolled" nil) ("turns" ()))) ("model" "xxxxxxxxxxxxx") ("modelProvider" "xxxxxx") ("serviceTier" "xxxxxxx") ("disabledPluginIds" ()) ("cwd" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("runtimeWorkspaceRoots" ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")) ("instructionSources" ()) ("approvalPolicy" "xxxxxxxxxx") ("approvalsReviewer" "xxxx") ("sandbox" (("type" "xxxxxxxxxxxxxx") ("writableRoots" ()) ("networkAccess" nil) ("excludeTmpdirEnvVar" nil) ("excludeSlashTmp" nil))) ("activePermissionProfile" (("id" "xxxxxxxxxx") ("extends" nil))) ("reasoningEffort" "xxxx") ("multiAgentMode" "xxxxxxxxxxxxxxxxxxx"))))
```
