use std::rc::Rc;

use crate::{code::Instructions, object::CompiledFn};

pub struct Frame {
    function: Rc<CompiledFn>,
    pub ip: isize,
    pub base_pointer: isize,
}

impl Frame {
    pub fn new(function: Rc<CompiledFn>, base_pointer: isize) -> Self {
        Self {
            function,
            ip: -1,
            base_pointer,
        }
    }

    pub fn instructions(&self) -> &Instructions {
        &self.function.instructions
    }
}
