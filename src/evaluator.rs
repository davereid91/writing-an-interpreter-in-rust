use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{
    ast::{BlockStatement, Expression, Identifier, Node, Statement},
    builtins::BUILTINS,
    object::{Env, Environment, Fn, Object, Quote},
};

pub type EvalError = String;

pub fn eval(node: Node, env: Env) -> Result<Rc<Object>, EvalError> {
    match node {
        Node::Program(program) => eval_statements(program.statements, env),
    }
}

fn eval_expression(expression: Expression, env: Env) -> Result<Rc<Object>, EvalError> {
    match expression {
        Expression::IntegerLiteral(int) => Ok(Rc::new(Object::Integer(int.value))),
        Expression::Boolean(bool) => Ok(Rc::new(Object::Boolean(bool.value))),
        Expression::Prefix(prefix) => {
            let right = eval_expression(*prefix.right, env)?;
            eval_prefix_expression(&prefix.operator, &right)
        }
        Expression::Infix(infix) => {
            let left = eval_expression(*infix.left, Rc::clone(&env))?;
            let right = eval_expression(*infix.right, env)?;
            eval_infix_expression(&infix.operator, &left, &right)
        }
        Expression::If(if_expr) => {
            let condition = eval_expression(*if_expr.condition, Rc::clone(&env))?;

            if is_truthy(&condition) {
                return eval_block_statement(if_expr.consequence, env);
            }

            match if_expr.alternative {
                Some(alternative) => eval_block_statement(alternative, env),
                None => Ok(Rc::new(Object::Null)),
            }
        }
        Expression::Identifier(ident) => eval_identifier(ident, env),
        Expression::FnLiteral(fnc) => {
            let params = fnc.parameters;
            let body = fnc.body;

            Ok(Rc::new(Object::Fn(Fn {
                parameters: params,
                env,
                body,
            })))
        }
        Expression::Call(call) => {
            if call.function.to_string() == "quote" {
                return quote(call.arguments[0].clone());
            }

            let fnc = eval_expression(*call.function, Rc::clone(&env))?;
            let args = eval_expressions(call.arguments, env)?;

            apply_function(fnc, args)
        }
        Expression::String(string) => Ok(Rc::new(Object::String(string.value))),
        Expression::ArrayLiteral(array_lit) => {
            let elements = eval_expressions(array_lit.elements, Rc::clone(&env))?;

            Ok(Rc::new(Object::Array(elements)))
        }
        Expression::IndexExpression(index_expr) => {
            let left = eval_expression(*index_expr.left, Rc::clone(&env))?;
            let index = eval_expression(*index_expr.index, Rc::clone(&env))?;

            eval_index_expression(&left, &index)
        }
        Expression::HashLiteral(hash_lit) => {
            let mut pairs = HashMap::new();

            for (key, val) in hash_lit.pairs {
                let key = eval_expression(key, Rc::clone(&env))?;

                if !key.is_hashable() {
                    return Err(format!("unusable as hash key: {}", key));
                }

                let val = eval_expression(val, Rc::clone(&env))?;

                pairs.insert(key, val);
            }

            Ok(Rc::new(Object::Hash(pairs)))
        }
    }
}

fn quote(node: Expression) -> Result<Rc<Object>, String> {
    Ok(Rc::new(Object::Quote(Quote { node: Some(node) })))
}

fn eval_statement(statement: Statement, env: Env) -> Result<Rc<Object>, EvalError> {
    match statement {
        Statement::Expression(expr_stmt) => eval_expression(expr_stmt.expression, env),
        Statement::Block(block_stmt) => eval_statements(block_stmt.statements, env),
        Statement::Return(return_stmt) => {
            let val = eval_expression(return_stmt.return_value, env)?;
            Ok(Rc::new(Object::Return(val)))
        }
        Statement::Let(let_stmt) => {
            let val = eval_expression(let_stmt.value, Rc::clone(&env))?;
            let val = env.borrow_mut().set(let_stmt.name.value.clone(), val);

            Ok(val)
        }
    }
}

