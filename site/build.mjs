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
const [editableRoute,editorRoute,editorTitle] = site.editor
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
function page(route,title,body) {
  const file = reserve(route==='404' ? '404.html' : hrefFor(route).slice(1)+'index.html')
  const link = 'href="'+escape(hrefFor(route))+'"'
  const navigation = header.replace('<a '+link,'<a aria-current="page" '+link)
  write(file,`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)} · Coworker Protocol</title><style>${css}</style>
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
  const download = file.endsWith('.rbel.md') ? `<a href="/${path.basename(file)}" download>Download document</a>`:''
  if(download) {
    const entry=file
    const dependencies = bundle === "self" ? [] : site[bundle]
    assert(Array.isArray(dependencies), 'Missing source bundle for '+route)
    const files=snapshot('..',[...new Set([...dependencies,entry])])
    const sourceUrl='/'+path.basename(file)
    write(reserve(path.basename(entry)),files[entry])
    write(reserve('_rbel/'+route+'.json'),JSON.stringify({entry:'~@/'+entry,files}))
    if (route===editableRoute) {
      const renderFence = md.renderer.rules.fence
      md.renderer.rules.fence = (tokens,i,...args) => {
        const {info,content,map:[start,end]}=tokens[i]
        const match=/^rbel (code|example)=(.+)$/.exec(info)
        if (!match) return defaultFence(tokens,i,...args)
        const [,kind,name]=match
        const example=kind==='example'
        return `<label class="pack-field" id="edit-${example?'example-':''}${escape(name)}">${example?'Example · ':''}${escape(name)}<textarea spellcheck="false" autocapitalize="off" autocomplete="off" rows="${end-start-1}" wrap="${name==='policy'?'soft':'off'}" data-start="${start+1}" data-count="${end-start-2}">${escape(content.slice(0,-1))}</textarea></label>`
      }
      slugs.clear()
      const editable=md.render(files[entry])
      md.renderer.rules.fence=renderFence
      page(editorRoute,editorTitle,`<div class="pack-controls">
        <nav aria-label="Pack editor"><button id="run-pack">Run pack</button><button id="check-examples">Check examples</button><a href="#edit-policy">Policy</a><button id="download-pack">Download</button><button id="reset-pack" disabled>Reset</button></nav>
        <div role="status"><p id="pack-status"></p><pre id="pack-ledger" hidden></pre></div></div>
        <p><a href="${escape(hrefFor(route))}">Back to the walkthrough</a></p>
        <p>Change <strong>100</strong> to <strong>150</strong> in the <a href="#edit-policy">policy</a>, then run the pack. Does support still need approval for the $125 refund? Edit the <a href="#edit-example-limit">limit example</a> and its expected answers after <code>=&gt;</code>. <strong>Check examples</strong> runs them in order and stops at the first mismatch. <strong>Run pack</strong> skips examples.</p>
        <p>Edits stay in this tab. Download the file to keep them.</p>
        <textarea hidden id="original">${escape(files[entry])}</textarea>
        <article>${editable}</article><script type="module" src="/_rbel/company-editor.js"></script>`)
    }
    if (example) {
      const paragraph = text => text ? '<p>'+md.renderInline(text)+'</p>' : ''
      body=body.replace('<h2', () => paragraph(before)+runner(example,sourceUrl,escape)+paragraph(after)+'<h2')
    }
    body=pageTools(body,sourceUrl,'/_rbel/'+route+'.json',escape)+'<script type="module" src="/_rbel/main.js"></script>'
  }
  page(route,title,`<article>${body}<aside><a href="${repo}/blob/${revision}/${file}">View source</a> ${download}${route===site.walkthrough?'<a href="/#run">Run this example locally</a>':''}</aside></article>`)
}
const intro=source(pages.find(page => page.route === site.introduction).file)
const office=pages.find(page => page.route === site.walkthrough).file
const example=intro.split('## Running The Office')[1].split('## FAQ')[0]
const commands=example.split('```sh\n')[1].split('```')[0].replace('cd coworker-protocol\n','cd coworker-protocol\ngit checkout '+revision+'\n')
assert(source(office).includes('grant-covers-only-one-exact-booking'))
assert(commands.includes(office))
// Each strand starts at the agent and converges at the same permission check.
const strands = Array.from({length: 33}, (_, i) => {
  const y = (i - 16) * 8
  return `<path d="M32 106 C155 ${106+y} 170 ${106-y} 284 106 S425 ${106+y} 520 106"/>`
}).join('')
const diagram = read(site.diagram,'utf8').replace('<!-- strands -->',strands)
const limits = source(office).split('code=limits')[1].split('```')[0]
const attempts = limits.split('\n').map(line => line.trim())
  .filter(line => /^(booking|retry|again) \(attempt /.test(line))
assert.equal(attempts.length,3)
page('',home.title,source(home.file)
  .replace('<!-- attempts -->',escape(attempts.join('\n')))
  .replace('<!-- diagram -->',diagram).replace('<!-- commands -->',escape(commands)))
page('404',site.missing,source(site.errorPage).trim())
write(reserve('revision.txt'),revision+'\n')
for (const name of site.required) assert(outputs.has(name), 'Missing required output: '+name)
for (const name of outputs) assert(statSync(path.join(root,name)).size, 'Empty output: '+name)
