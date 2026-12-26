import { strict as assert } from "node:assert";

type Row = Record<string, string | number>;
type Call = [string, Record<string, unknown>];

// Script only the provider. IDs and reply text come from real tool results.
export function* coordinate(
  body: string,
  context: Record<string, unknown>,
): Generator<Call, string, Row[] | null> {
  const { conversation_id, message_id } = context;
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
