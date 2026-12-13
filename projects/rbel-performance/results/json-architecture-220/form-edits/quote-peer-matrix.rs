
#[cfg(all(test,rbel_startup_images))]
#[test]
fn quote_peer_matrix() {
    let mut discrepancies=Vec::new();
    let read=|text|crate::Reader::new(text).read_one().unwrap();
    for shape in ["entry","prefix","body"] {
        for route in ["public","bootstrap","mev","no-leaf"] {
            let mut answers=Vec::new();
            for mode in ["untouched", "unrelated", "local", "peer"] {
                let mut e=Evaluator::for_stdin_document().unwrap();
                let mut other=Evaluator::for_stdin_document().unwrap();
                let forms=e.globals["forms"].clone();
                let entry=live_association(&symbol("quote"),forms.clone()).unwrap();
                let Value::Closure(current)=cdr(&entry).unwrap() else {unreachable!()};
                let replacement=e.runtime_form(read("(rbel-closure (operands env s r m) 'replacement)")).unwrap();
                let (op, cell, value) = match shape {
                    "entry" => ("xdr",entry,replacement),
                    "prefix" => ("xar",forms,Value::pair(symbol("quote"),replacement)),
                    _ => ("xar",current.body.clone(),symbol("lit")),
                };
                let before=e.compiler_dependencies();
                match mode {
                    "untouched" => {},
                    "unrelated" => {
                        let row = live_association(&symbol("quote"),other.globals["forms"].clone()).unwrap();
                        other.runtime_call("xdr",vec![row,symbol("other-writer")]).unwrap();
                    },
                    "local" => { e.runtime_call(op,vec![cell,value]).unwrap(); },
                    "peer" => { other.runtime_call(op,vec![cell,value]).unwrap(); },
                    _ => unreachable!(),
                }
                let call=read("(car '(x))");
                let answer=match route {
                    "public" => e.evaluate_bel(call),
                    "mev" => {
                        let stack=list([list([call,Value::Nil])]);
                        let machine=list([Value::Nil,e.globals["globe"].clone()]);
                        e.runtime_call("mev",vec![stack,Value::Nil,machine])
                    },
                    _ => {
                        if route=="no-leaf" {e.public_leaf_quote=false;}
                        e.runtime_call("bootstrap-evaluator",vec![call])
                    }
                };
                let value=match answer {
                    Ok(v) if identical(&v,&current.body) => "edited body".to_string(),
                    Ok(v) if named(&v,"replacement") => "replacement".to_string(),
                    Ok(v) if named(&v,"x") => "x".to_string(),
                    Ok(_) => "other".to_string(),
                    Err(s)=>format!("error: {s}"),
                };
                eprintln!("QUOTE {shape} {route} mode={mode} deps-changed={} trusted={} library={} result={value}",before!=e.compiler_dependencies(),e.trusted_bundled_dependencies_current(),e.library_definitions_current());
                answers.push(value);
            }
            let edited=if shape=="body" {"edited body"} else {"replacement"};
            if answers[0]!="x" || answers[1]!="x" || answers[2]!=edited || answers[2]!=answers[3] {
                discrepancies.push((shape, route, answers));
            }
        }
    }
    assert!(discrepancies.is_empty(),"{discrepancies:?}");
}
