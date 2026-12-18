import {renderAnswer} from './guide-markdown.mjs'

const panel = document.querySelector('#guide')
const form = panel.querySelector('form')
const input = form.querySelector('input')
const initialPlaceholder = input.placeholder
const log = panel.querySelector('[role=log]')
const status = panel.querySelector('[role=status]')
const suggestions = panel.querySelector('.suggestions')
const restart = panel.querySelector('.restart')
const endpoint = '/api/guide'
const messages = []
// Private HTTP previews lack randomUUID but still support getRandomValues.
function conversationId() {
  return Array.from(crypto.getRandomValues(new Uint8Array(18)), b => b.toString(16).padStart(2,'0')).join('')
}
let id = conversationId()

function show(who, text) {
  const row = document.createElement('div')
  const label = document.createElement('strong')
  label.textContent = who
  row.append(label)
  if (who === 'Guide') {
    const answer = document.createElement('div')
    answer.className = 'answer'
    answer.innerHTML = renderAnswer(text, panel.querySelector('header a').href, document.querySelector('a[href="/framework/"]')?.href)
    row.append(answer)
  } else row.append(text)
  log.append(row)
  // Start long replies at the first line without scrolling the page.
  log.scrollTop += row.getBoundingClientRect().top - log.getBoundingClientRect().top
  return row
}

suggestions.onclick = event => {
  if (event.target.tagName !== 'BUTTON') return
  input.value = event.target.textContent
  form.requestSubmit()
}
restart.onclick = () => {
  id = conversationId()
  messages.length = 0
  log.replaceChildren()
  restart.hidden = true
  suggestions.hidden = false
  status.textContent = input.value = ''
  input.placeholder = initialPlaceholder
  input.focus()
}
form.onsubmit = async event => {
  event.preventDefault()
  const question = input.value.trim()
  if (!question || input.disabled) return
  const row = show('You',question)
  suggestions.hidden = true
  restart.disabled = input.disabled = form.querySelector('button').disabled = true
  input.value = ''
  status.textContent = 'Guide is thinking…'
  try {
    const response = await fetch(endpoint, {
      method:'POST', headers:{'content-type':'application/json'}, signal:AbortSignal.timeout(50000),
      body:JSON.stringify({id,messages:[...messages,question]}),
    })
    if (!response.ok) throw Error(String(response.status))
    const {answer} = await response.json()
    show('Guide',answer)
    if (restart.hidden) document.dispatchEvent(new Event('guide-answered'))
    messages.push(question,answer)
    while (messages.length > 12 || JSON.stringify(messages).length > 12000) messages.splice(0,2)
    restart.hidden = false
    input.placeholder = 'Ask a follow-up…'
    status.textContent = ''
  } catch (error) {
    row.remove()
    input.value = question
    suggestions.hidden = messages.length > 0
    status.textContent = error.message === '429' ? 'Please try again in a minute.' :
      'Guide couldn’t answer. Try again or explore the docs below.'
  } finally {
    restart.disabled = input.disabled = form.querySelector('button').disabled = false
    input.focus({preventScroll:true})
  }
}

// Keep the static homepage usable when chat is not deployed.
fetch(endpoint).then(r => r.ok ? r.json() : null).then(config => {
  if (typeof config?.stored !== 'boolean') return
  panel.querySelector('small').hidden = !config.stored
  panel.hidden = false
}).catch(() => {})
