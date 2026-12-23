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

// Read only the string and list of strings that Guide exports. The REPL
// wraps lists between items and preserves real newlines inside strings.
export function readBrief(intent, sources) {
  const invalid = () => new Error('Guide could not read its brief. '+(sources ?? ''))
  const instructions = /^=> "((?:[^"\\]|\\["\\])*)"$/.exec(intent)
  if (!instructions || !sources?.startsWith('=> (') || !sources.endsWith(')')) throw invalid()
  const unquote = text => text.replace(/\\(["\\])/g, '$1')
  const names = []
  const string = /\s*"((?:[^"\\]|\\["\\])*)"/gy
  let at = 4
  while (at < sources.length - 1) {
    string.lastIndex = at
    const match = string.exec(sources)
    if (!match) throw invalid()
    names.push(unquote(match[1]))
    at = string.lastIndex
  }
  if (!names.length) throw invalid()
  return [unquote(instructions[1]), ...names]
}

export async function prepare(source = read('guide')) {
  const runtime = await RbelRuntime.create(await runtimeBytes(), new Map([['guide.rbel.md', source]]))
  runtime.documentReplInit('~@/guide.rbel.md')
  const result = expression => runtime.documentReplSubmit(expression).lines[0]
  const sources = result('(guide/load-sources)')
  const [instructions, ...names] = readBrief(result('guide/intent'), sources)
  const docs = names.map(name => {
    if (!Object.hasOwn(files,name)) throw Error('Unknown public source: '+name)
    const text = name === 'guide' ? source : read(name)
    // Include the explanations from long language and runtime references.
    const body = ['rbel','cwr','cwp'].includes(name) ? text.replace(/^```[^\n]*\n[\s\S]*?^```\s*$/gm, '') : text
    return '['+name+']\n'+body
  })
  return [instructions, ...docs].join('\n\n')
}
