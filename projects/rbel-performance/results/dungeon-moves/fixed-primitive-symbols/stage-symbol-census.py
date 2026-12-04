from pathlib import Path
import sys

code = Path(sys.argv[1]) / 'coworkers/rbel-bootstrap'

def edit(name, old, new):
    path=code/name
    text=path.read_text()
    assert text.count(old)==1,(name,old)
    path.write_text(text.replace(old,new,1))

edit("bootstrap.rs","mod benchmark;","mod benchmark;\nmod symbol_census;")
edit("base.rs",
'''            Self::Id => Ok(if identical(first, second) {
                Value::Symbol(Rc::from("t"))
            } else {
                Value::Nil
            }),
            Self::Type => Ok(symbol(first.type_name())),''',
'''            Self::Id => Ok(if identical(first, second) {
                crate::symbol_census::add(0);
                Value::Symbol(Rc::from("t"))
            } else {
                crate::symbol_census::add(1);
                Value::Nil
            }),
            Self::Type => {
                crate::symbol_census::add(2);
                Ok(symbol(first.type_name()))
            }''')
edit("eval.rs",'''pub(super) fn symbol(name: &str) -> Value { Value::Symbol(Rc::from(name)) }''',
     '''pub(super) fn symbol(name: &str) -> Value {
    crate::symbol_census::symbol(name);
    Value::Symbol(Rc::from(name))
}''')
edit("document_repl.rs", '        let displayed_input = event == "enter" && prompt != "rbel command> ";',
     '        if event == "enter" { super::symbol_census::submit(); }\n'
     '        let displayed_input = event == "enter" && prompt != "rbel command> ";')
edit("document_repl.rs", '        (prompt, editing) = view(evaluator, state.clone())?;\n        draw(output,',
     '''        (prompt, editing) = view(evaluator, state.clone())?;
        if event == "enter" {
            if let Some(row) = super::symbol_census::finish() {
                writeln!(output, "RBEL_SYMBOL_CENSUS {row:?}")?;
            }
        }
        draw(output,''')
(code/'symbol_census.rs').write_text('''use std::cell::{Cell,RefCell};

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static SUBMISSION: Cell<usize> = const { Cell::new(0) };
    static COUNTS: RefCell<[u64; 9]> = const { RefCell::new([0; 9]) };
}

pub fn submit() {
    let number = SUBMISSION.get()+1;
    SUBMISSION.set(number);
    if (2..=3).contains(&number) {
        COUNTS.replace([0; 9]);
        ACTIVE.set(true);
    }
}

pub fn add(index: usize) {
    if ACTIVE.get() { COUNTS.with_borrow_mut(|counts| counts[index] += 1); }
}

pub fn symbol(name: &str) {
    if !ACTIVE.get() { return; }
    let index = match name {
        "t" => 3,
        "symbol" => 4,
        "pair" => 5,
        "char" => 6,
        "stream" => 7,
        _ => 8,
    };
    add(index);
}

pub fn finish() -> Option<[u64; 9]> {
    ACTIVE.replace(false).then(|| COUNTS.take())
}
''')
