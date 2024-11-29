use crate::{code::Instructions, object::CompiledFn};

pub struct Frame<'a> {
    function: &'a CompiledFn,
    pub ip: isize,
}

impl<'a> Frame<'a> {
    pub fn new(function: &'a CompiledFn) -> Self {
        Self { function, ip: -1 }
    }

    pub fn instructions(&self) -> &Instructions {
        &self.function.instructions
    }
}
