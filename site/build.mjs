import {guideBundle} from './guide-bundle.mjs'
import {prepare as guideBrief} from '../projects/cwp-launch/protocol-guide/brief.mjs'
import {buildSync} from 'esbuild'
import {pageTools, example as runner} from './tools/components.mjs'
import {snapshot} from './directory.mjs'
import MarkdownIt from 'markdown-it'
import {readFileSync as read, writeFileSync as write, mkdirSync, statSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {posix as path} from 'node:path'
import assert from 'node:assert/strict'

const repo = 'https://github.com/getworkloop/coworker-protocol'
const revision = execFileSync('git',['rev-parse','HEAD'],{encoding:'utf8'}).trim()
const site = JSON.parse(read('site.json','utf8'))
const pages = site.pages.map(([route,title,label,file,bundle,example,before,after]) =>
  ({route: route === '/' ? '' : route,title,label,file,bundle,example,before,after}))
const home = pages.find(page => !page.route)
const documents = pages.filter(page => page.route)
const hrefFor = route => route ? '/'+route+'/' : '/'
const outputs = new Set()
function reserve(name) {
  assert(name && !name.includes('\\') && !name.split('/').some(p => !p || p==='.' || p==='..'),
    'Expected a relative output path: '+name)
  assert(!outputs.has(name), 'Duplicate site output: '+name)
  outputs.add(name)
  const target = path.join(root,name)
  mkdirSync(path.dirname(target),{recursive:true})
  return target
}
const md = new MarkdownIt({typographer:true})
const escape = md.utils.escapeHtml
const source = file => read('../'+file,'utf8')
const root = '../infra/cloudflare/public'
mkdirSync(root,{recursive:true})
const assets = root+'/_rbel'
reserve('_rbel/rbel.wasm')
for (const script of site.scripts) reserve('_rbel/'+path.parse(script).name+'.js')
buildSync({entryPoints:site.scripts,outdir:assets,bundle:true,format:'esm'})
buildSync({
  entryPoints: ['wave-demo.js'], outfile: reserve('wave-demo.js'), bundle: true, format: 'esm',
  loader: {'.html': 'text', '.css': 'text', '.svg': 'text'},
  alias: {'wave-diagram': './' + site.diagram}
})
const css = site.styles.map(file => read(file,'utf8')).join('\n')
const defaultFence = md.renderer.rules.fence
md.renderer.rules.fence = (tokens,i,...args) => {
  const {info,content} = tokens[i]
  if (!info.startsWith('rbel')) return defaultFence(tokens,i,...args)
  const kind = info.includes('example') ? 'Example' : info.includes('string') ? 'String' : 'Code'
  return `<details data-rbel-literate-only hidden open><summary>${kind}${info.includes('pending')?' · Pending':''}</summary><pre><code class="language-rbel" data-rbel-kind="code">${escape(content)}</code></pre></details>`
}
for (const [file,name] of site.assets) write(reserve(name),read(file))
const header = `<header>
<a class="brand" href="/"><img src="/cwp.svg" width="122" height="37" alt="Coworker Protocol"><span aria-hidden="true">Coworker Protocol</span></a>
<a class="git" href="${repo}">GitHub</a>
<details id="docs"><summary id="menu">Documentation</summary>
<nav aria-label="Documentation">
<a href="/booking/">Booking demo</a>
<a href="/booking/#download">Download RBel for macOS</a>
${pages.map(({route,label}) => `<a href="${escape(hrefFor(route))}">${escape(label)}</a>`).join('\n')}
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
write(reserve('analytics.js'),read('analytics.js'))
function page(route,title,body) {
  const file = reserve(route==='404' ? '404.html' : hrefFor(route).slice(1)+'index.html')
  const link = 'href="'+escape(hrefFor(route))+'"'
  const navigation = header.replace('<a '+link,'<a aria-current="page" '+link)
  write(file,`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)} · Coworker Protocol</title><style>${css}</style>
