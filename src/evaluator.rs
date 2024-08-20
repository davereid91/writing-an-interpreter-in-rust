use crate::{ast::{Expression, Node, Statement}, object::Object};

pub fn eval(node: Node) -> Option<Object> {
    match node {
        Node::Program(program) => eval_statements(&program.statements),
        Node::Statement(statement) => eval_statement(&statement),
        Node::Expression(expression) => eval_expression(&expression)
    }
}

fn eval_expression(expression: &Expression) -> Option<Object> {
    match expression {
        Expression::IntegerLiteral(int) => Some(Object::Integer(int.value)),
        _ => todo!()
    }
}

fn eval_statement(statement: &Statement) -> Option<Object> {
    match statement {
        Statement::Expression(expr_stmt) => {
            match &expr_stmt.expression {
                Some(expression) => eval_expression(expression),
                None => None
            }
        }
        _ => todo!()
    }
}

fn eval_statements(statements: &[Statement]) -> Option<Object> {
    let mut result = None;

    for statement in statements {
        result = eval_statement(statement)    
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::{ast, lexer::Lexer, object::Object, parser::Parser};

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
            let evaluated = test_eval(test.input).unwrap();
            assert!(test_integer_object(&evaluated, test.expected));
        }
    }

    fn test_eval(input: &str) -> Option<Object> {
        let mut l = Lexer::new(input.to_string());
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();

        eval(Node::Program(program))
    }

    fn test_integer_object(obj: &Object, expected: i64) -> bool {
        match obj {
            Object::Integer(int) => {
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
