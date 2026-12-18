"""Install the temporary stage observer in a scratch checkout."""
from pathlib import Path
import sys

path = Path(sys.argv[1]) / "coworkers/rbel-bootstrap/closure_regions.rs"
source = path.read_text()

old = 'fn dependencies('
new = 'std::thread_local! {\n    static BUDGET_DECLINED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };\n}\n\nfn dependencies('
assert source.count(old) == 1, old
source = source.replace(old, new)

old = '        budget = budget.checked_sub(1)?;'
new = '        let Some(remaining) = budget.checked_sub(1) else {\n            BUDGET_DECLINED.set(true);\n            return None;\n        };\n        budget = remaining;'
assert source.count(old) == 1, old
source = source.replace(old, new)

old = '        if !reusable {\n            let bindings = symbol_bindings(globe.clone())?;\n            let (dependencies, referenced) = dependencies(self, params, body, &names, &bindings)?;'
new = '        let report = std::env::var_os("RBEL_REPORT_BENCH_REGIONS").is_some();\n        if report && reusable\n            && matches!(params, Value::Pair(pair)\n                if matches!(&pair.borrow().0, Value::Symbol(name) if name.as_ref() == "bench-region-session"))\n        {\n            eprintln!("RBEL_REGION_WARM_REUSE bench-warm-request-control");\n        }\n        if !reusable {\n            let collection_start = report.then(std::time::Instant::now);\n            let bindings = symbol_bindings(globe.clone())?;\n            let collection_ns = collection_start.map(|start| start.elapsed().as_nanos());\n            BUDGET_DECLINED.set(false);\n            let walk_start = report.then(std::time::Instant::now);\n            let discovered = dependencies(self, params, body, &names, &bindings);\n            let walk_ns = walk_start.map(|start| start.elapsed().as_nanos());\n            if BUDGET_DECLINED.replace(false) {\n                let mut matching: Vec<_> = bindings.iter()\n                    .filter_map(|(name, value)| identical(value, source).then_some(name.as_ref()))\n                    .collect();\n                matching.sort_unstable();\n                if matching.is_empty() {\n                    if let Some(site) = body.source_site() {\n                        let path = site.file.as_ref().and_then(|source| source.path().file_name());\n                        eprintln!("RBEL_REGION_BUDGET_DECLINE source={path:?} line={:?}", site.line);\n                    } else {\n                        eprintln!("RBEL_REGION_BUDGET_DECLINE anonymous");\n                    }\n                } else {\n                    if let (Some(collection_ns), Some(walk_ns)) = (collection_ns, walk_ns) {\n                        eprintln!("RBEL_REGION_BUDGET_DECLINE names={matching:?} globe_ns={collection_ns} walk_ns={walk_ns}");\n                    } else {\n                        eprintln!("RBEL_REGION_BUDGET_DECLINE names={matching:?}");\n                    }\n                }\n            }\n            let (dependencies, referenced) = discovered?;'
assert source.count(old) == 1, old
source = source.replace(old, new)

path.write_text(source)
