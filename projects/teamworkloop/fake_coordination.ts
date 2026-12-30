import { strict as assert } from "node:assert";

type Row = Record<string, string | number>;
type Call = [string, Record<string, unknown>];

function* organize(target: Row): Generator<Call, void, Row[] | null> {
  for (
    const [op, status] of [
      ["rename", "renamed"],
      ["archive", "archived"],
      ["restore", "restored"],
    ]
  ) {
    const call: Call = ["cwr_" + op + "_branch", {
      ...target,
      request_id: op,
      ...(op === "rename" ? { text: "Launch review" } : {}),
    }];
    const result = yield call;
    assert.deepEqual(result, [{ ...target, status }]);
    assert.deepEqual(yield call, result);
  }
}

// Script only the provider. IDs and reply text come from real tool results.
export function* coordinate(
  body: string,
  context: Record<string, unknown>,
): Generator<Call, string, Row[] | null> {
  const { conversation_id, message_id } = context;
  if (body.startsWith("@assistant organize ")) {
    const id = Number(body.split(" ").at(-1));
    yield* organize({ conversation_id: id });
    return "Organized";
  }
  if (body.startsWith("@assistant delegate ")) {
    const pending = yield ["cwr_send_message", {
      conversation_id: Number(body.split(" ").at(-1)),
      text: "@reviewer hold",
      request_id: "delegate",
      return_on: "post",
    }];
    assert.equal(pending?.[0].status, "pending");
    return "Delegated " + pending![0].message_id;
  }
  if (body.startsWith("@assistant withdraw ")) {
    const [target, source] = body.split(" ").slice(-2).map(Number);
    const stop: Call = ["cwr_stop_invocation", {
      conversation_id: target,
      message_id: source,
      request_id: "withdraw",
    }];
    const stopped = yield stop;
    assert.deepEqual(stopped, [{
      conversation_id: target,
      message_id: source,
      status: "stopped",
    }]);
    assert.deepEqual(yield stop, stopped);
    return "Stopped";
  }
  if (body.startsWith("@assistant check ")) {
    const answer = yield ["cwr_send_message", {
      conversation_id: Number(body.split(" ").at(-1)),
      request_id: "hold",
      text: "@reviewer wait",
    }];
    assert.equal(answer, null);
    return "Reply withheld";
  }
  const grants = yield ["cwr_permissions", { conversation_id }];
  assert(!grants?.some((r) => r.operation === "invoke"));
  if (body === "@assistant revoked") {
    assert.deepEqual(grants, []);
    assert.equal(
      yield ["cwr_send_message", {
        conversation_id,
        request_id: "revoked",
        text: "must not post",
      }],
      null,
    );
    return "Grant withdrawn";
  }
  assert(grants?.some((r) => r.operation === "branch"));
  const reports = [];
  const count = body === "@assistant coordinate" ? 5 : 1;
  for (let i = 0; i < count; i++) {
    const branch: Call = ["cwr_create_branch", {
      conversation_id,
      message_id,
      text: "Review " + i,
      request_id: "branch" + i,
    }];
    const created = yield branch;
    assert(created);
    assert.deepEqual(yield branch, created);
    const id = created[0].conversation_id;
    const child = yield ["cwr_permissions", { conversation_id: id }];
    assert(child?.some((r) => r.operation === "invoke"));
    if (count === 5 && i === 0) {
      for (const extra of [{ sender: "reviewer" }, { grants: [] }]) {
        assert.equal(
          yield ["cwr_send_message", {
            conversation_id: id,
            request_id: "invalid",
            text: "must not post",
            ...extra,
          }],
          null,
        );
      }
      const note = yield ["cwr_send_message", {
        conversation_id: id,
        request_id: "note",
        text: "FYI @assistant",
      }];
      assert(note);
      assert.match(String(note[0].status), /without requesting work/);
      assert.equal(note[0].reply_message_id, undefined);
    }
    const text = count === 1
      ? "@reviewer investigate"
      : i === 0
      ? "@assistant investigate"
      : "@assistant status";
    const ask: Call = ["cwr_send_message", {
      conversation_id: id,
      request_id: "ask" + i,
      text,
    }];
    const answer = yield ask;
    assert(answer);
    assert.deepEqual(yield ask, answer);
    assert.equal(
      yield ["cwr_send_message", { ...ask[1], text: "changed" }],
      null,
    );
    assert.equal(answer[0].author, count === 1 ? "reviewer" : "assistant");
    reports.push(answer[0].text);
  }
  assert.equal(
    yield ["cwr_send_message", {
      conversation_id,
      text: "@assistant cycle",
      request_id: "cycle",
    }],
    null,
  );
  return reports.join(" / ");
}

