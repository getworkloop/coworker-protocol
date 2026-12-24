import { RBel } from "../../areas/rbel/integrations/typescript/mod.ts";

// Node and the Worker run the same two requests through a single evaluator.
export async function run(module, url) {
  let requests = 0;
  const vm = await RBel.create(module, {
    capabilities: {
      async read(endpoint) {
        if (endpoint !== url) throw Error("unexpected endpoint");
        requests++;
        const response = await fetch(endpoint);
        if (!response.ok) throw Error("HTTP " + response.status);
        return await response.text();
      },
      immediate: () => "ready",
      async fail() {
        throw Error("host-failed");
      },
    },
  });
  try {
    const [first, total] = await vm.evalList(
      `(fn (url)
         (do (set effects 0)
             (let a (rbel/integer/from-text (rbel/capability "read" url))
               (set effects (+ effects 1))
               (let b (rbel/integer/from-text (rbel/capability "read" url))
                 (list (+ a 1) (+ (+ a b) effects))))))`,
      url,
    );
    if (requests !== 2 || first !== 42 || total !== 83) {
      throw Error("incorrect resumed result or repeated operation");
    }
    if (await vm.eval('(rbel/capability "immediate" "")') !== "ready") {
      throw Error("incorrect immediate reply");
    }
    for (
      const [call, expected] of [
        ['(rbel/capability "missing" "")', "Unsupported capability: missing"],
        ['(rbel/capability "fail" "")', "host-failed"],
      ]
    ) {
      try {
        await vm.eval(call);
        throw Error("expected a failure");
      } catch (error) {
        if (!String(error).includes(expected)) throw error;
      }
    }
    if (await vm.eval("effects") !== 1) throw Error("lost evaluator state");
    return { request: { url }, result: first, error: "host-failed" };
  } finally {
    await vm.close();
  }
}
