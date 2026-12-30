// Extra backend for the Desktop operations. Only trusted templates
// below become code. Unsupported i2 steps must never disappear silently.
use common_lang_types::{Diagnostic, DiagnosticResult};
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue::Variable, ArtifactPath, ClientId, CompilationProfile, ExecutionPlanStep,
    ExecutionPlanStepTarget::To, IsographDb, LocalOrGlobal::Local, NestedPlan, PlanReader,
    PlanStep, PlanVariable, RecordPlanReader, anonymous_field, loadable_literals,
    loadable_record_plan_key, nested_record_plan,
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

#[memo(raw)]
pub(crate) fn request_artifact<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)> {
    let (request, _) = lower(db, client).clone_err()?;
    Ok((
        ArtifactPath::try_from("request.rbel".to_owned())?,
        request.clone(),
    ))
}

#[memo(raw)]
pub(crate) fn response_artifact<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)> {
    let (_, response) = lower(db, client).clone_err()?;
    Ok((
        ArtifactPath::try_from("response.rbel".to_owned())?,
        response.clone(),
    ))
}

// Both artifacts depend on the same checked plan. The session receives only
// the request decoder. Only the store can run the generated graph read.
#[memo]
fn lower<P: CompilationProfile>(
    db: &IsographDb<P>,
    client: ClientId,
) -> DiagnosticResult<(String, String)> {
    let entries = loadable_literals(db, client);
    if entries.len() != 1 {
        return Err(unsupported());
    }
    let text = entries.first().ok_or_else(unsupported)?;
    let entry = anonymous_field(db, client, *text).clone_err()?;
    if !entry.captured.is_empty()
        || !entry
            .parameter_types
            .iter()
            .all(|ty| ty.to_string() == "Number")
    {
        return Err(unsupported());
    }
    let key = loadable_record_plan_key(db, client, *text).clone_err()?;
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
    if call.field.selectable.lookup() == "sidebar" {
        if params.count() != 0 || !call.arguments.is_empty() {
            return Err(unsupported());
        }
        let mut projection = Vec::new();
        for (name, field) in fields(nested(db, client, call)?, "Sidebar")? {
            scalar(field)?;
            let expr = match name {
                "capabilities" => "(desktop-capabilities enabled)",
                "conversations" => "(or (reverse conversations) 'empty-list)",
                "historyIndex" => "(or (reverse summaries) 'empty-list)",
                _ => return Err(unsupported()),
            };
            projection.push(format!("'{name} {expr}"));
        }
        if projection.len() != 3 {
            return Err(unsupported());
        }
        let response = format!(
            r#"(define-function i2-sidebar (member enabled)
  (with (session (member-session member member-sessions)
         (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph))
         data (function (ref) (third (rest (cwr/read--record graph actor ref checkpoint))))
         optional-data (function (ref)
           (let row (cwr/visible--record graph actor ref checkpoint)
             (when row (third (rest row)))))
         rows (room-directory) conversations nil summaries nil
         joined (safe (rbel/capability "room/sidebar-join"
                  (list (second (cwr/get--graph-state graph)) (record/get (first graph) 'ref)
                        actor checkpoint rows member
                        (if (= member "justin") 'justin-joined (= member "jose") 'jose-joined)))))
    (if joined
      (let batch (first joined)
        (while batch
          (let (entry visible origin count latest other message) (first batch)
            (set conversations (prepend conversations
                   (joined-catalog-row (desktop-row entry) visible origin optional-data))
                 summaries (prepend summaries
                   (list (first entry) count latest other (if message (or (room-store/posted-time message) 0) 0)))))
          (set batch (rest batch))))
      (while rows
        (let batch (cwr/read--visible-batch graph actor checkpoint 'conversation (take rows 32))
          (while batch
            (let (entry thread) (first batch)
              (set conversations (prepend conversations (catalog-row (desktop-row entry) optional-data))
                   summaries (prepend summaries
                     (index-summary member (first entry) (thread-messages member thread) data))))
            (set batch (rest batch))))
        (set rows (drop rows 32))))
    (let result (record/create {})
      (list (record/get result 'capabilities) (record/get result 'conversations)
            (record/get result 'historyIndex)))))"#,
            projection.join("\n                               ")
        );
        let request = r#"(define-function i2-sidebar-request (member)
  (list "i2-sidebar" member))"#;
        return Ok((request.to_owned(), response));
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
        return Ok((request, response));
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
    Ok((request, response))
}
