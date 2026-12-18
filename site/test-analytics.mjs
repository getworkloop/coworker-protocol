import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'

const code = readFileSync(new URL('./analytics.js',import.meta.url),'utf8')
const storage = new Map()
const requests = []
function visit(origin='https://coworkerprotocol.org',navigator={},blocked=false) {
  const document = Object.assign(new EventTarget(),{
    currentScript:{dataset:{path:'/company/'}},
    referrer:'https://example.com/private?secret=1',
  })
  runInNewContext(code,{
    location:new URL(origin+'/company/?private#secret'), navigator, document, URL, crypto,
    localStorage:{
      getItem(key) {
        if (blocked) throw Error('No storage')
        return storage.get(key)
      },
      setItem:(key,value) => storage.set(key,value),
    },
    fetch:async (url,options) => requests.push({url,...options}),
  })
  return document
}
visit('http://localhost')
visit(undefined,{globalPrivacyControl:true})
visit(undefined,{doNotTrack:'1'})
visit(undefined,{},true)
assert.equal(requests.length,0)
visit().dispatchEvent(new CustomEvent('guide-answered',{detail:'private message'}))
visit()
const events = requests.map(request => {
  assert.equal(request.url,'https://us.i.posthog.com/i/v0/e/')
  assert.equal(request.referrerPolicy,'no-referrer')
  assert.equal(request.credentials,'omit')
  assert.doesNotMatch(request.body,/private|secret/)
  const event = JSON.parse(request.body)
  assert.equal(event.properties.$current_url,'https://coworkerprotocol.org/company/')
  assert.equal(event.properties.$referring_domain,'example.com')
  return event
})
assert.deepEqual(events.map(e => e.event),['$pageview','guide_answered','$pageview'])
assert.ok(events[0].distinct_id)
assert.equal(events[0].distinct_id,events[2].distinct_id)
