# RBel experiment

Target 25% on the complete checked response by reducing repeated traversal of identity keys, unused values and callback inputs. Expect limited change on one field and true.

Baseline `07ff48465ba41c16d76a93c12b19eb176e47c2af`, candidate `1df59692ff464ccef9ce9e7ce333e3967a32982d`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 163.3 |
| Native build | 150.1 |
| Prior regression precheck | 9.6 |

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `bel-string-concatenation-5` · 10.40% slower · 916.000 ns/op added · block

Do not merge. areas/rbel/benchmark-0-micro.rbel.md / bel-string-concatenation-5, Two material failures. Isolate the responsible change.
