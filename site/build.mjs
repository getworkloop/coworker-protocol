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
  company: ['Building a Coworker Protocol pack','company.rbel.md'],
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
const font = 'node_modules/@fontsource-variable/recursive/'
write(root+'/recursive.woff2', read(font+'files/recursive-latin-full-normal.woff2'))
write(root+'/recursive-license.txt', read(font+'LICENSE'))
const serif = 'node_modules/@fontsource-variable/source-serif-4/'
for (const style of ['normal','italic']) {
  write(root+'/serif-'+style+'.woff2',read(serif+'files/source-serif-4-latin-standard-'+style+'.woff2'))
}
write(root+'/serif-license.txt',read(serif+'LICENSE'))
write(root+'/cwp.svg',read('cwp.svg'))
const header = `<header>
<a class="brand" href="/"><img src="/cwp.svg" width="122" height="37" alt="Coworker Protocol"><span aria-hidden="true">Coworker Protocol</span></a>
<a class="git" href="${repo}">GitHub</a>
<details id="docs"><summary id="menu">Documentation</summary>
<nav aria-label="Documentation">
<a href="/">Overview</a>
<a href="/introduction/">Introduction</a>
<a href="/company/">Build a company pack</a>
<a href="/office/">Booking walkthrough</a>
<a href="/rbel/">RBel language</a>
<a href="/cwp/">CWP framework</a>
<a href="/cwr/">CWR runtime</a>
<a href="${repo}">GitHub</a>
</nav></details>
<script>
  const docs = document.querySelector('#docs')
  document.addEventListener('keydown', event => {
    if (docs.open && event.key === 'Escape') {
      docs.open = false
      docs.querySelector('summary').focus()
    }
  })
  document.addEventListener('click', event => {
    if (!docs.contains(event.target)) docs.open = false
  })
  docs.addEventListener('focusout', event => {
    if (event.relatedTarget && !docs.contains(event.relatedTarget)) docs.open = false
  })
</script></header>`
function page(route,title,body) {
  const dir=route==='404'?root:root+'/'+route
  mkdirSync(dir,{recursive:true})
  const file=route==='404'?root+'/404.html':dir+'/index.html'
  const link = 'href="/'+(route ? route+'/' : '')+'"'
  const navigation = header.replace('<a '+link,'<a aria-current="page" '+link)
  write(file,`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)} · Coworker Protocol</title><style>${css}</style>
<a class="skip" href="#main">Skip to content</a>${navigation}
<main id="main">${body}</main><footer><a href="/">Coworker Protocol</a> <a href="${repo}/tree/${revision}">Source at ${revision.slice(0,7)}</a></footer></html>`)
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
  const download = file.endsWith('.rbel.md') ? `<a href="/${path.basename(file)}" download>Download document</a>`:''
  if(download) {
    const entry=file
    const files=snapshot('..',route==='company'?[entry]:route==='rbel'?language:protocol)
    const sourceUrl='/'+path.basename(file)
    write(root+sourceUrl,files[entry])
    write(assets+'/'+route+'.json',JSON.stringify({entry:'~@/'+entry,files}))
    if(route==='company') {
      const instructions = '<p>Choose <strong>Run</strong> to run the company in this browser. The first run can take a few minutes. The ledger should show two refunds, $125 and $100, newest first.</p>'
      const experiment = '<p>Try <code>(company/refund-needs-approval? 100)</code>, then change the amount to <code>101</code>. In RBel, <code>nil</code> means no and <code>t</code> means yes.</p>'
      body=body.replace('<h2', () => instructions+runner('company/ledger',sourceUrl,escape)+experiment+'<h2')
    }
    if(route==='office') body=body.replace('<h2', '<p>Inspect the proposed meeting, then edit the expression and run it again.</p>'+runner('scenarios/office/tuesday-meeting',sourceUrl,escape)+'<h2')
    body=pageTools(body,sourceUrl,'/_rbel/'+route+'.json',escape)+'<script type="module" src="/_rbel/main.js"></script>'
  }
  page(route,title,`<article>${body}<aside><a href="${repo}/blob/${revision}/${file}">View source</a> ${download}${route==='office'?'<a href="/#run">Run this example locally</a>':''}</aside></article>`)
}
const intro=source('README.md')
const example=intro.split('## Running The Office')[1].split('## FAQ')[0]
const commands=example.split('```sh\n')[1].split('```')[0].replace('cd coworker-protocol\n','cd coworker-protocol\ngit checkout '+revision+'\n')
assert(source(sources.office[1]).includes('grant-covers-only-one-exact-booking'))
assert(commands.includes(sources.office[1]))
// Each strand starts at the agent and converges at the same permission check.
const strands = Array.from({length: 33}, (_, i) => {
  const y = (i - 16) * 8
  return `<path d="M32 106 C155 ${106+y} 170 ${106-y} 284 106 S425 ${106+y} 520 106"/>`
}).join('')
const diagram = read('diagram.svg','utf8').replace('<!-- strands -->',strands)
const limits = source(sources.office[1]).split('code=limits')[1].split('```')[0]
const attempts = limits.split('\n').map(line => line.trim())
  .filter(line => /^(booking|retry|again) \(attempt /.test(line))
assert.equal(attempts.length,3)
page('','On delegation',read('home.html','utf8')
  .replace('<!-- attempts -->',escape(attempts.join('\n')))
  .replace('<!-- diagram -->',diagram).replace('<!-- commands -->',escape(commands)))
page('404','Page missing','<article><h1>Page not found</h1><a href="/">Back to Coworker Protocol</a></article>')
write(root+'/revision.txt',revision+'\n')
for(const name of ['index.html','company/index.html','office/index.html','404.html']) assert(existsSync(root+'/'+name))
