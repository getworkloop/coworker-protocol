use super::{eval::Evaluator, load_document, Reader, Value};
use std::{fs, path::{Path, PathBuf}, sync::atomic::{AtomicUsize, Ordering}, time::{SystemTime, UNIX_EPOCH}};

struct Files(PathBuf);

impl Files {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("rbel-load-{}-{stamp}-{sequence}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, name: &str, source: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, source).unwrap();
        path
    }

    fn document(&self, name: &str, code: &str) -> PathBuf {
        self.write(name, &format!("```rbel code\n{code}\n```\n"))
    }
}

impl Drop for Files {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn value(evaluator: &mut Evaluator, expression: &str) -> Result<Value, String> {
    evaluator.evaluate_bel(Reader::new(expression).read_one().unwrap())
}

fn run(path: &Path) -> Evaluator {
    load_document(path.to_str().unwrap(), |_| {}).unwrap()
}

#[test]
fn named_writes_keep_their_first_source_and_only_suppress_requested_assignments() {
    let files = Files::new();
    files.write("owner.bel", r#"; The owner and its setter.
(set feature/value 'initial feature/secondary 'initial)
(def owner-setter (value)
  (set feature/value value))
(def reporter () 'original)
(mac show-value () 'feature/value)
(mac generate (value)
  (list 'set 'feature/value value))"#);
    let path = files.document("caller.rbel.md", r#"(load "owner.bel")
(load "./owner.bel")
(owner-setter 'quiet)
(let feature/value 'local (set feature/value 'quiet-lexical))
(set feature/value 'external)
(unsafeset feature/value (set feature/secondary 'inner) feature/secondary 'safe)
(def reporter () 'updated)
(mac show-value () 'feature/secondary)
(generate 'expanded)
(list feature/value feature/secondary (reporter) (show-value))"#);
    let mut evaluator = run(&path);
    let events = evaluator.runtime_form(
        Reader::new("(cdr rbel/assignment-events)").read_one().unwrap(),
    ).unwrap();
    let events = super::eval::proper_list(events).unwrap();
    let mut actual = Vec::new();
    for event in events.into_iter().rev() {
        let fields = super::eval::proper_list(event).unwrap();
        let to_line = |location| {
            let location = super::eval::proper_list(location).unwrap();
            let path = super::document_repl::bel_text(location[0].clone()).unwrap();
            let line = super::document_repl::bel_text(location[1].clone()).unwrap();
            format!("{}:{line}", Path::new(&path).file_name().unwrap().to_str().unwrap())
        };
        let super::Value::Symbol(name) = &fields[0] else { panic!("expected assignment symbol") };
        actual.push((name.to_string(), to_line(fields[1].clone()), to_line(fields[2].clone())));
    }
    let actual: Vec<_> = actual.iter().map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str())).collect();
    assert_eq!(actual, [
        ("feature/value", "owner.bel:2", "caller.rbel.md:6"),
        ("feature/secondary", "owner.bel:2", "caller.rbel.md:7"),
        ("reporter", "owner.bel:5", "caller.rbel.md:8"),
        ("show-value", "owner.bel:6", "caller.rbel.md:9"),
        ("feature/value", "owner.bel:2", "caller.rbel.md:10"),
    ]);
    super::assert_value(&value(&mut evaluator, "(list feature/value feature/secondary (reporter) (show-value))").unwrap(),
        "(expanded safe updated safe)");
}

#[test]
fn local_layers_replace_definitions_in_source_order() {
    let files = Files::new();
    files.write("guide/foundation/base.bel", "(set order (join (version) order))\n(def version () 'plain)");
    files.write("guide/bel.rbel.md", r#"Prose (err 'prose)
```text
(err 'foreign-code)
```
```rbel type=code name=base
(load "foundation/base.bel")
(set order (join (version) order))
```
```rbel code pending
(err 'pending)
```
```rbel example=skipped
(err 'example)
=> nil
```
```rbel code
(def version () 'literate)
```
"#);
    files.document("rbel.rbel.md", r#"(load "guide/bel.rbel.md")
(set order (join (version) order))
(def version () 'rbel)"#);
    let path = files.document("caller.rbel.md", r#"(set order nil)
(def version () 'caller)
(def current () (version))
(load "rbel.rbel.md")
(set order (join (current) order))"#);
    crate::assert_value(&value(&mut run(&path), "order").unwrap(), "(rbel literate plain caller)");

}

#[test]
fn explicit_library_preserves_user_closures_and_loads_from_the_issuing_file() {
    let files = Files::new();
    files.write("parts/reader.bel", r#"(def read-sibling (path) (load path))"#);
    files.write("parts/next.bel", r#"(set sibling 'from-parts)"#);
    files.write("next.bel", r#"(err 'wrong-source-directory)"#);
    let path = files.document("main.rbel.md", r#"(def role () 'early)
(set captured (let old 'outer (fn () (join old (role)))))
(load "parts/reader.bel")
(load "rbel.rbel.md")
(def role () 'late)"#);
    let mut evaluator = run(&path);
    crate::assert_value(&value(&mut evaluator, "(captured)").unwrap(), "(outer . late)");
    crate::assert_value(&value(&mut evaluator, r#"(list (read-sibling "next.bel") sibling)"#).unwrap(), "(nil from-parts)");
    crate::assert_value(&value(&mut evaluator, r#"(list (load "rbel.rbel.md") (role))"#).unwrap(), "(nil late)");
}

#[test]
fn plain_document_runs_in_bel_and_sees_definitions_from_a_nested_load() {
    let files = Files::new();
    files.write("definitions.bel", "(def prior () 'updated)\n(def added () (prior))");
    files.document("rbel.rbel.md", "(set library-loaded 'yes)");
    let path = files.document("main.rbel.md", r#"(def prior () 'original)
(mac hold (form) (list 'quote form))
(set saved (hold (err 'not-evaluated)))
(set loaded (list (load "definitions.bel") (prior) (added)))"#);
    let mut evaluator = run(&path);
    crate::assert_value(&value(&mut evaluator, "saved").unwrap(), "(err (quote not-evaluated))");
    crate::assert_value(&value(&mut evaluator, "loaded").unwrap(), "(nil updated updated)");
    crate::assert_value(
        &value(&mut evaluator, "(or nil (case 'key key 'selected) (err 'not-evaluated))").unwrap(),
        "selected",
    );
    assert!(value(&mut evaluator, "(quote a b)").err().unwrap().contains("bad-form"));
    assert!(value(&mut evaluator, "library-loaded").is_err());
    value(&mut evaluator, r#"(load "rbel.rbel.md")"#).unwrap();
    crate::assert_value(&value(&mut evaluator, "library-loaded").unwrap(), "yes");
    crate::assert_value(
        &value(&mut evaluator, r#"(list (load "definitions.bel") (prior) (added))"#).unwrap(),
        "(nil updated updated)",
    );
    crate::assert_value(
        &value(&mut evaluator, "(list (set first 'value second first) second)").unwrap(),
        "(value value)",
    );
}

#[test]
fn cyclic_or_failed_loads_restore_the_source_stack() {
    let files = Files::new();
    files.document("parts/loop.rbel.md", r#"(load "../main.rbel.md")"#);
    files.write("ok.bel", "(set restored 'yes)");
    let path = files.document("main.rbel.md", "");
    let mut evaluator = run(&path);
    assert!(value(&mut evaluator, r#"(load "parts/loop.rbel.md")"#).err().unwrap().contains("cyclic load"));
    assert!(value(&mut evaluator, r#"(load "parts/missing.bel")"#).err().unwrap().contains("missing.bel"));
    value(&mut evaluator, r#"(load "ok.bel")"#).unwrap();
    crate::assert_value(&value(&mut evaluator, "restored").unwrap(), "yes");
}

#[test]
fn file_load_keeps_earlier_definitions_when_later_syntax_is_invalid() {
    let files = Files::new();
    files.write("broken.bel", "(set before-plain-error 'kept)\n)");
    files.document("broken.rbel.md", "(set before-markdown-error 'kept)\n)");
    let path = files.document("main.rbel.md", "'ready");
    let mut evaluator = run(&path);
    for (file, binding) in [
        ("broken.bel", "before-plain-error"),
        ("broken.rbel.md", "before-markdown-error"),
    ] {
        let error = value(&mut evaluator, &format!("(load \"{file}\")")).err().unwrap();
        assert!(error.contains("unexpected closing parenthesis"), "{error}");
        crate::assert_value(&value(&mut evaluator, binding).unwrap(), "kept");
    }
}

#[test]
fn repl_example_loads_run_examples_and_restore_the_calling_block() {
    use super::eval::{proper_list, text_value};
    let files = Files::new();
    files.write("nested.rbel.md", "```rbel example\n'unexpected\n```\n");
    files.write("examples.rbel.md", r#"```rbel code
(load "nested.rbel.md")
(set ready 'yes)
```
```rbel example
ready => yes
'generated
```
"#);
    let mut evaluator = run(&files.document("main.rbel.md", "'ready"));
    evaluator.load_repl().unwrap();
    let submission = r#"```rbel example
(load "examples.rbel.md") => nil
```
```rbel code
(load "nested.rbel.md")
```
"#;
    let result = evaluator.runtime_call("rbel/repl-submit", vec![super::Value::Nil, super::Value::Nil, text_value(submission)]).unwrap();
    let result = proper_list(result).unwrap();
    let lines = proper_list(result[3].clone()).unwrap().into_iter().map(|line| {
        let pieces = proper_list(line).unwrap();
        super::document_repl::bel_text(pieces[0].clone()).unwrap()
    }).collect::<Vec<_>>();
    assert_eq!(lines, ["generated", "✓", "nil"]);
}
