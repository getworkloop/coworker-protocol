# coworkerprotocol.org

The Workloop Production zone, static Worker and apex custom domain share
one Terraform root. Build the site before testing this root.

```sh
npm --prefix site ci --ignore-scripts
nix develop -c npm --prefix site run build
node site/test-loader.mjs
python3 -m http.server 8246 --bind 127.0.0.1 --directory infra/cloudflare/public
```

The site renders the README and four runnable documents from this checkout.
The Office command checks out that same revision. Use a fresh checkout for
publication so removed pages do not survive in the build directory.

The manual `coworker-protocol-cloudflare` target in `wlp-mono` supplies the
account ID, provider credentials and isolated R2 state. It builds the public
site separately and gives Terraform only static assets. Changes to this
Terraform directory require review and a new revision pin in the runner.
For the initial deployment, plan first. Expect only the Worker and custom
domain to be created. The existing zone must remain intact.
