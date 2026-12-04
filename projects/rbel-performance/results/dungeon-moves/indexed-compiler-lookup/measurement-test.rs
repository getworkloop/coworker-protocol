    // Identical scratch-only harness can be appended to baseline and candidate.
    // All setup/expectations are outside the timer; direct generated helper is timed.
    #[test]
    #[ignore]
    fn compiler_cell_lookup_measurement() {
        use std::{hint::black_box, time::Instant};
        let calls = 10_000u32;
        for case in ["warm-late450", "cold-long-late450", "warm-early1", "warm-missing480",
            "warm-duplicate450", "alternate-fuel-late450", "short-fuel-hit20",
            "malformed-early-hit", "alternate-root-late450"] {
            let mut evaluator = evaluator();
            let position = match case { "warm-early1" | "malformed-early-hit" => 1,
                "short-fuel-hit20" => 20, _ => 450 };
            let length = if case == "cold-long-late450" { 600 } else { 480 };
            let expected = Value::pair(symbol("measurement-target"), list([symbol("kept")]));
            let rows = (1..=length).map(|index| {
                if index == position { expected.clone() }
                else if case == "warm-duplicate450" && index == 470 {
                    Value::pair(symbol("measurement-target"), symbol("later-duplicate"))
                } else { Value::pair(symbol(&format!("measurement-filler-{index}")), Value::Nil) }
            }).collect::<Vec<_>>();
            let entries = if case == "malformed-early-hit" {
                list([expected.clone(), symbol("bad-row")])
            } else { list(rows.iter().cloned()) };
            evaluator.runtime_call("rbel-bind", vec![symbol("globe"), entries.clone()]).unwrap();
            evaluator.public_cells = None;
            if case != "cold-long-late450" && case != "malformed-early-hit" {
                assert!(identical(&evaluator.public_cell(&symbol("measurement-target"), &entries).unwrap(), &expected));
            }
            let operand = if case == "alternate-root-late450" { list(rows) } else { entries.clone() };
            let key = symbol(if case == "warm-missing480" { "absent" } else { "measurement-target" });
            let fuel = match case {
                "alternate-fuel-late450" => list(std::iter::repeat_n(Value::Nil, 512)),
                "short-fuel-hit20" => list(std::iter::repeat_n(Value::Nil, 32)),
                _ => PUBLIC_LOOKUP_FUEL.with(Clone::clone),
            };
            let args = [key, operand, fuel];
            let actual = public_plan_cell(&mut evaluator, &args).unwrap();
            if case == "warm-missing480" { assert!(matches!(actual, Value::Nil)); }
            else { assert!(identical(&actual, &expected)); }
            let clock = Instant::now();
            for _ in 0..calls { black_box(public_plan_cell(&mut evaluator, &args).unwrap()); }
            let elapsed_ns = clock.elapsed().as_nanos();
            if case == "cold-long-late450" { assert!(evaluator.public_cells.is_none()); }
            println!("COMPILER_CELL_MEASURE_V1 {{\"case\":\"{}\",\"calls\":{},\"elapsed_ns\":{}}}", case, calls, elapsed_ns);
        }
    }
