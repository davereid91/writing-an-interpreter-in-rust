use crate::ast::{BlockStatement, Expression, Program, Statement};
use crate::code::{make, Instructions, Opcode};
use crate::object::builtins::BUILTINS;
use crate::object::{CompiledFn, Object};
use crate::symbol_table::{Scope, Symbol, SymbolTable};
use std::cell::RefCell;
use std::rc::Rc;

pub type CompilerError = String;

pub struct CompilationScope {
    instructions: Instructions,
    last_instruction: Option<EmittedInstruction>,
    previous_instruction: Option<EmittedInstruction>,
}

pub struct Compiler<'a> {
    constants: &'a mut Vec<Rc<Object>>,
    symbol_table: Rc<RefCell<SymbolTable>>,
    scopes: Vec<CompilationScope>,
    scope_index: isize,
}

pub struct Bytecode<'a> {
    pub instructions: &'a Instructions,
    pub constants: &'a [Rc<Object>],
}

pub struct EmittedInstruction {
    pub opcode: Opcode,
    pub position: usize,
}

impl CompilationScope {
    fn new() -> Self {
        Self {
            instructions: vec![],
            last_instruction: None,
            previous_instruction: None,
        }
    }
}

impl<'a> Compiler<'a> {
    pub fn new(s: Rc<RefCell<SymbolTable>>, constants: &'a mut Vec<Rc<Object>>) -> Self {
        let main_scope = CompilationScope::new();

        for (index, (name, builtin)) in BUILTINS.iter().enumerate() {
            s.borrow_mut().define_builtin(index, name.to_string());
        }

        Self {
            constants,
            symbol_table: s,
            scopes: vec![main_scope],
            scope_index: 0,
        }
    }

    pub fn compile(&mut self, program: Program) -> Result<(), CompilerError> {
        self.eval_statements(program.statements)
    }

    pub fn bytecode(&self) -> Bytecode {
        Bytecode {
            instructions: self.current_instructions(),
            constants: &self.constants,
        }
    }

    pub fn current_instructions(&self) -> &Instructions {
        &self.scopes[self.scope_index as usize].instructions
    }

    pub fn current_instructions_mut(&mut self) -> &mut Instructions {
        &mut self.scopes[self.scope_index as usize].instructions
    }

    fn enter_scope(&mut self) {
        let scope = CompilationScope::new();

        self.scopes.push(scope);
        self.scope_index += 1;

        self.symbol_table = Rc::new(RefCell::new(SymbolTable::new_enclosed(
            self.symbol_table.clone(),
        )));
    }

    fn leave_scope(&mut self) -> Instructions {
        let scope = self
            .scopes
            .pop()
            .expect("scopes vec is empty, so we have nothing to pop");

        self.scope_index -= 1;

        let symbol_table = Rc::clone(&self.symbol_table);

        if let Some(outer_symbol_table) = symbol_table.borrow().outer.as_ref() {
            self.symbol_table = Rc::clone(&outer_symbol_table);
        }

        scope.instructions
    }

    fn eval_statements(&mut self, statements: Vec<Statement>) -> Result<(), CompilerError> {
        for statement in statements {
            self.eval_statement(&statement)?;
        }

        Ok(())
    }

    fn eval_statement(&mut self, statement: &Statement) -> Result<(), CompilerError> {
        match statement {
            Statement::Let(let_statement) => {
                let (symbol_scope, symbol_index) = {
                    let mut symbol_table = self.symbol_table.borrow_mut();
                    let symbol = symbol_table.define(&let_statement.name.value);

                    (symbol.scope, symbol.index)
                };
                self.eval_expression(&let_statement.value)?;

                if symbol_scope == Scope::Global {
                    self.emit(Opcode::OpSetGlobal, &[symbol_index]);
                } else {
                    self.emit(Opcode::OpSetLocal, &[symbol_index]);
                }

                Ok(())
            }
            Statement::Return(return_statement) => {
                self.eval_expression(&return_statement.return_value)?;
                self.emit(Opcode::OpReturnValue, &[]);

                Ok(())
            }
            Statement::Expression(expression_statement) => {
                self.eval_expression(&expression_statement.expression)?;
                self.emit(Opcode::OpPop, &[]);
                Ok(())
            }
            Statement::Block(block_statement) => {
                for statement in block_statement.statements.iter() {
                    self.eval_statement(&statement)?;
                }

                Ok(())
            }
        }
    }