fn eval_statements(statements: Vec<Statement>, env: Env) -> Result<Rc<Object>, EvalError> {
    let mut result = Rc::new(Object::Null);

    for statement in statements {
        result = eval_statement(statement, Rc::clone(&env))?;

        if let Object::Return(return_value) = &*result {
            return Ok(Rc::clone(return_value));
        }
    }

    Ok(result)
}

fn eval_expressions(expressions: Vec<Expression>, env: Env) -> Result<Vec<Rc<Object>>, EvalError> {
    let mut result = Vec::new();

    for expression in expressions {
        let evaluated = eval_expression(expression, Rc::clone(&env))?;
        result.push(evaluated);
    }

    Ok(result)
}

fn eval_block_statement(statement: BlockStatement, env: Env) -> Result<Rc<Object>, EvalError> {
    let mut result = Rc::new(Object::Null);

    for statement in statement.statements {
        result = eval_statement(statement, Rc::clone(&env))?;

        if let Object::Return(_) = *result {
            return Ok(result);
        }
    }

    Ok(result)
}

fn eval_prefix_expression(operator: &str, right: &Object) -> Result<Rc<Object>, EvalError> {
    match operator {
        "!" => Ok(eval_bang_operator_expression(right)),
        "-" => eval_minus_prefix_operator_expression(right),
        _ => Err(format!("unknown operator: {operator}{}", right.get_type())),
    }
}

fn eval_infix_expression(
    operator: &str,
    left: &Object,
    right: &Object,
) -> Result<Rc<Object>, EvalError> {
    match (left, right) {
        (Object::Integer(_), Object::Integer(_)) => {
            eval_integer_infix_expression(operator, left, right)
        }
        (Object::Boolean(bool_left), Object::Boolean(bool_right)) => match operator {
            "==" => Ok(Rc::new(Object::Boolean(bool_left == bool_right))),
            "!=" => Ok(Rc::new(Object::Boolean(bool_left != bool_right))),
            unknown => Err(format!(
                "unknown operator: {} {unknown} {}",
                left.get_type(),
                right.get_type()
            )),
        },
        (Object::String(_), Object::String(_)) => {
            eval_string_infix_expression(operator, left, right)
        }
        (unknown_left, unknown_right) => {
            if unknown_left.get_type() != unknown_right.get_type() {
                return Err(format!(
                    "type mismatch: {} {operator} {}",
                    left.get_type(),
                    right.get_type()
                ));
            }

            Err(format!(
                "unknown operator: {} {operator} {}",
                left.get_type(),
                right.get_type()
            ))
        }
    }
}

fn eval_bang_operator_expression(right: &Object) -> Rc<Object> {
    let result = match right {
        Object::Boolean(bool) => Object::Boolean(!bool),
        Object::Null => Object::Boolean(true),
        _ => Object::Boolean(false),
    };

    Rc::new(result)
}

fn eval_minus_prefix_operator_expression(right: &Object) -> Result<Rc<Object>, EvalError> {
    if let Object::Integer(int) = right {
        Ok(Rc::new(Object::Integer(-int)))
    } else {
        Err(format!("unknown operator: -{}", right.get_type()))
    }
}

fn eval_integer_infix_expression(
    operator: &str,
    left: &Object,
    right: &Object,
) -> Result<Rc<Object>, EvalError> {
    let int_left = if let Object::Integer(val) = left {
        val
    } else {
        unreachable!()
    };
    let int_right = if let Object::Integer(val) = right {
        val
    } else {
        unreachable!()
    };

    let result = match operator {
        "+" => Object::Integer(int_left + int_right),
        "-" => Object::Integer(int_left - int_right),
        "*" => Object::Integer(int_left * int_right),
        "/" => Object::Integer(int_left / int_right),
        "<" => Object::Boolean(int_left < int_right),
        ">" => Object::Boolean(int_left > int_right),
        "==" => Object::Boolean(int_left == int_right),
        "!=" => Object::Boolean(int_left != int_right),
        unknown => {
            return Err(format!(
                "unknown operator: {} {unknown} {}",
                left.get_type(),
                right.get_type()
            ));
        }
    };

    Ok(Rc::new(result))
}

