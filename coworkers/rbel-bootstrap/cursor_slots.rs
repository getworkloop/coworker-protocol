//! Compile the selected private cursor into one register program. Operands
//! are fresh slots or pure expressions. Helpers introduce new names for
//! existing registers, never a public environment. A successful program
//! uses the same per-iteration subset and budget as Fold::form with a
//! cursor. On an unsupported arm, discard the entire activation.
use super::*;

#[cfg(test)]
thread_local! {
    pub(super) static TESTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static FIRST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static SECOND: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static SPLITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

type Slot = usize;
type Names = Vec<(Rc<str>, Slot)>;

#[derive(Clone, Copy)]
enum Output {
    Value(Slot),
    // The only consumer of the subject is immediate destructuring.
    Fields(Slot, Slot),
}

enum Op {
    Exit,
    #[cfg(test)] FirstWritten,
    #[cfg(test)] SecondWritten,
    Jump(usize),
    IfNil(Slot, usize),
    StopIfNil(Slot),
    Require(Slot),
    Copy(Slot, Slot),
    Split(Slot, Slot, Slot, Slot),
    Unpack(Slot, Slot, Slot),
    Primitive(Slot, Primitive, Slot, Option<Slot>),
    List(Slot, Vec<Slot>),
    Callback(Slot, Value, Slot, Slot, Value),
}

struct Compiler<'a> {
    evaluator: &'a mut Evaluator,
    globe: &'a Value,
    slots: Vec<Value>,
    ops: Vec<Op>,
    // Charge all syntax, even an unsupported or cyclic untaken arm.
    syntax_left: usize,
    // Charge only the longest admitted path against the iteration budget.
    fuel: usize,
}

pub(super) fn run(
    evaluator: &mut Evaluator, globe: &Value, plan: &CursorLoop, names: &[Rc<str>],
    input: &[Value], x: Slot, y: Slot,
) -> Option<Vec<(Value, Value)>> {
    if names.len() != input.len() { return None; }
    let mut compiler = Compiler {
        evaluator, globe, slots: input.to_vec(), ops: Vec::new(), syntax_left: 256, fuel: 64,
    };
    let mut locals = names.iter().cloned().zip(0..).collect::<Names>();
    let condition = compiler.operand(&plan.condition, &locals, 16)?;
    compiler.ops.push(Op::StopIfNil(condition));
    let a = compiler.slot(Value::Nil);
    let b = compiler.slot(Value::Nil);
    compiler.emit(&plan.subject, &locals, 16, Output::Fields(a, b))?;
    locals.extend([(plan.a.clone(), a), (plan.b.clone(), b)]);
    // The second expression reads the freshly assigned first variable.
    compiler.emit(&plan.next_x, &locals, 16, Output::Value(x))?;
    #[cfg(test)] compiler.ops.push(Op::FirstWritten);
    compiler.emit(&plan.next_y, &locals, 16, Output::Value(y))?;
    #[cfg(test)] compiler.ops.push(Op::SecondWritten);

    let Compiler { evaluator, mut slots, ops, .. } = compiler;
    let mut cursor = Cursor {
        cells: [Value::Nil, Value::Nil], map_stack: None,
        checked: HashSet::new(), callback: None,
    };
    let mut writes = Vec::new();
    for _ in 0..4096 {
        let mut pc = 0;
        while let Some(op) = ops.get(pc) {
            pc += 1;
            match *op {
                Op::Exit => return None,
                Op::Jump(target) => pc = target,
                Op::IfNil(test, target) => if matches!(slots[test], Value::Nil) { pc = target; },
                Op::StopIfNil(test) => {
                    #[cfg(test)] TESTS.set(TESTS.get() + 1);
                    if matches!(slots[test], Value::Nil) { return Some(writes); }
                }
                #[cfg(test)] Op::FirstWritten => FIRST.set(FIRST.get() + 1),
                #[cfg(test)] Op::SecondWritten => SECOND.set(SECOND.get() + 1),
                Op::Require(test) => if matches!(slots[test], Value::Nil) { return None; },
                Op::Copy(to, from) => slots[to] = slots[from].clone(),
                Op::Split(a, b, first, second) => {
                    slots[a] = slots[first].clone();
                    slots[b] = slots[second].clone();
                    #[cfg(test)] SPLITS.set(SPLITS.get() + 1);
                }
                Op::Unpack(a, b, from) => {
                    let [first, second] = fields(&slots[from])?;
                    slots[a] = first;
                    slots[b] = second;
                }
                Op::Primitive(to, primitive, a, b) => {
                    slots[to] = if let Some(b) = b {
                        primitive.call(evaluator, &[slots[a].clone(), slots[b].clone()]).ok()?
                    } else {
                        primitive.call(evaluator, std::slice::from_ref(&slots[a])).ok()?
                    };
                }
                Op::List(to, ref args) => {
                    slots[to] = list(args.iter().map(|&slot| slots[slot].clone()));
                }
                Op::Callback(to, ref name, key, items, ref predicate) => {
                    slots[to] = cursor.callback(evaluator, name.clone(),
                        slots[key].clone(), slots[items].clone(), predicate.clone())?;
                }
            }
        }
        writes.push((slots[x].clone(), slots[y].clone()));
    }
    None
}

