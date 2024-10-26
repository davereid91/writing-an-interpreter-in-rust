use crate::ast::{Expression, Program, Statement};
use crate::code::{make, Instructions, Opcode};
use crate::object::Object;
use std::rc::Rc;

pub type CompilerError = String;

pub struct Compiler {
    instructions: Instructions,
    constants: Vec<Rc<Object>>,
}

pub struct Bytecode<'a> {
    pub instructions: &'a Instructions,
    pub constants: &'a [Rc<Object>],
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            instructions: vec![],
            constants: vec![],
        }
    }

    pub fn compile(&mut self, program: Program) -> Result<(), CompilerError> {
        self.eval_statements(program.statements)
    }

    pub fn bytecode(&self) -> Bytecode {
        Bytecode {
            instructions: &self.instructions,
            constants: &self.constants,
        }
    }

    fn eval_statements(&mut self, statements: Vec<Statement>) -> Result<(), CompilerError> {
        for statement in statements {
            self.eval_statement(statement)?;
        }

        Ok(())
    }

    fn eval_statement(&mut self, statement: Statement) -> Result<(), CompilerError> {
        match statement {
            Statement::Let(let_statement) => todo!(),
            Statement::Return(return_statement) => todo!(),
            Statement::Expression(expression_statement) => {
                self.eval_expression(&expression_statement.expression)?;
                self.emit(Opcode::OpPop, &[]);
                Ok(())
            }
            Statement::Block(block_statement) => todo!(),
        }
    }

    fn eval_expression(&mut self, expression: &Expression) -> Result<(), CompilerError> {
        match expression {
            Expression::Identifier(identifier) => todo!(),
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
            Expression::If(if_expression) => todo!(),
            Expression::FnLiteral(fn_literal) => todo!(),
            Expression::Call(call_expression) => todo!(),
            Expression::String(string_expression) => todo!(),
            Expression::ArrayLiteral(array_literal) => todo!(),
            Expression::HashLiteral(hash_literal) => todo!(),
            Expression::IndexExpression(index_expression) => todo!(),
        }
    }

    fn add_constant(&mut self, obj: Rc<Object>) -> usize {
        self.constants.push(obj);

        self.constants.len() - 1
    }

    fn emit(&mut self, op: Opcode, operands: &[usize]) -> usize {
        let ins = make(op, operands);
        let pos = self.add_instruction(&ins);

        pos
    }

    fn add_instruction(&mut self, instruction: &[u8]) -> usize {
        let pos_new_instruction = self.instructions.len();

        self.instructions.extend_from_slice(instruction);

        pos_new_instruction
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ast::Program,
        code::{make, pretty_print_instructions, Opcode},
        lexer::Lexer,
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

    fn run_compiler_tests(tests: &[CompilerTestCase]) {
        for test in tests {
            let program = parse(test.input);
            let mut compiler = Compiler::new();

            compiler.compile(program).expect("Compiler error");

            let bytecode = compiler.bytecode();

            test_instructions(&test.expected_instructions, bytecode.instructions);
            test_constants(&test.expected_constants, bytecode.constants);
        }
    }

    fn test_constants(expected: &[Rc<Object>], actual: &[Rc<Object>]) {
        assert_eq!(expected.len(), actual.len());

        for (i, constant) in expected.iter().enumerate() {
            match &**constant {
                Object::Integer(int) => test_integer_object(*int, &actual[i]),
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
