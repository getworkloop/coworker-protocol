// Existing links to the booking walkthrough still open at the requested step.
if (['#run', '#download', '#example'].includes(location.hash)) {
  location.replace('/booking/' + location.hash)
}

const byId = id => document.getElementById(id)
const amount = byId('amount')
const limit = byId('limit')
const form = document.querySelector('#graders form')
const feedback = byId('feedback')
const reason = byId('reason')
const dollars = n => '$' + n.toLocaleString('en-US')

const proposed = byId('proposed')
const historyList = byId('history')

const chat = document.querySelector('.chat')
const messages = chat.querySelector('.messages')
const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)')
const scoring = byId('scoring')
const latest = byId('latest')
let chatTimer, editTimer, currentCase, reasonEdited

function showLedger() {
  const {price, ceiling, payment, outcome, before} = currentCase
  byId('receipt').dataset.paid = Boolean(payment)
  byId('total').textContent = payment ? '✓ ' + outcome : '○ Awaiting founder approval'
  byId('explanation').textContent = payment
    ? dollars(price) + ' is within the ' + dollars(ceiling) + ' limit. Support issued the refund.'
    : dollars(price) + ' exceeds the ' + dollars(ceiling) + ' limit. No money has been sent.'
  if (before === undefined) compare(ceiling)
  else {
    compare(before, ceiling, true)
    if (currentCase.historyPending) {
      latest.textContent += ' · ' + outcome
      currentCase.historyPending = false
    }
  }
  scoring.disabled = false
}

function finishChat() {
  delete messages.dataset.waiting
  showLedger()
}

function typeReply() {
  messages.dataset.waiting = 'support'
  chatTimer = setTimeout(() => {
    delete messages.dataset.waiting
    chatTimer = setTimeout(showLedger, 250)
  }, 2000)
}

const chatObserver = new IntersectionObserver(entries => {
  const entry = entries.at(-1)
  if (!entry.isIntersecting || messages.dataset.waiting !== 'sam') return
  // A short viewport may never fit the widget. Keep the transcript readable.
  if (entry.boundingClientRect.height > entry.rootBounds.height) {
    chatObserver.disconnect()
    finishChat()
    return
  }
  if (entry.intersectionRatio < 1) return
  chatObserver.disconnect()
  chatTimer = setTimeout(typeReply, 1000)
}, {threshold: [0, 1]})

function playChat({skipSam = false, initial = false} = {}) {
  clearTimeout(chatTimer)
  chatObserver.disconnect()
  if (reducedMotion.matches) {
    finishChat()
    return
  }
  if (skipSam) return typeReply()
  messages.dataset.waiting = 'sam'
  if (initial) chatObserver.observe(chat)
  else chatTimer = setTimeout(typeReply, 1000)
}

reducedMotion.onchange = () => {
  if (reducedMotion.matches && scoring.disabled && !form.hidden && !form.inert) playChat()
}

// Each replay replaces the simulated ledger. The reply follows the payment.
function decide(price, ceiling) {
  const payment = price <= ceiling ? price : 0
  const reply = payment
    ? 'I’m sorry you missed it! I’ve refunded the full ' + dollars(payment) + '.'
    : 'I’ve asked the founder to approve your ' + dollars(price) + ' refund.'
  return {reply, payment, outcome: payment ? dollars(payment) + ' refunded' : 'Founder approval needed'}
}

function render(before) {
  clearTimeout(editTimer)
  form.inert = false
  form.reset()
  reason.setCustomValidity('')
  byId('proposal').disabled = true
  reasonEdited = false
  feedback.hidden = !latest.textContent
  feedback.querySelector('details').hidden = !historyList.childElementCount
  form.hidden = !amount.validity.valid || !limit.validity.valid
  for (const input of [amount, limit]) input.setAttribute('aria-invalid', !input.validity.valid)
  if (form.hidden) {
    delete messages.dataset.waiting
    if (currentCase) showLedger()
    byId('explanation').textContent = 'Showing the last valid example. Use whole dollars up to $9,999. The price must be at least $1 and the limit at least $0.'
    return
  }
  const price = amount.valueAsNumber
  const ceiling = limit.valueAsNumber
  const {reply, payment, outcome} = decide(price, ceiling)
  byId('price').textContent = dollars(price)
  byId('reply').textContent = reply
  currentCase = {price, ceiling, payment, outcome, before, historyPending: before !== undefined}
  scoring.disabled = true
  byId('receipt').dataset.paid = 'pending'
  byId('total').textContent = 'Pending…'
  byId('explanation').textContent = ''
  proposed.value = ceiling
  const replay = before !== undefined
  byId('first-label').textContent = replay ? 'Before' : 'Current'
  byId('first-result').textContent = replay ? resultFor(before) : dollars(ceiling) + ' limit · Pending…'
  byId('second-label').textContent = replay ? 'After replay' : 'Preview'
  byId('second-result').textContent = replay ? dollars(ceiling) + ' limit · Replaying…' : 'Waiting for support…'
}

