// Trusted browser capability. Only the binding survives a same-tab reload.
// The matching HttpOnly cookie and server session expire independently.
const key = "cwp.first.binding";
let binding = sessionStorage.getItem(key) ?? "";

export function authorizedFetch(input, init) {
  const request = new Request(input, {
    ...init,
    credentials: "same-origin",
    redirect: "error",
  });
  if (new URL(request.url).origin !== location.origin) {
    throw Error("Expected same origin");
  }
  if (binding) request.headers.set("x-session-binding", binding);
  return fetch(request);
}

async function post(path, body = {}) {
  const res = await authorizedFetch("identity/" + path, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw Error("Identity request declined");
  return res.json();
}

function accept({ principal, deviceRef, provisional, binding: next }) {
  if (next) {
    binding = next;
    sessionStorage.setItem(key, next);
  }
  return { principal, deviceRef, provisional };
}

export async function resume() {
  const me = await authorizedFetch("identity/me");
  if (me.status === 401) return accept(await post("guest"));
  if (!me.ok) throw Error("Could not resume session");
  return accept(await me.json());
}

async function assertion(options) {
  const credential = await navigator.credentials.get({
    publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options),
  });
  return credential.toJSON();
}

export async function signIn() {
  const { ticket, options } = await post("login/options");
  return accept(
    await post("login/verify", { ticket, response: await assertion(options) }),
  );
}

export async function claim(code) {
  if (location.protocol === "https:" && code === undefined) {
    code = prompt("One-time enrollment code")?.trim();
    if (!code) throw Error("Enrollment cancelled");
  }
  const { ticket, options, proof } = await post("claim/options", { code });
  const credential = await navigator.credentials.create({
    publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(options),
  });
  // Only the new credential can confirm the claim. Ordinary sign-in remains discoverable.
  proof.allowCredentials = [{ type: "public-key", id: credential.id }];
  return accept(
    await post("claim/verify", {
      ticket,
      response: credential.toJSON(),
      assertion: await assertion(proof),
    }),
  );
}

export async function logout() {
  await post("logout");
  binding = "";
  sessionStorage.removeItem(key);
}
