use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{
    code::{read_uint_16, read_uint_8, Opcode},
    compiler::Bytecode,
    frame::Frame,
    object::{builtins::BUILTINS, BuiltInFunction, Closure, CompiledFn, Object},
};

const MAX_FRAMES: usize = 1024;
const STACK_SIZE: usize = 2048;
pub const GLOBALS_SIZE: usize = 65536;

pub type VirtualMachineError = String;

pub struct VirtualMachine<'a> {
    constants: &'a [Rc<Object>],
    stack: Vec<Rc<Object>>,
    sp: usize,
    globals: &'a mut Vec<Rc<Object>>,
    frames: Vec<Frame>,
    frames_index: usize,
}

thread_local! {
    pub static TRUE: Rc<Object> = Rc::new(Object::Boolean(true));
    pub static FALSE: Rc<Object> = Rc::new(Object::Boolean(false));
    pub static NULL: Rc<Object> = Rc::new(Object::Null);
}

impl<'a> VirtualMachine<'a> {
    pub fn new(
        main_frame: Frame,
        bytecode: Bytecode<'a>,
        globals: &'a mut Vec<Rc<Object>>,
    ) -> Rc<RefCell<Self>> {
        let mut frames = Vec::with_capacity(MAX_FRAMES);
        frames.insert(0, main_frame);

        let vm = VirtualMachine {
            constants: &bytecode.constants,
            stack: Vec::with_capacity(STACK_SIZE),
            sp: 0,
            globals,
            frames,
            frames_index: 1,
        };

        Rc::new(RefCell::new(vm))
    }

