import markup from './wave-demo.html'
import styles from './wave-demo.css'
import diagram from 'wave-diagram'

// Each strand starts at the agent and converges at the same permission check.
const strands = Array.from({length: 33}, (_, i) => {
  const y = (i - 16) * 8
  // Neighbors share the first two waves, then fan out on the way to the grant.
  const paired = Math.sign(y) * Math.ceil(Math.abs(y) / 16) * 16
  return `<path d="M32 106 C155 ${106+paired} 170 ${106-paired} 284 106 C398 ${106+y} 425 ${106+y} 520 106"/>`
}).join('')

const template = document.createElement('template')
const svg = diagram.replace('<!-- strands -->', strands)
template.innerHTML = '<style>' + styles + '</style>' + markup.replace('<!-- diagram -->', svg)

class WaveDemo extends HTMLElement {
  constructor() {
    super()
    const root = this.attachShadow({mode: 'open'})
    root.append(template.content.cloneNode(true))
    this.cancel = setup(root.querySelector('form'))
  }

  disconnectedCallback() {
    this.cancel()
  }
}

function setup(form) {
  const fields = form.querySelector('fieldset')
  const legend = fields.querySelector('legend')
  const selects = [...fields.querySelectorAll('select')]
  const statusBox = form.querySelector('[role=status]')
  const log = form.querySelector('tbody')
  const retry = form.querySelector('#retry')
  const another = form.querySelector('#another')
  const restart = form.querySelector('#restart')
  const send = form.querySelector('#send')
  let sequence = 0
  let booking = null

  let previous = null
  const strands = form.querySelectorAll('.strands path')
  const route = form.querySelector('.route')
  const packet = form.querySelector('.packet')
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)')
  let frame

  function showState(state) {
    form.dataset.state = state
    form.toggleAttribute("data-booked", booking !== null)
    form.querySelector('figcaption span:last-child').textContent = booking ? '1 meeting' : 'No meeting'
    form.querySelector('figcaption span:nth-child(2)').textContent =
      {ready: 'Grant', refused: 'Refused', booked: 'Approved', replay: 'Replayed'}[state]
  }

  function setBusy(busy) {
    for (const button of [send, retry, another]) button.disabled = busy
    fields.disabled = busy || booking !== null
    form.setAttribute('aria-busy', String(busy))
  }

  function clearResult() {
    cancelAnimationFrame(frame)
    packet.style.visibility = 'hidden'
    showState('ready')
    statusBox.querySelector('strong').textContent = ''
    statusBox.querySelector('p').textContent = ''
  }

  function trace({id, path}, state, finish) {
    clearResult()
    route.setAttribute('d', path)
    const length = route.getTotalLength()
    const gate = route.getPointAtLength(length)
    const start = performance.now()
    const arrival = 720
    const departure = arrival + 80
    const duration = {refused: arrival, booked: departure + 360, replay: departure + 720}[state]
    packet.querySelector('text').textContent = id
    function move(now) {
      const elapsed = reducedMotion.matches ? duration : Math.max(0, now - start)
      if (elapsed >= duration) {
        packet.style.visibility = 'hidden'
        finish()
        return
      }
      if (elapsed >= arrival && form.dataset.state === 'ready') showState(state)
      const progress = state === 'replay' && elapsed > departure
        ? 1 - (elapsed - departure) / 720 : Math.min(1, elapsed / arrival)
      const point = route.getPointAtLength(length * progress)
      const x = state === 'booked' && elapsed > departure
        ? gate.x + (750 - gate.x) * (elapsed - departure) / 360 : point.x
      packet.setAttribute('transform', 'translate(' + x + ' ' + point.y + ')')
      packet.style.visibility = 'visible'
      frame = requestAnimationFrame(move)
    }
    if (reducedMotion.matches) return finish()
    setBusy(true)
    form.querySelector('figure').scrollIntoView({block: 'nearest', behavior: 'instant'})
    frame = requestAnimationFrame(move)
  }

  function attempt(request) {
    const {id} = request
    const [duration, guests, day] = selects.map(select => select.value)
    const details = [day, duration, guests]
    const changed = selects.filter(select => select.selectedIndex !== 0)
    let state, reason, refusal
    if (booking?.id === id) {
      state = 'replay'
      reason = 'The runtime returned the original booking for ' + id + '. No second meeting was created.'
    } else if (booking) {
      state = 'refused'
      refusal = 'Grant used by ' + booking.id
      reason = id + ' asks for a second meeting. Request ' + booking.id + ' already used the grant.'
    } else if (changed.length) {
      state = 'refused'
      const labels = {day: 'Time', duration: 'Duration', guests: 'Guest list'}
      refusal = changed.map(select => labels[select.id] + ' not approved').join('. ')
      reason = changed.map(select => 'Requested ' + select.value + '. Approved ' + select.options[0].text + '.').join(' ') +
        ' The grant is still available.'
    } else {
      state = 'booked'
      reason = 'The calendar saved the meeting, but the reply got lost. What happens if the agent sends ' + id + ' again?'
    }

    trace(request, state, () => {
      if (state === 'booked') booking = request
      setBusy(false)
      showState(state)
      record(id, state, details, reason, refusal)
    })
  }

  function record(id, state, details, reason, refusal) {
    const result = {refused: '403 Refused', booked: '200 Booked', replay: 'Original returned'}[state]
    statusBox.querySelector('strong').textContent = id + ' · ' + (refusal ? refusal + ' (403)' : result)
    statusBox.querySelector('p').textContent = reason
    log.closest('table').hidden = false
    const row = log.insertRow()
    const changes = details.filter((value, i) => value !== previous?.[i])
    const summary = state === 'replay' ? 'Retry of ' + id
      : booking && booking.id !== id ? 'New ID only'
      : changes.join(', ') || 'Same details'
    for (const value of [id, summary, refusal || result, booking ? 1 : 0]) row.insertCell().textContent = value
    if (refusal) {
      const code = document.createElement('small')
      code.textContent = '403 Refused'
      row.cells[2].append(code)
    }
    previous = details
    if (state === 'booked') {
      fields.disabled = send.hidden = true
      legend.textContent = 'Booked request'
      retry.hidden = another.hidden = false
      retry.focus({preventScroll: true})
    }
    if (document.activeElement === document.body) {
      const action = state === 'replay' ? retry : booking ? another : send
      action.focus({preventScroll: true})
    }
    const top = fields.getBoundingClientRect().top
    const overflow = statusBox.getBoundingClientRect().bottom + 16 - innerHeight
    if (overflow > 0 || top < 0) {
      const shift = top < 0 ? top - 16 : Math.min(overflow, top)
      window.scrollBy({top: shift, behavior: 'instant'})
    }
  }

  function submitNew() {
    const strand = strands[Math.floor(Math.random() * strands.length)]
    attempt({id: 'R' + ++sequence, path: strand.getAttribute('d')})
  }
  form.onsubmit = event => {
    event.preventDefault()
    submitNew()
  }
  fields.onchange = clearResult
  retry.onclick = () => attempt(booking)
  another.onclick = submitNew
  function resetExample() {
    form.reset()
    route.removeAttribute('d')
    previous = null
    sequence = 0
    booking = null
    setBusy(false)
    send.hidden = false
    legend.textContent = 'Simulated request'
    retry.hidden = another.hidden = log.closest('table').hidden = true
    log.replaceChildren()
    clearResult()
  }
  restart.onclick = () => {
    resetExample()
    form.querySelector('#day').focus()
  }
  resetExample()

  return () => {
    if (form.getAttribute('aria-busy') === 'true') {
      clearResult()
      setBusy(false)
    }
  }
}

customElements.define('cwp-wave-demo', WaveDemo)
