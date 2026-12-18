// Use only the published route and fixed event names. Never inspect Guide content.
(() => {
  if (location.origin !== 'https://coworkerprotocol.org' ||
      navigator.globalPrivacyControl || navigator.doNotTrack === '1') return

  const path = document.currentScript.dataset.path
  const visitorKey = 'cwp-visitor'
  let visitor
  try {
    visitor = localStorage.getItem(visitorKey)
    if (!visitor) {
      visitor = crypto.randomUUID()
      localStorage.setItem(visitorKey,visitor)
    }
  } catch {
    // Storage is unavailable. Leave analytics off.
    return
  }
  const referrer = document.referrer && new URL(document.referrer)
  const domain = referrer?.hostname || '$direct'
  function capture(event) {
    fetch('https://us.i.posthog.com/i/v0/e/', {
      method:'POST', credentials:'omit', referrerPolicy:'no-referrer', keepalive:true,
      headers:{'Content-Type':'application/json'},
      body:JSON.stringify({
        api_key:'phc_usEvxSV4gE2nyPbGKfk96e2xantewPAsYMadrjh8G4AC',
        distinct_id:visitor, event,
        properties:{
          $process_person_profile:false, $ip:null,
          $current_url:location.origin+path, $pathname:path, $host:location.hostname,
          $referring_domain:domain, $referrer:referrer?.origin || '$direct',
        },
      }),
    }).catch(() => {})
  }
  capture('$pageview')
  document.addEventListener('guide-answered', () => capture('guide_answered'))
})()
