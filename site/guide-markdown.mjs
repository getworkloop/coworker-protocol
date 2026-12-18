import MarkdownIt from 'markdown-it'

// Keep model-supplied HTML inert. Only named citations may create links.
const md = new MarkdownIt({html: false}).disable('reference')
const {escapeHtml} = md.utils
md.renderer.rules.link_open = md.renderer.rules.link_close = () => ''
md.renderer.rules.image = (tokens, i) => escapeHtml(tokens[i].content)
const sources = new Set(['introduction', 'framework', 'rbel', 'cwp', 'cwr', 'guide'])
md.renderer.rules.text = (tokens, i, options, env) =>
  escapeHtml(tokens[i].content).replace(/\[([a-z]+(?:,\s*[a-z]+)*)\]/g, (label, names) => {
    const refs = names.split(/,\s*/)
    if (!refs.every(name => sources.has(name))) return label
    return '[' + refs.map(name => {
      const href = name === 'guide' ? env.guideUrl : new URL('/' + name + '/', env.docsUrl).href
      return '<a href="' + escapeHtml(href) + '">' + name + '</a>'
    }).join(', ') + ']'
  })

export function renderAnswer(text, guideUrl, docsUrl = 'https://coworkerprotocol.org/') {
  return md.render(text, {guideUrl, docsUrl})
}
