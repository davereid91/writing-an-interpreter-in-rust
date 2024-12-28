use std::rc::Rc;

use crate::{code::Instructions, object::Closure};

pub struct Frame {
    pub closure: Rc<Closure>,
    pub ip: isize,
    pub base_pointer: isize,
}

impl Frame {
    pub fn new(closure: Rc<Closure>, base_pointer: isize) -> Self {
        Self {
            closure,
            ip: -1,
            base_pointer,
        }
    }

    pub fn instructions(&self) -> &Instructions {
        &self.closure.func.instructions
    }
}