    fn eval_block_statement(
        &mut self,
        block_statement: &BlockStatement,
    ) -> Result<(), CompilerError> {
        for statement in block_statement.statements.iter() {
            self.eval_statement(statement)?;
        }

        Ok(())
    }

    fn eval_expression(&mut self, expression: &Expression) -> Result<(), CompilerError> {
        match expression {
            Expression::Identifier(identifier) => {
                let resolved_symbol = self.symbol_table.borrow_mut().resolve(&identifier.value);

                if let Some(resolved_symbol) = resolved_symbol {
                    self.load_symbol(resolved_symbol);

                    return Ok(());
                }

                Err(format!("undefined variable {}", identifier.value))
            }
            Expression::IntegerLiteral(integer_literal) => {
                let int = Rc::new(Object::Integer(integer_literal.value));
                let constant = self.add_constant(int);
                self.emit(Opcode::OpConstant, &[constant]);

                Ok(())
            }
            Expression::Prefix(prefix_expression) => {
                self.eval_expression(&prefix_expression.right)?;

                match prefix_expression.operator.as_ref() {
                    "!" => {
                        self.emit(Opcode::OpBang, &[]);
                    }
                    "-" => {
                        self.emit(Opcode::OpMinus, &[]);
                    }
                    unknown => return Err(format!("unknown operator {}", unknown)),
                }

                Ok(())
            }
            Expression::Infix(infix_expression) => {
                if infix_expression.operator == "<" {
                    self.eval_expression(&infix_expression.right)?;
                    self.eval_expression(&infix_expression.left)?;
                    self.emit(Opcode::OpGreaterThan, &[]);

                    return Ok(());
                }

                self.eval_expression(&infix_expression.left)?;
                self.eval_expression(&infix_expression.right)?;

                match infix_expression.operator.as_ref() {
                    "+" => {
                        self.emit(Opcode::OpAdd, &[]);
                    }
                    "-" => {
                        self.emit(Opcode::OpSub, &[]);
                    }
                    "*" => {
                        self.emit(Opcode::OpMul, &[]);
                    }
                    "/" => {
                        self.emit(Opcode::OpDiv, &[]);
                    }
                    ">" => {
                        self.emit(Opcode::OpGreaterThan, &[]);
                    }
                    "==" => {
                        self.emit(Opcode::OpEqual, &[]);
                    }
                    "!=" => {
                        self.emit(Opcode::OpNotEqual, &[]);
                    }
                    unknown => return Err(format!("unknown operator {}", unknown)),
                }

                Ok(())
            }
            Expression::Boolean(boolean_expression) => {
                if boolean_expression.value {
                    self.emit(Opcode::OpTrue, &[]);
                } else {
                    self.emit(Opcode::OpFalse, &[]);
                }

                Ok(())
            }
            Expression::If(if_expression) => {
                self.eval_expression(&if_expression.condition)?;
                // Emit an `Opcode::OpJumpNotTruthy` with a bogus value
                let jump_not_truthy_pos = self.emit(Opcode::OpJumpNotTruthy, &[9999]);
                self.eval_block_statement(&if_expression.consequence)?;

                if self.last_instruction_is(Opcode::OpPop) {
                    self.remove_last_pop();
                }

                let jump_pos = self.emit(Opcode::OpJump, &[9999]);

                let after_consequence_pos = self.current_instructions().len();
                self.change_operand(jump_not_truthy_pos, after_consequence_pos);

                if let Some(alternative) = &if_expression.alternative {
                    self.eval_block_statement(alternative)?;

                    if self.last_instruction_is(Opcode::OpPop) {
                        self.remove_last_pop();
                    }
                } else {
                    self.emit(Opcode::OpNull, &[]);
                }

                let after_alternative_pos = self.current_instructions().len();
                self.change_operand(jump_pos, after_alternative_pos);

                Ok(())
            }
            Expression::FnLiteral(fn_literal) => {
                self.enter_scope();

                if !fn_literal.name.is_empty() {
                    self.symbol_table
                        .borrow_mut()
                        .define_function_name(&fn_literal.name);
                }

                for param in &fn_literal.parameters {
                    self.symbol_table.borrow_mut().define(&param.value);
                }

                self.eval_block_statement(&fn_literal.body)?;

                if self.last_instruction_is(Opcode::OpPop) {
                    self.replace_last_pop_with_return();
                }

                if !self.last_instruction_is(Opcode::OpReturnValue) {
                    self.emit(Opcode::OpReturn, &[]);
                }

                // TODO: Can we refactor this so that we don't have to clone all the contents
                let free_symbols = self.symbol_table.borrow().free_symbols.clone();
                let num_locals = self.symbol_table.borrow().num_definitions;

                let num_parameters = fn_literal.parameters.len();
                let instructions = self.leave_scope();

                for s in &free_symbols {
                    self.load_symbol(s.clone());
                }

                let compiled_fn = Rc::new(Object::CompiledFn(
                    CompiledFn {
                        instructions,
                        num_locals,
                        num_parameters,
                    }
                    .into(),
                ));
                let fn_index = self.add_constant(compiled_fn);

                self.emit(Opcode::OpClosure, &[fn_index, free_symbols.len()]);

                Ok(())
            }
            Expression::Call(call_expression) => {
                self.eval_expression(&call_expression.function)?;

                for arg in &call_expression.arguments {
                    self.eval_expression(&arg)?;
                }

                self.emit(Opcode::OpCall, &[call_expression.arguments.len()]);

                Ok(())
            }
            Expression::String(string_expression) => {
                let obj = Rc::new(Object::String(string_expression.value.clone()));
                let constant = self.add_constant(obj);

                self.emit(Opcode::OpConstant, &[constant]);

                Ok(())
            }
            Expression::ArrayLiteral(array_literal) => {
                for el in &array_literal.elements {
                    self.eval_expression(el)?;
                }

                self.emit(Opcode::OpArray, &[array_literal.elements.len()]);

                Ok(())
            }
            Expression::HashLiteral(hash_literal) => {
                for (key, val) in &hash_literal.pairs {
                    self.eval_expression(key)?;
                    self.eval_expression(val)?;
                }

                self.emit(Opcode::OpHash, &[hash_literal.pairs.len() * 2]);

                Ok(())
            }
            Expression::IndexExpression(index_expression) => {
                self.eval_expression(&index_expression.left)?;
                self.eval_expression(&index_expression.index)?;

                self.emit(Opcode::OpIndex, &[]);

                Ok(())
            }
        }
    }

