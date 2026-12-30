// Backend for entity data and Desktop operations. Only trusted templates
// below become code. Unsupported i2 steps must never disappear silently.
use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText};
use intern::Lookup;
use isograph_compiler::{
    anonymous_field, keys_for_entity, loadable_literals, loadable_record_plan_key,
    nested_record_plan, selectable_named, ArgumentValue::Variable, ArtifactPath, ClientId,
    CompilationProfile, ExecutionPlanStep, ExecutionPlanStepTarget::To, FieldOwner, IsographDb,
    LocalOrGlobal::Local, NestedPlan, PlanReader, PlanStep, PlanVariable, RecordPlanReader,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

fn unsupported() -> Diagnostic {
    Diagnostic::new("Unsupported RBEL query selection or arguments.", None)
}

fn nested<'a, P: CompilationProfile>(
    db: &'a IsographDb<P>,
    client: ClientId,
    field: &ExecutionPlanStep,
) -> DiagnosticResult<&'a NestedPlan> {
    let To(key) = &field.target else {
        return Err(unsupported());
    };
    nested_record_plan(db, client, key.clone().to()).clone_err()
}

// Require one direct, unaliased reader. Resolve each response key through
// i2's value index rather than assuming source or compiler step order.
fn fields<'a>(
    plan: &'a NestedPlan,
    owner: &str,
) -> DiagnosticResult<Vec<(&'static str, &'a ExecutionPlanStep)>> {
    let [PlanReader::Fields(reader)] = &plan.selection_sets[..] else {
        return Err(unsupported());
    };
    if reader.0.len() != plan.steps.0.len() || reader.0.is_empty() {
        return Err(unsupported());
    }
    reader
        .0
        .iter()
        .map(|(name, index)| {
            let Some(PlanStep::Field(step)) = plan.steps.0.get(index.0) else {
                return Err(unsupported());
            };
            if step.field.entity().to_string() != owner
                || step.field.selectable.lookup() != name.lookup()
                || !step.arguments.is_empty()
                || step.data.is_some()
            {
                return Err(unsupported());
            }
            Ok((name.lookup(), step))
        })
        .collect()
}

fn scalar(step: &ExecutionPlanStep) -> DiagnosticResult<()> {
    if matches!(&step.target, To(key) if matches!(key.readers(), [RecordPlanReader::WholeRecord])) {
        Ok(())
    } else {
        Err(unsupported())
    }
}

fn identifier(value: &str) -> bool {
    value.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && value != "nil"
}

// The backend writes bare address atoms. Check the entire token before
// interpolating metadata into a quoted operation.
fn address(value: &str) -> bool {
    let Some((entity, revision)) = value.strip_prefix("cwp://").and_then(|s| s.split_once('@'))
    else {
        return false;
    };
    entity != revision && uuidv7(entity) && uuidv7(revision)
}

fn uuidv7(uuid: &str) -> bool {
    uuid.len() == 36
        && uuid.bytes().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => byte == b'-',
            14 => byte == b'7',
            19 => matches!(byte, b'8' | b'9' | b'a' | b'b'),
            _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte),
        })
}

// Each selected key contributes its own dependencies. Read the metadata
// from i2's schema, never from source text or a second schema file.
fn selection<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
    call: &ExecutionPlanStep,
    kind: &str,
) -> DiagnosticResult<String> {
    let mut revision = None;
    let mut selections = Vec::new();
    for (name, step) in fields(nested(db, client, call)?, &format!("Cwp_{kind}"))? {
        let FieldOwner::Entity(entity) = step.field.entity() else {
            return Err(unsupported());
        };
        let key = keys_for_entity(db, client, entity)
            .iter()
            .find(|key| key.name.lookup() == name)
            .ok_or_else(unsupported)?;
        let words = key
            .description
            .ok_or_else(unsupported)?
            .lookup()
            .split_ascii_whitespace()
            .collect::<Vec<_>>();
        let [publication, shape @ ..] = words.as_slice() else {
            return Err(unsupported());
        };
        if !identifier(kind)
            || !address(publication)
            || revision
                .replace(*publication)
                .is_some_and(|v| v != *publication)
        {
            return Err(unsupported());
        }
        let shape = match shape {
            [scalar_kind @ ("symbol" | "text")] => {
                scalar(step)?;
                scalar_kind.to_string()
            }
            [direction @ ("ordered-many" | "inverse-one"), relation, target, other]
                if address(relation) && identifier(target) && identifier(other) =>
            {
                let child = selection(db, client, step, target)?;
                format!("{direction} {relation} {other} {child}")
            }
            _ => return Err(unsupported()),
        };
        selections.push(format!("({name} {shape})"));
    }
    let publication = revision.ok_or_else(unsupported)?;
    Ok(format!("({publication} {})", selections.join(" ")))
}

#[memo(raw)]
pub(crate) fn request_artifact<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)> {
    let (request, response) = lower(db, client).clone_err()?;
    Ok((
        ArtifactPath::try_from(
            if response.is_none() {
                "query.rbel"
            } else {
                "request.rbel"
            }
            .to_owned(),
        )?,
        request.clone(),
    ))
}

