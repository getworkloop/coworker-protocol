resource "cloudflare_workers_kv_namespace" "guide_chats" {
  account_id = var.account_id
  title      = "coworker-protocol-guide-chats"
}

# The pinned Terraform checkout supplies both executable modules. Only the
# text of the public reading list comes from the unprivileged site build.
resource "cloudflare_workers_script" "guide" {
  account_id         = var.account_id
  script_name        = "coworker-protocol-guide"
  compatibility_date = "2026-11-01"
  main_module        = "guide.mjs"
  content_file       = "${path.module}/guide.mjs"
  content_sha256     = filesha256("${path.module}/guide.mjs")
  files = {
    "chat.mjs" = {
      content_base64 = filebase64("${path.module}/chat.mjs")
      content_type   = "application/javascript+module"
    }
    "brief.txt" = {
      content_base64 = filebase64("${path.module}/public/_rbel/guide.txt")
      content_type   = "text/plain"
    }
  }

  # The private release runner installs GEMINI_API_KEY outside Terraform.
  keep_bindings = ["secret_text"]
  bindings = [
    {
      name         = "CHATS"
      type         = "kv_namespace"
      namespace_id = cloudflare_workers_kv_namespace.guide_chats.id
    },
    {
      name         = "LIMIT"
      type         = "ratelimit"
      namespace_id = "872461"
      simple       = { limit = 30, period = 60 }
    }
  ]
}

resource "cloudflare_workers_route" "guide" {
  zone_id = cloudflare_zone.coworkerprotocol_org.id
  pattern = "coworkerprotocol.org/api/guide"
  script  = cloudflare_workers_script.guide.script_name
}