    fn add_constant(&mut self, obj: Rc<Object>) -> usize {
        self.constants.push(obj);

        self.constants.len() - 1
    }

    fn emit(&mut self, op: Opcode, operands: &[usize]) -> usize {
        let ins = make(op, operands);
        let pos = self.add_instruction(&ins);

        self.set_last_instruction(op, pos);

        pos
    }

    fn add_instruction(&mut self, instruction: &[u8]) -> usize {
        let pos_new_instruction = self.current_instructions().len();

        self.current_instructions_mut()
            .extend_from_slice(instruction);

        pos_new_instruction
    }

    fn set_last_instruction(&mut self, op: Opcode, pos: usize) {
        let previous = self.scopes[self.scope_index as usize]
            .last_instruction
            .take();
        let last = EmittedInstruction {
            opcode: op,
            position: pos,
        };

        self.scopes[self.scope_index as usize].previous_instruction = previous;
        self.scopes[self.scope_index as usize].last_instruction = Some(last);
    }

    fn last_instruction_is(&self, op: Opcode) -> bool {
        if self.current_instructions().is_empty() {
            return false;
        }

        match &self.scopes[self.scope_index as usize].last_instruction {
            Some(ins) => ins.opcode == op,
            None => false,
        }
    }

    fn remove_last_pop(&mut self) {
        let scope = &mut self.scopes[self.scope_index as usize];

        if let Some(ref ins) = scope.last_instruction {
            scope.instructions.truncate(ins.position);
            scope.last_instruction = scope.previous_instruction.take();
        }
    }

