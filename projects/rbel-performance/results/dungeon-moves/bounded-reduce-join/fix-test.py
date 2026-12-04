from pathlib import Path
p=Path('/tmp/rbel-reduce-compilation-trial/source/coworkers/rbel-bootstrap/aot.rs');s=p.read_text();a=s.index('        // A callback error occurs once,');b=s.index('\n    }',a)
s=s[:a]+'''        // Capture a mutable cell without installing or changing any global.
        let setup = Reader::new("(let counter (join nil nil) (list counter (fn (a b) (let ignored (xdr counter (join a (cdr counter))) (err 'stop)))))").read_one().unwrap();
        let values = proper_list(evaluator.runtime_form(setup).unwrap()).unwrap();
        let error = evaluator.runtime_call("reduce", vec![values[1].clone(), list([symbol("a"), symbol("b"), symbol("c")])]).unwrap_err();
        assert!(error.contains("stop"));
        crate::assert_value(&cdr(&values[0]).unwrap(), "(b)");''' +s[b:];p.write_text(s)
