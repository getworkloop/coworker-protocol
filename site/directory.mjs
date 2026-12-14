import {realpathSync, readFileSync, lstatSync} from 'node:fs'
import {join} from 'node:path'

// Publish only the selected sources. No filesystem or URL lookup at run time.
export function snapshot(directory, names) {
  const root = realpathSync(directory)
  return Object.fromEntries(names.map(name => {
    let file = root
    for (const part of name.split('/')) {
      if (!part || part === '.' || part === '..' || /[:\\]/.test(part)) throw Error('Invalid source path')
      file = join(file, part)
      if (lstatSync(file).isSymbolicLink()) throw Error('Source symlink denied: '+name)
    }
    if (realpathSync(file) !== file || !lstatSync(file).isFile()) throw Error('Invalid source: '+name)
    return [name, readFileSync(file,'utf8')]
  }))
}

export const protocol = [
  'cwp/cwp', 'cwp/declarations', 'cwp/pack-composition', 'cwr/runtime',
  'cwr/adapters/software','cwr/adapters/codex-model','cwr/adapters/codex-app-server',
  ...['pack','chief','scheduler','delegation'].map(name=>'cwr/scenarios/office/'+name)
].map(name=>'areas/'+name+'.rbel.md')
export const language = ['rbel','bel','stdlib','subprocess','stdlib/json/json','stdlib/json/schema','stdlib/yaml']
  .map(name=>'areas/rbel/'+name+'.rbel.md')
