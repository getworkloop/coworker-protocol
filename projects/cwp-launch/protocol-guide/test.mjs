import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {once} from 'node:events'
import {prepare, readBrief} from './brief.mjs'
import {chat} from '../../../infra/cloudflare/chat.mjs'
import {localServer} from './serve.mjs'

const env = {GEMINI_API_KEY:'fake-for-test'}
const id = crypto.randomUUID()
const headers = {'content-type':'application/json',origin:'https://coworkerprotocol.org'}
function request(messages, extra = {}) {
  const body = JSON.stringify({messages,id})
  return new Request(headers.origin+'/api/guide',{method:'POST',body,
    headers:{...headers,'content-length':String(Buffer.byteLength(body)),...extra}})
}
function model(text) {
  return Response.json({candidates:[{finishReason:'STOP',content:{parts:[{thought:true,text:'omit'}, {text}]}}]})
}

test('The brief preserves literal newlines, quotes and backslashes', () => {
  assert.deepEqual(readBrief('=> "a\\"b\\\\c\nd"', '=> ("guide")'), ['a"b\\c\nd','guide'])
  for (const invalid of ['=> ()','=> ("a" name)','=> ("a" ("b"))','err> denied']) {
    assert.throws(() => readBrief('=> "instructions"', invalid), /could not read/)
  }
})

test('CWR reads the public source list, honors edits and denies missing grants', async () => {
  const source = readFileSync(new URL('guide.rbel.md',import.meta.url),'utf8')
  const brief = await prepare(source.replace('You are Guide','Test the bike shop'))
  assert.match(brief,/^Test the bike shop/)
  for (const name of ['introduction','framework','rbel','cwp','cwr','guide']) assert.ok(brief.includes('\n['+name+']\n'))
  const framework = brief.split('\n[framework]\n')[1].split('\n[rbel]\n')[0]
  assert.match(framework, /How is this different from Claude Code\?[\s\S]*\$101 refund needs approval/)
  await assert.rejects(prepare(source.replace('((consult guide (read-resource)))','nil')),/permission-denied|invalid-graph|could not read/)
})

test('local host serves chat without storage and passes only the current thread',async t=>{
  const calls=[]
  const server=localServer('instructions',env,async (url,opts)=>{
    calls.push(JSON.parse(opts.body))
    return model('An example [guide]')
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  t.after(()=>server.close())
  const origin='http://127.0.0.1:'+server.address().port
  assert.match(await (await fetch(origin)).text(),/See how I’m built/)
  const api=origin+'/api/guide'
  assert.deepEqual(await (await fetch(api)).json(),{stored:false})
  for (const messages of [['Hi'],['Hi','An example [guide]','Why?'],['New conversation']]) {
    const response=await fetch(api,{method:'POST',headers:{...headers,origin},body:JSON.stringify({id,messages})})
    assert.deepEqual(await response.json(),{answer:'An example [guide]'})
  }
  assert.deepEqual(calls[1].contents.map(m=>m.role),['user','model','user'])
  assert.equal(calls[2].contents.length,1)
  assert.equal(calls[0].systemInstruction.parts[0].text,'instructions')
})

test('public host saves only new exchanges with a 30 day expiry',async ()=>{
  const saved=[]
  const config={...env,CHATS:{put:(...args)=>saved.push(args)}}
  const response=await chat(request(['Earlier','Old answer','Follow up']),config,'brief',async()=>model('Answer'))
  assert.equal(response.status,200)
  const [key,value,options]=saved[0]
  assert.ok(key.startsWith(id+'/'))
  assert.equal(options.expirationTtl,2592000)
  assert.equal(JSON.parse(value).question,'Follow up')
  assert.equal(JSON.parse(value).answer,'Answer')
  assert.doesNotMatch(value,/Earlier|fake-for-test|brief/)
})

test('bad requests and throttled visitors never reach Gemini',async()=>{
  let calls=0
  const config={...env,LIMIT:{limit:async ({key})=>({success:key!=='busy'})}}
  const send=req=>chat(req,config,'brief',async()=>{calls++;return model('OK')})
  for (const messages of [[],[''],['x','y'],['x'.repeat(2001)],[{}]])
    assert.equal((await send(request(messages))).status,400)
  assert.equal((await send(request(['X'],{origin:'https://example.org'}))).status,403)
  assert.equal((await send(request(['X'],{'cf-connecting-ip':'busy'}))).status,429)
  assert.equal(calls,0)
  assert.equal((await send(request(['X'],{'cf-connecting-ip':'other'}))).status,200)
  assert.equal(calls,1)
})

test('blocked or unfinished replies stay out of the transcript',async()=>{
  let writes=0
  const config={...env,CHATS:{put:()=>writes++}}
  const result=await chat(request(['hello']),config,'brief',async()=>Response.json({
    candidates:[{finishReason:'SAFETY',content:{parts:[{text:'incomplete'}]}}],
  }))
  assert.equal(result.status,502)
  assert.equal(writes,0)
})

test('Guide formats Markdown and links only approved citations outside code', async () => {
  const {renderAnswer} = await import('../../../site/guide-markdown.mjs')
  const html = renderAnswer([
    '- **Support** [introduction, framework]', '- *Billing* [guide]', '',
    '`[cwr]`', '', '~~~js', '<script>example</script>', '~~~', '',
    '[other](https://example.org) ![image](https://example.org) <img src=x>',
  ].join('\n'), '/guide.rbel.md')
  assert.match(html, /<li><strong>Support<\/strong>/)
  assert.match(html, /<em>Billing<\/em>/)
  assert.match(html, /<code>\[cwr\]<\/code>/)
  assert.match(html, /&lt;script&gt;example/)
  assert.deepEqual([...html.matchAll(/href="([^"]+)"/g)].map(match => match[1]), [
    'https://coworkerprotocol.org/introduction/', 'https://coworkerprotocol.org/framework/', '/guide.rbel.md',
  ])
  assert.match(renderAnswer('[framework]', '/guide.rbel.md', 'http://localhost:8248/framework/'),
    /href="http:\/\/localhost:8248\/framework\/"/)
  assert.doesNotMatch(html, /<img|<script|example\.org/)
})
