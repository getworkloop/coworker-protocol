import {readFileSync, existsSync} from 'node:fs'
import {RbelRuntime} from '../../../site/tools/runtime.ts'

const files = {
  introduction: 'README.md', framework: 'site/framework.md',
  rbel: 'areas/rbel/rbel.rbel.md', cwp: 'areas/cwp/cwp.rbel.md',
  cwr: 'areas/cwr/runtime.rbel.md', guide: 'projects/cwp-launch/protocol-guide/guide.rbel.md',
}
const read = name => readFileSync(new URL('../../../'+files[name], import.meta.url), 'utf8')

async function runtimeBytes() {
  const built = new URL('../../../infra/cloudflare/public/_rbel/rbel.wasm', import.meta.url)
  if (existsSync(built)) return readFileSync(built)
  const response = await fetch('https://coworkerprotocol.org/_rbel/rbel.wasm', {signal: AbortSignal.timeout(30000)})
  if (!response.ok) throw Error('Unable to load the site runtime. See site/wasm.sh for a local build.')
  return response.arrayBuffer()
}

// Guide returns a flat list of strings. The REPL can wrap between items
// and prints actual line breaks inside the instructions.
export function readBrief(line) {
  const invalid = () => new Error('Guide could not read its brief. '+line)
  if (!line?.startsWith('=> (') || !line.endsWith(')')) throw invalid()
  const string = /\s*"((?:[^"\\]|\\["\\])*)"/gy
  const fields = []
  let at = 4
  while (at < line.length - 1) {
    string.lastIndex = at
    const match = string.exec(line)
    if (!match) throw invalid()
    fields.push(match[1].replace(/\\(["\\])/g, '$1'))
    at = string.lastIndex
  }
  if (!fields.length) throw invalid()
  return fields
}

export async function prepare(source = read('guide')) {
  const runtime = await RbelRuntime.create(await runtimeBytes(), new Map([['guide.rbel.md', source]]))
  runtime.documentReplInit('~@/guide.rbel.md')
  const [line] = runtime.documentReplSubmit('(guide/load-brief)').lines
  const [instructions, ...names] = readBrief(line)
  const docs = names.map(name => {
    if (!Object.hasOwn(files,name)) throw Error('Unknown public source: '+name)
    const text = name === 'guide' ? source : read(name)
    // Include the explanations from long language and runtime references.
    const body = ['rbel','cwr','cwp'].includes(name) ? text.replace(/^```[^\n]*\n[\s\S]*?^```\s*$/gm, '') : text
    return '['+name+']\n'+body
  })
  return [instructions, ...docs].join('\n\n')
}