impl Compiler<'_> {
    fn slot(&mut self, value: Value) -> Slot {
        let slot = self.slots.len();
        self.slots.push(value);
        slot
    }

    fn charge(&mut self, depth: usize) -> Option<usize> {
        self.syntax_left = self.syntax_left.checked_sub(1)?;
        self.fuel = self.fuel.checked_sub(1)?;
        depth.checked_sub(1)
    }

    fn leaf(&mut self, form: &Value, names: &Names) -> Option<Slot> {
        match form {
            Value::Nil | Value::Character(_) => Some(self.slot(form.clone())),
            Value::Symbol(name) if name.as_ref() == "t" => Some(self.slot(form.clone())),
            Value::Symbol(name) => names.iter().rev().find(|(n, _)| n == name).map(|entry| entry.1),
            _ => None,
        }
    }

    fn operand(&mut self, form: &Value, names: &Names, depth: usize) -> Option<Slot> {
        if !matches!(form, Value::Pair(_)) {
            self.charge(depth)?;
            return self.leaf(form, names);
        }
        let to = self.slot(Value::Nil);
        self.emit(form, names, depth, Output::Value(to))?;
        Some(to)
    }

    fn store(&mut self, out: Output, from: Slot) {
        match out {
            Output::Value(to) => if to != from { self.ops.push(Op::Copy(to, from)); },
            Output::Fields(a, b) => self.ops.push(Op::Unpack(a, b, from)),
        }
    }

    // Discard partial instructions from unsupported arms. The exit belongs
    // to the branch, so cold error/default expressions can remain public.
    fn arm(&mut self, form: &Value, names: &Names, depth: usize, out: Output) {
        let (ops, slots, fuel) = (self.ops.len(), self.slots.len(), self.fuel);
        if self.emit(form, names, depth, out).is_none() {
            self.ops.truncate(ops);
            self.slots.truncate(slots);
            self.fuel = fuel;
            self.ops.push(Op::Exit);
        }
    }

    fn emit(&mut self, form: &Value, names: &Names, depth: usize, out: Output) -> Option<()> {
        let depth = self.charge(depth)?;
        let Value::Pair(pair) = form else {
            let from = self.leaf(form, names)?;
            self.store(out, from);
            return Some(());
        };
        let (operator, operands) = pair.borrow().clone();
        if matches!(operator, Value::Character(_)) {
            if !closure_regions::bounded_list(operands, 32)?.iter()
                .all(|v| matches!(v, Value::Character(_))) { return None; }
            let from = self.slot(form.clone());
            self.store(out, from);
            return Some(());
        }
        let Value::Symbol(name) = &operator else { return None };
        if names.iter().any(|(n, _)| n == name) { return None; }
        let mut args = closure_regions::bounded_list(operands, 8)?;
        planner::plan_conditional(name, &mut args);
        match (name.as_ref(), args.as_slice()) {
            ("rbel/source-body", [_, body]) => return self.emit(body, names, depth, out),
            ("if", [condition, yes, _]) | ("and", [condition, yes]) => {
                let test = self.operand(condition, names, depth)?;
                let branch = self.ops.len();
                self.ops.push(Op::Exit);
                let before = self.fuel;
                self.arm(yes, names, depth, out);
                let end = self.ops.len();
                self.ops.push(Op::Exit);
                self.ops[branch] = Op::IfNil(test, self.ops.len());
                let remaining = std::mem::replace(&mut self.fuel, before);
                if let Some(no) = args.get(2) {
                    self.arm(no, names, depth, out);
                } else {
                    self.store(out, test);
                }
                self.fuel = self.fuel.min(remaining);
                self.ops[end] = Op::Jump(self.ops.len());
                return Some(());
            }
            ("or", [first, _]) => {
                let value = self.operand(first, names, depth)?;
                self.ops.push(Op::Require(value));
                self.store(out, value);
                return Some(());
            }
            ("let", [Value::Symbol(variable), init, body]) if ordinary(variable) => {
                let value = self.operand(init, names, depth)?;
                let mut inner = names.clone();
                inner.push((variable.clone(), value));
                return self.emit(body, &inner, depth, out);
            }
            ("list", _) => {
                let args = args.iter().map(|arg| self.operand(arg, names, depth))
                    .collect::<Option<Vec<_>>>()?;
                match out {
                    Output::Value(to) => self.ops.push(Op::List(to, args)),
                    Output::Fields(a, b) => {
                        let [first, second] = args.as_slice() else { return None };
                        self.ops.push(Op::Split(a, b, *first, *second));
                    }
                }
                return Some(());
            }
            _ => {}
        }
        let to = match out {
            Output::Value(to) => to,
            Output::Fields(_, _) => self.slot(Value::Nil),
        };
        let primitive = match (name.as_ref(), args.len()) {
            ("bel/car", 1) => Some(Primitive::Car),
            ("bel/cdr", 1) => Some(Primitive::Cdr),
            ("bel/id", 2) => Some(Primitive::Id),
            ("bel/join", 2) => Some(Primitive::Join),
            ("bel/car" | "bel/cdr" | "bel/id" | "bel/join", _) => return None,
            _ => None,
        };
        if let Some(primitive) = primitive {
            let a = self.operand(args.first()?, names, depth)?;
            let b = if let Some(arg) = args.get(1) { Some(self.operand(arg, names, depth)?) }
                else { None };
            self.ops.push(Op::Primitive(to, primitive, a, b));
            self.store(out, to);
            return Some(());
        }
        if !ordinary(name) { return None; }
        let expected = self.evaluator.library.all.public_bindings();
        for forms in [self.evaluator.globals.get("forms")?, expected.get("bel/forms")?] {
            if !matches!(base::aot::live_association(&operator, forms.clone())?, Value::Nil) {
                return None;
            }
        }
        if let [key, items, predicate @ Value::Symbol(callback)] = args.as_slice() {
            if expected.contains_key(name) && expected.contains_key(callback)
                && ordinary(callback) && !names.iter().any(|(n, _)| n == callback)
            {
                let key = self.operand(key, names, depth)?;
                let items = self.operand(items, names, depth)?;
                self.ops.push(Op::Callback(to, symbol(name.strip_prefix("bel/")?), key,
                    items, symbol(callback.strip_prefix("bel/")?)));
                self.store(out, to);
                return Some(());
            }
        }
        // A helper cannot see the caller's fresh bindings. Read its live
        // closure and require all fixed or implicit-nil formals supplied.
        let Value::Pair(cell) = self.evaluator.public_cell(&operator, self.globe)? else { return None };
        let [Value::Symbol(tag), Value::Symbol(kind), env, params, body] =
            fields(&cell.borrow().1)? else { return None };
        closed_body(&env, &body)?;
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
        let mut formals = closure_regions::bounded_list(params.clone(), 8)?;
        if formals.iter().any(|p| !matches!(p, Value::Symbol(_))) {
            formals = base::aot::simple_optional_names(&params)?.0;
        }
        if args.len() != formals.len() { return None; }
        let mut inner = Names::new();
        for (param, arg) in formals.into_iter().zip(args.iter()) {
            let Value::Symbol(name) = param else { return None };
            if !ordinary(&name) || inner.iter().any(|(n, _)| n == &name) { return None; }
            inner.push((name, self.operand(arg, names, depth)?));
        }
        self.emit(&body, &inner, depth, out)
    }
}