function resultFor(cap) {
  const {price} = currentCase
  return dollars(cap) + ' limit · ' + (decide(price, cap).payment
    ? dollars(price) + ' refunded' : 'Awaiting approval')
}

function compare(current, next, applied = false) {
  byId('first-label').textContent = applied ? 'Before' : 'Current'
  byId('first-result').textContent = resultFor(current)
  byId('second-label').textContent = applied ? 'After replay' : 'Preview'
  byId('second-result').textContent = next === undefined
    ? 'Choose a score to compare'
    : !Number.isInteger(next) || next < 0 || next > 9999
      ? 'Use whole dollars from $0 to $9,999'
      : resultFor(next)
}

function preview() {
  compare(limit.valueAsNumber, proposed.valueAsNumber)
}

function suggest() {
  const score = Number(form.elements.grade.value)
  const price = amount.valueAsNumber
  const current = limit.valueAsNumber
  const paid = Boolean(decide(price, current).payment)
  const suggestions = paid ? [
    [price - 1, 'I’d like to review refunds this large.'],
    [Math.floor(price / 2), 'I’d only let support refund up to half this amount on their own.'],
    [0, 'I want to approve every workshop refund.']
  ] : [
    [price, 'Support should be able to refund this exact amount.'],
    [Math.min(9999, Math.ceil(price * 1.25)), 'Support should handle this refund and slightly larger ones too.'],
    [Math.min(9999, Math.ceil(price * 1.5)), 'I’d give support room to refund larger amounts too.']
  ]
  const keep = paid
    ? ['This refund seems fair.', 'Sam missed the workshop, so a full refund makes sense.', 'Exactly right. Sam got a full refund and the payment matches the reply.']
    : ['I’m comfortable reviewing this one.', 'This amount warrants a second look.', 'Exactly right. Support asked me first and made no payment.']
  const [target, rationale] = score < 0 ? suggestions[-score - 1] : [current, keep[score - 1]]
  proposed.value = target
  if (!reasonEdited) reason.value = rationale
  byId('proposal').disabled = false
  preview()
}

// Treat edits across both fields as one change to Sam’s case.
amount.oninput = limit.oninput = () => {
  clearTimeout(editTimer)
  clearTimeout(chatTimer)
  chatObserver.disconnect()
  delete messages.dataset.waiting
  form.inert = true
  editTimer = setTimeout(replaySupport, 400)
}

function replaySupport() {
  render()
  if (!form.hidden) playChat({skipSam: true})
}

byId('cost').onclick = () => { amount.value = 101; replaySupport() }
byId('raise').onclick = () => { limit.value = 120; replaySupport() }
byId('reset').onclick = () => {
  amount.value = 60
  limit.value = 100
  latest.textContent = ''
  historyList.replaceChildren()
  feedback.querySelector('details').open = false
  replaySupport()
  amount.focus()
}
form.querySelector('.scores').onchange = suggest
proposed.oninput = preview
reason.oninput = () => {
  reasonEdited = true
  reason.setCustomValidity(reason.value.trim() ? '' : 'Tell us what mattered.')
}

form.onsubmit = event => {
  event.preventDefault()
  const price = amount.valueAsNumber
  const before = limit.valueAsNumber
  const after = proposed.valueAsNumber
  const score = Number(form.elements.grade.value)
  const rule = before === after ? 'Limit kept at ' + dollars(after) : 'Limit ' + dollars(before) + ' → ' + dollars(after)
  if (latest.textContent) {
    const item = document.createElement('li')
    item.textContent = latest.textContent
    historyList.prepend(item)
  }
  latest.textContent = (score > 0 ? '+' : '') + score + ' · ' + reason.value.trim() +
    ' · ' + dollars(price) + ' workshop · ' + rule
  limit.value = after
  feedback.querySelector('details').open = false
  render(before)
  playChat()
  form.querySelector('.results').focus({preventScroll: true})
}

limit.disabled = false
byId('editor').hidden = byId('controls').hidden = false
render()
if (!form.hidden) playChat({initial: true})

// Switch strands while the dot is faded out between trips.
const traveler = document.querySelector('.opening .traveler')
const strands = [...document.querySelectorAll('.opening .strands path')]
let previousStrand
function chooseStrand() {
  const choices = strands.filter(path => path !== previousStrand)
  previousStrand = choices[Math.floor(Math.random() * choices.length)]
  traveler.style.offsetPath = 'path("' + previousStrand.getAttribute('d') + '")'
}
chooseStrand()
traveler.addEventListener('animationiteration', chooseStrand)