fn eval_string_infix_expression(
    operator: &str,
    left: &Object,
    right: &Object,
) -> Result<Rc<Object>, EvalError> {
    let str_left = if let Object::String(val) = left {
        val
    } else {
        unreachable!()
    };
    let str_right = if let Object::String(val) = right {
        val
    } else {
        unreachable!()
    };
    let result = match operator {
        "+" => Object::String(format!("{str_left}{str_right}")),
        unknown => {
            return Err(format!(
                "unknown operator: {} {unknown} {}",
                left.get_type(),
                right.get_type()
            ));
        }
    };

    Ok(Rc::new(result))
}

fn eval_identifier(ident: Identifier, env: Env) -> Result<Rc<Object>, EvalError> {
    let env = env.borrow_mut();
    let val = env.get(&ident.value);

    if let Some(obj) = val {
        return Ok(obj.clone());
    };

    if let Some(builtin) = BUILTINS.get(&ident.value.as_str()) {
        return Ok(Rc::new(Object::BuiltIn(*builtin)));
    }

    Err(format!("identifier not found: {}", ident.value))
}

fn eval_index_expression(left: &Object, index: &Object) -> Result<Rc<Object>, EvalError> {
    if let Object::Array(array_lit) = left {
        if let Object::Integer(int) = index {
            return eval_array_index_expression(array_lit, *int);
        }
    }

    if let Object::Hash(_) = left {
        return eval_hash_index_expression(left, index);
    }

    Err(format!("Index operator not supported: {}", left))
}

fn eval_hash_index_expression(hash: &Object, index: &Object) -> Result<Rc<Object>, EvalError> {
    match hash {
        Object::Hash(hash_lit) => {
            if !index.is_hashable() {
                return Err(format!("unusable as hash key: {}", index.get_type()));
            }

            match hash_lit.get(index) {
                Some(val) => Ok(Rc::clone(val)),
                None => Ok(Rc::new(Object::Null)),
            }
        }
        unknown => Err(format!("Expected Object::Hash. Got {}", unknown.get_type())),
    }
}

fn eval_array_index_expression(
    array_lit: &Vec<Rc<Object>>,
    idx: i64,
) -> Result<Rc<Object>, String> {
    let max = (array_lit.len() - 1) as i64;

    if idx < 0 || idx > max {
        return Ok(Rc::new(Object::Null));
    }

    Ok(Rc::clone(&array_lit[idx as usize]))
}

fn is_truthy(obj: &Object) -> bool {
    match obj {
        Object::Null => false,
        Object::Boolean(bool) => *bool,
        _ => true,
    }
}

fn apply_function(obj: Rc<Object>, args: Vec<Rc<Object>>) -> Result<Rc<Object>, EvalError> {
    match &*obj {
        Object::Fn(fnc) => {
            let extended_env = extend_function_env(fnc, args);
            let evaluated = eval_statements(
                fnc.body.statements.clone(),
                Rc::new(RefCell::new(extended_env)),
            );

            unwrap_return_value(evaluated)
        }
        Object::BuiltIn(builtin) => builtin(args),
        unknown => Err(format!("not a function. Got {}", unknown)),
    }
}

fn unwrap_return_value(obj: Result<Rc<Object>, String>) -> Result<Rc<Object>, EvalError> {
    if let Ok(obj) = &obj {
        if let Object::Return(rtn) = &**obj {
            return Ok(Rc::clone(rtn));
        }
    }

    obj
}

fn extend_function_env(fnc: &Fn, args: Vec<Rc<Object>>) -> Environment {
    let mut env = Environment::new_enclosed_environment(Rc::clone(&fnc.env));

    for (idx, parameter) in fnc.parameters.iter().enumerate() {
        env.set(parameter.value.clone(), Rc::clone(&args[idx]));
    }

    env
}

#[cfg(test)]
mod tests {
    use crate::object::Environment;
    use std::cell::RefCell;

