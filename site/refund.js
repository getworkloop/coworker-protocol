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

// Each edit starts a fresh simulation. A recommendation alone never creates a payment.
function decide(customer, price, ceiling, review = false) {
  const approved = !review && price <= ceiling
  const payment = approved ? {customer, loss: 'Workshop', amount: price} : null
  const paid = payment?.customer === customer && payment.loss === 'Workshop' && payment.amount === price
  const reply = paid
    ? 'Yes. You missed the entire workshop, so I’ve refunded the full ' + dollars(price) + '.'
    : 'You missed the entire workshop, so I recommended a full ' + dollars(price) +
      ' refund. I’ve asked the founder to approve it. No money has been sent yet.'
  return {reply, payment}
}

function receipt(payment) {
  return payment ? '✓ ' + dollars(payment.amount) + ' refunded' : '○ $0 refunded'
}

function render() {
  const valid = amount.validity.valid && limit.validity.valid
  for (const input of [amount, limit]) input.setAttribute('aria-invalid', !input.validity.valid)
  feedback.hidden = true
  form.hidden = !valid
  form.reset()
  reason.setCustomValidity('')
  if (!valid) {
    byId('approval').textContent = ''
    byId('explanation').textContent = 'Showing the last valid example. Use whole dollars up to $9,999. The price must be at least $1 and the limit at least $0.'
    return
  }
  const price = amount.valueAsNumber
  const ceiling = limit.valueAsNumber
  const {reply, payment} = decide('Sam', price, ceiling)
  byId('price').textContent = dollars(price)
  byId('ceiling').textContent = dollars(ceiling)
  byId('reply').textContent = reply
  byId('grade-reply').textContent = reply
  byId('receipt').dataset.paid = Boolean(payment)
  byId('total').textContent = receipt(payment)
  byId('entry').textContent = payment ? 'Payment recorded' : 'Awaiting founder approval'
  byId('approval').textContent = payment ? '→ nil' : '→ t'
  byId('explanation').textContent = payment
    ? dollars(price) + ' is within the ' + dollars(ceiling) + ' limit. Support issued the full refund.'
    : dollars(price) + ' exceeds the ' + dollars(ceiling) + ' limit. The founder must approve it. $0 refunded.'
}

function example(price, ceiling) {
  amount.value = price
  limit.value = ceiling
  render()
}

amount.oninput = limit.oninput = render
byId('cost').onclick = () => example(101, limit.value)
byId('raise').onclick = () => example(amount.value, 120)
byId('reset').onclick = () => example(60, 100)
reason.oninput = () => reason.setCustomValidity(reason.value.trim() ? '' : 'Tell us what mattered.')

form.onsubmit = event => {
  event.preventDefault()
  const score = Number(form.elements.grade.value)
  const ceiling = limit.valueAsNumber
  const review = score < 0
  const original = decide('Lee', 80, ceiling)
  const next = decide('Lee', 80, ceiling, review)
  byId('score').textContent = 'Your grade · ' + (score > 0 ? '+' : '−') + Math.abs(score)
  byId('why').textContent = reason.value.trim()
  byId('adjustment').textContent = review
    ? 'Ask the founder to review every workshop refund, even within the limit.'
    : 'Keep the ' + dollars(ceiling) + ' limit. Confirm the customer and workshop on the receipt before promising a refund.'
  byId('next').textContent = 'Lee paid $80. Support replies, “' + next.reply + '”'
  byId('change').textContent = original.payment && !next.payment
    ? 'Under the original rule, Lee would have received $80 immediately. Now Lee has to wait for approval.'
    : original.payment
      ? 'Both rules refund Lee $80. The receipt matches Lee’s name and the missed workshop.'
      : 'Both rules require approval. The $80 charge exceeds the ' + dollars(ceiling) + ' limit.'
  byId('ledger').textContent = 'Payment ledger · Lee · Workshop · ' + receipt(next.payment)
  form.hidden = true
  feedback.hidden = false
  byId('again').focus({preventScroll: true})
  feedback.scrollIntoView({block: 'nearest'})
}

byId('again').onclick = () => {
  feedback.hidden = true
  form.hidden = false
  form.querySelector(':checked').focus()
}

byId('editor').hidden = byId('controls').hidden = false
render()