#[memo(raw)]
pub(crate) fn response_artifact<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
) -> DiagnosticResult<Option<(ArtifactPath, String)>> {
    let (_, response) = lower(db, client).clone_err()?;
    let Some(response) = response else {
        return Ok(None);
    };
    Ok(Some((
        ArtifactPath::try_from("response.rbel".to_owned())?,
        response.clone(),
    )))
}

// Both artifacts depend on the same checked plan. The session receives only
// the request decoder. Only the store can run the generated graph read.
#[memo]
fn lower<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
) -> DiagnosticResult<(String, Option<String>)> {
    let entries = loadable_literals(db, client);
    let mut operations = std::collections::BTreeMap::new();
    for text in entries.iter() {
        match lower_one(db, client, *text)? {
            Operation::Desktop(request, response) if entries.len() == 1 => {
                return Ok((request, Some(response)));
            }
            Operation::Entity(name, value) => {
                if operations.insert(name, value).is_some() {
                    return Err(unsupported());
                }
            }
            _ => return Err(unsupported()),
        }
    }
    let data = match operations.len() {
        0 => return Err(unsupported()),
        1 => operations.into_values().next().ok_or_else(unsupported)?,
        _ => {
            let rows = operations
                .into_iter()
                .map(|(name, value)| format!("({name} {value})"))
                .collect::<Vec<_>>();
            format!("({})", rows.join("\n       "))
        }
    };
    Ok((data, None))
}

