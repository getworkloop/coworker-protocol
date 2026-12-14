# coworkerprotocol.org

This root manages the destination Cloudflare zone. DNS records, site deployment
and registrar changes are separate. The zone can remain pending until delegation.

After merging this root, dispatch the manual `coworker-protocol-cloudflare`
target in `wlp-mono` in plan mode. That runner supplies the Workloop Production
account ID, provider credentials and isolated R2 state. Review changes here
with that access in mind.

Check for an existing zone in the destination account before applying. If one
exists outside this state, import it before proceeding. Otherwise expect one
zone creation. Check the assigned nameservers and reproduce any needed DNS
records before moving the domain.
