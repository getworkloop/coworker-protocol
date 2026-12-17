import {chat} from './chat.mjs'
import brief from './brief.txt'
export default {
  fetch(request, env) {
    if (!env.LIMIT || !env.CHATS) return new Response(null, {status:503})
    return chat(request,env,brief)
  }
}