    pub fn run(&mut self) -> Result<(), VirtualMachineError> {
        let mut ip;
        let mut ins;
        let mut op: Opcode;

        while self.current_frame().ip < self.current_frame().instructions().len() as isize - 1 {
            self.current_frame_mut().ip += 1;

            ip = self.current_frame().ip as usize;
            ins = self.current_frame().instructions();
            op = ins[ip].try_into()?;

            match op {
                Opcode::OpConstant => {
                    let const_index = read_uint_16(&ins[ip + 1..]);

                    self.current_frame_mut().ip += 2;

                    self.push(&self.constants[const_index as usize])?;
                }
                Opcode::OpAdd | Opcode::OpSub | Opcode::OpMul | Opcode::OpDiv => {
                    self.execute_binary_operation(op)?;
                }
                Opcode::OpPop => {
                    self.pop();
                }
                Opcode::OpTrue => {
                    TRUE.with(|t| self.push(t))?;
                }
                Opcode::OpFalse => {
                    FALSE.with(|t| self.push(t))?;
                }
                Opcode::OpEqual | Opcode::OpNotEqual | Opcode::OpGreaterThan => {
                    self.execute_comparison(op)?;
                }
                Opcode::OpBang => {
                    self.execute_bang_operator()?;
                }
                Opcode::OpMinus => {
                    self.execute_minus_operator()?;
                }
                Opcode::OpJump => {
                    let pos = read_uint_16(&ins[ip + 1..]);
                    self.current_frame_mut().ip = (pos - 1) as isize;
                }
                Opcode::OpJumpNotTruthy => {
                    let pos = read_uint_16(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 2;

                    let condition = self.pop();

                    if !self.is_truthy(&condition) {
                        self.current_frame_mut().ip = (pos - 1) as isize;
                    }
                }
                Opcode::OpNull => {
                    NULL.with(|t| self.push(t))?;
                }
                Opcode::OpSetGlobal => {
                    let global_index = read_uint_16(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 2;

                    let obj = self.pop();

                    self.globals.insert(global_index as usize, obj);
                }
                Opcode::OpGetGlobal => {
                    let global_index = read_uint_16(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 2;

                    let global = &self.globals[global_index as usize].clone();

                    self.push(global)?;
                }
                Opcode::OpArray => {
                    let num_elements = read_uint_16(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 2;

                    let array = self.build_array(self.sp - num_elements as usize, self.sp);
                    self.sp = self.sp - num_elements as usize;

                    self.push(&array)?;
                }
                Opcode::OpHash => {
                    let num_elements = read_uint_16(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 2;

                    let hash = self.build_hash(self.sp - num_elements as usize, self.sp)?;
                    self.sp = self.sp - num_elements as usize;

                    self.push(&hash)?;
                }
                Opcode::OpIndex => {
                    let index = self.pop();
                    let left = self.pop();

                    self.execute_index_expression(left, index)?;
                }
                Opcode::OpCall => {
                    let num_args = read_uint_8(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 1;

                    self.execute_call(num_args)?;
                }
                Opcode::OpReturnValue => {
                    let return_value = self.pop();

                    let frame = self.pop_frame();
                    self.sp = (frame.base_pointer - 1) as usize;

                    self.push(&return_value)?;
                }
                Opcode::OpReturn => {
                    let frame = self.pop_frame();
                    self.sp = (frame.base_pointer - 1) as usize;

                    NULL.with(|t| self.push(t))?;
                }
                Opcode::OpGetLocal => {
                    let local_index = read_uint_8(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 1;

                    let base_pointer = self.current_frame().base_pointer;

                    let local = self
                        .stack
                        .get((base_pointer + local_index as isize) as usize)
                        .expect("Local not found");

                    self.push(&Rc::clone(local))?;
                }
                Opcode::OpSetLocal => {
                    let local_index = read_uint_8(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 1;

                    let index = (self.current_frame().base_pointer + local_index as isize) as usize;

                    self.stack[index] = self.pop();
                }
                Opcode::OpGetBuiltIn => {
                    let builtin_index = read_uint_8(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 1;

                    let (_, definition) = BUILTINS[builtin_index as usize];

                    self.push(&Rc::new(Object::BuiltIn(definition)))?;
                }
                Opcode::OpClosure => {
                    let const_index = read_uint_16(&ins[ip + 1..]);
                    let num_free = read_uint_8(&ins[ip + 3..]);
                    self.current_frame_mut().ip += 3;

                    self.push_closure(const_index as usize, num_free as usize)?;
                }
                Opcode::OpGetFree => {
                    let free_index = read_uint_8(&ins[ip + 1..]);
                    self.current_frame_mut().ip += 1;

                    let current_closure = self.current_frame().closure.clone();
                    self.push(&current_closure.free[free_index as usize])?;
                }
                Opcode::OpCurrentClosure => {
                    let current_closure = &self.current_frame().closure;
                    self.push(&Rc::new(Object::Closure(current_closure.clone())))?;
                }
            }
        }

        Ok(())
    }

    pub fn stack_top(&self) -> Option<Rc<Object>> {
        if self.sp == 0 {
            return None;
        }

        Some(self.stack[self.sp - 1].clone())
    }

    fn push(&mut self, o: &Rc<Object>) -> Result<(), VirtualMachineError> {
        if self.sp >= STACK_SIZE {
            return Err("stack overflow".to_string());
        }

        // TODO: Find a better way to do this. We need to have blank gaps in the stack
        // that can be filled with frame locals. See page 191 - 200. Rust doesn't let us have
        // 'holey' vecs like JS so we need to initialise it with something.
        if self.stack.len() <= self.sp {
            self.stack.resize(self.sp + 1, Rc::new(Object::Null))
        }

        self.stack[self.sp] = o.clone();
        self.sp += 1;

        Ok(())
    }

    fn push_closure(
        &mut self,
        const_index: usize,
        num_free: usize,
    ) -> Result<(), VirtualMachineError> {
        let constant = &self.constants[const_index];

        match constant.as_ref() {
            Object::CompiledFn(compiled_fn) => {
                let mut free = Vec::with_capacity(num_free);

                for i in 0..num_free {
                    free.insert(i, self.stack[self.sp - num_free + i].clone());
                }

                self.sp -= num_free;

                let closure = Rc::new(Object::Closure(Rc::new(Closure {
                    func: compiled_fn.clone(),
                    free,
                })));

                self.push(&closure)
            }
            unknown => Err(format!("not a function: {}", unknown)),
        }
    }

    fn pop(&mut self) -> Rc<Object> {
        let object = self.stack[self.sp - 1].clone();

        self.sp -= 1;

        object
    }

    fn is_truthy(&self, o: &Rc<Object>) -> bool {
        match o.as_ref() {
            Object::Boolean(b) => *b,
            Object::Null => false,
            _ => true,
        }
    }

    pub fn last_popped_stack_elem(&self) -> Rc<Object> {
        self.stack[self.sp].clone()
    }

    fn execute_minus_operator(&mut self) -> Result<(), VirtualMachineError> {
        let operand = self.pop();

        match &*operand {
            Object::Integer(val) => {
                self.push(&Rc::new(Object::Integer(-val)))?;
            }
            unknown => return Err(format!("unsupported type for negation {}", unknown)),
        };

        Ok(())
    }

    fn execute_bang_operator(&mut self) -> Result<(), VirtualMachineError> {
        let operand = self.pop();

        match &*operand {
            Object::Boolean(b) => {
                if *b {
                    FALSE.with(|t| self.push(t))?;
                } else {
                    TRUE.with(|t| self.push(t))?;
                }
            }
            Object::Null => {
                TRUE.with(|t| self.push(t))?;
            }
            _ => FALSE.with(|t| self.push(t))?,
        }

        Ok(())
    }
    fn execute_binary_operation(&mut self, op: Opcode) -> Result<(), VirtualMachineError> {
        let right = self.pop();
        let left = self.pop();

        match (&*left, &*right) {
            (Object::Integer(_), Object::Integer(_)) => {
                return self.execute_binary_integer_operation(op, &left, &right);
            }
            (Object::String(_), Object::String(_)) => {
                return self.execute_binary_string_operation(op, &left, &right);
            }
            unknown => {
                return Err(format!(
                    "unsupported types for binary operations: {} {}",
                    unknown.0, unknown.1
                ))
            }
        }
    }

    fn execute_comparison(&mut self, op: Opcode) -> Result<(), VirtualMachineError> {
        let right = self.pop();
        let left = self.pop();

        match (&*left, &*right) {
            (Object::Integer(_), Object::Integer(_)) => {
                return self.execute_integer_comparison(op, &left, &right);
            }
            unknown => match op {
                Opcode::OpEqual => {
                    return self.push(&self.native_bool_to_boolean_object(left == right))
                }
                Opcode::OpNotEqual => {
                    return self.push(&self.native_bool_to_boolean_object(left != right))
                }
                _ => {
                    return Err(format!(
                        "unsupported types for comparison: {} {}",
                        unknown.0, unknown.1
                    ))
                }
            },
        }
    }

    fn execute_integer_comparison(
        &mut self,
        op: Opcode,
        left: &Rc<Object>,
        right: &Rc<Object>,
    ) -> Result<(), VirtualMachineError> {
        match (left.as_ref(), right.as_ref()) {
            (Object::Integer(int_left), Object::Integer(int_right)) => match op {
                Opcode::OpEqual => {
                    return self.push(&self.native_bool_to_boolean_object(*int_right == *int_left))
                }
                Opcode::OpNotEqual => {
                    return self.push(&self.native_bool_to_boolean_object(*int_right != *int_left))
                }
                Opcode::OpGreaterThan => {
                    return self.push(&self.native_bool_to_boolean_object(*int_left > *int_right))
                }
                _ => return Err(format!("unknown operator: {}", op)),
            },
            unknown => {
                return Err(format!(
                    "unsupported types for binary interger comparison: {} {}",
                    unknown.0, unknown.1
                ))
            }
        }
    }

    fn execute_binary_integer_operation(
        &mut self,
        op: Opcode,
        left: &Rc<Object>,
        right: &Rc<Object>,
    ) -> Result<(), VirtualMachineError> {
        match (&**left, &**right) {
            (Object::Integer(int_left), Object::Integer(int_right)) => {
                let result;

                match op {
                    Opcode::OpAdd => {
                        result = int_left + int_right;
                    }
                    Opcode::OpSub => {
                        result = int_left - int_right;
                    }
                    Opcode::OpMul => {
                        result = int_left * int_right;
                    }
                    Opcode::OpDiv => {
                        result = int_left / int_right;
                    }
                    _ => return Err(format!("unknown integer operator: {}", op)),
                };

                self.push(&Rc::new(Object::Integer(result)))?;

                Ok(())
            }
            unknown => {
                return Err(format!(
                    "unsupported types for binary integer operations: {} {}",
                    unknown.0, unknown.1
                ))
            }
        }
    }

    fn execute_binary_string_operation(
        &mut self,
        op: Opcode,
        left: &Rc<Object>,
        right: &Rc<Object>,
    ) -> Result<(), VirtualMachineError> {
        match (&**left, &**right) {
            (Object::String(str_left), Object::String(str_right)) => {
                let result;

                match op {
                    Opcode::OpAdd => {
                        result = format!("{}{}", str_left, str_right);
                    }
                    _ => return Err(format!("unknown integer operator: {}", op)),
                };

                self.push(&Rc::new(Object::String(result)))?;

                Ok(())
            }
            unknown => {
                return Err(format!(
                    "unsupported types for binary integer operations: {} {}",
                    unknown.0, unknown.1
                ))
            }
        }
    }

    fn native_bool_to_boolean_object(&self, input: bool) -> Rc<Object> {
        if input {
            return TRUE.with(|t| t.clone());
        } else {
            return FALSE.with(|t| t.clone());
        }
    }

    fn build_array(&self, start_index: usize, end_index: usize) -> Rc<Object> {
        let mut elements = Vec::with_capacity(end_index - start_index);

        for i in start_index..end_index {
            elements.insert(i - start_index, self.stack[i].clone())
        }

        Rc::new(Object::Array(elements))
    }

    fn build_hash(
        &self,
        start_index: usize,
        end_index: usize,
    ) -> Result<Rc<Object>, VirtualMachineError> {
        let mut hashed_pairs = HashMap::with_capacity(end_index - start_index);

        for i in (start_index..end_index).step_by(2) {
            let key = &self.stack[i];
            let val = &self.stack[i + 1];

            if !key.is_hashable() {
                return Err(format!("unusable as hash key: {}", key.get_type()));
            }

            hashed_pairs.insert(key.clone(), val.clone());
        }

        Ok(Rc::new(Object::Hash(hashed_pairs)))
    }

    fn execute_index_expression(
        &mut self,
        left: Rc<Object>,
        index: Rc<Object>,
    ) -> Result<(), VirtualMachineError> {
        match (left.as_ref(), index.as_ref()) {
            (Object::Array(array), Object::Integer(int)) => self.execute_array_index(array, *int),
            (Object::Hash(hash), _) => self.execute_hash_index(hash, index),
            unknown => Err(format!("index operator not supported: {}", unknown.0)),
        }
    }

    fn execute_array_index(
        &mut self,
        array: &[Rc<Object>],
        i: i64,
    ) -> Result<(), VirtualMachineError> {
        let max = array.len() as i64 - 1;

        if i < 0 || i > max {
            return NULL.with(|t| self.push(t));
        }

        self.push(&array[i as usize])
    }

    fn execute_hash_index(
        &mut self,
        hash: &HashMap<Rc<Object>, Rc<Object>>,
        index: Rc<Object>,
    ) -> Result<(), VirtualMachineError> {
        if !index.is_hashable() {
            return Err(format!("unusable as hash key: {}", index.get_type()));
        }

        match hash.get(&index) {
            Some(val) => self.push(val),
            None => NULL.with(|t| self.push(t)),
        }
    }

    fn current_frame(&self) -> &Frame {
        &self.frames[self.frames_index - 1]
    }

    fn current_frame_mut(&mut self) -> &mut Frame {
        &mut self.frames[self.frames_index - 1]
    }

    fn push_frame(&mut self, frame: Frame) {
        self.frames.insert(self.frames_index, frame);
        self.frames_index += 1;
    }

    fn pop_frame(&mut self) -> Frame {
        let frame = self
            .frames
            .pop()
            .expect("call stack is empty so no frame to pop");

        self.frames_index -= 1;

        frame
    }

    fn execute_call(&mut self, num_args: u8) -> Result<(), VirtualMachineError> {
        let callee = self.stack[self.sp - 1 - num_args as usize].clone();

        match callee.as_ref() {
            Object::Closure(closure) => self.call_closure(closure, num_args),
            Object::BuiltIn(builtin_fn) => self.call_builtin(builtin_fn, num_args),
            unknown => {
                return Err(format!(
                    "calling non-function and non-built-in. got {}",
                    unknown
                ))
            }
        }
    }

    fn call_closure(
        &mut self,
        closure: &Rc<Closure>,
        num_args: u8,
    ) -> Result<(), VirtualMachineError> {
        if num_args as usize != closure.func.num_parameters {
            return Err(format!(
                "wrong number of arguments: want={}, got={}",
                closure.func.num_parameters, num_args
            ));
        }

        let frame = Frame::new(closure.clone(), self.sp as isize - num_args as isize);
        let new_sp = (frame.base_pointer + closure.func.num_locals as isize) as usize;
        self.push_frame(frame);
        self.sp = new_sp;

        Ok(())
    }

    fn call_builtin(
        &mut self,
        builtin: &BuiltInFunction,
        num_args: u8,
    ) -> Result<(), VirtualMachineError> {
        let args = &self.stack[(self.sp - num_args as usize)..self.sp];
        let result = builtin(args.iter().cloned().collect());

        self.sp = self.sp - num_args as usize - 1;

        match &result {
            Ok(result) => self.push(result),
            Err(err) => Err(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::{
        ast::Program,
        code::pretty_print_instructions,
        compiler::Compiler,
        lexer::Lexer,
        object::{Closure, CompiledFn},
        parser::Parser,
        symbol_table::SymbolTable,
    };

    use super::*;

    enum ArrayOutput {
        Int(Vec<i64>),
    }

    enum ExpectedOutput {
        Int(i64),
        Boolean(bool),
        String(String),
        Array(ArrayOutput),
        Hash(HashMap<Rc<Object>, Rc<Object>>),
        Err(String),
        Null,
    }

    struct VmTestCase<'a> {
        input: &'a str,
        expected: ExpectedOutput,
    }

    #[test]
    fn test_integer_arithmetic() {
        let tests = [
            VmTestCase {
                input: "1",
                expected: ExpectedOutput::Int(1),
            },
            VmTestCase {
                input: "2",
                expected: ExpectedOutput::Int(2),
            },
            VmTestCase {
                input: "1 + 2",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "1 - 2",
                expected: ExpectedOutput::Int(-1),
            },
            VmTestCase {
                input: "1 * 2",
                expected: ExpectedOutput::Int(2),
            },
            VmTestCase {
                input: "4 / 2",
                expected: ExpectedOutput::Int(2),
            },
            VmTestCase {
                input: "50 / 2 * 2 + 10 - 5",
                expected: ExpectedOutput::Int(55),
            },
            VmTestCase {
                input: "5 + 5 + 5 + 5 - 10",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "2 * 2 * 2 * 2 * 2",
                expected: ExpectedOutput::Int(32),
            },
            VmTestCase {
                input: "5 * 2 + 10",
                expected: ExpectedOutput::Int(20),
            },
            VmTestCase {
                input: "5 + 2 * 10",
                expected: ExpectedOutput::Int(25),
            },
            VmTestCase {
                input: "5 * (2 + 10)",
                expected: ExpectedOutput::Int(60),
            },
            VmTestCase {
                input: "1 < 2",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "1 > 2",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "1 < 1",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "1 > 1",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "1 == 1",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "1 != 1",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "1 == 2",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "1 != 2",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "true == true",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "false == false",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "true == false",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "true != false",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "false != true",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "(1 < 2) == true",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "(1 < 2) == false",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "(1 > 2) == true",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "(1 > 2) == false",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "-5",
                expected: ExpectedOutput::Int(-5),
            },
            VmTestCase {
                input: "-10",
                expected: ExpectedOutput::Int(-10),
            },
            VmTestCase {
                input: "-50 + 100 + -50",
                expected: ExpectedOutput::Int(0),
            },
            VmTestCase {
                input: "(5 + 10 * 2 + 15 / 3) * 2 + -10",
                expected: ExpectedOutput::Int(50),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_boolean_expression() {
        let tests = [
            VmTestCase {
                input: "true",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "false",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "!true",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "!false",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "!5",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "!!true",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "!!false",
                expected: ExpectedOutput::Boolean(false),
            },
            VmTestCase {
                input: "!!5",
                expected: ExpectedOutput::Boolean(true),
            },
            VmTestCase {
                input: "!(if (false) { 5; })",
                expected: ExpectedOutput::Boolean(true),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_conditionals() {
        let tests = [
            VmTestCase {
                input: "if (true) { 10 }",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "if (true) { 10 } else { 20 }",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "if (false) { 10 } else { 20 }",
                expected: ExpectedOutput::Int(20),
            },
            VmTestCase {
                input: "if (1) { 10 }",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "if (1 < 2) { 10 }",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "if (1 < 2) { 10 } else { 20 }",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "if (1 > 2) { 10 } else { 20 }",
                expected: ExpectedOutput::Int(20),
            },
            VmTestCase {
                input: "if (1 > 2) { 10 }",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "if (false) { 10 }",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "if ((if (false) { 10 })) { 10 } else { 20 }",
                expected: ExpectedOutput::Int(20),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_global_let_statements() {
        let tests = [
            VmTestCase {
                input: "let one = 1; one",
                expected: ExpectedOutput::Int(1),
            },
            VmTestCase {
                input: "let one = 1; let two = 2; one + two",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "let one = 1; let two = one + one; one + two",
                expected: ExpectedOutput::Int(3),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_string_expression() {
        let tests = [
            VmTestCase {
                input: r#""monkey""#,
                expected: ExpectedOutput::String("monkey".to_string()),
            },
            VmTestCase {
                input: r#""mon" + "key""#,
                expected: ExpectedOutput::String("monkey".to_string()),
            },
            VmTestCase {
                input: r#""mon" + "key" + "banana""#,
                expected: ExpectedOutput::String("monkeybanana".to_string()),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_array_literals() {
        let tests = [
            VmTestCase {
                input: "[]",
                expected: ExpectedOutput::Array(ArrayOutput::Int(vec![])),
            },
            VmTestCase {
                input: "[1, 2, 3]",
                expected: ExpectedOutput::Array(ArrayOutput::Int(vec![1, 2, 3])),
            },
            VmTestCase {
                input: "[1 + 2, 3 * 4, 5 + 6]",
                expected: ExpectedOutput::Array(ArrayOutput::Int(vec![3, 12, 11])),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_hash_literals() {
        let tests = [
            VmTestCase {
                input: "{}",
                expected: ExpectedOutput::Hash(HashMap::new()),
            },
            VmTestCase {
                input: "{1: 2, 2: 3}",
                expected: ExpectedOutput::Hash(HashMap::from([
                    (Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))),
                    (Rc::new(Object::Integer(2)), Rc::new(Object::Integer(3))),
                ])),
            },
            VmTestCase {
                input: "{1 + 1: 2 * 2, 3 + 3: 4 * 4}",
                expected: ExpectedOutput::Hash(HashMap::from([
                    (Rc::new(Object::Integer(2)), Rc::new(Object::Integer(4))),
                    (Rc::new(Object::Integer(6)), Rc::new(Object::Integer(16))),
                ])),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_index_expression() {
        let tests = [
            VmTestCase {
                input: "[1, 2, 3][1]",
                expected: ExpectedOutput::Int(2),
            },
            VmTestCase {
                input: "[1, 2, 3][0 + 2]",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "[[1, 1, 1]][0][0]",
                expected: ExpectedOutput::Int(1),
            },
            VmTestCase {
                input: "[][0]",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "[1, 2, 3][99]",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "[1][-1]",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "{1: 1, 2: 2}[1]",
                expected: ExpectedOutput::Int(1),
            },
            VmTestCase {
                input: "{1: 1, 2: 2}[2]",
                expected: ExpectedOutput::Int(2),
            },
            VmTestCase {
                input: "{1: 1}[0]",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "{}[0]",
                expected: ExpectedOutput::Null,
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_calling_functions_without_arguments() {
        let tests = [VmTestCase {
            input: "let fivePlusTen = fn() { 5 + 10 }; fivePlusTen();",
            expected: ExpectedOutput::Int(15),
        }];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_calling_functions_with_bindings() {
        let tests = [
            VmTestCase {
                input: "let one = fn() { let one = 1; one }; one()",
                expected: ExpectedOutput::Int(1),
            },
            VmTestCase {
                input:
                    "let oneAndTwo = fn() { let one = 1; let two = 2; one + two; }; oneAndTwo();",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "
                    let oneAndTwo = fn() { let one = 1; let two = 2; one + two; };
                    let threeAndFour = fn() { let three = 3; let four = 4; three + four; };
                    oneAndTwo() + threeAndFour();
                ",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "
                    let firstFoobar = fn() { let foobar = 50; foobar; };
                    let secondFoobar = fn() { let foobar = 100; foobar; };
                    firstFoobar() + secondFoobar();
                ",
                expected: ExpectedOutput::Int(150),
            },
            VmTestCase {
                input: "
                    let globalSeed = 50;
                    let minusOne = fn() { let num = 1; globalSeed - num; }
                    let minusTwo = fn() { let num = 2; globalSeed - num; }
                    minusOne() + minusTwo();
                ",
                expected: ExpectedOutput::Int(97),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_functions_with_return_statement() {
        let tests = [
            VmTestCase {
                input: "let earlyExit = fn() { return 99; 100; }; earlyExit();",
                expected: ExpectedOutput::Int(99),
            },
            VmTestCase {
                input: "let earlyExit = fn() { return 99; return 100; }; earlyExit();",
                expected: ExpectedOutput::Int(99),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_functions_without_return_statement() {
        let tests = [
            VmTestCase {
                input: "let noReturn = fn() { }; noReturn();",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "
                    let noReturn = fn() { };
                    let noReturnTwo = fn() { noReturn(); };
                    noReturn();
                    noReturnTwo();
                ",
                expected: ExpectedOutput::Null,
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_first_class_functions() {
        let tests = [VmTestCase {
            input: "
                    let returnsOne = fn() { 1; };
                    let returnsOneReturner = fn() { returnsOne; };
                    returnsOneReturner()();
                ",
            expected: ExpectedOutput::Int(1),
        }];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_calling_functions_with_arguments_and_bindings() {
        let tests = [
            VmTestCase {
                input: "let identity = fn(a) { a; }; identity(4);",
                expected: ExpectedOutput::Int(4),
            },
            VmTestCase {
                input: "let sum = fn(a, b) { a + b }; sum(1, 2);",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "
                    let sum = fn(a, b) {
                        let c = a + b;
                        c;
                    };
                    
                    sum(1, 2);
                ",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "
                    let sum = fn(a, b) {
                        let c = a + b;
                        c;
                    };
                    
                    sum(1, 2) + sum(3, 4);
                ",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "
                    let sum = fn(a, b) {
                        let c = a + b;
                        c;
                    };
                    
                    let outer = fn () {
                        sum(1, 2) + sum(3, 4);
                    };
                    
                    outer();
                ",
                expected: ExpectedOutput::Int(10),
            },
            VmTestCase {
                input: "
                    let globalNum = 10;
                    
                    let sum = fn(a, b) {
                        let c = a + b;
                        c + globalNum;
                    };
                    
                    let outer = fn () {
                        sum(1, 2) + sum(3, 4) + globalNum;
                    };
                    
                    outer() + globalNum;
                ",
                expected: ExpectedOutput::Int(50),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_calling_functions_with_wrong_arguments() {
        let tests = [
            VmTestCase {
                input: "fn() { 1; }(1)",
                expected: ExpectedOutput::Err(
                    "wrong number of arguments: want=0, got=1".to_string(),
                ),
            },
            VmTestCase {
                input: "fn(a) { a; }();",
                expected: ExpectedOutput::Err(
                    "wrong number of arguments: want=1, got=0".to_string(),
                ),
            },
            VmTestCase {
                input: "fn(a, b) { a + b; }(1);",
                expected: ExpectedOutput::Err(
                    "wrong number of arguments: want=2, got=1".to_string(),
                ),
            },
        ];

        for test in tests {
            let program = parse(test.input);
            let symbol_table = Rc::new(RefCell::new(SymbolTable::new()));
            let mut constants = Vec::new();
            let mut compiler = Compiler::new(symbol_table, &mut constants);

            compiler.compile(program).expect("Compiler error");

            let bytecode = compiler.bytecode();
            let mut globals = Vec::new();
            let main_fn = Rc::new(CompiledFn {
                instructions: bytecode.instructions.to_vec(),
                num_locals: 0,
                num_parameters: 0,
            });
            let main_closure = Closure {
                func: main_fn,
                free: vec![],
            };
            let main_frame = Frame::new(Rc::new(main_closure), 0);
            let vm = VirtualMachine::new(main_frame, bytecode, &mut globals);
            let mut vm = vm.borrow_mut();

            match vm.run() {
                Ok(_) => {
                    panic!("expected VM error but resulted in none.");
                }
                Err(vm_err) => match test.expected {
                    ExpectedOutput::Err(expected_err) => assert_eq!(
                        vm_err, expected_err,
                        "wrong VM error. want={}, got={}",
                        expected_err, vm_err
                    ),
                    _ => panic!("Expected an err"),
                },
            }
        }
    }

    #[test]
    fn test_builtin_functions() {
        let tests = [
            VmTestCase {
                input: r#"len("")"#,
                expected: ExpectedOutput::Int(0),
            },
            VmTestCase {
                input: r#"len("four")"#,
                expected: ExpectedOutput::Int(4),
            },
            VmTestCase {
                input: r#"len("hello world")"#,
                expected: ExpectedOutput::Int(11),
            },
            VmTestCase {
                input: "len(1)",
                expected: ExpectedOutput::Err(
                    "argument to `len` not supported, got INTEGER".to_string(),
                ),
            },
            VmTestCase {
                input: r#"len("one", "two")"#,
                expected: ExpectedOutput::Err(
                    "wrong number of arguments. got=2, want=1".to_string(),
                ),
            },
            VmTestCase {
                input: "len([1, 2, 3])",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "len([])",
                expected: ExpectedOutput::Int(0),
            },
            VmTestCase {
                input: r#"puts("hello", "world!")"#,
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "first([1, 2, 3])",
                expected: ExpectedOutput::Int(1),
            },
            VmTestCase {
                input: "first([])",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "first(1)",
                expected: ExpectedOutput::Err(
                    "argument to `first` must be ARRAY, got INTEGER".to_string(),
                ),
            },
            VmTestCase {
                input: "last([1, 2, 3])",
                expected: ExpectedOutput::Int(3),
            },
            VmTestCase {
                input: "last([])",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "last(1)",
                expected: ExpectedOutput::Err(
                    "argument to `last` must be ARRAY, got INTEGER".to_string(),
                ),
            },
            VmTestCase {
                input: "rest([1, 2, 3])",
                expected: ExpectedOutput::Array(ArrayOutput::Int(vec![2, 3])),
            },
            VmTestCase {
                input: "rest([])",
                expected: ExpectedOutput::Null,
            },
            VmTestCase {
                input: "push([], 1)",
                expected: ExpectedOutput::Array(ArrayOutput::Int(vec![1])),
            },
            VmTestCase {
                input: "push(1, 1)",
                expected: ExpectedOutput::Err(
                    "argument to `push` must be ARRAY, got INTEGER".to_string(),
                ),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_closures() {
        let tests = [
            VmTestCase {
                input: "
                    let newClosure = fn(a) { fn() { a; } };
                    let closure = newClosure(99);
                    closure();
                ",
                expected: ExpectedOutput::Int(99),
            },
            VmTestCase {
                input: "
                    let newAdder = fn(a, b) {
                        fn(c) { a + b + c };
                    };
                    let adder = newAdder(1, 2);
                    adder(8);
                ",
                expected: ExpectedOutput::Int(11),
            },
            VmTestCase {
                input: "
                    let newAdder = fn(a, b) {
                        let c = a + b;
                        fn(d) { c + d };
                    };
                    let adder = newAdder(1, 2);
                    adder(8);
                ",
                expected: ExpectedOutput::Int(11),
            },
            VmTestCase {
                input: "
                    let newAdderOuter = fn(a, b) {
                        let c = a + b;
                        fn(d) {
                            let e = d + c;
                            fn(f) { e + f; }
                        };
                    };
                    let newAdderInner = newAdderOuter(1, 2);
                    let adder = newAdderInner(3);
                    adder(8);
                ",
                expected: ExpectedOutput::Int(14),
            },
            VmTestCase {
                input: "
                    let a = 1;
                    let newAdderOuter = fn(b) {
                        fn(c) {
                            fn(d) { a + b + c + d };
                        };
                    };
                    let newAdderInner = newAdderOuter(2);
                    let adder = newAdderInner(3);
                    adder(8);
                ",
                expected: ExpectedOutput::Int(14),
            },
            VmTestCase {
                input: "
                    let newClosure = fn(a, b) {
                        let one = fn() { a; };
                        let two = fn() { b; };
                        fn() { one() + two(); };
                    };
                    let closure = newClosure(9, 90);
                    closure();
                ",
                expected: ExpectedOutput::Int(99),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_recursive_functions() {
        let tests = [
            VmTestCase {
                input: "
                    let countdown = fn(x) {
                        if (x == 0) {
                            return 0;
                        } else {
                            countdown(x - 1);
                        }
                    };
                    countdown(1);
                ",
                expected: ExpectedOutput::Int(0),
            },
            VmTestCase {
                input: "
                    let countdown = fn(x) {
                        if (x == 0) {
                            return 0;
                        } else {
                            countdown(x - 1);
                        }
                    };
                    let wrapper = fn() {
                        countdown(1);
                    };
                    wrapper();
                ",
                expected: ExpectedOutput::Int(0),
            },
            VmTestCase {
                input: "
                    let wrapper = fn() {
                        let countdown = fn(x) {
                            if (x == 0) {
                                return 0;
                            } else {
                                countdown(x - 1);
                            }
                        };
                        countdown(1);
                    };
                    wrapper();
                ",
                expected: ExpectedOutput::Int(0),
            },
        ];

        run_vm_tests(&tests);
    }

    #[test]
    fn test_recursive_fibonacci() {
        let tests = [
            VmTestCase {
                input: "
                    let fibonacci = fn(x) {
                        if (x == 0) {
                            return 0;
                        } else {
                            if (x == 1) {
                                return 1;
                            } else {
                                fibonacci(x - 1) + fibonacci(x - 2);
                            }
                        }
                    };
                    fibonacci(15);
                ",
                expected: ExpectedOutput::Int(610),
            },
        ];

        run_vm_tests(&tests);
    }

    fn run_vm_tests(tests: &[VmTestCase]) {
        for test in tests {
            let program = parse(test.input);
            let symbol_table = Rc::new(RefCell::new(SymbolTable::new()));
            let mut constants = Vec::new();
            let mut compiler = Compiler::new(symbol_table, &mut constants);

            compiler.compile(program).expect("Compiler error");

            let bytecode = compiler.bytecode();

            for (i, constant) in bytecode.constants.iter().enumerate() {
                print!("CONSTANT {} {:p} ({}):\n", i, constant, constant);

                match constant.as_ref() {
                    Object::Integer(int) => print!(" Value: {}\n", int),
                    Object::CompiledFn(compiled_fn) => print!(
                        " Instructions:\n{}",
                        pretty_print_instructions(&compiled_fn.instructions)
                    ),
                    _ => (),
                };

                println!("\n");
            }

            let mut globals = Vec::new();
            let main_fn = Rc::new(CompiledFn {
                instructions: bytecode.instructions.to_vec(),
                num_locals: 0,
                num_parameters: 0,
            });
            let main_closure = Closure {
                func: main_fn,
                free: vec![],
            };
            let main_frame = Frame::new(Rc::new(main_closure), 0);
            let vm = VirtualMachine::new(main_frame, bytecode, &mut globals);
            let mut vm = vm.borrow_mut();

            match vm.run() {
                Ok(_) => {
                    let stack_elem = vm.last_popped_stack_elem();
                    test_expected_object(&test.expected, stack_elem);
                }
                Err(err) => {
                    test_error(&test.expected, &err);
                }
            }
        }
    }

    fn test_expected_object(expected: &ExpectedOutput, actual: Rc<Object>) {
        match expected {
            ExpectedOutput::Int(i) => test_integer_object(*i, &actual),
            ExpectedOutput::Boolean(bool) => test_boolean_object(*bool, &actual),
            ExpectedOutput::String(string) => test_string_object(string, &actual),
            ExpectedOutput::Array(array) => test_array_object(array, &actual),
            ExpectedOutput::Hash(hash) => test_hash_object(hash, &actual),
            ExpectedOutput::Null => test_null_object(&actual),
            _ => panic!("Unknown object"),
        }
    }

    fn test_string_object(expected: &str, actual: &Object) {
        match actual {
            Object::String(string) => assert_eq!(expected, string),
            unknown => panic!("Object is not an String. Got {}", unknown),
        }
    }

    fn test_integer_object(expected: i64, actual: &Object) {
        match actual {
            Object::Integer(int) => assert_eq!(expected, *int),
            unknown => panic!("Object is not an Integer. Got {}", unknown),
        }
    }

    fn test_boolean_object(expected: bool, actual: &Object) {
        match actual {
            Object::Boolean(bool) => assert_eq!(expected, *bool),
            unknown => panic!("Object is not a Boolean. Got {}", unknown),
        }
    }

    fn test_array_object(expected: &ArrayOutput, actual: &Object) {
        match actual {
            Object::Array(obj_array) => match expected {
                ArrayOutput::Int(exp_array) => {
                    assert_eq!(obj_array.len(), exp_array.len());

                    for (i, actual_elem) in obj_array.iter().enumerate() {
                        test_integer_object(exp_array[i], actual_elem);
                    }
                }
            },
            unknown => panic!("Object is not Array. Got {}", unknown),
        }
    }

    fn test_hash_object(expected: &HashMap<Rc<Object>, Rc<Object>>, actual: &Object) {
        match actual {
            Object::Hash(hash) => {
                assert_eq!(hash.len(), expected.len());

                for (expected_key, expected_value) in expected {
                    match hash.get(expected_key) {
                        Some(actual_value) => match expected_value.as_ref() {
                            Object::Integer(int) => test_integer_object(*int, actual_value),
                            unknown => panic!("value is not an integer. Got {}", unknown),
                        },
                        None => panic!("no pair for given key in Pairs"),
                    }
                }
            }
            unknown => panic!("Object is not Hash. Got {}", unknown),
        }
    }

    fn test_null_object(actual: &Object) {
        match actual {
            Object::Null => assert!(true),
            unknown => panic!("Object is not Null. Got {}", unknown),
        }
    }

    fn test_error(expected: &ExpectedOutput, actual: &str) {
        match expected {
            ExpectedOutput::Err(err) => assert_eq!(err, actual),
            _ => panic!("Expected output is not an error"),
        }
    }

    fn parse(input: &str) -> Program {
        let mut l = Lexer::new(input.to_string());
        let mut p = Parser::new(&mut l);

        p.parse_program()
    }
}
