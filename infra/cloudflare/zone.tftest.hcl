mock_provider "cloudflare" {}

run "destination_zone" {
  command = plan

  variables {
    account_id = "0123456789abcdef0123456789abcdef"
  }

  assert {
    condition = (
      cloudflare_zone.coworkerprotocol_org.account.id == var.account_id &&
      cloudflare_zone.coworkerprotocol_org.name == "coworkerprotocol.org" &&
      cloudflare_zone.coworkerprotocol_org.type == "full"
    )
    error_message = "Expected the full coworkerprotocol.org zone in the supplied account."
  }
}

run "apex" {
  command = plan
  variables {
    account_id = "0123456789abcdef0123456789abcdef"
  }
  assert {
    condition = (
      cloudflare_workers_custom_domain.site.hostname == "coworkerprotocol.org" &&
      cloudflare_workers_custom_domain.site.service == "coworkerprotocol-org" &&
      cloudflare_workers_script.site.account_id == var.account_id &&
      cloudflare_workers_script.site.assets.directory == "./public"
    )
    error_message = "Serve the public build on the apex of the managed zone."
  }
}

run "guide" {
  command = plan
  variables {
    account_id = "0123456789abcdef0123456789abcdef"
  }
  assert {
    condition = (
      cloudflare_workers_route.guide.pattern == "coworkerprotocol.org/api/guide" &&
      cloudflare_workers_route.guide.script == "coworker-protocol-guide" &&
      cloudflare_workers_kv_namespace.guide_chats.title == "coworker-protocol-guide-chats" &&
      cloudflare_workers_script.guide.files["brief.txt"].content_type == "text/plain" &&
      contains(cloudflare_workers_script.guide.keep_bindings, "secret_text") &&
      alltrue([for b in cloudflare_workers_script.guide.bindings :
        b.name == "LIMIT" ? b.type == "ratelimit" && b.simple.limit == 30 && b.simple.period == 60 :
        b.name == "CHATS" && b.type == "kv_namespace"
      ])
    )
    error_message = "Guide needs an isolated route, private chat storage, preserved secrets and throttling."
  }
}
