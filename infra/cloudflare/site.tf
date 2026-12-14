resource "cloudflare_workers_script" "site" {
  account_id         = var.account_id
  script_name        = "coworkerprotocol-org"
  compatibility_date = "2026-11-10"
  main_module        = "site.js"
  content_file       = "${path.module}/site.js"
  content_sha256     = filesha256("${path.module}/site.js")
  assets = {
    directory = "${path.module}/public"
    config    = { not_found_handling = "404-page" }
  }
  bindings = [{ name = "ASSETS", type = "assets" }]
}

resource "cloudflare_workers_custom_domain" "site" {
  account_id = var.account_id
  hostname   = cloudflare_zone.coworkerprotocol_org.name
  zone_id    = cloudflare_zone.coworkerprotocol_org.id
  service    = cloudflare_workers_script.site.script_name
}