    fn replace_instruction(&mut self, pos: usize, new_instruction: &[u8]) {
        let instructions = self.current_instructions_mut();

        for (i, _) in new_instruction.iter().enumerate() {
            instructions[pos + i] = new_instruction[i];
        }
    }

    fn replace_last_pop_with_return(&mut self) {
        if let Some(ins) = &self.scopes[self.scope_index as usize].last_instruction {
            let last_pos = ins.position;
            self.replace_instruction(last_pos, &make(Opcode::OpReturnValue, &[]));
        }

        if let Some(ins) = &mut self.scopes[self.scope_index as usize].last_instruction {
            ins.opcode = Opcode::OpReturnValue;
        }
    }

    fn change_operand(&mut self, op_pos: usize, operand: usize) {
        let op: Opcode = self.current_instructions()[op_pos].try_into().unwrap();
        let new_instruction = make(op, &[operand]);

        self.replace_instruction(op_pos, &new_instruction);
    }

    fn load_symbol(&mut self, s: Rc<Symbol>) {
        match s.scope {
            Scope::Global => self.emit(Opcode::OpGetGlobal, &[s.index]),
            Scope::Local => self.emit(Opcode::OpGetLocal, &[s.index]),
            Scope::BuiltIn => self.emit(Opcode::OpGetBuiltIn, &[s.index]),
            Scope::Free => self.emit(Opcode::OpGetFree, &[s.index]),
            Scope::Function => self.emit(Opcode::OpCurrentClosure, &[]),
        };
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ast::Program,
        code::{make, pretty_print_instructions, Opcode},
        lexer::Lexer,
        object::CompiledFn,
        parser::Parser,
    };

    use super::*;

