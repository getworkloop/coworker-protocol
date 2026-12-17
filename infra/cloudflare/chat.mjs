// Shared by the loopback quickstart and the public Worker.
const error = status => new Response(null, {status})
export async function chat(request, env, brief, generate = fetch) {
  const url = new URL(request.url)
  if (url.pathname !== '/api/guide') return error(404)
  if (!env.GEMINI_API_KEY) return error(503)
  if (request.method === 'GET') return Response.json({stored: !!env.CHATS}, {headers:{'cache-control':'no-store'}})
  if (request.method !== 'POST') return error(405)
  if (request.headers.get('origin') !== url.origin) return error(403)
  if (request.headers.get('content-type') !== 'application/json') return error(415)
  const bytes = Number(request.headers.get('content-length'))
  if (!bytes || bytes > 65536) return error(413)
  if (env.LIMIT) {
    const {success} = await env.LIMIT.limit({key:request.headers.get('cf-connecting-ip') || 'unknown'})
    if (!success) return error(429)
  }
  const {id, messages} = await request.json().catch(() => null) ?? {}
  if (typeof id !== 'string' || !/^[a-f0-9-]{36}$/.test(id) ||
      !Array.isArray(messages) || messages.length > 13 || messages.length % 2 !== 1 ||
      messages.some((m,i) => typeof m !== 'string' || !m.trim() || m.length > (i%2 ? 8000 : 2000))) return error(400)

  const model = env.GEMINI_MODEL || 'gemini-3.5-flash-lite'
  const endpoint = 'https://generativelanguage.googleapis.com/v1beta/models/'+encodeURIComponent(model)+':generateContent'
  try {
    const result = await generate(endpoint, {
      method:'POST', signal:AbortSignal.timeout(45000),
      headers:{'content-type':'application/json','x-goog-api-key':env.GEMINI_API_KEY},
      body:JSON.stringify({
        systemInstruction:{parts:[{text:brief}]},
        contents:messages.map((text,i) => ({role:i%2 ? 'model' : 'user', parts:[{text}]})),
        generationConfig:{maxOutputTokens:2048},
      }),
    })
    if (!result.ok) {
      console.warn('Guide model HTTP status',result.status)
      return error(result.status === 429 ? 429 : 502)
    }
    const candidate = (await result.json()).candidates?.[0]
    const answer = candidate?.content?.parts?.filter(p=>!p.thought).map(p=>p.text).join('').trim()
    if (!answer || answer.length > 8000 || candidate.finishReason !== 'STOP') return error(502)
    if (env.CHATS) {
      const time = new Date().toISOString()
      await env.CHATS.put(id+'/'+time+'/'+crypto.randomUUID(),
        JSON.stringify({time,question:messages.at(-1),answer}), {expirationTtl:30*86400})
    }
    return Response.json({answer}, {headers:{'cache-control':'no-store'}})
  } catch (e) {
    console.warn('Guide request failed', e.name)
    return error(503)
  }
}
