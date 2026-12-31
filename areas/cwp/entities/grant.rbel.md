# Grant a capability

One grant authorizes one capability for one recipient. Issue separate
grants for independently revocable capabilities. An absent resource
means the issuing authority itself is the scope. The host seeds the
first manager. Further issues require both access to the permissions
collection and a current management grant at that authority.

The consuming schema supplies the endpoint types and management
capability. The grant definition belongs to CWP. Only the issuer
can revoke, and that issuer must still have management access.

```rbel code
(namespace cwp)

(define-function grant (pin principal authority resource manage)
  (let guard (list pin 'by-authority 'authority manage 'active nil)
    `((name ~cwp/grant)
      (fields ((state (enum active revoked)) (capability symbol) (domain (ref ,authority))))
      (relationships ((authority (one ,authority) (inverse (ordered-many permissions)))
                      (scope (optional-one ,resource))
                      (issuer (one ,principal))
                      (recipient (one ,principal))))
      (indexes ((by-scope ((keys (scope recipient capability state))))
                (by-authority ((keys (domain recipient capability state scope))))))
      (read-policy ((allow (issuer recipient))
                    (fields (((state capability) (issuer recipient))))
                    (links ((scope (issuer recipient)) (recipient (issuer recipient))
                            (issuer (issuer recipient)) (authority (issuer))))))
      (mutations
        ((issue ((mode create)
                 (input ((authority (ref ,authority)) (scope (optional (ref ,resource)))
                         (recipient (ref ,principal)) (capability symbol)))
                 (allow (can-append? actor (input authority) permissions))
                 (lookup ,guard)
                 (set ((domain (input authority)) (state (constant active)) (capability (input capability))))
                 (link ((authority (input authority)) (scope (input scope))
                        (issuer actor) (recipient (input recipient))))))
         (revoke ((mode update) (allow issuer) (lookup ,guard)
                  (require (= state (constant active)))
                  (set ((state (constant revoked)))))))))))
(export grant)
```
