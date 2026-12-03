# Captured-call decline trace

Start with main 8304ade. In a disposable archive, change the local-operator branch of public-region-application in areas/rbel/public-regions.bel to raise (err (list 'trace-local-operator operator form locals)). Change make_region in coworkers/rbel-bootstrap/aot.rs to print the PUBLIC_REGION error before returning None. Build normally with direnv exec . and evaluate the existing singleton keep fixture under its lock and err scopes. The speculative failure still falls back to the reference evaluator.

The trace records rem’s (f _ x), put’s (f (car x) y), and the correct final singleton result. This diagnostic identifies the compiler decline and supplies no performance result.
