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

# Keep the existing Linear main history ruleset independent. The provider does
# not represent every field in the existing policy returned by GitHub.
resource "github_repository_ruleset" "native_tests" {
  name        = "RBel native tests"
  repository  = "coworker-protocol"
  target      = "branch"
  enforcement = "active"

  bypass_actors {
    actor_id    = 20937381 # getworkloop/production-controls
    actor_type  = "Team"
    bypass_mode = "always"
  }

  conditions {
    ref_name {
      include = ["refs/heads/main"]
      exclude = []
    }
  }

  rules {
    required_status_checks {
      strict_required_status_checks_policy = false

      required_check {
        context        = jsondecode(file("${path.module}/ci.json")).jobs["native-tests"]
        integration_id = 15368 # GitHub Actions
      }
    }
  }

  lifecycle {
    prevent_destroy = true
  }
}

import {
  to = github_repository_ruleset.linear_all_branches
  id = "coworker-protocol:29317365"
}

resource "github_repository_ruleset" "linear_all_branches" {
  name        = "Linear history on all branches"
  repository  = "coworker-protocol"
  target      = "branch"
  enforcement = "active"

  bypass_actors {
    actor_id    = 20937381 # getworkloop/production-controls
    actor_type  = "Team"
    bypass_mode = "always"
  }

  conditions {
    ref_name {
      include = ["~ALL"]
      exclude = []
    }
  }

  rules {
    required_linear_history = true
  }

  lifecycle {
    prevent_destroy = true
  }
}
