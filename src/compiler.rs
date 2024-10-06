use crate::ast::Program;
use crate::code::Instructions;
use crate::object::Object;
use std::rc::Rc;

pub type CompilerError = String;

struct Compiler {
    instructions: Instructions,
    constants: Vec<Rc<Object>>,
}

struct Bytecode<'a> {
    instructions: &'a Instructions,
    constants: &'a Vec<Rc<Object>>,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            instructions: vec![],
            constants: vec![],
        }
    }

    pub fn compile(&self, program: Program) -> Result<(), CompilerError> {
        Ok(())
    }

    pub fn bytecode(&self) -> Bytecode {
        Bytecode {
            instructions: &self.instructions,
            constants: &self.constants,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ast::Program,
        code::{make, Opcode},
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
        let tests = [CompilerTestCase {
            input: "1 + 2",
            expected_constants: vec![Rc::new(Object::Integer(1)), Rc::new(Object::Integer(2))],
            expected_instructions: [
                make(Opcode::OpConstant, &[0]),
                make(Opcode::OpConstant, &[1]),
            ]
            .concat(),
        }];

        run_compiler_tests(&tests)
    }

    fn run_compiler_tests(tests: &[CompilerTestCase]) {
        for test in tests {
            let program = parse(test.input);
            let compiler = Compiler::new();

            let compiled = compiler.compile(program).expect("Compiler error");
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
        assert_eq!(expected.len(), actual.len());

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
