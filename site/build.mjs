import {buildSync} from 'esbuild'
import {pageTools, example as runner} from './tools/components.mjs'
import {snapshot, protocol, language} from './directory.mjs'
import MarkdownIt from 'markdown-it'
import {readFileSync as read, writeFileSync as write, mkdirSync, existsSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {posix as path} from 'node:path'
import assert from 'node:assert/strict'

const repo = 'https://github.com/getworkloop/coworker-protocol'
const revision = execFileSync('git',['rev-parse','HEAD'],{encoding:'utf8'}).trim()
const sources = {
  rbel: ['RBel','areas/rbel/rbel.rbel.md'],
  cwp: ['CWP','areas/cwp/cwp.rbel.md'],
  cwr: ['CWR','areas/cwr/runtime.rbel.md'],
  office: ['The Office','areas/cwr/scenarios/office/delegation.rbel.md'],
  introduction: ['Introduction','README.md'],
}
const md = new MarkdownIt({typographer:true})
const escape = md.utils.escapeHtml
const source = file => read('../'+file,'utf8')
const root = '../infra/cloudflare/public'
mkdirSync(root,{recursive:true})
const assets = root+'/_rbel'
mkdirSync(assets,{recursive:true})
buildSync({entryPoints:['tools/main.ts','tools/repl-worker.ts'],outdir:assets,bundle:true,format:'esm'})
const css = read('style.css','utf8')+'\n'+read('tools/style.css','utf8')
const defaultFence = md.renderer.rules.fence
md.renderer.rules.fence = (tokens,i,...args) => {
  const {info,content} = tokens[i]
  if (!info.startsWith('rbel')) return defaultFence(tokens,i,...args)
  const kind = info.includes('example') ? 'Example' : info.includes('string') ? 'String' : 'Code'
  return `<details data-rbel-literate-only hidden open><summary>${kind}${info.includes('pending')?' · Pending':''}</summary><pre><code class="language-rbel" data-rbel-kind="code">${escape(content)}</code></pre></details>`
}
const header = `<header><a href="/" class="brand"><svg width="35" height="33" viewBox="0 0 35 33" aria-hidden="true"><path d="M17 2 3 10v14l14 7 14-7V10Z M3 10l14 8 14-8M17 18v13" stroke="currentColor" stroke-width="2.5" fill="none"/><circle cx="17" cy="17" r="5" fill="#f54e28"/></svg>Coworker Protocol</a>
<nav>${Object.entries(sources).slice(0,4).map(([key,[title]])=>`<a href="/${key}/">${title}</a>`).join('')}<a href="${repo}">GitHub ↗</a></nav></header>`
function page(route,title,body) {
  const dir=route==='404'?root:root+'/'+route
  mkdirSync(dir,{recursive:true})
  const file=route==='404'?root+'/404.html':dir+'/index.html'
  write(file,`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)} · Coworker Protocol</title><style>${css}</style>
${header.replace('href="/'+route+'/"','aria-current="page" href="/'+route+'/"')}
<main>${body}</main><footer><a href="/">Coworker Protocol</a><a href="${repo}/tree/${revision}">Source · ${revision.slice(0,7)} ↗</a></footer></html>`)
}
for (const [route,[title,file]] of Object.entries(sources)) {
  const slugs = new Set()
  md.renderer.rules.heading_open = (tokens,i) => {
    const slug=tokens[i+1].content.toLowerCase().replace(/[^\p{L}\p{N}_ -]/gu,'').replaceAll(' ','-')
    let id=slug
    for(let n=1;slugs.has(id);n++) id=slug+'-'+n
    slugs.add(id)
    return `<${tokens[i].tag} id="${id}">`
  }
  md.renderer.rules.link_open = (tokens,i,options,env,renderer) => {
    const token=tokens[i], href=token.attrGet('href')
    if(!/^(?:[a-z]+:|#|\/)/i.test(href)) {
      const [target,hash]=href.split('#')
      const dest=path.join(path.dirname(file),target)
      const local=Object.keys(sources).find(k=>sources[k][1]===dest)
      token.attrSet('href',(local?'/'+local+'/':repo+'/blob/'+revision+'/'+dest)+(hash?'#'+hash:''))
    }
    return renderer.renderToken(tokens,i,options)
  }
  let body=md.render(source(file))
  const download = file.endsWith('.rbel.md') ? `<a href="/${path.basename(file)}" download>Download document ↓</a>`:''
  if(download) {
    const entry=file
    const files=snapshot('..',route==='rbel'?language:protocol)
    const sourceUrl='/'+path.basename(file)
    write(root+sourceUrl,files[entry])
    write(assets+'/'+route+'.json',JSON.stringify({entry:'~@/'+entry,files}))
    if(route==='office') body=body.replace('<h2', '<p>Inspect the proposed meeting, then edit the expression and run it again.</p>'+runner('scenarios/office/tuesday-meeting',sourceUrl,escape)+'<h2')
    body=pageTools(body,sourceUrl,'/_rbel/'+route+'.json',escape)+'<script type="module" src="/_rbel/main.js"></script>'
  }
  page(route,title,`<article><aside>${title} · <a href="${repo}/blob/${revision}/${file}">View source ↗</a> ${download}</aside>${route==='office'?'<a href="/#run">Run this example locally ↓</a>':''}${body}</article>`)
}
const intro=source('README.md')
const example=intro.split('## Running The Office')[1].split('## FAQ')[0]
const commands=example.split('```sh\n')[1].split('```')[0].replace('cd coworker-protocol\n','cd coworker-protocol\ngit checkout '+revision+'\n')
assert(source(sources.office[1]).includes('grant-covers-only-one-exact-booking'))
assert(commands.includes(sources.office[1]))
page('','People, AI and software',read('home.html','utf8').replace('<!-- commands -->',escape(commands)).replace('<!-- illustration -->',read('diagram.svg','utf8')))
page('404','Page missing','<article><h1>Page not found</h1><a href="/">Back to Coworker Protocol</a></article>')
write(root+'/revision.txt',revision+'\n')
for(const name of ['index.html','office/index.html','404.html']) assert(existsSync(root+'/'+name))
