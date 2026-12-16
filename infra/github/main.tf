terraform {
  required_version = ">= 1.5"

  backend "s3" {}

  required_providers {
    github = {
      source  = "integrations/github"
      version = "6.13.0"
    }
  }
}

variable "github_app_private_key" {
  type      = string
  sensitive = true
}

provider "github" {
  owner = "getworkloop"

  app_auth {
    id              = "5994358"
    installation_id = "187531685"
    pem_file        = var.github_app_private_key
  }
}

# Repository rulesets are generated in rulesets.tf.json.
import {
  to = github_repository_ruleset.linear_all_branches
  id = "coworker-protocol:29317365"
}
