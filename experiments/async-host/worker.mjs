import module from "./rbel-async-spike.wasm";
import { run } from "./continuation-shared.mjs";
export default {
  async fetch(request) {
    if (new URL(request.url).pathname === "/value") return new Response("41");
    try { return Response.json(await run(module, new URL("/value", request.url).href)); }
    catch (error) { return new Response(String(error.stack || error), {status: 500}); }
  }
};
