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
