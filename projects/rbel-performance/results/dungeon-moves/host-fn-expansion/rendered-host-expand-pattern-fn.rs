#[allow(unused_variables, unused_mut, unused_parens, clippy::never_loop)]
fn host_expand_pattern_fn(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
    let mut v_0 = args[0].clone();
    let mut v_1 = args[1].clone();
    loop {
        if !matches!(&({ let v_2 = [v_0.clone()]; bootstrap_parameter_list_p(evaluator, &v_2)? }), Value::Nil) {
            return Ok({ let v_3 = [v_0.clone(), v_1.clone()]; bootstrap_expand_fn(evaluator, &v_3)? });
        } else {
            let v_4 = { let v_5 = vec![constant(0), list([v_0.clone(), v_1.clone()])]; evaluator.runtime_call("host-fresh-name", v_5)? };
            return Ok(list([constant(1), v_4.clone(), { let v_6 = vec![v_0.clone(), v_4.clone(), v_1.clone()]; evaluator.runtime_call("host-pattern-bind", v_6)? }]));
        }
    }
}

