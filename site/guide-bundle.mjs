import {buildSync} from 'esbuild'
import {fileURLToPath} from 'node:url'

// The static site and the local Guide quickstart serve the same browser code.
export function guideBundle() {
  return buildSync({
    entryPoints: [fileURLToPath(new URL('./guide.js', import.meta.url))],
    format: 'esm', bundle: true, minify: true, write: false,
  }).outputFiles[0].contents
}