    use crate::{lexer::Lexer, object::Object, parser::Parser};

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
            Test {
                input: "-5",
                expected: -5,
            },
            Test {
                input: "-10",
                expected: -10,
            },
            Test {
                input: "5 + 5 + 5 + 5 - 10",
                expected: 10,
            },
            Test {
                input: "2 * 2 * 2 * 2 * 2",
                expected: 32,
            },
            Test {
                input: "-50 + 100 + -50",
                expected: 0,
            },
            Test {
                input: "5 * 2 + 10",
                expected: 20,
            },
            Test {
                input: "5 + 2 * 10",
                expected: 25,
            },
            Test {
                input: "20 + 2 * -10",
                expected: 0,
            },
            Test {
                input: "50 / 2 * 2 + 10",
                expected: 60,
            },
            Test {
                input: "2 * (5 + 10)",
                expected: 30,
            },
            Test {
                input: "3 * 3 * 3 + 10",
                expected: 37,
            },
            Test {
                input: "3 * (3 * 3) + 10",
                expected: 37,
            },
            Test {
                input: "(5 + 10 * 2 + 15 / 3) * 2 + -10",
                expected: 50,
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => assert!(test_integer_object(&obj, test.expected)),
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_eval_boolean_expression() {
        struct Test<'a> {
            input: &'a str,
            expected: bool,
        }

        let tests = [
            Test {
                input: "true",
                expected: true,
            },
            Test {
                input: "false",
                expected: false,
            },
            Test {
                input: "1 < 2",
                expected: true,
            },
            Test {
                input: "1 > 2",
                expected: false,
            },
            Test {
                input: "1 < 1",
                expected: false,
            },
            Test {
                input: "1 > 1",
                expected: false,
            },
            Test {
                input: "1 == 1",
                expected: true,
            },
            Test {
                input: "1 != 1",
                expected: false,
            },
            Test {
                input: "1 == 2",
                expected: false,
            },
            Test {
                input: "1 != 2",
                expected: true,
            },
            Test {
                input: "true == true",
                expected: true,
            },
            Test {
                input: "false == false",
                expected: true,
            },
            Test {
                input: "true == false",
                expected: false,
            },
            Test {
                input: "true != false",
                expected: true,
            },
            Test {
                input: "false != true",
                expected: true,
            },
            Test {
                input: "(1 < 2) == true",
                expected: true,
            },
            Test {
                input: "(1 < 2) == false",
                expected: false,
            },
            Test {
                input: "(1 > 2) == true",
                expected: false,
            },
            Test {
                input: "(1 > 2) == false",
                expected: true,
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => assert!(test_boolean_object(&obj, test.expected)),
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_eval_bang_expression() {
        struct Test<'a> {
            input: &'a str,
            expected: bool,
        }

        let tests = [
            Test {
                input: "!true",
                expected: false,
            },
            Test {
                input: "!false",
                expected: true,
            },
            Test {
                input: "!5",
                expected: false,
            },
            Test {
                input: "!!true",
                expected: true,
            },
            Test {
                input: "!!false",
                expected: false,
            },
            Test {
                input: "!!5",
                expected: true,
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => assert!(test_boolean_object(&obj, test.expected)),
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_if_else_expression() {
        struct Test<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        let tests = [
            Test {
                input: "if (true) { 10 }",
                expected: Some(10),
            },
            Test {
                input: "if (false) { 10 }",
                expected: None,
            },
            Test {
                input: "if (1) { 10 }",
                expected: Some(10),
            },
            Test {
                input: "if (1 < 2 ) { 10 }",
                expected: Some(10),
            },
            Test {
                input: "if (1 > 2) { 10 }",
                expected: None,
            },
            Test {
                input: "if (1 > 2) { 10 } else { 20 }",
                expected: Some(20),
            },
            Test {
                input: "if (1 < 2) { 10 } else { 20 }",
                expected: Some(10),
            },
        ];

        for test in tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }
    }

    #[test]
    fn test_return_statements() {
        struct Test<'a> {
            input: &'a str,
            expected: i64,
        }

        let tests = [
            Test {
                input: "return 10;",
                expected: 10,
            },
            Test {
                input: "return 10; 9;",
                expected: 10,
            },
            Test {
                input: "return 2 * 5; 9;",
                expected: 10,
            },
            Test {
                input: "9; return 2 * 5; 9;",
                expected: 10,
            },
            Test {
                input: "
                    if (10 > 1) {
                        if (10 > 1) {
                            return 10;
                        }
                    }

                    return 1;
                ",
                expected: 10,
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => assert!(test_integer_object(&obj, test.expected)),
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_error_handling() {
        struct Test<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let tests = [
            Test {
                input: "5 + true",
                expected: "type mismatch: INTEGER + BOOLEAN",
            },
            Test {
                input: "5 + true; 5;",
                expected: "type mismatch: INTEGER + BOOLEAN",
            },
            Test {
                input: "-true",
                expected: "unknown operator: -BOOLEAN",
            },
            Test {
                input: "true + false;",
                expected: "unknown operator: BOOLEAN + BOOLEAN",
            },
            Test {
                input: "5; true + false; 5",
                expected: "unknown operator: BOOLEAN + BOOLEAN",
            },
            Test {
                input: "if (10 > 1) { true + false; }",
                expected: "unknown operator: BOOLEAN + BOOLEAN",
            },
            Test {
                input: "
                    if (10 > 1) {
                        if (10 > 1) {
                            return true + false;
                        }
                    }

                    return 1;
                ",
                expected: "unknown operator: BOOLEAN + BOOLEAN",
            },
            Test {
                input: "foobar",
                expected: "identifier not found: foobar",
            },
            Test {
                input: r#""Hello" - "World""#,
                expected: "unknown operator: STRING - STRING",
            },
            Test {
                input: r#"{"name": "Monkey"}[fn(x) { x }];"#,
                expected: "unusable as hash key: FUNCTION",
            },
        ];

        for test in tests {
            let evaluated = test_eval(test.input);

            match evaluated {
                Ok(obj) => panic!("No error returned. Got {}", obj),
                Err(err) => assert_eq!(err, test.expected),
            }
        }
    }

    #[test]
    fn test_let_statement() {
        struct Test<'a> {
            input: &'a str,
            expected: i64,
        }

        let tests = [
            Test {
                input: "let a = 5; a;",
                expected: 5,
            },
            Test {
                input: "let a = 5 * 5; a;",
                expected: 25,
            },
            Test {
                input: "let a = 5; let b = a; b;",
                expected: 5,
            },
            Test {
                input: "let a = 5; let b = a; let c = a + b + 5; c;",
                expected: 15,
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => assert!(test_integer_object(&obj, test.expected)),
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_function_object() {
        let input = "fn(x) { x + 2 };";
        let obj = test_eval(input).unwrap();

        if let Object::Fn(fnc) = &*obj {
            assert_eq!(fnc.parameters.len(), 1);
            assert_eq!(fnc.parameters[0].to_string(), "x");
            assert_eq!(fnc.body.to_string(), "(x + 2)");

            return;
        }

        panic!("object is not Function. Got {}", obj)
    }

    #[test]
    fn test_function_application() {
        struct Test<'a> {
            input: &'a str,
            expected: i64,
        }

        let tests = [
            Test {
                input: "let identity = fn(x) { x; }; identity(5);",
                expected: 5,
            },
            Test {
                input: "let identity = fn(x) { return x; }; identity(5);",
                expected: 5,
            },
            Test {
                input: "let double = fn(x) { x * 2 }; double(5);",
                expected: 10,
            },
            Test {
                input: "let add = fn(x, y) { x + y }; add(5, 5);",
                expected: 10,
            },
            Test {
                input: "let add = fn(x, y) { x + y }; add(5 + 5, add(5, 5));",
                expected: 20,
            },
            Test {
                input: "fn(x) { x; }(5)",
                expected: 5,
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => assert!(test_integer_object(&obj, test.expected)),
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_closures() {
        let input = "
            let newAdder = fn(x) {
                fn(y) { x + y };
            };

            let addTwo = newAdder(2);
            addTwo(2);
        ";

        let obj = test_eval(input).unwrap();
        assert!(test_integer_object(&obj, 4));
    }

    #[test]
    fn test_string_literal() {
        let input = r#""Hello World!""#;

        match test_eval(input) {
            Ok(obj) => match &*obj {
                Object::String(string) => {
                    assert_eq!(string, "Hello World!")
                }
                unknown => panic!("object is not String. Got {}", unknown),
            },
            Err(err) => panic!("{err}"),
        }
    }

    #[test]
    fn test_string_concatenation() {
        let input = r#""Hello" + " " + "World!""#;

        match test_eval(input) {
            Ok(obj) => match &*obj {
                Object::String(string) => {
                    assert_eq!(string, "Hello World!")
                }
                unknown => panic!("object is not String. Got {}", unknown),
            },
            Err(err) => panic!("{err}"),
        }
    }

    #[test]
    fn test_builtin_function_len() {
        struct ValidTest<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        struct ErrorTest<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let valid_tests = [
            ValidTest {
                input: r#"len("")"#,
                expected: Some(0),
            },
            ValidTest {
                input: r#"len("four")"#,
                expected: Some(4),
            },
            ValidTest {
                input: r#"len("hello world")"#,
                expected: Some(11),
            },
            ValidTest {
                input: "len([1, 2, 3])",
                expected: Some(3),
            },
            ValidTest {
                input: "len([])",
                expected: Some(0),
            },
        ];

        let error_tests = [
            ErrorTest {
                input: "len(1)",
                expected: "argument to `len` not supported, got INTEGER",
            },
            ErrorTest {
                input: r#"len("one", "two")"#,
                expected: "wrong number of arguments. got=2, want=1",
            },
        ];

        for test in valid_tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }

        for test in error_tests {
            match test_eval(test.input) {
                Ok(obj) => panic!("Object is not an Error. Got {}", obj),
                Err(err) => assert_eq!(err, test.expected),
            }
        }
    }

    #[test]
    fn test_builtin_function_puts() {
        struct ValidTest<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        let valid_tests = [ValidTest {
            input: r#"puts("hello", "world!")"#,
            expected: None,
        }];

        for test in valid_tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }
    }

    #[test]
    fn test_builtin_function_first() {
        struct ValidTest<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        struct ErrorTest<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let valid_tests = [
            ValidTest {
                input: "first([1, 2, 3])",
                expected: Some(1),
            },
            ValidTest {
                input: "first([])",
                expected: None,
            },
        ];

        let error_tests = [ErrorTest {
            input: "first(1)",
            expected: "argument to `first` must be ARRAY, got INTEGER",
        }];

        for test in valid_tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }

        for test in error_tests {
            match test_eval(test.input) {
                Ok(obj) => panic!("Object is not an Error. Got {}", obj),
                Err(err) => assert_eq!(err, test.expected),
            }
        }
    }

    #[test]
    fn test_builtin_function_last() {
        struct ValidTest<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        struct ErrorTest<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let valid_tests = [
            ValidTest {
                input: "last([1, 2, 3])",
                expected: Some(3),
            },
            ValidTest {
                input: "last([])",
                expected: None,
            },
        ];

        let error_tests = [ErrorTest {
            input: "last(1)",
            expected: "argument to `last` must be ARRAY, got INTEGER",
        }];

        for test in valid_tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }

        for test in error_tests {
            match test_eval(test.input) {
                Ok(obj) => panic!("Object is not an Error. Got {}", obj),
                Err(err) => assert_eq!(err, test.expected),
            }
        }
    }

    #[test]
    fn test_builtin_function_rest() {
        struct ValidTest<'a> {
            input: &'a str,
            expected: Option<[i64; 2]>,
        }

        let valid_tests = [
            ValidTest {
                input: "rest([1, 2, 3])",
                expected: Some([2, 3]),
            },
            ValidTest {
                input: "rest([])",
                expected: None,
            },
        ];

        for test in valid_tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(expected) => {
                    assert!(test_array_object(&evaluated, &expected));
                }
                None => assert!(test_null_object(&evaluated)),
            }
        }
    }

    #[test]
    fn test_builtin_function_push() {
        struct ValidTest<'a> {
            input: &'a str,
            expected: Option<[i64; 1]>,
        }

        struct ErrorTest<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let valid_tests = [ValidTest {
            input: "push([], 1)",
            expected: Some([1]),
        }];

        let error_tests = [ErrorTest {
            input: "push(1, 1)",
            expected: "argument to `push` must be ARRAY, got INTEGER",
        }];

        for test in valid_tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(expected) => assert!(test_array_object(&evaluated, &expected)),
                None => assert!(test_null_object(&evaluated)),
            }
        }

        for test in error_tests {
            match test_eval(test.input) {
                Ok(obj) => panic!("Object is not an Error. Got {}", obj),
                Err(err) => assert_eq!(err, test.expected),
            }
        }
    }