    struct CompilerTestCase<'a> {
        input: &'a str,
        expected_constants: Vec<Rc<Object>>,
        expected_instructions: Instructions,
    }

    #[test]
    fn test_integer_arithmetic() {
        let tests = [
            CompilerTestCase {
                input: "1 + 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpAdd, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "1; 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpPop, &[]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "1 - 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpSub, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "1 * 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpMul, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "2 / 1",
                expected_constants: vec![Rc::new(Object::Integer(2)), Rc::new(Object::Integer(1))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpDiv, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "-1",
                expected_constants: vec![Rc::new(Object::Integer(1))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpMinus, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests)
    }

    #[test]
    fn test_boolean_expression() {
        let tests = [
            CompilerTestCase {
                input: "true",
                expected_constants: vec![],
                expected_instructions: [make(Opcode::OpTrue, &[]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "false",
                expected_constants: vec![],
                expected_instructions: [make(Opcode::OpFalse, &[]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "false",
                expected_constants: vec![],
                expected_instructions: [make(Opcode::OpFalse, &[]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "1 > 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpGreaterThan, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "1 < 2",
                expected_constants: vec![Rc::new(Object::Integer(2)), Rc::new(Object::Integer(1))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpGreaterThan, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "1 == 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpEqual, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "1 != 2",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpNotEqual, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "true == false",
                expected_constants: vec![],
                expected_instructions: [
                    make(Opcode::OpTrue, &[]),
                    make(Opcode::OpFalse, &[]),
                    make(Opcode::OpEqual, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "true != false",
                expected_constants: vec![],
                expected_instructions: [
                    make(Opcode::OpTrue, &[]),
                    make(Opcode::OpFalse, &[]),
                    make(Opcode::OpNotEqual, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "!true",
                expected_constants: vec![],
                expected_instructions: [
                    make(Opcode::OpTrue, &[]),
                    make(Opcode::OpBang, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests)
    }

    #[test]
    fn test_conditionals() {
        let tests = [
            CompilerTestCase {
                input: "if (true) { 10 }; 3333;",
                expected_constants: vec![
                    Rc::new(Object::Integer(10)),
                    Rc::new(Object::Integer(3333)),
                ],
                expected_instructions: [
                    make(Opcode::OpTrue, &[]),
                    make(Opcode::OpJumpNotTruthy, &[10]),
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpJump, &[11]),
                    make(Opcode::OpNull, &[]),
                    make(Opcode::OpPop, &[]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "if (true) { 10 } else { 20 }; 3333;",
                expected_constants: vec![
                    Rc::new(Object::Integer(10)),
                    Rc::new(Object::Integer(20)),
                    Rc::new(Object::Integer(3333)),
                ],
                expected_instructions: [
                    // 0000
                    make(Opcode::OpTrue, &[]),
                    // 0001
                    make(Opcode::OpJumpNotTruthy, &[10]),
                    // 0004
                    make(Opcode::OpConstant, &[0]),
                    // 0007
                    make(Opcode::OpJump, &[13]),
                    // 0010
                    make(Opcode::OpConstant, &[1]),
                    // 0013
                    make(Opcode::OpPop, &[]),
                    // 0014
                    make(Opcode::OpConstant, &[2]),
                    // 0017
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_global_let_statement() {
        let tests = [
            CompilerTestCase {
                input: "let one = 1; let two = 2;",
                expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpSetGlobal, &[1]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "let one = 1; one;",
                expected_constants: vec![Rc::new(Object::Integer(1))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "let one = 1; let two = one; two;",
                expected_constants: vec![Rc::new(Object::Integer(1))],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpSetGlobal, &[1]),
                    make(Opcode::OpGetGlobal, &[1]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_string_expressions() {
        let tests = [
            CompilerTestCase {
                input: r#""monkey""#,
                expected_constants: vec![Rc::new(Object::String("monkey".to_string()))],
                expected_instructions: [make(Opcode::OpConstant, &[0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: r#""mon" + "key""#,
                expected_constants: vec![
                    Rc::new(Object::String("mon".to_string())),
                    Rc::new(Object::String("key".to_string())),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpAdd, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_array_literals() {
        let tests = [
            CompilerTestCase {
                input: "[]",
                expected_constants: vec![],
                expected_instructions: [make(Opcode::OpArray, &[0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "[1, 2, 3]",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(3)),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpArray, &[3]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "[1 + 2, 3 - 4, 5 * 6]]",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(3)),
                    Rc::new(Object::Integer(4)),
                    Rc::new(Object::Integer(5)),
                    Rc::new(Object::Integer(6)),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpAdd, &[]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpConstant, &[3]),
                    make(Opcode::OpSub, &[]),
                    make(Opcode::OpConstant, &[4]),
                    make(Opcode::OpConstant, &[5]),
                    make(Opcode::OpMul, &[]),
                    make(Opcode::OpArray, &[3]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_hash_literals() {
        let tests = [
            CompilerTestCase {
                input: "{}",
                expected_constants: vec![],
                expected_instructions: [make(Opcode::OpHash, &[0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "{1: 2, 3: 4, 5: 6}",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(3)),
                    Rc::new(Object::Integer(4)),
                    Rc::new(Object::Integer(5)),
                    Rc::new(Object::Integer(6)),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpConstant, &[3]),
                    make(Opcode::OpConstant, &[4]),
                    make(Opcode::OpConstant, &[5]),
                    make(Opcode::OpHash, &[6]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "{1: 2 + 3, 4: 5 * 6}",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(3)),
                    Rc::new(Object::Integer(4)),
                    Rc::new(Object::Integer(5)),
                    Rc::new(Object::Integer(6)),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpAdd, &[]),
                    make(Opcode::OpConstant, &[3]),
                    make(Opcode::OpConstant, &[4]),
                    make(Opcode::OpConstant, &[5]),
                    make(Opcode::OpMul, &[]),
                    make(Opcode::OpHash, &[4]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_index_expression() {
        let tests = [
            CompilerTestCase {
                input: "[1, 2, 3][1 + 1]",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(3)),
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(1)),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpArray, &[3]),
                    make(Opcode::OpConstant, &[3]),
                    make(Opcode::OpConstant, &[4]),
                    make(Opcode::OpAdd, &[]),
                    make(Opcode::OpIndex, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "{1: 2}[2 - 1]",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(1)),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpHash, &[2]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpConstant, &[3]),
                    make(Opcode::OpSub, &[]),
                    make(Opcode::OpIndex, &[]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_functions() {
        let tests = [
            CompilerTestCase {
                input: "fn() { return 5 + 10 }",
                expected_constants: vec![
                    Rc::new(Object::Integer(5)),
                    Rc::new(Object::Integer(10)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpConstant, &[1]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[2, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "fn() { 5 + 10 }",
                expected_constants: vec![
                    Rc::new(Object::Integer(5)),
                    Rc::new(Object::Integer(10)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpConstant, &[1]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[2, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "fn() { 1; 2 }",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpPop, &[]),
                                make(Opcode::OpConstant, &[1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[2, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_function_calls() {
        let tests = [
            CompilerTestCase {
                input: "fn() { 24 }()",
                expected_constants: vec![
                    Rc::new(Object::Integer(24)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [
                    make(Opcode::OpClosure, &[1, 0]),
                    make(Opcode::OpCall, &[0]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "let noArg = fn() { 24 }; noArg()",
                expected_constants: vec![
                    Rc::new(Object::Integer(24)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [
                    make(Opcode::OpClosure, &[1, 0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpCall, &[0]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "let oneArg = fn(a) { a }; oneArg(1);",
                expected_constants: vec![
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::Integer(1)),
                ],
                expected_instructions: [
                    make(Opcode::OpClosure, &[0, 0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpCall, &[1]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "let manyArg = fn(a, b, c) { a; b; c }; manyArg(1, 2, 3);",
                expected_constants: vec![
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpPop, &[]),
                                make(Opcode::OpGetLocal, &[1]),
                                make(Opcode::OpPop, &[]),
                                make(Opcode::OpGetLocal, &[2]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::Integer(2)),
                    Rc::new(Object::Integer(3)),
                ],
                expected_instructions: [
                    make(Opcode::OpClosure, &[0, 0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpConstant, &[1]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpConstant, &[3]),
                    make(Opcode::OpCall, &[3]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_functions_without_return_value() {
        let tests = [CompilerTestCase {
            input: "fn() { }",
            expected_constants: vec![Rc::new(Object::CompiledFn(
                CompiledFn {
                    instructions: [make(Opcode::OpReturn, &[])].concat(),
                    num_locals: 0,
                    num_parameters: 0,
                }
                .into(),
            ))],
            expected_instructions: [make(Opcode::OpClosure, &[0, 0]), make(Opcode::OpPop, &[])]
                .concat(),
        }];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_compiler_scopes() {
        let global_symbol_table = Rc::new(RefCell::new(SymbolTable::new()));
        let mut constants = Vec::new();
        let mut compiler = Compiler::new(global_symbol_table, &mut constants);

        assert_eq!(
            compiler.scope_index, 0,
            "Scope index wrong. Got {}, want {}",
            compiler.scope_index, 0
        );

        compiler.emit(Opcode::OpMul, &[]);
        compiler.enter_scope();

        assert_eq!(
            compiler.scope_index, 1,
            "Scope index wrong. Got {}, want {}",
            compiler.scope_index, 1
        );

        compiler.emit(Opcode::OpSub, &[]);

        let instructions = compiler.scopes[compiler.scope_index as usize]
            .instructions
            .len();
        assert_eq!(
            instructions, 1,
            "Instructions length wrong. Got {}, want {}",
            instructions, 1
        );

        let last = &compiler.scopes[compiler.scope_index as usize].last_instruction;

        match last {
            Some(last_ins) => assert_eq!(
                last_ins.opcode,
                Opcode::OpSub,
                "last_ins.opcode is wrong. Got {}, want {}",
                last_ins.opcode,
                Opcode::OpSub
            ),
            None => panic!("last_ins.opcode is none."),
        }

        compiler.leave_scope();

        assert_eq!(
            compiler.scope_index, 0,
            "Scope index wrong. Got {}, want {}",
            compiler.scope_index, 0
        );

        compiler.emit(Opcode::OpAdd, &[]);

        let instructions = compiler.scopes[compiler.scope_index as usize]
            .instructions
            .len();
        assert_eq!(
            instructions, 2,
            "Instructions length wrong. Got {}, want {}",
            instructions, 2
        );

        let last = &compiler.scopes[compiler.scope_index as usize].last_instruction;

        match last {
            Some(last_ins) => assert_eq!(
                last_ins.opcode,
                Opcode::OpAdd,
                "last_ins.opcode is wrong. Got {}, want {}",
                last_ins.opcode,
                Opcode::OpAdd
            ),
            None => panic!("last_ins.opcode is none."),
        }

        let previous = &compiler.scopes[compiler.scope_index as usize].previous_instruction;

        match previous {
            Some(previous_ins) => assert_eq!(
                previous_ins.opcode,
                Opcode::OpMul,
                "previous_ins.opcode is wrong. Got {}, want {}",
                previous_ins.opcode,
                Opcode::OpMul
            ),
            None => panic!("previous_ins.opcode is none."),
        }
    }

    #[test]
    fn test_let_statement_scopes() {
        let tests = [
            CompilerTestCase {
                input: "let num = 55; fn() { num }",
                expected_constants: vec![
                    Rc::new(Object::Integer(55)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetGlobal, &[0]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpClosure, &[1, 0]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "fn() { let num = 55; num }",
                expected_constants: vec![
                    Rc::new(Object::Integer(55)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpSetLocal, &[0]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[1, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "fn() { let a = 55; let b = 77; a + b }",
                expected_constants: vec![
                    Rc::new(Object::Integer(55)),
                    Rc::new(Object::Integer(77)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpSetLocal, &[0]),
                                make(Opcode::OpConstant, &[1]),
                                make(Opcode::OpSetLocal, &[1]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpGetLocal, &[1]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[2, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_builtins() {
        let tests = [
            CompilerTestCase {
                input: "len([]); push([], 1);",
                expected_constants: vec![Rc::new(Object::Integer(1))],
                expected_instructions: [
                    make(Opcode::OpGetBuiltIn, &[0]),
                    make(Opcode::OpArray, &[0]),
                    make(Opcode::OpCall, &[1]),
                    make(Opcode::OpPop, &[]),
                    make(Opcode::OpGetBuiltIn, &[5]),
                    make(Opcode::OpArray, &[0]),
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpCall, &[2]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "fn() { len([]) }",
                expected_constants: vec![Rc::new(Object::CompiledFn(
                    CompiledFn {
                        instructions: [
                            make(Opcode::OpGetBuiltIn, &[0]),
                            make(Opcode::OpArray, &[0]),
                            make(Opcode::OpCall, &[1]),
                            make(Opcode::OpReturnValue, &[1]),
                        ]
                        .concat(),
                        num_locals: 0,
                        num_parameters: 0,
                    }
                    .into(),
                ))],
                expected_instructions: [make(Opcode::OpClosure, &[0, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_closures() {
        let tests = [
            CompilerTestCase {
                input: "
                    fn(a) {
                        fn(b) {
                            a + b
                        }
                    }
                ",
                expected_constants: vec![
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetFree, &[0]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpClosure, &[0, 1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[1, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "
                    fn(a) {
                        fn(b) {
                            fn(c) {
                                a + b + c
                            }
                        }
                    }
                ",
                expected_constants: vec![
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetFree, &[0]),
                                make(Opcode::OpGetFree, &[1]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetFree, &[0]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpClosure, &[0, 2]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpClosure, &[1, 1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [make(Opcode::OpClosure, &[2, 0]), make(Opcode::OpPop, &[])]
                    .concat(),
            },
            CompilerTestCase {
                input: "
                    let global = 55;

                    fn() {
                        let a = 66;

                        fn() {
                            let b = 77;

                            fn() {
                                let c = 88;

                                global + a + b + c;
                            }
                        }
                    }
                ",
                expected_constants: vec![
                    Rc::new(Object::Integer(55)),
                    Rc::new(Object::Integer(66)),
                    Rc::new(Object::Integer(77)),
                    Rc::new(Object::Integer(88)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[3]),
                                make(Opcode::OpSetLocal, &[0]),
                                make(Opcode::OpGetGlobal, &[0]),
                                make(Opcode::OpGetFree, &[0]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpGetFree, &[1]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpAdd, &[]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[2]),
                                make(Opcode::OpSetLocal, &[0]),
                                make(Opcode::OpGetFree, &[0]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpClosure, &[4, 2]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpConstant, &[1]),
                                make(Opcode::OpSetLocal, &[0]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpClosure, &[5, 1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [
                    make(Opcode::OpConstant, &[0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpClosure, &[6, 0]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    #[test]
    fn test_recursive_functions() {
        let tests = [
            CompilerTestCase {
                input: "let countdown = fn(x) { countdown(x - 1); }; countdown(1);",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpCurrentClosure, &[]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpSub, &[]),
                                make(Opcode::OpCall, &[1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::Integer(1)),
                ],
                expected_instructions: [
                    make(Opcode::OpClosure, &[1, 0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpConstant, &[2]),
                    make(Opcode::OpCall, &[1]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
            CompilerTestCase {
                input: "
                    let wrapper = fn() {
                        let countdown = fn(x) { countdown(x - 1); };
                        countdown(1);
                    };
                    wrapper();
                ",
                expected_constants: vec![
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpCurrentClosure, &[]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpConstant, &[0]),
                                make(Opcode::OpSub, &[]),
                                make(Opcode::OpCall, &[1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                    Rc::new(Object::Integer(1)),
                    Rc::new(Object::CompiledFn(
                        CompiledFn {
                            instructions: [
                                make(Opcode::OpClosure, &[1, 0]),
                                make(Opcode::OpSetLocal, &[0]),
                                make(Opcode::OpGetLocal, &[0]),
                                make(Opcode::OpConstant, &[2]),
                                make(Opcode::OpCall, &[1]),
                                make(Opcode::OpReturnValue, &[]),
                            ]
                            .concat(),
                            num_locals: 0,
                            num_parameters: 0,
                        }
                        .into(),
                    )),
                ],
                expected_instructions: [
                    make(Opcode::OpClosure, &[3, 0]),
                    make(Opcode::OpSetGlobal, &[0]),
                    make(Opcode::OpGetGlobal, &[0]),
                    make(Opcode::OpCall, &[0]),
                    make(Opcode::OpPop, &[]),
                ]
                .concat(),
            },
        ];

        run_compiler_tests(&tests);
    }

    fn run_compiler_tests(tests: &[CompilerTestCase]) {
        for test in tests {
            let program = parse(test.input);
            let symbol_table = Rc::new(RefCell::new(SymbolTable::new()));
            let mut constants = Vec::new();
            let mut compiler = Compiler::new(symbol_table, &mut constants);

            compiler.compile(program).expect("Compiler error");

            let bytecode = compiler.bytecode();

            test_instructions(&test.expected_instructions, bytecode.instructions);
            test_constants(&test.expected_constants, bytecode.constants);
        }
    }

    fn test_constants(expected: &[Rc<Object>], actual: &[Rc<Object>]) {
        assert_eq!(expected.len(), actual.len());

        for (i, constant) in expected.iter().enumerate() {
            match constant.as_ref() {
                Object::Integer(int) => test_integer_object(*int, &actual[i]),
                Object::String(string) => test_string_object(string, &actual[i]),
                Object::CompiledFn(compiled_fn) => test_compiled_fn(compiled_fn, &actual[i]),
                _ => (),
            }
        }
    }

    fn test_integer_object(expected: i64, actual: &Object) {
        match actual {
            Object::Integer(int) => assert_eq!(expected, *int),
            unknown => panic!("Object is not an Integer. Got {}", unknown),
        }
    }

    fn test_string_object(expected: &str, actual: &Object) {
        match actual {
            Object::String(string) => assert_eq!(expected, string),
            unknown => panic!("Object is not an String. Got {}", unknown),
        }
    }

    fn test_compiled_fn(expected: &CompiledFn, actual: &Object) {
        match actual {
            Object::CompiledFn(compiled_fn) => {
                test_instructions(&expected.instructions, &compiled_fn.instructions);
            }
            unknown => panic!("Object is not a CompiledFn. Got {}", unknown),
        }
    }

    fn test_instructions(expected: &[u8], actual: &[u8]) {
        assert_eq!(
            expected.len(),
            actual.len(),
            "test_instructions failed: wrong instruction length.\n -- want --\n {} -- got --\n {}",
            pretty_print_instructions(expected),
            pretty_print_instructions(actual)
        );

        assert_eq!(
            pretty_print_instructions(expected),
            pretty_print_instructions(actual),
        );

        for (i, instruction) in expected.iter().enumerate() {
            assert_eq!(actual[i], *instruction);
        }
    }

    fn parse(input: &str) -> Program {
        let mut l = Lexer::new(input.to_string());
        let mut p = Parser::new(&mut l);

        p.parse_program()
    }
}
