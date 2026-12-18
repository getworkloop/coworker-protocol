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

let proposedLimit
const historyList = byId('history')

const run = byId('run')
const rows = [...run.querySelectorAll('.ledger strong')]
const latest = byId('latest')
let reasonEdited

function replay() {
  run.getAnimations({subtree: true}).forEach(animation => {
    animation.currentTime = 0
    animation.play()
  })
}

function render(before) {
  form.reset()
  reason.setCustomValidity('')
  byId('proposal').disabled = true
  byId('suggestion').textContent = ''
  reasonEdited = false
  feedback.hidden = !latest.textContent
  feedback.querySelector('details').hidden = !historyList.childElementCount
  const valid = amount.validity.valid && limit.validity.valid
  for (const input of [amount, limit]) input.setAttribute('aria-invalid', !input.validity.valid)
  byId('grading').hidden = !valid
  byId('replay').disabled = !valid
  byId('explanation').textContent = valid ? '' :
    'Showing the last valid results. Enter whole dollars up to $9,999. The price must be at least $1 and the limit at least $0.'
  if (!valid) return

  const prices = [amount.valueAsNumber, 85, 150]
  const ceiling = limit.valueAsNumber
  const refunded = []
  const waiting = []
  rows.forEach((status, i) => {
    const allowed = prices[i] <= ceiling
    status.dataset.paid = allowed
    status.textContent = allowed ? 'Refunded' : 'Needs approval'
    const name = ['Sam', 'Alex', 'Jordan'][i]
    if (allowed) refunded.push(name)
    else waiting.push(name + '’s ' + dollars(prices[i]) + ' refund')
  })
  const list = new Intl.ListFormat('en-US')
  const paid = refunded.length
  const pending = waiting.length
  const receipt = paid ? 'I refunded ' + list.format(refunded) + '.' : ''
  const review = pending ? list.format(waiting) + (pending === 1 ? ' needs' : ' need') + ' your approval.' : ''
  byId('billing').textContent = '“' + [receipt, review].filter(Boolean).join(' ') + '”'
  const summary = pending === 0 ? 'All 3 refunded. No approvals needed.' :
    paid + ' refunded. ' + pending + (pending === 1 ? ' needs' : ' need') + ' your approval.'
  byId('total').textContent = '3 customers identified. ' + summary
  if (before !== undefined) latest.textContent += ' · ' + summary
  run.classList.remove('playing')
}

const observer = new IntersectionObserver(entries => {
  if (!entries.some(entry => entry.isIntersecting)) return
  observer.disconnect()
  run.classList.add('playing')
})
observer.observe(run)

function play() {
  observer.disconnect()
  run.classList.add('playing')
  replay()
  run.scrollIntoView({block: 'nearest'})
}

function suggest() {
  const score = Number(form.elements.grade.value)
  const price = amount.valueAsNumber
  const current = limit.valueAsNumber
  const paid = price <= current
  const suggestions = paid ? [
    [price - 1, 'I’d like to review refunds this large.'],
    [Math.floor(price / 2), 'I’d only let Billing refund up to half this amount on their own.'],
    [0, 'I want to approve every workshop refund.']
  ] : [
    [price, 'Billing should be able to refund this exact amount.'],
    [Math.min(9999, Math.ceil(price * 1.25)), 'Billing should handle this refund and slightly larger ones too.'],
    [Math.min(9999, Math.ceil(price * 1.5)), 'I’d give Billing room to refund larger amounts too.']
  ]
  const keep = paid
    ? ['This refund seems fair.', 'Sam missed the workshop, so a full refund makes sense.', 'Exactly right. Sam got a full refund and the payment matches the price.']
    : ['I’m comfortable reviewing this one.', 'This amount warrants a second look.', 'Exactly right. Sam’s refund is waiting for approval.']
  const [target, rationale] = score < 0 ? suggestions[-score - 1] : [current, keep[score - 1]]
  proposedLimit = target
  byId('suggestion').textContent = (target === current ? 'Keep limit at ' : 'Change limit to ') + dollars(target)
  if (!reasonEdited) reason.value = rationale
  byId('proposal').disabled = false
}

amount.oninput = limit.oninput = () => render()
byId('replay').onclick = play
byId('cost').onclick = () => { amount.value = 101; render() }
byId('raise').onclick = () => { limit.value = 150; render() }
byId('reset').onclick = () => {
  amount.value = 60
  limit.value = 100
  latest.textContent = ''
  historyList.replaceChildren()
  feedback.querySelector('details').open = false
  byId('grading').open = false
  render()
  limit.focus()
}
form.querySelector('.scores').onchange = suggest
reason.oninput = () => {
  reasonEdited = true
  reason.setCustomValidity(reason.value.trim() ? '' : 'Tell us what mattered.')
}

form.onsubmit = event => {
  event.preventDefault()
  const price = amount.valueAsNumber
  const before = limit.valueAsNumber
  const after = proposedLimit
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
  play()
  latest.focus({preventScroll: true})
}

amount.disabled = limit.disabled = false
byId('controls').hidden = false
form.hidden = false
byId('scoring').disabled = false
render()

// Switch strands while the dot is faded out between trips.
const traveler = document.querySelector('#refund .traveler')
const strands = [...document.querySelectorAll('#refund .strands path')]
let previousStrand
function chooseStrand() {
  const choices = strands.filter(path => path !== previousStrand)
  previousStrand = choices[Math.floor(Math.random() * choices.length)]
  traveler.style.offsetPath = 'path("' + previousStrand.getAttribute('d') + '")'
}
chooseStrand()
traveler.addEventListener('animationiteration', chooseStrand)
