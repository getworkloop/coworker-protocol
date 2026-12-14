// Cloudflare serves matching assets directly. Let the asset service handle misses.
export default {
  fetch(request, env) {
    return env.ASSETS.fetch(request)
  },
}
