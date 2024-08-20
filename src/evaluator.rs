use crate::{ast::{Node, Program}, object::ObjectEnum};

pub fn eval(node: impl Node) -> Option<ObjectEnum> {

    None
}

#[cfg(test)]
mod tests {
    use crate::{ast, lexer::Lexer, object::ObjectEnum, parser::Parser};

    use super::*;

    #[test]
    fn test_eval_integer_expression() {
        struct Test<'a> {
            input: &'a str,
            expected: i64,
        }

        let tests = [
            Test {
                input: "5",
                expected: 5,
            },
            Test {
                input: "10",
                expected: 10,
            },
        ];

        for test in tests {
            let evaluated = test_eval(test.input);
            assert!(test_integer_object(&evaluated, test.expected));
        }
    }

    fn test_eval(input: &str) -> ObjectEnum {
        let mut l = Lexer::new(input.to_string());
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();

        eval(program);
        todo!();
    }

    fn test_integer_object(obj: &ObjectEnum, expected: i64) -> bool {
        match obj {
            ObjectEnum::Integer(int) => {
                if *int != expected {
                    eprintln!("Object is not an Integer. Got {}", obj);
                    return false;
                }

                true
            }
            unknown => {
                eprintln!("Object is not an Integer. Got {}", unknown);
                false
            }
        }
    }
}
