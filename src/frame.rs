use std::rc::Rc;

use crate::{code::Instructions, object::CompiledFn};

pub struct Frame {
    function: Rc<CompiledFn>,
    pub ip: isize,
}

impl Frame {
    pub fn new(function: Rc<CompiledFn>) -> Self {
        Self { function, ip: -1 }
    }

    pub fn instructions(&self) -> &Instructions {
        &self.function.instructions
    }
}
