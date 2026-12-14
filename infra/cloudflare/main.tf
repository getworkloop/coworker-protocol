terraform {
  required_version = ">= 1.7"
  backend "s3" {}

  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "5.29.0"
    }
  }
}

provider "cloudflare" {}

variable "account_id" {
  type        = string
  description = "Cloudflare account that will host coworkerprotocol.org."
}

# Prepare the destination zone before the domain owner changes delegation.
resource "cloudflare_zone" "coworkerprotocol_org" {
  account = { id = var.account_id }
  name    = "coworkerprotocol.org"
  type    = "full"

  lifecycle {
    prevent_destroy = true
  }
}

output "coworkerprotocol_org_zone_id" {
  value = cloudflare_zone.coworkerprotocol_org.id
}

output "coworkerprotocol_org_name_servers" {
  value = cloudflare_zone.coworkerprotocol_org.name_servers
}

output "coworkerprotocol_org_zone_status" {
  value = cloudflare_zone.coworkerprotocol_org.status
}
