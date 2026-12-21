import { strict as assert } from "node:assert";
import { chatTime } from "./chat_time.ts";

Deno.test("Eastern dates follow the message's local day and daylight saving", () => {
  // Still Saturday evening in New York, before the spring clock change.
  const posted = Date.parse("2027-03-14T02:00:00Z");
  const parse = (when: string) =>
    chatTime(`@assistant at ${when}, check the build`, posted, false);
  assert.equal(parse("11:55 pm Eastern")[1], Date.parse("2027-03-14T04:55Z"));
  assert.equal(
    parse("3 pm Eastern tomorrow")[1],
    Date.parse("2027-03-14T19:00Z"),
  );
  assert.equal(parse("12 pm UTC today")[1], Date.parse("2027-03-14T12:00Z"));
  assert.equal(parse("12 am UTC tomorrow")[1], Date.parse("2027-03-15T00:00Z"));
  assert.match(parse("2:30 am Eastern tomorrow")[0]!, /skipped or repeated/);
  assert.match(
    chatTime(
      "@assistant at 1:30 am Eastern, check",
      Date.parse("2027-11-07T04:00Z"),
      false,
    )[0]!,
    /skipped or repeated/,
  );
});

Deno.test("only an explicit time-first mention can create a schedule", () => {
  const posted = Date.parse("2026-12-21T12:00Z");
  for (
    const text of [
      "@assistant review",
      "@assistant at 90% CPU, should we scale?",
      "@assistant at 3 requests per second, how long will this take?",
      "@assistant at what time?",
      "quoted @assistant at 3 pm UTC, check",
    ]
  ) {
    assert.deepEqual(chatTime(text, posted, false), []);
  }
  for (
    const text of [
      "noon Eastern",
      "3 p.m. Eastern",
      "midnight UTC",
      "15:00 Eastern",
      "3 pm",
      "13 pm UTC",
      "3:70 pm Eastern",
      "3 pm Eastern every day",
    ]
  ) {
    assert.match(
      chatTime(`@assistant at ${text}, check`, posted, false)[0]!,
      /Nothing scheduled/,
    );
  }
  assert.match(
    chatTime("@assistant at 3 pm UTC, check", posted, true)[0]!,
    /text-only/,
  );
});
