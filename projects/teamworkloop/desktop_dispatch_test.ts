import { strict as assert } from "node:assert";
import { DesktopDispatch } from "./resume.ts";

const page = [
  "line",
  1,
  "history-page-v1 " + crypto.randomUUID() + " 000000001000000032",
];
const reactions = ["line", 2, "subscribe-reactions"];
const attention = ["line", 3, "subscribe-attention"];
const ready = () => true;

Deno.test("one page can pass other clients' subscriptions only once", () => {
  const dispatch = new DesktopDispatch();
  const queue = [reactions, attention, page, page];
  assert.equal(dispatch.take(queue, ready), page);
  assert.equal(dispatch.take(queue, ready), reactions);
  assert.equal(dispatch.take(queue, ready), attention);
  assert.equal(dispatch.take(queue, ready), page);
  assert.equal(queue.length, 0);
});

Deno.test("preserve same-peer order, session boundaries and unknown work", () => {
  for (
    const barrier of [
      ["line", 1, "subscribe-reads"],
      ["line", 2, "send"],
      ["line", 2, "subscribe-other"],
      ["closed", 2],
      ["snapshot-ready", 2],
      ["drain"],
      ["line", 2, "history-page-v1 "],
    ]
  ) {
    const queue = [reactions, barrier, page];
    assert.equal(new DesktopDispatch().take(queue, ready), reactions);
    assert.deepEqual(queue, [barrier, page]);
  }
  for (const unready of [1, 2]) {
    assert.equal(
      new DesktopDispatch().take([reactions, page], (peer) => peer !== unready),
      reactions,
    );
  }
});

Deno.test("bounded lookahead leaves a distant page in place", () => {
  const backlog = Array.from({ length: 32 }, () => [...attention]);
  const queue = [...backlog, page];
  const dispatch = new DesktopDispatch();
  assert.equal(dispatch.take(queue, ready), backlog[0]);
  assert.equal(dispatch.take(queue, ready), page);
  assert.deepEqual(queue, backlog.slice(1));
});

Deno.test("invalid page inputs stay in FIFO order", () => {
  for (const input of ["000000000000000000", "00000000100000000x"]) {
    const invalid = [
      "line",
      1,
      "history-page-v1 " + crypto.randomUUID() + " " + input,
    ];
    assert.equal(
      new DesktopDispatch().take([attention, invalid], ready),
      attention,
    );
  }
});
