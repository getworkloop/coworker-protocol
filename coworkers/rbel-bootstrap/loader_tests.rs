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

    fn shared_document(&self, name: &str, code: &str) -> PathBuf {
        self.document(name, &format!("(namespace nil) {code}"))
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
    load_document(path.to_str().unwrap(), &[], &Default::default(), |_, _| Ok(())).unwrap()
}

#[test]
fn nested_loads_restore_bel_and_rbel_word_syntax() {
    let files = Files::new();
    files.shared_document("inner.rbel.md", "(set inner '(~task !=))");
    files.write("legacy.bel", r#"(namespace nil)
        (require "inner.rbel.md")
        (set different (~= 'open 'done))
        (def not-open (x) (~= x 'open))
        (set legacy '(~f ~= != ~@/grants/foo ~runtime/example))"#);
    let entry = files.shared_document("main.rbel.md", r#"(require "legacy.bel")
        (set outer '(~task !=))"#);
    let mut e = run(&entry);
    crate::assert_value(&value(&mut e, "(list inner legacy outer different (not-open 'open))").unwrap(),
        "((~task !=) ((compose no f) (compose no =) (upon (quote =)) ~@/grants/foo ~runtime/example) (~task !=) t nil)");
}

fn record_assignment_warnings(path: &Path) -> Evaluator {
    let mut evaluator = Evaluator::for_document(path).unwrap();
    for definition in [
        "(set rbel/assignment-events (join nil nil))",
        "(def rbel/assignment-warning (name owner writer)
           (xdr rbel/assignment-events
                (cons (list name owner writer) (cdr rbel/assignment-events))))",
    ] {
        evaluator.runtime_form(Reader::new(definition).read_one().unwrap()).unwrap();
    }
    // These host-side test hooks change runtime bindings. Recheck the compiled
    // group before loading the document, just as a trusted reload does.
    evaluator.activate_bundled_compiler_for_test_data("rbel/assignment-events");
    evaluator
}

fn assignment_events(evaluator: &mut Evaluator) -> Vec<super::Value> {
    let events = evaluator.runtime_form(
        Reader::new("(cdr rbel/assignment-events)").read_one().unwrap(),
    ).unwrap();
    super::eval::proper_list(events).unwrap()
}

fn run_with_recorded_warnings(path: &Path) -> Evaluator {
    let mut evaluator = record_assignment_warnings(path);
    let source = fs::read_to_string(path).unwrap();
    super::document::run_source(&mut evaluator, path, &source, |_, _| Ok(())).unwrap();
    evaluator
}

#[test]
fn named_writes_keep_their_first_source_and_only_suppress_requested_assignments() {
    let files = Files::new();
    files.write("owner.bel", r#"(namespace nil) ; The owner and its setter.
(set feature/value 'initial feature/secondary 'initial)
(def owner-setter (value)
  (set feature/value value))
(def reporter () 'original)
(mac show-value () 'feature/value)
(mac generate (value)
  (list 'set 'feature/value value))
(mac write-during-expansion (value)
  (let written (set feature/value value)
    (list 'quote written)))
(mac install-generated-setter ()
  (list 'def 'generated-setter '(value) (list 'set 'feature/value 'value)))"#);
    files.write("parts/third.bel", "(namespace nil) (generated-setter 'generated-closure)\n(set feature/value 'third)");
    let path = files.shared_document("caller.rbel.md", r#"(bel/load "owner.bel")
(bel/load "./owner.bel")
(owner-setter 'quiet)
(let feature/value 'local (set feature/value 'quiet-lexical))
(set feature/value 'external)
(rbel/set-unsafe feature/value (set feature/secondary 'inner) feature/secondary 'safe)
(def reporter () 'updated)
(mac show-value () 'feature/secondary)
(generate 'expanded)
(dyn feature/value 'dynamic (set feature/value 'quiet-dynamic))
(write-during-expansion 'quiet-expansion)
(install-generated-setter)
(bel/load "parts/third.bel")
(list feature/value feature/secondary (reporter) (show-value))"#);
    let mut evaluator = run_with_recorded_warnings(&path);
    let events = assignment_events(&mut evaluator);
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
        ("feature/value", "owner.bel:2", "caller.rbel.md:13"),
        ("feature/value", "owner.bel:2", "third.bel:2"),
    ]);
    super::assert_value(&value(&mut evaluator, "(list feature/value feature/secondary (reporter) (show-value))").unwrap(),
        "(third safe updated safe)");
}

#[test]
fn named_writes_do_not_invent_a_source_for_anonymous_input() {
    let files = Files::new();
    files.shared_document("owner.rbel.md", "(set named 'original)");
    let path = files.shared_document("writer.rbel.md", "(set anonymous 'visible-file)\n(set bel/car 'rebound)");
    let mut evaluator = record_assignment_warnings(&path);
    let submit = |evaluator: &mut Evaluator, expression: &str| {
        let form = super::document_repl::read_one(evaluator, expression).unwrap();
        evaluator.evaluate_bel(form).unwrap()
    };
    super::assert_value(&submit(&mut evaluator, "(set anonymous 'original)"), "original");
    super::assert_value(&submit(&mut evaluator, "(set anonymous 'also-anonymous)"), "also-anonymous");
    value(&mut evaluator, "(bel/load \"owner.rbel.md\")").unwrap();
    submit(&mut evaluator, "(set named 'overwritten)");
    let source = fs::read_to_string(&path).unwrap();
    super::document::run_source(&mut evaluator, &path, &source, |_, _| Ok(())).unwrap();
    let events = assignment_events(&mut evaluator);
    assert_eq!(events.len(), 3);
    let builtin = super::eval::proper_list(events[0].clone()).unwrap();
    let owner = super::eval::proper_list(builtin[1].clone()).unwrap();
    super::assert_value(&builtin[0], "bel/car");
    assert_eq!(super::document_repl::bel_text(owner[0].clone()).unwrap(), "bel.rbel.md");
    assert!(matches!(owner[1], super::Value::Nil));
    let from_file = super::eval::proper_list(events[1].clone()).unwrap();
    let from_input = super::eval::proper_list(events[2].clone()).unwrap();
    super::assert_value(&from_file[0], "anonymous");
    assert!(matches!(from_file[1], super::Value::Nil));
    assert!(matches!(from_file[2], super::Value::Pair(_)));
    super::assert_value(&from_input[0], "named");
    assert!(matches!(from_input[1], super::Value::Pair(_)));
    assert!(matches!(from_input[2], super::Value::Nil));
    super::assert_value(&value(&mut evaluator, "(list anonymous named)").unwrap(), "(visible-file overwritten)");
}

#[test]
fn startup_provides_std_without_loading_a_local_setup() {
    let files = Files::new();
    files.shared_document("rbel.rbel.md", "(err 'local-setup-must-be-explicit)");
    let path = files.shared_document("caller.rbel.md", "(set startup-state (record/get '((state ready)) 'state))");
    let mut evaluator = run(&path);
    super::assert_value(&value(&mut evaluator,
        "(pipeline '(a b a) (unique) (rest) (first))").unwrap(), "b");
    super::assert_value(&value(&mut evaluator, "(record? (record/create 'name 'test))").unwrap(), "t");
    super::assert_value(&value(&mut evaluator,
        "(pipeline '(b c) (prepend 'a) (rest) (filter (fn (x) (identical? x 'c))))").unwrap(), "(c)");
    super::assert_value(&value(&mut evaluator, "startup-state").unwrap(), "ready");
    assert!(value(&mut evaluator, r#"(bel/load "rbel.rbel.md")"#).is_err());
}

#[test]
fn std_io_read_text_reads_file_contents_without_evaluating_them() {
    let files = Files::new();
    let document = files.shared_document("caller.rbel.md", "nil");
    let mut evaluator = run(&document);
    for (name, contents) in [
        ("empty.txt", ""),
        ("plain.txt", "cat"),
        ("lines.txt", "a\nb\n"),
        ("unicode.txt", "café"),
        ("code.txt", "(err 'x)"),
    ] {
        let path = files.write(name, contents);
        let expression = format!("(std/io/read-text {:?})", path.to_str().unwrap());
        let actual = value(&mut evaluator, &expression).unwrap();
        assert_eq!(super::document_repl::bel_text(actual).unwrap(), contents);
    }
    let missing = files.0.join("missing.txt");
    let expression = format!("(std/io/read-text {:?})", missing.to_str().unwrap());
    assert!(value(&mut evaluator, &expression).is_err());
}

#[test]
fn std_io_read_text_preserves_macro_scope_and_dynamic_reader() {
    let files = Files::new();
    let document = files.shared_document("caller.rbel.md", "nil");
    let path = files.write("input.txt", "ab");
    let read = format!("(std/io/read-text {:?})", path.to_str().unwrap());
    let mut evaluator = run(&document);
    let dynamic = format!("(dyn bel/rdc (fn args nil) {read})");
    assert!(matches!(value(&mut evaluator, &dynamic).unwrap(), Value::Nil));
    let mut from = run(&document);
    let body = format!("(do (mac bel/from (name . body) (list 'quote body)) {read})");
    super::assert_value(&value(&mut from, &body).unwrap(), "((bel/drain (bel/rdc)))");
    let lexical = format!("(do (mac bel/drain args 'path) {read})");
    let result = value(&mut evaluator, &lexical).unwrap();
    assert_eq!(super::document_repl::bel_text(result).unwrap(), path.to_str().unwrap());
}

#[test]
fn std_io_read_text_preserves_virtual_row_order_and_edits() {
    let files = Files::new();
    let document = files.shared_document("caller.rbel.md", "nil");
    let path = files.write("input.txt", "雪");
    let read = format!("(std/io/read-text {:?})", path.to_str().unwrap());
    let mut evaluator = run(&document);
    let order = format!(r#"(do {read} (let x (bel/car "雪") (let row (get (bel/car "🛸") bel/chars)
        (do (bel/xar row x) (identical? row (get x bel/chars))))))"#);
    assert!(matches!(value(&mut evaluator, &order).unwrap(), Value::Nil));
    let edited = format!(r#"(do (bel/xar (get (bel/car "雪") bel/chars) (bel/car "z")) {read})"#);
    let result = value(&mut evaluator, &edited).unwrap();
    assert_eq!(super::document_repl::bel_text(result).unwrap(), "z");
}

#[test]
fn std_io_read_text_replays_incomplete_utf8_from_the_start() {
    let files = Files::new();
    let document = files.shared_document("caller.rbel.md", "nil");
    let path = files.write("input.txt", "");
    fs::write(&path, b"A\xe2\x82").unwrap();
    let mut evaluator = run(&document);
    let read = format!("(std/io/read-text {:?})", path.to_str().unwrap());
    let result = value(&mut evaluator, &read).unwrap();
    assert_eq!(super::document_repl::bel_text(result).unwrap(), "A");
}

#[test]
fn std_io_read_text_observes_rebound_drain() {
    let files = Files::new();
    let document = files.shared_document("caller.rbel.md", "nil");
    let path = files.write("input.txt", "ab");
    let mut evaluator = run(&document);
    let expression = format!("(do (mac bel/drain args ''changed) (std/io/read-text {:?}))", path.to_str().unwrap());
    super::assert_value(&value(&mut evaluator, &expression).unwrap(), "changed");
}

#[test]
fn std_io_read_text_observes_rebound_rdc() {
    let files = Files::new();
    let document = files.shared_document("caller.rbel.md", "nil");
    let path = files.write("input.txt", "ab");
    let mut evaluator = run(&document);
    let expression = format!("(do (set bel/rdc (fn args nil)) (std/io/read-text {:?}))", path.to_str().unwrap());
    assert!(matches!(value(&mut evaluator, &expression).unwrap(), Value::Nil));
}

#[test]
fn unmodified_rbel_setup_reuses_the_already_loaded_reference() {
    let files = Files::new();
    files.write("rbel.rbel.md", include_str!("../../areas/rbel/rbel.rbel.md"));
    files.write("bel.rbel.md", include_str!("../../areas/rbel/bel.rbel.md"));
    files.write("component.rbel.md", include_str!("../../areas/rbel/component.rbel.md"));
    files.write("stdlib.rbel.md", include_str!("../../areas/rbel/stdlib.rbel.md"));
    files.write("stdlib/record.rbel.md", include_str!("../../areas/rbel/stdlib/record.rbel.md"));
    files.write("stdlib/json-aliases.rbel.md", include_str!("../../areas/rbel/stdlib/json-aliases.rbel.md"));
    files.write("subprocess.rbel.md", include_str!("../../areas/rbel/subprocess.rbel.md"));
    files.write("stdlib/json/json.rbel.md", include_str!("../../areas/rbel/stdlib/json/json.rbel.md"));
    files.write("stdlib/json/schema.rbel.md", include_str!("../../areas/rbel/stdlib/json/schema.rbel.md"));
    files.write("stdlib/toml.rbel.md", include_str!("../../areas/rbel/stdlib/toml.rbel.md"));
    files.write("stdlib/yaml.rbel.md", include_str!("../../areas/rbel/stdlib/yaml.rbel.md"));
    let path = files.shared_document("caller.rbel.md", "(bel/load \"rbel.rbel.md\")");
    let mut evaluator = run_with_recorded_warnings(&path);
    super::assert_value(&value(&mut evaluator, "(record/get '((name useful)) 'name)").unwrap(), "useful");
    super::assert_value(&value(&mut evaluator, "(slow-json/decode \"true\")").unwrap(), "t");
    let yaml = value(&mut evaluator, "(std/yaml/encode 'null)").unwrap();
    assert_eq!(super::document_repl::bel_text(yaml).unwrap(), "null\n");
    super::assert_value(&value(&mut evaluator, "(json/decode \"[true]\")").unwrap(), "(t)");
    // Bel is reused. Explicit local library definitions still record their
    // assignments over the bundled standard library installed at startup.
    let mut affected_field = false;
    let mut entry_names = std::collections::BTreeSet::new();
    for event in assignment_events(&mut evaluator) {
        let event = super::eval::proper_list(event).unwrap();
        let writer = super::eval::proper_list(event[2].clone()).unwrap();
        let path = super::document_repl::bel_text(writer[0].clone()).unwrap();
        match Path::new(&path).file_name().and_then(|name| name.to_str()) {
            Some("rbel.rbel.md") => {
                let super::Value::Symbol(name) = &event[0] else { panic!("expected a binding name") };
                entry_names.insert(name.to_string());
            }
            Some("component.rbel.md" | "record.rbel.md" | "json-aliases.rbel.md"
                | "stdlib.rbel.md" | "subprocess.rbel.md" | "json.rbel.md" | "schema.rbel.md" | "toml.rbel.md" | "yaml.rbel.md") => {}
            _ => panic!("unexpected assignment from {path}"),
        }
        affected_field |= matches!(&event[0], super::Value::Symbol(name) if name.as_ref() == "record/get");
    }
    assert!(affected_field);
    assert_eq!(entry_names, [
        "rbel/deadline", "rbel/getenv", "rbel/now", "rbel/temp-directory",
        "bel/if", "bel/quote", "bel/fn", "bel/where", "bel/dyn", "bel/after", "bel/ccc", "bel/thread",
        "first", "rest", "second", "third", "prepend", "length", "take", "drop", "nth", "find", "sort", "reverse", "contains?", "any?", "all?", "remove", "duplicates", "starts-with?", "filter", "map", "unique", "union",
        "intersection", "difference", "subset?", "string?", "symbol?", "character?", "pair?", "list?",
        "define-function", "define-macro", "function", "reduce", "with", "error", "identical?", "optional", "try", "to-text", "text-to-symbol", "symbol-to-text", "function?", "even?", "odd?",
        "!=", "not", "number?", "real?", "integer?", "nonnegative-integer?", "record?", "pipeline",
        "render", "render/build", "render/tree", "define-component",
    ].into_iter().map(String::from).collect());
}

#[test]
fn local_layers_replace_definitions_in_source_order() {
    let files = Files::new();
    files.write("guide/foundation/base.bel", "(namespace nil) (set order (bel/join (version) order))\n(def version () 'plain)");
    files.write("guide/bel.rbel.md", r#"Prose (err 'prose)
```text
(err 'foreign-code)
```
```rbel type=code name=base
(namespace nil)
(bel/load "foundation/base.bel")
(set order (bel/join (version) order))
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
    files.shared_document("rbel.rbel.md", r#"(bel/load "guide/bel.rbel.md")
(set order (bel/join (version) order))
(def version () 'rbel)"#);
    let path = files.shared_document("caller.rbel.md", r#"(set order nil)
(def version () 'caller)
(def current () (version))
(bel/load "rbel.rbel.md")
(set order (bel/join (current) order))"#);
    crate::assert_value(&value(&mut run(&path), "order").unwrap(), "(rbel literate plain caller)");

}

#[test]
fn explicit_library_preserves_user_closures_and_loads_from_the_issuing_file() {
    let files = Files::new();
    files.write("parts/reader.bel", r#"(namespace nil) (def read-sibling (path) (do 'before-load (bel/load path)))"#);
    files.write("parts/next.bel", r#"(namespace nil) (set sibling 'from-parts)"#);
    files.write("next.bel", r#"(namespace nil) (err 'wrong-source-directory)"#);
    let path = files.shared_document("main.rbel.md", r#"(def role () 'early)
(set captured (let old 'outer (fn () (bel/join old (role)))))
(bel/load "parts/reader.bel")
(bel/load "rbel.rbel.md")
(def role () 'late)"#);
    let mut evaluator = run(&path);
    crate::assert_value(&value(&mut evaluator, "(captured)").unwrap(), "(outer . late)");
    crate::assert_value(&value(&mut evaluator, r#"(list (read-sibling "next.bel") sibling)"#).unwrap(), "(nil from-parts)");
    crate::assert_value(&value(&mut evaluator, r#"(list (bel/load "rbel.rbel.md") (role))"#).unwrap(), "(nil late)");
}

#[test]
fn plain_document_runs_in_bel_and_sees_definitions_from_a_nested_load() {
    let files = Files::new();
    files.write("definitions.bel", "(namespace nil) (def prior () 'updated)\n(def added () (prior))");
    files.shared_document("rbel.rbel.md", "(set library-loaded 'yes)");
    let path = files.shared_document("main.rbel.md", r#"(def prior () 'original)
(mac hold (form) (list 'quote form))
(set saved (hold (err 'not-evaluated)))
(set loaded (list (bel/load "definitions.bel") (prior) (added)))"#);
    let mut evaluator = run(&path);
    crate::assert_value(&value(&mut evaluator, "saved").unwrap(), "(err (quote not-evaluated))");
    crate::assert_value(&value(&mut evaluator, "loaded").unwrap(), "(nil updated updated)");
    crate::assert_value(
        &value(&mut evaluator, "(or nil (case 'key key 'selected) (err 'not-evaluated))").unwrap(),
        "selected",
    );
    assert!(value(&mut evaluator, "(quote a b)").err().unwrap().contains("bad-form"));
    assert!(value(&mut evaluator, "library-loaded").is_err());
    value(&mut evaluator, r#"(bel/load "rbel.rbel.md")"#).unwrap();
    crate::assert_value(&value(&mut evaluator, "library-loaded").unwrap(), "yes");
    crate::assert_value(
        &value(&mut evaluator, r#"(list (bel/load "definitions.bel") (prior) (added))"#).unwrap(),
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
    files.shared_document("parts/loop.rbel.md", r#"(bel/load "~@/main.rbel.md")"#);
    files.write("ok.bel", "(namespace nil) (set restored 'yes)");
    let path = files.shared_document("main.rbel.md", "");
    let mut evaluator = run(&path);
    assert!(value(&mut evaluator, r#"(bel/load "parts/loop.rbel.md")"#).err().unwrap().contains("cyclic load"));
    assert!(value(&mut evaluator, r#"(bel/load "parts/missing.bel")"#).err().unwrap().contains("missing.bel"));
    value(&mut evaluator, r#"(bel/load "ok.bel")"#).unwrap();
    crate::assert_value(&value(&mut evaluator, "restored").unwrap(), "yes");
}

#[test]
fn file_load_keeps_earlier_definitions_when_later_syntax_is_invalid() {
    let files = Files::new();
    files.write("broken.bel", "(namespace nil) (set before-plain-error 'kept)\n)");
    files.shared_document("broken.rbel.md", "(set before-markdown-error 'kept)\n)");
    let path = files.shared_document("main.rbel.md", "'ready");
    let mut evaluator = run(&path);
    for (file, binding) in [
        ("broken.bel", "before-plain-error"),
        ("broken.rbel.md", "before-markdown-error"),
    ] {
        let error = value(&mut evaluator, &format!("(bel/load \"{file}\")")).err().unwrap();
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
(bel/load "nested.rbel.md")
(set ready 'yes)
```
```rbel example
ready => yes
'generated
```
"#);
    let mut evaluator = run(&files.shared_document("main.rbel.md", "'ready"));
    evaluator.load_repl().unwrap();
    let submission = r#"```rbel example
(bel/load "examples.rbel.md") => nil
```
```rbel code
(bel/load "nested.rbel.md")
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

#[test]
fn repl_examples_use_the_live_finisher_after_a_relative_runtime_load() {
    use super::eval::{proper_list, text_value};
    let files = Files::new();
    files.write("rebind-finisher.rbel.md", r#"```rbel code runtime
(def rbel/repl-finish-example (state source outcome)
  (list (car state) (join (list "live finisher") (cadr state)) t))
```
"#);
    let mut evaluator = run(&files.shared_document("main.rbel.md", "'ready"));
    evaluator.load_repl().unwrap();
    let submission = r#"```rbel example
(bel/load "rebind-finisher.rbel.md") => nil
'ready => ready
```
"#;
    let result = evaluator.runtime_call("rbel/repl-submit", vec![Value::Nil, Value::Nil, text_value(submission)]).unwrap();
    let result = proper_list(result).unwrap();
    crate::assert_value(&result[0], "t");
    let display = proper_list(result[3].clone()).unwrap().into_iter()
        .map(|line| super::document_repl::fragments(line).unwrap()).collect::<Vec<_>>();
    assert_eq!(display, ["live finisher", "live finisher"]);
}

#[test]
fn stream_reader_preserves_lookahead_word_delimiters_and_partial_bits() {
    let files = Files::new();
    let path = files.write("input.txt", "ab x.y\nZ");
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let open = format!("(set reader-test-port (bel/open \"{}\" 'in))", path.display());
    value(&mut evaluator, &open).unwrap();
    for (form, expected) in [
        ("(bel/peek reader-test-port)", r"\a"),
        ("(bel/peek reader-test-port)", r"\a"),
        ("(bel/read reader-test-port)", "ab"),
        ("(bel/rdc reader-test-port)", r"\sp"),
        ("(bel/read reader-test-port)", "(x y)"),
        ("(bel/rdc reader-test-port)", r"\lf"),
        ("(do (set bel/bbuf (list (list reader-test-port (bel/rdb reader-test-port)))) nil)", "nil"),
        ("(bel/rdc reader-test-port)", r"\Z"),
        ("bel/bbuf", "nil"),
        ("(bel/peek reader-test-port)", "nil"),
        ("(bel/cdr (get reader-test-port bel/cbuf bel/id))", "eof"),
        ("(bel/rdc reader-test-port)", "nil"),
        ("(bel/cdr (get reader-test-port bel/cbuf bel/id))", "nil"),
    ] {
        let actual = value(&mut evaluator, form).unwrap();
        crate::assert_value(&actual, expected);
    }
    value(&mut evaluator, "(bel/close reader-test-port)").unwrap();
}

#[test]
fn stream_word_read_uses_the_live_public_parser() {
    let files = Files::new();
    let path = files.write("word.txt", "alpha\n");
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let open = format!("(set reader-test-port (bel/open \"{}\" 'in))", path.display());
    value(&mut evaluator, &open).unwrap();
    value(&mut evaluator, "(set bel/parseword (fn (text base) 'rebound))").unwrap();
    let result = value(&mut evaluator, "(bel/read reader-test-port)").unwrap();
    crate::assert_value(&result, "rebound");
    let delimiter = value(&mut evaluator, "(bel/peek reader-test-port)").unwrap();
    crate::assert_value(&delimiter, r"\lf");
    value(&mut evaluator, "(bel/close reader-test-port)").unwrap();
}

#[test]
fn stream_bit_errors_reach_the_public_handler() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let primitive = value(&mut evaluator, "(bel/rdb rbel/stdout)").err().unwrap();
    for name in ["bitc", "rdc", "peek"] {
        let form = format!("(bel/{name} rbel/stdout)");
        assert_eq!(value(&mut evaluator, &form).err().unwrap(), primitive);
    }
}

#[test]
fn string_block_interpolation_uses_document_scope_once() {
    let files = Files::new();
    let path = files.write("prompt.rbel.md", r#"```rbel code
(namespace prompt)
(set role "chief" raw "{{missing}}")
```
```rbel string bind=text
{{role}}{{(append " " role)}} {{raw}} {{"}}"}}{{nil}}
```
```rbel code
(export text)
```
"#);
    let mut e = run(&path);
    assert_eq!(super::document_repl::bel_text(value(&mut e, "prompt/text").unwrap()).unwrap(),
               "chief chief {{missing}} }}\n");
}

#[test]
fn bad_string_blocks_do_not_replace_a_binding() {
    let files = Files::new();
    let mut e = run(&files.shared_document("main.rbel.md", "(set saved 'original)"));
    for body in ["{{unknown}}", "{{}}", "{{nil nil}}", "{{'word}}", "{{nil"] {
        let source = format!("```rbel code\n(namespace nil)\n```\n```rbel string bind=saved\n{body}\n```\n");
        assert!(super::document::run_source(&mut e, Path::new("bad.rbel.md"), &source, |_, _| Ok(())).is_err(), "{body}");
        crate::assert_value(&value(&mut e, "saved").unwrap(), "original");
    }
}

#[test]
fn block_bindings_preserve_literal_text_and_last_code_result() {
    let files = Files::new();
    let source = concat!(
        "```rbel code\n(namespace nil)\n```\n",
        "```rbel string id=opening bind=adventure/text\r\n",
        "  A torch lights the crypt.\r\n\r\n",
        "\\{{literal}} \\\" café\r\n",
        "```\r\n",
        "```rbel code\n(set calls nil)\n```\n",
        "```rbel type=code id=assemble bind=adventure/result\n",
        "'ignored\n(list adventure/text (set calls (bel/join 'once calls)))\n```\n",
        "```rbel code bind=adventure/empty\n```\n",
        "```rbel type=string bind=adventure/pending pending\nignored\n```\n",
    );
    let mut evaluator = run(&files.write("bindings.rbel.md", source));
    let text = value(&mut evaluator, "adventure/text").unwrap();
    assert_eq!(super::document_repl::bel_text(text).unwrap(),
        "  A torch lights the crypt.\r\n\r\n{{literal}} \\\" café\r\n");
    crate::assert_value(&value(&mut evaluator, "(= adventure/result (list adventure/text calls))").unwrap(), "t");
    crate::assert_value(&value(&mut evaluator, "calls").unwrap(), "(once)");
    crate::assert_value(&value(&mut evaluator, "adventure/empty").unwrap(), "nil");
    assert!(value(&mut evaluator, "adventure/pending").is_err());
    assert!(value(&mut evaluator, "opening").is_err());
}

#[test]
fn block_bindings_share_loads_and_keep_assignment_owners() {
    let files = Files::new();
    files.write("owner.rbel.md", "```rbel code\n(namespace nil)\n```\n```rbel string bind=adventure/text\noriginal\n```\n");
    files.write("writer.rbel.md", "```rbel code\n(namespace nil)\n```\n```rbel code bind=adventure/text\n'changed\n```\n");
    let path = files.shared_document("main.rbel.md", concat!(
        "(bel/load \"owner.rbel.md\")\n(bel/load \"owner.rbel.md\")\n",
        "(bel/load \"writer.rbel.md\")\n",
    ));
    let mut evaluator = run_with_recorded_warnings(&path);
    crate::assert_value(&value(&mut evaluator, "adventure/text").unwrap(), "changed");
    let events = assignment_events(&mut evaluator);
    assert_eq!(events.len(), 1);
    let event = super::eval::proper_list(events[0].clone()).unwrap();
    crate::assert_value(&event[0], "adventure/text");
    for (field, file) in [(1, "owner.rbel.md"), (2, "writer.rbel.md")] {
        let location = super::eval::proper_list(event[field].clone()).unwrap();
        let name = super::document_repl::bel_text(location[0].clone()).unwrap();
        assert_eq!(Path::new(&name).file_name().unwrap(), file);
        assert_eq!(super::document_repl::bel_text(location[1].clone()).unwrap(), "4");
    }
}

#[test]
fn invalid_block_bindings_and_failed_code_leave_the_target_unchanged() {
    let files = Files::new();
    let path = files.shared_document("main.rbel.md", "(set target 'original)");
    let mut evaluator = run(&path);
    for target in ["", "(car)", "123", "nil"] {
        let text = format!("```rbel code bind={target}\n(set target 'changed)\n```\n");
        let child = files.write("invalid.rbel.md", &text);
        assert!(evaluator.evaluate_source(super::source::Source::File(child)).is_err(), "{target}");
        crate::assert_value(&value(&mut evaluator, "target").unwrap(), "original");
    }
    let child = files.write("failure.rbel.md",
        "```rbel code bind=target\n(err 'failed)\n```\n");
    assert!(evaluator.evaluate_source(super::source::Source::File(child)).is_err());
    crate::assert_value(&value(&mut evaluator, "target").unwrap(), "original");
}

#[test]
fn repl_bound_blocks_wait_for_closing_fences_and_save_reloadable_source() {
    use super::eval::{proper_list, text_value};
    let files = Files::new();
    let mut evaluator = run(&files.shared_document("main.rbel.md", "'ready"));
    evaluator.load_repl().unwrap();
    let mut fence = Value::Nil;
    let mut transcript = Value::Nil;
    let chunks = [
        "```rbel string bind=adventure/text\n  First line.\n",
        "{{\"Second\"}} line.\n", "```\n",
        "```rbel code bind=adventure/result\n(set calls '(once))\n",
        "(list adventure/text calls)\n", "```\n",
    ];
    for (i, source) in chunks.iter().enumerate() {
        let result = proper_list(evaluator.runtime_call("rbel/repl-submit",
            vec![fence, transcript, text_value(source)]).unwrap()).unwrap();
        crate::assert_value(&result[0], "t");
        fence = result[1].clone();
        transcript = result[2].clone();
        if i < 2 { assert!(value(&mut evaluator, "adventure/text").is_err()); }
        if (3..5).contains(&i) { assert!(value(&mut evaluator, "calls").is_err()); }
    }
    assert_eq!(super::document_repl::bel_text(value(&mut evaluator, "adventure/text").unwrap()).unwrap(),
        "  First line.\nSecond line.\n");
    crate::assert_value(&value(&mut evaluator, "(= adventure/result (list adventure/text calls))").unwrap(), "t");
    let saved = proper_list(transcript).unwrap().into_iter().rev()
        .map(|piece| super::document_repl::bel_text(piece).unwrap()).collect::<String>();
    assert_eq!(saved, chunks.concat());
    let proof = format!("{saved}\n```rbel code\n(= adventure/result (list adventure/text calls))\n```\n");
    let path = files.write("saved.rbel.md", &proof);
    let mut restored = Evaluator::for_document(&path).unwrap();
    let last = super::document::run_source(&mut restored, &path, &proof, |_, _| Ok(())).unwrap().unwrap();
    crate::assert_value(&last, "t");
    assert!(value(&mut restored, "adventure/result").is_err());
}

#[test]
fn example_loading_uses_bound_values_and_skips_pending_bindings() {
    let files = Files::new();
    let source = concat!(
        "```rbel type=string bind=story/text\nhello\n```\n",
        "```rbel code bind=story/result\n(list story/text 'ready)\n```\n",
        "```rbel code bind=story/result pending\n(err 'must-not-run)\n```\n",
        "```rbel example\n(= story/result (list story/text 'ready)) => t\n```\n",
    );
    let path = files.write("examples.rbel.md", source);
    let mut evaluator = Evaluator::for_document(&path).unwrap();
    super::document::load_example_document(&mut evaluator, &path, source, |_, _| Ok(())).unwrap();
}

#[test]
fn repl_rejects_invalid_binding_names_before_effects_and_does_not_bind_failed_code() {
    use super::eval::{proper_list, text_value};
    let files = Files::new();
    let mut evaluator = run(&files.shared_document("main.rbel.md", "(set target 'original)"));
    evaluator.load_repl().unwrap();
    for name in ["", "(car)", "123", "nil"] {
        let source = format!("```rbel code bind={name}\n(set target 'changed)\n```\n");
        let result = proper_list(evaluator.runtime_call("rbel/repl-submit",
            vec![Value::Nil, Value::Nil, text_value(&source)]).unwrap()).unwrap();
        crate::assert_value(&result[0], "nil");
        crate::assert_value(&value(&mut evaluator, "target").unwrap(), "original");
    }
    let source = concat!(
        "```rbel string bind=skipped pending\nignored\n```\n",
        "```rbel type=string bind=empty\n```\n",
        "```rbel code bind=target\n(set side-effect 'kept)\n(err 'failed)\n```\n",
    );
    let result = proper_list(evaluator.runtime_call("rbel/repl-submit",
        vec![Value::Nil, Value::Nil, text_value(source)]).unwrap()).unwrap();
    crate::assert_value(&result[0], "t");
    crate::assert_value(&value(&mut evaluator, "target").unwrap(), "original");
    crate::assert_value(&value(&mut evaluator, "side-effect").unwrap(), "kept");
    crate::assert_value(&value(&mut evaluator, "empty").unwrap(), "nil");
    assert!(value(&mut evaluator, "skipped").is_err());
}

#[test]
fn ordinary_files_keep_recursive_helpers_and_bindings_private() {
    let files = Files::new();
    let path = files.write("child.rbel.md", r#"```rbel code
(set color 'blue)
(define-macro select-color (expr) expr)
(define-function choose (items) (if items (choose (bel/cdr items)) (select-color color)))
```
```rbel code
(set color 'green)
(choose '(one two))
```
"#);
    let mut evaluator = Evaluator::for_document(&path).unwrap();
    value(&mut evaluator, "(set color 'outside)").unwrap();
    let source = fs::read_to_string(&path).unwrap();
    let last = super::document::run_source(&mut evaluator, &path, &source, |_, _| Ok(())).unwrap().unwrap();
    super::assert_value(&last, "green");
    super::assert_value(&value(&mut evaluator, "color").unwrap(), "outside");
    assert!(value(&mut evaluator, "choose").is_err());
    assert!(value(&mut evaluator, "select-color").is_err());
}

#[test]
fn exports_are_live_in_both_directions_even_after_reload() {
    let files = Files::new();
    files.write("palette.bel", r#"(namespace palette)
(set color 'blue)
(def current () color)
(def read-color () (current))
(def patch (v) (set current (fn () v)))
(export current)
(export read-color)
(export patch)"#);
    let path = files.shared_document("main.rbel.md", r#"(bel/load "palette.bel")
(set old-reader palette/read-color)
(rbel/set-unsafe palette/current (fn () 'patched))"#);
    let mut e = run(&path);
    super::assert_value(&value(&mut e, "(old-reader)").unwrap(), "patched");
    value(&mut e, "(palette/patch 'red)").unwrap();
    super::assert_value(&value(&mut e, "(palette/current)").unwrap(), "red");
    value(&mut e, r#"(bel/load "palette.bel")"#).unwrap();
    super::assert_value(&value(&mut e, "(old-reader)").unwrap(), "blue");
    value(&mut e, "(palette/patch 'green)").unwrap();
    super::assert_value(&value(&mut e, "(list (old-reader) (palette/read-color))").unwrap(), "(green green)");
    for name in ["current", "color", "palette/color"] {
        assert!(value(&mut e, name).is_err(), "{name} leaked");
    }
}

#[test]
fn nested_loads_restore_namespace_after_success_and_failure() {
    let files = Files::new();
    files.document("child.rbel.md", "(namespace child) (set name 'child) (export name)");
    files.document("broken.rbel.md", "(namespace broken) (namespace duplicate) (set leak t) (export leak)");
    let path = files.document("parent.rbel.md", r#"(namespace parent)
(set name 'parent)
(bel/load "child.rbel.md")
(safe (bel/load "broken.rbel.md"))
(def read () (list name child/name))
(export read)"#);
    let mut evaluator = run(&path);
    super::assert_value(&value(&mut evaluator, "(parent/read)").unwrap(), "(parent child)");
    for name in ["name", "broken/leak", "duplicate/leak"] {
        assert!(value(&mut evaluator, name).is_err(), "{name} leaked");
    }
}

#[test]
fn slash_separated_namespace_exports_the_full_name() {
    let files = Files::new();
    files.write("worker.bel", "(namespace team/workers/chief-of-staff) (set role 'chief) (export role)");
    let mut e = run(&files.shared_document("main.rbel.md", r#"(require "worker.bel")"#));
    super::assert_value(&value(&mut e, "team/workers/chief-of-staff/role").unwrap(), "chief");
    assert!(value(&mut e, "chief-of-staff/role").is_err());
}

#[test]
fn invalid_namespace_and_export_forms_fail() {
    let files = Files::new();
    let mut e = run(&files.document("main.rbel.md", "nil"));
    for code in ["(namespace /a)", "(namespace a/)", "(namespace a//b)", "(namespace a) (namespace nil)", "(set a t) (namespace x)",
                 "(namespace x) (export missing)", "(set a t) (export a)", "(namespace nil) (export a)"] {
        let result = super::document::run_source(&mut e, Path::new("bad.bel"), code, |_, _| Ok(()));
        assert!(result.is_err(), "{code}");
    }
}

#[test]
fn grouped_local_assignments_see_only_previous_targets() {
    let files = Files::new();
    let mut e = run(&files.shared_document("main.rbel.md", "(set color 'red)"));
    for op in ["set", "rbel/set-unsafe"] {
        let file = files.write("colors.bel", &format!(
            "(namespace palette) ({op} saved color color 'blue last color) (export saved) (export last)"));
        e.evaluate_source(super::source::Source::File(file)).unwrap();
        super::assert_value(&value(&mut e, "(list palette/saved palette/last color)").unwrap(), "(red blue red)");
    }
}

#[test]
fn benchmark_examples_share_the_setup_scope() {
    let files = Files::new();
    let file = files.write("measure.rbel.md", "```rbel code\n(set answer 'ready)\n```\n\n```rbel example=read-it calls=1\nanswer\n=> ready\n```\n");
    super::benchmark::run(file.to_str().unwrap()).unwrap();
}

#[test]
fn configuration_writers_load_independently_and_keep_helpers_private() {
    let files = Files::new();
    let mut evaluator = run(&files.document("writers.rbel.md", ""));
    let bindings = "(bel/keep (fn (name) (get name globe identical?))
                          '(std/toml/document std/toml/assignment
                            std/yaml/node std/yaml/excluded-characters std/yaml/children))";
    super::assert_value(&value(&mut evaluator, bindings).unwrap(), "nil");
    value(&mut evaluator, "(std/toml/encode 'empty-record)").unwrap();
    super::assert_value(&value(&mut evaluator, bindings).unwrap(), "(std/toml/document)");
    value(&mut evaluator, "(std/yaml/encode 'empty-list)").unwrap();
    super::assert_value(&value(&mut evaluator, bindings).unwrap(),
        "(std/toml/document std/yaml/node std/yaml/excluded-characters)");
}

#[test]
fn bundled_yaml_preserves_order_types_and_script_indentation() {
    let files = Files::new();
    let mut evaluator = run(&files.document("yaml.rbel.md", ""));
    let result = value(&mut evaluator, r#"(std/yaml/encode
        (list '("on" "true") '("enabled" false)
              (list "run" (append "  first" (list \lf) "second"))
              '("steps" (empty-record empty-list null ""))))"#).unwrap();
    assert_eq!(super::document_repl::bel_text(result).unwrap(),
        "\"on\": \"true\"\n\"enabled\": false\n\"run\": |2-\n    first\n  second\n\"steps\":\n  - {}\n  - []\n  - null\n  - \"\"\n");
    let excluded = value(&mut evaluator, "(std/yaml/excluded-characters)").unwrap();
    let expected: String = ('\u{7f}'..='\u{9f}')
        .chain(['\u{2028}', '\u{2029}', '\u{fffe}', '\u{ffff}'])
        .collect();
    assert_eq!(super::document_repl::bel_text(excluded).unwrap(), expected);
    for invalid in [r#"'(("a" "") ("a" 2))"#, r#"'(("valid" t) (1 2))"#, "'(unsupported)"] {
        let expression = format!("(bel/onerr 'rejected (std/yaml/encode {invalid}))");
        super::assert_value(&value(&mut evaluator, &expression).unwrap(), "rejected");
    }
}

#[test]
fn first_yaml_call_in_a_repl_example_loads_without_recursing() {
    use super::eval::{proper_list, text_value};
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    evaluator.load_repl().unwrap();
    let submission = r#"```rbel example
(= (std/yaml/encode 'null) (append "null" (list \lf))) => t
```
"#;
    let result = evaluator.runtime_call("rbel/repl-submit",
        vec![Value::Nil, Value::Nil, text_value(submission)]).unwrap();
    let result = proper_list(result).unwrap();
    let lines = proper_list(result[3].clone()).unwrap();
    let output = lines.into_iter().map(|line| {
        let pieces = proper_list(line).unwrap();
        super::document_repl::bel_text(pieces[0].clone()).unwrap()
    }).collect::<Vec<_>>();
    assert_eq!(output, ["✓"]);
}

#[test]
fn hosted_top_level_loads_start_fresh_and_preserve_the_last_good_origin() {
    let mut host = super::RbelHost::new().unwrap();
    host.bind("read-source", |key| match key {
        r#""nested/page.bel""# | r#""nested/sibling.bel""# | r#""other.bel""# => Ok(r#""nil""#.into()),
        _ => Err(format!("unexpected key {key}")),
    });
    host.use_source_capability().unwrap();
    for _ in 0..2 {
        host.load_document(Path::new("~@/nested/page.bel")).unwrap();
    }
    assert!(host.load_document(Path::new("missing.bel")).is_err());
    value(&mut host.evaluator, r#"(bel/load "./sibling.bel")"#).unwrap();
    host.load_document(Path::new("other.bel")).unwrap();
}

#[test]
fn bundled_toml_encodes_worker_settings_and_cargo_dependencies() {
    let files = Files::new();
    let mut evaluator = run(&files.document("toml.rbel.md", ""));
    let worker = value(&mut evaluator, r#"(std/toml/encode
        '(("name" "sample") ("main" "worker.mjs") ("compatibility_date" "2026-04-01")))"#).unwrap();
    assert_eq!(super::document_repl::bel_text(worker).unwrap(),
        "name = \"sample\"\nmain = \"worker.mjs\"\ncompatibility_date = \"2026-04-01\"\n");

    // The bootstrap Reader treats numeric tokens as symbols. Construct the
    // signed integer explicitly, as the document reader would.
    let cargo = value(&mut evaluator, r#"(std/toml/encode
        (list '("package" (("name" "demo")))
                 '("dependencies" (("reqwest" (("version" "0.12") ("default-features" false)
                                      ("features" ("json" "blocking"))))
                   ("serde_json" "1")))
                 (list "dotted.key" (rbel/integer/from-text "-42"))))"#).unwrap();
    assert_eq!(super::document_repl::bel_text(cargo).unwrap(),
        r#""dotted.key" = -42

[package]
name = "demo"

[dependencies]
reqwest = { version = "0.12", default-features = false, features = ["json", "blocking"] }
serde_json = "1"
"#);
    let duplicate = value(&mut evaluator,
        r#"(std/toml/encode '(("a" (("x" "") ("x" "second")))))"#);
    assert!(matches!(duplicate, Err(message) if message.contains("duplicate-toml-key")));
    for invalid in [
        "'empty-list", r#"'((bad-key "value"))"#, r#"'(("a" null))"#,
        r#"(list (list "n" (rbel/integer/from-text "9223372036854775808")))"#,
    ] {
        let expression = format!("(bel/onerr 'rejected (std/toml/encode {invalid}))");
        super::assert_value(&value(&mut evaluator, &expression).unwrap(), "rejected");
    }
}

#[test]
fn named_documents_load_without_a_checkout() {
    let files = Files::new();
    let mut e = run(&files.document("app.rbel.md", r#"(bel/load "~cwr")"#));
    for name in ["cwp/define--pack", "cwr/create--graph", "cwr/adapters/software/run--action"] {
        assert!(value(&mut e, name).is_ok(), "{name}");
    }
}

#[test]
fn directories_require_an_explicit_document() {
    let files = Files::new();
    files.document("pkg/MAIN.rbel.md", "nil");
    let mut e = run(&files.document("app.rbel.md", "nil"));
    assert!(value(&mut e, r#"(bel/load "pkg")"#).is_err());
    assert!(value(&mut e, r#"(bel/load "pkg/MAIN.rbel.md")"#).is_ok());
}

#[test]
fn require_tracks_success_by_resolved_document_per_interpreter() {
    let files = Files::new();
    let entry = files.shared_document("main.rbel.md", "(set visits nil)");
    files.shared_document("pkg/part.rbel.md", "(set visits (bel/join 'hit visits))");
    files.shared_document("pkg/init.rbel.md", r#"(require "./part.rbel.md")"#);
    let mut e = run(&entry);
    for (expression, expected) in [
        (r#"(rbel/loader/loaded? "~rbel")"#, "t"),
        (r#"(rbel/loader/loaded? "pkg/part.rbel.md")"#, "nil"),
        (r#"(require "pkg/init.rbel.md")"#, "nil"),
        (r#"(rbel/loader/loaded? "~@/pkg/part.rbel.md")"#, "t"),
        (r#"(require "pkg/part.rbel.md")"#, "nil"),
        ("visits", "(hit)"),
        (r#"(bel/load "pkg/part.rbel.md")"#, "nil"),
        ("visits", "(hit hit)"),
    ] {
        crate::assert_value(&value(&mut e, expression).unwrap(), expected);
    }
    let mut other = run(&entry);
    crate::assert_value(&value(&mut other, r#"(rbel/loader/loaded? "pkg/part.rbel.md")"#).unwrap(), "nil");
    value(&mut other, r#"(bel/load "pkg/part.rbel.md")"#).unwrap();
    value(&mut other, r#"(require "./pkg/part.rbel.md")"#).unwrap();
    crate::assert_value(&value(&mut other, "visits").unwrap(), "(hit)");
}

#[test]
fn require_retries_failures_and_reports_cycles() {
    let files = Files::new();
    let mut e = run(&files.shared_document("main.rbel.md", ""));
    files.shared_document("part.rbel.md", "(set partial t)\n)");
    let request = r#"(require "part.rbel.md")"#;
    let query = r#"(rbel/loader/loaded? "part.rbel.md")"#;
    assert!(value(&mut e, request).is_err());
    crate::assert_value(&value(&mut e, query).unwrap(), "nil");
    files.shared_document("part.rbel.md", request);
    assert!(value(&mut e, request).err().unwrap().contains("cyclic load"));
    files.shared_document("part.rbel.md", "(set complete t)");
    value(&mut e, request).unwrap();
    crate::assert_value(&value(&mut e, "(list partial complete)").unwrap(), "(t t)");
    crate::assert_value(&value(&mut e, query).unwrap(), "t");
}

#[test]
fn local_bindings_follow_the_importing_document() {
    use super::source::LocalBindings;
    let app = Files::new();
    let deps = Files::new();
    let entry = app.shared_document("main.rbel.md", "(set visits nil)");
    let mut args = Vec::new();
    for name in ["left", "right"] {
        app.document(&format!("{name}.rbel.md"), &format!(
            r#"(bind-resources '((~tool {name}))) (require "~tool")"#));
        let target = deps.document(&format!("{name}/pack.rbel.md"), r#"(require "part.rbel.md")"#);
        deps.shared_document(&format!("{name}/part.rbel.md"), &format!("(set visits (bel/join '{name} visits))"));
        args.extend(["--resource".to_owned(), name.to_owned(), target.display().to_string()]);
    }
    let mut e = run(&entry);
    assert!(value(&mut e, r#"(require "left.rbel.md")"#).err().unwrap().contains("unresolved binding"));
    let workspace = |args: &[String]| {
        let mut e = run(&entry);
        e.document.bindings = LocalBindings::parse(args).unwrap().0;
        for name in ["left", "right", "left"] {
            value(&mut e, &format!(r#"(bel/load "{name}.rbel.md")"#)).unwrap();
        }
        assert!(value(&mut e, r#"(require "~tool")"#).err().unwrap().contains("unknown binding"));
        e
    };
    let mut e = workspace(&args);
    crate::assert_value(&value(&mut e, "visits").unwrap(), "(right left)");
    let origin = super::source::Source::File(deps.0.canonicalize().unwrap().join("left/pack.rbel.md"));
    for path in ["~tool", "../right/part.rbel.md", "~@/../part.rbel.md"] {
        assert!(e.document.resolve(path, Some(&origin)).is_err());
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(deps.0.join("right/part.rbel.md"), deps.0.join("left/link")).unwrap();
        assert!(e.document.resolve("link", Some(&origin)).is_err());
    }
    let mut dev = args.clone();
    dev.extend(["--override".to_owned(), app.0.join("left.rbel.md").display().to_string(),
                "~tool".to_owned(), args[5].clone()]);
    crate::assert_value(&value(&mut workspace(&dev), "visits").unwrap(), "(right)");
    crate::assert_value(&value(&mut workspace(&args), "visits").unwrap(), "(right left)");
    dev[8] = "~cwp".into();
    assert!(LocalBindings::parse(&dev).is_err());
    assert!(value(&mut e, "(bind-resources '((~cwp left)))").is_err());
}

#[test]
fn std_io_read_text_bound_assets_are_document_local_data() {
    let app = Files::new();
    let deps = Files::new();
    let pack = app.write("nested/pack.rbel.md",
        include_str!("../../areas/rbel/integrations/typescript/fixtures/read-text.rbel.md"));
    app.shared_document("sibling.rbel.md", r#"
        (def sibling-read (alias) (std/io/read-text alias))
        (def sibling-forward (alias) (read-prototype-later alias))"#);
    let entry = app.shared_document("main.rbel.md", r#"
        (bind-resources '((~prototype html) (~missing absent)))
        (require "nested/pack.rbel.md")
        (require "sibling.rbel.md")
        (set outer-html (std/io/read-text "~prototype"))"#);
    let markup = format!("\u{feff}<html>雪😀\r\n```rbel code\n(error 'oops)\n```\n{}</html>",
        "<p>prototype</p>".repeat(27_700));
    let large = deps.write("prototype.html", &markup);
    let empty = deps.write("empty.html", "");
    let args = ["--resource", "html", empty.to_str().unwrap(), "--override",
        pack.to_str().unwrap(), "~prototype", large.to_str().unwrap()].map(String::from);
    let bindings = super::source::LocalBindings::parse(&args).unwrap().0;
    let mut e = load_document(entry.to_str().unwrap(), &[], &bindings, |_, _| Ok(())).unwrap();
    assert_eq!(super::document_repl::bel_text(value(&mut e, "prototype-html").unwrap()).unwrap(), markup);
    // A sibling cannot borrow the outer binding, even after a successful
    // read. Forwarding to the declaring module uses that module's override.
    assert!(value(&mut e, r#"(sibling-read "~prototype")"#).err().unwrap().contains("unknown binding"));
    let later = value(&mut e, r#"(sibling-forward "~prototype")"#).unwrap();
    assert_eq!(super::document_repl::bel_text(later).unwrap(), markup);
    assert!(matches!(value(&mut e, "outer-html").unwrap(), Value::Nil));
    for (alias, error) in [("~missing", "unresolved binding"), ("~unknown", "unknown binding"),
                           ("~@/main.rbel.md", "invalid or reserved binding")] {
        assert!(value(&mut e, &format!("(std/io/read-text {alias:?})")).err().unwrap().contains(error));
    }
    fs::write(empty, [0xff]).unwrap();
    assert!(value(&mut e, r#"(std/io/read-text "~prototype")"#).is_err());
}