${route==='404' ? '' : `<script defer src="/analytics.js" data-path="${escape(hrefFor(route))}"></script>`}
<a class="skip" href="#main">Skip to content</a>${navigation}
<main id="main">${body}</main><footer><a href="/">Coworker Protocol</a> <a href="${repo}/tree/${revision}">Source at ${revision.slice(0,7)}</a></footer></html>`)
}
for (const {route,title,file,bundle,example,before,after} of documents) {
  assert(/^[a-z0-9_-]+$/.test(route) && route !== "404", "Invalid route: "+route)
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
      const local=documents.find(page=>page.file===dest)
      token.attrSet('href',(local?hrefFor(local.route):repo+'/blob/'+revision+'/'+dest)+(hash?'#'+hash:''))
    }
    return renderer.renderToken(tokens,i,options)
  }
  let body=md.render(source(file))
  if (route === 'explore-rbel') body = body.replaceAll('data-rbel-literate-only hidden open', 'open')
  const localMarkdown = route === 'explore-rbel' || route === 'framework'
  const sourceLink = localMarkdown ? '/'+path.basename(file) : repo+'/blob/'+revision+'/'+file
  if (localMarkdown && !file.endsWith('.rbel.md')) write(reserve(path.basename(file)),source(file))
  const download = file.endsWith('.rbel.md') ? `<a href="/${path.basename(file)}" download>Download document</a>`:''
  if(download) {
    const entry=file
    const dependencies = bundle === "self" ? [] : site[bundle]
    assert(Array.isArray(dependencies), 'Missing source bundle for '+route)
    const files=snapshot('..',[...new Set([...dependencies,entry])])
    const sourceUrl='/'+path.basename(file)
    write(reserve(path.basename(entry)),files[entry])
    write(reserve('_rbel/'+route+'.json'),JSON.stringify({entry:'~@/'+entry,files}))
    if (example) {
      const paragraph = text => text ? '<p>'+md.renderInline(text)+'</p>' : ''
      body=body.replace('<h2', () => paragraph(before)+runner(example,sourceUrl,escape)+paragraph(after)+'<h2')
    }
    body=pageTools(body,sourceUrl,'/_rbel/'+route+'.json',escape)+'<script type="module" src="/_rbel/main.js"></script>'
  }
  page(route,title,`<article>${body}<aside><a href="${sourceLink}">View source</a> ${download}${route===site.walkthrough?'<a href="/booking/#run">Run this example locally</a>':''}</aside></article>`)
}
const intro=source(pages.find(page => page.route === site.introduction).file)
const office=pages.find(page => page.route === site.walkthrough).file
const example=intro.split('## Running The Office')[1].split('## FAQ')[0]
const commands=example.split('```sh\n')[1].split('```')[0].replace('cd coworker-protocol\n','cd coworker-protocol\ngit checkout '+revision+'\n')
assert(source(office).includes('grant-covers-only-one-exact-booking'))
assert(commands.includes(office))
const limits = source(office).split('code=limits')[1].split('```')[0]
const attempts = limits.split('\n').map(line => line.trim())
  .filter(line => /^(booking|retry|again) \(attempt /.test(line))
assert.equal(attempts.length,3)
page('',home.title,source(home.file).replace('<!-- guide -->',source('site/guide.html').replace('/blob/main/', '/blob/'+revision+'/')))
write(reserve('guide.js'),guideBundle())
write(reserve('guide.css'),read('guide.css'))
write(reserve('_rbel/guide.txt'), await guideBrief())
write(reserve('refund.js'),read('refund.js'))
write(reserve('refund.css'),read('refund.css'))
page('booking','On delegation',source('site/booking.html')
  .replace('<!-- attempts -->',escape(attempts.join('\n')))
  .replace('<!-- commands -->',escape(commands)))
page('404',site.missing,source(site.errorPage).trim())
write(reserve('revision.txt'),revision+'\n')
for (const name of site.required) assert(outputs.has(name), 'Missing required output: '+name)
for (const name of outputs) assert(statSync(path.join(root,name)).size, 'Empty output: '+name)
