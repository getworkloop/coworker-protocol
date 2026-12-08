// Appended to a disposable copy of bootstrap.rs by cycle-test.py.
#[cfg(test)]
mod memory_cycle_characterization {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn acyclic_pair_is_released_after_last_owner() {
        let Value::Pair(pair) = Value::pair(Value::Nil, Value::Nil) else { panic!() };
        let weak = Rc::downgrade(&pair);
        drop(pair);
        assert!(weak.upgrade().is_none(), "unowned acyclic pair remains alive");
    }

    #[test]
    fn self_cycle_survives_last_external_owner_until_broken() {
        let Value::Pair(pair) = Value::pair(Value::Nil, Value::Nil) else { panic!() };
        let weak = Rc::downgrade(&pair);
        pair.borrow_mut().1 = Value::Pair(Rc::clone(&pair));
        drop(pair);
        let surviving = weak.upgrade().expect("cycle was collected; investigate the new memory manager");
        surviving.borrow_mut().1 = Value::Nil;
        drop(surviving);
        assert!(weak.upgrade().is_none(), "breaking cycle should release the pair");
    }
}