export function* uuidHandoff(
  body: string,
  context: Record<string, unknown>,
): Generator<Call, string, Row[] | null> {
  assert(!("conversation_id" in context));
  assert(!("message_id" in context));
  assert.match(String(context.graph_ref), /^cwp:\/\/[a-f0-9-]{36}$/);
  const { conversation_ref, message_ref, coworker_ref } = context;
  assert(
    context.actor_ref && coworker_ref && context.invocation_ref && message_ref,
  );
  if (body.startsWith("@assistant uuid stop ")) {
    const pending = JSON.parse(body.slice("@assistant uuid stop ".length));
    const stop: Call = ["cwr_stop_invocation", {
      conversation_ref: pending.conversation_ref,
      invocation_ref: pending.invocation_ref,
      request_id: "stop",
    }];
    const stopped = yield stop;
    assert.deepEqual(stopped, [{ ...pending, status: "stopped" }]);
    assert.deepEqual(yield stop, stopped);
    return "Stopped";
  }
  const list = yield ["cwr_list_conversations", {}];
  assert(list?.some((row) => row.conversation_ref === conversation_ref));
  const permissions = yield ["cwr_permissions", { conversation_ref }];
  assert(permissions?.some((row) => row.operation === "branch"));
  const found = yield ["cwr_search_conversations", { query: "kite workshop" }];
  assert(found);
  const origin = found[0];
  assert.equal(origin.conversation_ref, conversation_ref);
  assert(origin.message_ref);
  assert.equal(
    yield ["cwr_browse_conversation", { conversation_ref, conversation_id: 1 }],
    null,
  );
  const browse = yield ["cwr_browse_conversation", {
    conversation_ref,
    message_ref: origin.message_ref,
  }];
  assert.deepEqual(browse?.[0], origin);
  const request: Call = ["cwr_create_branch", {
    conversation_ref,
    message_ref: origin.message_ref,
    text: "Review",
    request_id: "create",
  }];
  const created = yield request;
  assert(created);
  assert.deepEqual(yield request, created);
  const child = created[0].conversation_ref;
  assert.equal(created[0].parent_conversation_ref, conversation_ref);
  assert.equal(created[0].source_message_ref, origin.message_ref);
  const branches = yield ["cwr_navigate_conversation", { conversation_ref }];
  assert(branches?.some((b) => b.conversation_ref === child));
  yield* organize({ conversation_ref: child });
  const resolved = yield ["cwr_resolve_ref", { ref: child }];
  assert.equal(resolved?.[0].conversation_ref, child);
  assert.equal(resolved?.[0].source_message_ref, origin.message_ref);
  assert.equal(
    yield ["cwr_send_message", {
      conversation_ref,
      text: "@assistant cycle",
      request_id: "cycle",
    }],
    null,
  );
  const posted = yield ["cwr_send_message", {
    conversation_ref: child,
    text: "FYI",
    request_id: "note",
  }];
  assert(posted?.[0].message_ref && !posted[0].invocation_ref);
  const ask: Call = ["cwr_send_message", {
    conversation_ref: child,
    text: "@assistant status",
    coworker_ref,
    request_id: "ask",
  }];
  assert.equal(
    yield ["cwr_send_message", { ...ask[1], text: "@other status" }],
    null,
  );
  const answered = yield ask;
  assert(answered?.[0].reply_message_ref);
  assert.deepEqual(yield ask, answered);
  assert.equal(
    yield ["cwr_send_message", { ...ask[1], text: "@assistant changed" }],
    null,
  );
  const start: Call = ["cwr_send_message", {
    conversation_ref: child,
    text: "@assistant uuid hold",
    request_id: "hold",
    return_on: "post",
  }];
  const pending = yield start;
  assert(pending?.[0].invocation_ref);
  assert.deepEqual(yield start, pending);
  assert.equal(pending[0].status, "pending");
  return JSON.stringify(pending[0]);
}

// Only script the provider. The second turn must find the actual reply.
export function* watchBranch(
  context: Record<string, unknown>,
): Generator<Call, string, Row[] | null> {
  const { conversation_ref, message_ref, watched_conversation_ref } = context;
  if (watched_conversation_ref) {
    const history = yield ["cwr_browse_conversation", {
      conversation_ref: watched_conversation_ref,
    }];
    const reply = history?.find((row) => row.text === "Reviewed the launch.");
    assert(reply);
    return "Report: " + reply.text;
  }
  const branch = yield ["cwr_create_branch", {
    conversation_ref,
    message_ref,
    text: "Standup review",
    request_id: "branch",
  }];
  const child = branch![0].conversation_ref;
  const work = yield ["cwr_send_message", {
    conversation_ref: child,
    text: "@assistant wait",
    return_on: "post",
    request_id: "review",
  }];
  assert(work?.[0].invocation_ref);
  const receipt = yield ["cwr_invoke_action", {
    address: "@notifications--register--watch",
    input: {
      conversation_ref: child,
      request_id: "standup",
      instruction: "Review the result and report back.",
    },
  }];
  assert.equal(receipt?.[0].status, "pending");
  return "Delegated and registered";
}