enum Operation {
    Desktop(String, String),
    Entity(&'static str, String),
}

// Input names belong to the declaration. Parameter names belong to the
// caller. Resolve the latter through the checked plan's argument indices.
fn mutation<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
    call: &ExecutionPlanStep,
    parameters: &[&str],
) -> DiagnosticResult<Operation> {
    let field = selectable_named(db, client, call.field).clone_err()?;
    let description = field.description.ok_or_else(unsupported)?.lookup();
    let words = description.split_ascii_whitespace().collect::<Vec<_>>();
    let [mode @ ("create" | "update"), kind, name, inputs @ ..] = words.as_slice() else {
        return Err(unsupported());
    };
    let root = call.field.selectable.lookup();
    if root != format!("mutate_{kind}_{name}")
        || inputs.len() % 2 != 0
        || call.arguments.len() != 1 + inputs.len() / 2
        || !inputs
            .iter()
            .all(|s| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    {
        return Err(unsupported());
    }
    let mut used = std::collections::BTreeSet::new();
    let mut parameter = |index: usize| {
        let Variable(Local(PlanVariable(position))) = call.arguments[index] else {
            return Err(unsupported());
        };
        used.insert(position);
        parameters.get(position).copied().ok_or_else(unsupported)
    };
    let key = parameter(0)?;
    let mut args = Vec::new();
    for (index, pair) in inputs.chunks_exact(2).enumerate() {
        args.push(format!(
            "({} {} {})",
            pair[0],
            pair[1],
            parameter(index + 1)?
        ));
    }
    if used.len() != parameters.len() {
        return Err(unsupported());
    }
    let result = selection(db, client, call, kind)?;
    Ok(Operation::Entity(
        root,
        format!(
            "(entity-mutation ({key} integer) {name} {mode} ({}) {result})",
            args.join(" ")
        ),
    ))
}

fn lower_one<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<Operation> {
    let entry = anonymous_field(db, client, text).clone_err()?;
    if !entry.captured.is_empty() {
        return Err(unsupported());
    }
    let key = loadable_record_plan_key(db, client, text).clone_err()?;
    let root = nested_record_plan(db, client, key.clone()).clone_err()?;
    let [PlanStep::Field(call), PlanStep::SelectionSet(output)] = &root.steps.0[..] else {
        return Err(unsupported());
    };
    if call.field.entity().to_string() != "Root"
        || call.data.is_some()
        || output.0.len() != 1
        || !output
            .0
            .iter()
            .any(|(k, i)| k.lookup() == call.field.selectable.lookup() && i.0 == 0)
    {
        return Err(unsupported());
    }
    let params = entry.parameters.iter().map(|v| v.lookup());
    let name = call.field.selectable.lookup();
    if name.starts_with("mutate_") {
        return mutation(db, client, call, &params.collect::<Vec<_>>());
    }
    if !entry
        .parameter_types
        .iter()
        .all(|ty| ty.to_string() == "Number")
    {
        return Err(unsupported());
    }
    if let Some(kind) = name.strip_prefix("lookup_") {
        let [parameter] = entry.parameters.as_slice() else {
            return Err(unsupported());
        };
        if !matches!(call.arguments[..], [Variable(Local(PlanVariable(0)))]) {
            return Err(unsupported());
        }
        let data = selection(db, client, call, kind)?;
        return Ok(Operation::Entity(
            name,
            format!("(entity-query ({} integer) {data})", parameter.lookup()),
        ));
    }
    if call.field.selectable.lookup() == "sidebar" {
        if params.count() != 0 || !call.arguments.is_empty() {
            return Err(unsupported());
        }
        let mut projection = Vec::new();
        for (name, field) in fields(nested(db, client, call)?, "Sidebar")? {
            scalar(field)?;
            let expr = match name {
                "capabilities" => "(desktop-capabilities enabled)",
                "conversations" => "(or (directory-catalog member desktop-row rows) 'empty-list)",
                "historyIndex" => "(or (directory-index member nil rows) 'empty-list)",
                _ => return Err(unsupported()),
            };
            projection.push(format!("'{name} {expr}"));
        }
        if projection.len() != 3 {
            return Err(unsupported());
        }
        let response = format!(
            r#"(define-function i2-sidebar (member enabled)
  (with (rows (member-directory member)
         result (record/create {}))
    (list (record/get result 'capabilities) (record/get result 'conversations)
          (record/get result 'historyIndex))))"#,
            projection.join("\n                               ")
        );
        let request = r#"(define-function i2-sidebar-request (member)
  (list "i2-sidebar" member))"#;
        return Ok(Operation::Desktop(request.to_owned(), response));
    }
    if call.field.selectable.lookup() == "historyPage" {
        if !params.eq(["ref", "before"])
            || !matches!(
                call.arguments[..],
                [
                    Variable(Local(PlanVariable(0))),
                    Variable(Local(PlanVariable(1)))
                ]
            )
        {
            return Err(unsupported());
        }
        let mut projection = Vec::new();
        for (name, field) in fields(nested(db, client, call)?, "Page")? {
            scalar(field)?;
            let expr = match name {
                "room" => "(first page)",
                "start" => "(second continuation)",
                "rows" => "(or (drop page 2) 'empty-list)",
                _ => return Err(unsupported()),
            };
            projection.push(format!("'{name} {expr}"));
        }
        if projection.len() != 3 {
            return Err(unsupported());
        }
        let response = format!(
            r#"(define-function i2-page (member room before)
  (let (continuation page) (history-turn member (list room) before "recent")
    (let result (record/create {})
      (list (record/get result 'room) (record/get result 'start) (record/get result 'rows)))))"#,
            projection.join(" ")
        );
        let request = format!(
            r#"(define-function i2-page-request (input)
  (when (and (= (length input) 18)
             (all? input (function (c) (contains? "0123456789" c))))
    (with (room (rbel/integer/from-text (take input 9))
           before (rbel/integer/from-text (drop input 9)))
      (when (> room 0) (record/create 'operation "i2-{}" 'ref room 'before before)))))"#,
            call.field.selectable.lookup()
        );
        return Ok(Operation::Desktop(request, response));
    }
    if call.field.selectable.lookup() != "threadSource"
        || !params.eq(["ref"])
        || !matches!(call.arguments[..], [Variable(Local(PlanVariable(0)))])
    {
        return Err(unsupported());
    }
    // The existing Desktop connection carries JSON frames. Emit the codec's
    // schema with the projection so empty text and empty manifests stay distinct.
    let mut row = Vec::new();
    let mut properties = Vec::new();
    for (name, field) in fields(nested(db, client, call)?, "Source")? {
        scalar(field)?;
        let (expr, kind) = match name {
            "id" => ("source", "integer"),
            "parent" => ("parent", "integer"),
            "author" => (
                "(symbol-to-text (record/get message 'author_ref))",
                "string",
            ),
            "text" => ("(record/get message 'text)", "string"),
            "reply" => (
                "(or (third (record/get message 'reply_to_message_ref)) 0)",
                "integer",
            ),
            "files" => ("(room-store/message-files message)", "array"),
            _ => return Err(unsupported()),
        };
        let schema = if kind == "array" {
            r#"(("type" "array") ("items" (("type" "array") ("items" (("type" "string"))))))"#
                .to_owned()
        } else {
            format!(r#"(("type" "{kind}"))"#)
        };
        properties.push(format!(r#"("{name}" {schema})"#));
        row.push(format!(r#""{name}" {expr}"#));
    }
    if row.len() != 6 {
        return Err(unsupported());
    }
    let response = format!(
        r#"(define-function i2-source-row (parent source message)
  (json/encode
    (record/create
      {})
    '(("type" "object")
      ("properties"
        ({})))))"#,
        row.join("\n      "),
        properties.join("\n         ")
    );
    // A ref is a positive local conversation number. The authenticated
    // transport supplies the actor and a correlation ID separately.
    let request = format!(
        r#"(define-function i2-source-request (input)
  (when (and input (<= (length input) 9)
             (not (identical? (first input) \0))
             (all? input (function (c) (contains? "0123456789" c))))
    (record/create 'operation "i2-{}" 'ref (rbel/integer/from-text input))))"#,
        call.field.selectable.lookup()
    );
    Ok(Operation::Desktop(request, response))
}
