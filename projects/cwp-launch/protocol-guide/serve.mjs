import {guideBundle} from '../../../site/guide-bundle.mjs'
import {createServer} from 'node:http'
import {readFileSync} from 'node:fs'
import {prepare} from './brief.mjs'
import {chat} from '../../../infra/cloudflare/chat.mjs'

export function localServer(brief, env, generate) {
  const site = name => readFileSync(new URL('../../../site/'+name, import.meta.url))
  const page = `<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Ask Guide</title><link rel="stylesheet" href="/style.css">
<main><h1>Coworker Protocol</h1>${site('guide.html').toString().replace(/https:\/\/github.com\/[^"]+/, '/guide.rbel.md')}
<a href="https://coworkerprotocol.org/framework/">Read the framework</a></main>`
  const assets = new Map([
    ['/', ['text/html', page]],
    ['/guide.rbel.md',['text/plain',readFileSync(new URL('guide.rbel.md',import.meta.url))]],
    ['/guide.js', ['text/javascript', guideBundle()]],
    ...['style.css','guide.css'].map(name => ['/'+name,['text/css',site(name)]]),
  ])
  return createServer(async (req,res) => {
    const origin = 'http://127.0.0.1:'+req.socket.localPort
    if (req.headers.host !== origin.slice(7)) return res.writeHead(403).end()
    const asset = assets.get(req.url)
    if (asset && req.method === 'GET') return res.writeHead(200,{'content-type':asset[0]+'; charset=utf-8'}).end(asset[1])
    if (req.url !== '/api/guide') return res.writeHead(404).end()
    try {
      const request = new Request(origin+req.url,{method:req.method,headers:req.headers,
        ...(req.method === 'POST' ? {body:req,duplex:'half'} : {})})
      const response = await chat(request,env,brief,generate)
      res.writeHead(response.status,Object.fromEntries(response.headers)).end(await response.text())
    } catch { res.writeHead(400).end() }
  })
}

if (import.meta.main) {
  if (!process.env.GEMINI_API_KEY) throw Error('Set GEMINI_API_KEY before starting Guide.')
  console.log('Loading Guide’s pack…')
  const server = localServer(await prepare(), {GEMINI_API_KEY:process.env.GEMINI_API_KEY,GEMINI_MODEL:process.env.GEMINI_MODEL})
  server.listen(Number(process.env.PORT || 8247),'127.0.0.1',() => console.log('http://127.0.0.1:'+server.address().port))
}
