# Guide

Start with the [runnable quickstart](guide.rbel.md) and [launch intent](INTENT.md).
From the repository root, install the browser dependencies with
`npm --prefix site ci --ignore-scripts`, then run the pack, API and loopback tests with
`node --test projects/cwp-launch/protocol-guide/test.mjs`. The tests
substitute a model response and need no API key.

## Hosting the homepage chat

The [site build](../../../site/build.mjs) runs the pack and writes its
public instructions and documents to `/_rbel/guide.txt`. The local server
builds the same text at startup. Keep private material out of these sources.

The [Terraform configuration](../../../infra/cloudflare/guide.tf) packages
that text with the reviewed [Worker](../../../infra/cloudflare/guide.mjs)
and [chat handler](../../../infra/cloudflare/chat.mjs). The Worker owns
only the exact path `/api/guide`. It limits each IP to 30 requests per
minute per location. The homepage shows the chat only when the API reports
that it is configured.

The local server keeps no transcripts. The public Worker saves one private
KV entry per successful exchange. Each expires after 30 days. The browser
supplies up to six recent turns and resets on reload. There is no public
transcript reader.

Follow the [site release instructions](../../../infra/cloudflare/README.md)
to publish. After release, ask about intent, try a follow-up, and ask a
question the docs leave open. Check the citations and the saved exchange’s
expiry. Verify the GitHub quickstart from a fresh checkout.