    #[test]
    fn test_array_literal() {
        let input = "[1, 2 * 2, 3 + 3]";

        match test_eval(input) {
            Ok(obj) => match &*obj {
                Object::Array(arr) => {
                    assert_eq!(arr.len(), 3);
                    assert!(test_integer_object(&arr[0], 1));
                    assert!(test_integer_object(&arr[1], 4));
                    assert!(test_integer_object(&arr[2], 6));
                }
                unknown => panic!("object is not an Array. Got {}", unknown),
            },
            Err(err) => panic!("{err}"),
        }
    }

    #[test]
    fn test_array_index_expression() {
        struct Tests<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        let tests = [
            Tests {
                input: "[1, 2, 3][0]",
                expected: Some(1),
            },
            Tests {
                input: "[1, 2, 3][1]",
                expected: Some(2),
            },
            Tests {
                input: "[1, 2, 3][2]",
                expected: Some(3),
            },
            Tests {
                input: "let i = 0; [1][i];",
                expected: Some(1),
            },
            Tests {
                input: "[1, 2, 3][1 + 1];",
                expected: Some(3),
            },
            Tests {
                input: "let myArray = [1, 2, 3]; myArray[2];",
                expected: Some(3),
            },
            Tests {
                input: "let myArray = [1, 2, 3]; myArray[0] + myArray[1] + myArray[2];",
                expected: Some(6),
            },
            Tests {
                input: "let myArray = [1, 2, 3]; let i = myArray[0]; myArray[i]",
                expected: Some(2),
            },
            Tests {
                input: "[1, 2, 3][3]",
                expected: None,
            },
            Tests {
                input: "[1, 2, 3][-1]",
                expected: None,
            },
        ];

        for test in tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }
    }

    #[test]
    fn test_hash_literals() {
        let input = r#"
            let two = "two";
            {
                "one": 10 - 9,
                two: 1 + 1,
                "thr" + "ee": 6 / 2,
                4: 4,
                true: 5,
                false: 6,
            }
        "#;

        match test_eval(input) {
            Ok(obj) => match &*obj {
                Object::Hash(hash) => {
                    assert_eq!(hash.len(), 6);

                    let expected_map = HashMap::from([
                        (Rc::new(Object::String("one".to_string())), 1),
                        (Rc::new(Object::String("two".to_string())), 2),
                        (Rc::new(Object::String("three".to_string())), 3),
                        (Rc::new(Object::Integer(4)), 4),
                        (Rc::new(Object::Boolean(true)), 5),
                        (Rc::new(Object::Boolean(false)), 6),
                    ]);

                    for (expected_key, expected_val) in expected_map {
                        match hash.get(&expected_key) {
                            Some(obj) => assert!(test_integer_object(obj, expected_val)),
                            None => panic!("no value for given key. Got {:?}", &expected_key),
                        }
                    }
                }
                unknown => panic!("object is not an Hash. Got {}", unknown),
            },
            Err(err) => panic!("{err}"),
        }
    }

    #[test]
    fn test_hash_index_expression() {
        struct Tests<'a> {
            input: &'a str,
            expected: Option<i64>,
        }

        let tests = [
            Tests {
                input: r#"{"foo": 5}["foo"]"#,
                expected: Some(5),
            },
            Tests {
                input: r#"{"foo": 5}["bar"]"#,
                expected: None,
            },
            Tests {
                input: r#"let key = "foo"; {"foo": 5}[key]"#,
                expected: Some(5),
            },
            Tests {
                input: r#"{}["foo"]"#,
                expected: None,
            },
            Tests {
                input: r#"{5: 5}[5]"#,
                expected: Some(5),
            },
            Tests {
                input: r#"{true: 5}[true]"#,
                expected: Some(5),
            },
            Tests {
                input: r#"{false: 5}[false]"#,
                expected: Some(5),
            },
        ];

        for test in tests {
            let evaluated = match test_eval(test.input) {
                Ok(obj) => obj,
                Err(err) => panic!("{err}"),
            };

            match test.expected {
                Some(int) => assert!(test_integer_object(&evaluated, int)),
                None => assert!(test_null_object(&evaluated)),
            }
        }
    }

    #[test]
    fn test_quote() {
        struct Tests<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let tests = [
            Tests {
                input: "quote(5)",
                expected: "5",
            },
            Tests {
                input: "quote(5 + 8)",
                expected: "(5 + 8)",
            },
            Tests {
                input: "quote(foobar)",
                expected: "foobar",
            },
            Tests {
                input: "quote(foobar + barfoo)",
                expected: "(foobar + barfoo)",
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => match &*obj {
                    Object::Quote(quote) => match &quote.node {
                        Some(node) => {
                            assert_eq!(node.to_string(), test.expected);
                        }
                        None => panic!("quote.node is None"),
                    },
                    unknown => panic!("expected Object::Quote. Got {}", unknown),
                },
                Err(err) => panic!("{err}"),
            }
        }
    }

    #[test]
    fn test_unquote() {
        struct Tests<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let tests = [
            Tests {
                input: "quote(unquote(4))",
                expected: "4",
            },
            Tests {
                input: "quote(unquote(4 + 4))",
                expected: "8",
            },
            Tests {
                input: "quote(8 + unquote(4 + 4))",
                expected: "(8 + 8)",
            },
            Tests {
                input: "quote(unquote(4 + 4) + 8)",
                expected: "(8 + 8)",
            },
        ];

        for test in tests {
            match test_eval(test.input) {
                Ok(obj) => match &*obj {
                    Object::Quote(quote) => match &quote.node {
                        Some(node) => {
                            assert_eq!(node.to_string(), test.expected);
                        }
                        None => panic!("quote.node is None"),
                    },
                    unknown => panic!("expected Object::Quote. Got {}", unknown),
                },
                Err(err) => panic!("{err}"),
            }
        }
    }

    fn test_eval(input: &str) -> Result<Rc<Object>, EvalError> {
        let mut l = Lexer::new(input.to_string());
        let mut p = Parser::new(&mut l);
        let program = p.parse_program();
        let env = Rc::new(RefCell::new(Environment::new()));

        eval(Node::Program(program), env)
    }

    fn test_integer_object(obj: &Object, expected: i64) -> bool {
        match obj {
            Object::Integer(int) => {
                if *int != expected {
                    eprintln!("int ({}) is not equal to expected ({}).", *int, expected);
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

    fn test_boolean_object(obj: &Object, expected: bool) -> bool {
        match obj {
            Object::Boolean(bool) => {
                if *bool != expected {
                    eprintln!("bool ({}) is not equal to expected ({}).", *bool, expected);
                    return false;
                }

                true
            }
            unknown => {
                eprintln!("Object is not an Boolean. Got {}", unknown);
                false
            }
        }
    }

    fn test_null_object(obj: &Object) -> bool {
        match obj {
            Object::Null => true,
            unknown => {
                eprintln!("Object is not Null. Got {}", unknown);
                false
            }
        }
    }

    fn test_array_object(obj: &Object, expected: &[i64]) -> bool {
        match obj {
            Object::Array(array_lit) => {
                array_lit.len() == expected.len()
                    && array_lit
                        .iter()
                        .zip(expected)
                        .all(|(el, &exp)| match &**el {
                            Object::Integer(int) => {
                                if *int == exp {
                                    true
                                } else {
                                    eprintln!(
                                        "Int and expected do not match. Got={int}. Want={exp}"
                                    );
                                    false
                                }
                            }
                            unknown => {
                                eprintln!("El is not an Integer. Got {}", unknown);
                                false
                            }
                        })
            }
            unknown => {
                eprintln!("Object is not Array. Got {}", unknown);
                false
            }
        }
    }
}
