use super::{check, eval::{proper_list, Evaluator}, fixtures, Reader, Value};

const WALKTHROUGH: &str = include_str!("../../projects/cwp-launch/examples/document-edit/trace.rbel.md");

fn fields<const N: usize>(source: &str, kind: &str) -> Result<[String; N], String> {
    let values = proper_list(Reader::new(source).read_one()?)?;
    let names: Vec<_> = values.into_iter().map(|value| match value {
        Value::Symbol(name) if name.bytes().all(|c|
            c.is_ascii_alphanumeric() || b"-_.:/~@".contains(&c)
        ) => Ok(name.to_string()),
        _ => Err(format!("{kind} fields must be plain symbols")),
    }).collect::<Result<_, _>>()?;
    names.try_into().map_err(|_| format!("{kind} requires {N} fields"))
}

fn fixture_name(target: &str) -> Result<&str, String> {
    match target {
        "cwp://org.example/team-meeting.md" => Ok("team-meeting.md"),
        "cwp://org.example/other-meeting.md" => Ok("other-meeting.md"),
        _ => Err("target must resolve to a document-edit fixture".into()),
    }
}

pub(super) fn invoke(invocation: &str, grant: &str) -> Result<(), String> {
    let [invocation_ref, request, caller, actor, operation, target] = fields(invocation, "invocation")?;
    let [grant_ref, issuer, grantee, granted_operation, granted_target] = fields(grant, "grant")?;
    let file = fixture_name(&target)?;
    fixture_name(&granted_target)?;
    if issuer != "person" || grantee != "editor" || granted_operation != "apply-patch" {
        return Err("expected a document-edit fixture grant issued by person".into());
    }
    println!("invocation {invocation_ref} request={request} caller={caller} actor={actor} operation={operation} target={target}");
    println!("grant {grant_ref} issuer={issuer} grantee={grantee} operation={granted_operation} target={granted_target}");

    let mut evaluator = Evaluator::load()?;
    check::load_document_code(&mut evaluator, WALKTHROUGH, |_| {})?;
    let expression = format!(
        "(plan-edit '({grant_ref} {grantee} {granted_operation} {granted_target}) '({actor} {operation} {target} {file}))"
    );
    let decision = evaluator.evaluate_bel(Reader::new(&expression).read_one()?)?;
    let approved = if decision.to_string() == format!("(decision {grant_ref} nil)") {
        false
    } else if actor == "editor" && operation == "apply-patch" && target == granted_target
        && decision.to_string() == format!("(decision {grant_ref} (dispatch {actor} {operation} {file}))")
    {
        true
    } else {
        return Err(format!("unexpected fixture decision: {decision}"));
    };
    let verdict = if approved { "approved" } else { "denied" };
    println!("authority-decision invocation={invocation_ref} grant={grant_ref} verdict={verdict}");

    if let Err(error) = fixtures::execute_fixture(file, approved) {
        println!("outcome invocation={invocation_ref} grant={grant_ref} target={target} result=failed reason={error}");
        return Err(error);
    }
    if approved {
        println!("outcome invocation={invocation_ref} grant={grant_ref} target={target} result=applied dispatched=true");
        println!("{}", fixtures::fixture_diff(file));
    } else {
        println!("outcome invocation={invocation_ref} grant={grant_ref} target={target} result=denied dispatched=false unchanged=true reason=outside-grant");
    }
    Ok(())
}
