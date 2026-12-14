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
