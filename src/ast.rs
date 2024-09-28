use std::{fmt::Display, mem};

use crate::token::{Token, TokenType};

#[derive(PartialEq, Debug)]
pub enum Node {
    Program(Program),
}

#[derive(PartialEq, Debug)]
pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(PartialEq, Clone, Debug)]
pub enum Statement {
    Let(LetStatement),
    Return(ReturnStatement),
    Expression(ExpressionStatement),
    Block(BlockStatement),
}

#[derive(PartialEq, Clone, Debug)]
pub enum Expression {
    Identifier(Identifier),
    IntegerLiteral(IntegerLiteral),
    Prefix(PrefixExpression),
    Infix(InfixExpression),
    Boolean(BooleanExpression),
    If(IfExpression),
    FnLiteral(FnLiteral),
    Call(CallExpression),
    String(StringExpression),
    ArrayLiteral(ArrayLiteral),
    HashLiteral(HashLiteral),
    IndexExpression(IndexExpression),
}

#[derive(PartialEq, Clone, Debug)]
pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Expression,
}

#[derive(PartialEq, Clone, Debug)]
pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Expression,
}

#[derive(PartialEq, Clone, Debug)]
pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Expression,
}

#[derive(PartialEq, Clone, Debug)]
pub struct BlockStatement {
    pub token: Token,
    pub statements: Vec<Statement>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Identifier {
    pub token: Token,
    pub value: String,
}

#[derive(PartialEq, Clone, Debug)]
pub struct IntegerLiteral {
    pub token: Token,
    pub value: i64,
}

#[derive(PartialEq, Clone, Debug)]
pub struct PrefixExpression {
    pub token: Token,
    pub operator: String,
    pub right: Box<Expression>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct InfixExpression {
    pub token: Token,
    pub left: Box<Expression>,
    pub operator: String,
    pub right: Box<Expression>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct BooleanExpression {
    pub token: Token,
    pub value: bool,
}

#[derive(PartialEq, Clone, Debug)]
pub struct IfExpression {
    pub token: Token,
    pub condition: Box<Expression>,
    pub consequence: BlockStatement,
    pub alternative: Option<BlockStatement>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct FnLiteral {
    pub token: Token,
    pub parameters: Vec<Identifier>,
    pub body: BlockStatement,
}

#[derive(PartialEq, Clone, Debug)]
pub struct CallExpression {
    pub token: Token,
    pub function: Box<Expression>,
    pub arguments: Vec<Expression>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct StringExpression {
    pub token: Token,
    pub value: String,
}

#[derive(PartialEq, Clone, Debug)]
pub struct ArrayLiteral {
    pub token: Token,
    pub elements: Vec<Expression>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct HashLiteral {
    pub token: Token,
    pub pairs: Vec<(Expression, Expression)>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct IndexExpression {
    pub token: Token,
    pub left: Box<Expression>,
    pub index: Box<Expression>,
}

impl Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::Program(program) => program.fmt(f),
        }
    }
}

impl Program {
    pub fn new() -> Self {
        Self { statements: vec![] }
    }
}

impl Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.statements
                .iter()
                .map(|stmt| stmt.to_string())
                .collect::<String>()
        )
    }
}

impl Display for Statement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Statement::Let(let_stmt) => let_stmt.to_string(),
                Statement::Return(return_stmt) => return_stmt.to_string(),
                Statement::Expression(expr_stmt) => expr_stmt.to_string(),
                Statement::Block(block_stmt) => block_stmt.to_string(),
            }
        )
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Expression::Identifier(idnt_expr) => idnt_expr.to_string(),
                Expression::IntegerLiteral(int_expr) => int_expr.to_string(),
                Expression::Prefix(prefix_expr) => prefix_expr.to_string(),
                Expression::Infix(infix_expr) => infix_expr.to_string(),
                Expression::Boolean(boolean_expr) => boolean_expr.to_string(),
                Expression::If(if_expr) => if_expr.to_string(),
                Expression::FnLiteral(fn_lit) => fn_lit.to_string(),
                Expression::Call(call_expr) => call_expr.to_string(),
                Expression::String(string_expr) => string_expr.to_string(),
                Expression::ArrayLiteral(array_lit) => array_lit.to_string(),
                Expression::HashLiteral(hash_lit) => hash_lit.to_string(),
                Expression::IndexExpression(index_expr) => index_expr.to_string(),
            }
        )
    }
}

impl Display for LetStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} = ", self.token.literal, self.name)?;
        write!(f, "{}", self.value)?;
        write!(f, ";")
    }
}

impl Display for ReturnStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} = ", self.token.literal)?;
        write!(f, "{}", self.return_value)?;
        write!(f, ";")
    }
}

impl Display for ExpressionStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.expression)
    }
}

impl Display for BlockStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.statements
                .iter()
                .map(|stmt| stmt.to_string())
                .collect::<String>()
        )
    }
}

impl Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Display for IntegerLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token.literal)
    }
}

impl Display for PrefixExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(")?;
        write!(f, "{}", self.operator)?;
        write!(f, "{}", self.right)?;
        write!(f, ")")
    }
}

impl Display for InfixExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(")?;
        write!(f, "{}", self.left)?;
        write!(f, " {} ", self.operator)?;
        write!(f, "{}", self.right)?;
        write!(f, ")")
    }
}

impl Display for BooleanExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token.literal)
    }
}

impl Display for IfExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "if")?;
        write!(f, "{}", self.condition)?;
        write!(f, " {}", self.consequence)?;

        if let Some(alternative) = &self.alternative {
            write!(f, "else ")?;
            write!(f, "{}", alternative)?;
        }

        Ok(())
    }
}

impl Display for FnLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<String> = self
            .parameters
            .iter()
            .map(|param| param.to_string())
            .collect();

        write!(f, "{}", self.token.literal)?;
        write!(f, "(")?;
        write!(f, "{}", params.join(", "))?;
        write!(f, ") ")?;
        write!(f, "{}", self.body)?;

        Ok(())
    }
}

impl Display for CallExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({})",
            &*self.function.to_string(),
            self.arguments
                .iter()
                .map(|arg| arg.to_string())
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}

impl Display for StringExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token.literal)
    }
}

impl Display for ArrayLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{}]",
            self.elements
                .iter()
                .map(|param| param.to_string())
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}

impl Display for HashLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{{}}}",
            self.pairs
                .iter()
                .map(|(key, val)| format!("{}:{}", key.to_string(), val.to_string()))
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}

impl Display for IndexExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}[{}])", self.left, self.index)
    }
}

fn modify_statement(
    statement: &mut Statement,
    modifier_func: fn(&mut Statement) -> &Statement,
) -> &Statement {
    modifier_func(statement)
}

fn modify_statements(
    statements: &mut Vec<Statement>,
    modifier_func: fn(&mut Statement) -> &Statement,
) {
    for statement in statements {
        modify_statement(statement, modifier_func);
    }
}

pub fn modify(node: &mut Node, modifier_func: fn(&mut Statement) -> &Statement) -> &Node {
    match node {
        Node::Program(program) => {
            modify_statements(&mut program.statements, modifier_func);
        }
    }

    node
}

#[cfg(test)]
mod tests {
    use crate::token::TokenType;

    use super::*;

    #[test]
    fn test_string() {
        let program = Program {
            statements: vec![Statement::Let(LetStatement {
                token: Token {
                    token_type: TokenType::Let,
                    literal: "let".to_string(),
                },
                name: Identifier {
                    token: Token {
                        token_type: TokenType::Ident,
                        literal: "myVar".to_string(),
                    },
                    value: "myVar".to_string(),
                },
                value: Expression::Identifier(Identifier {
                    token: Token {
                        token_type: TokenType::Ident,
                        literal: "anotherVar".to_string(),
                    },
                    value: "anotherVar".to_string(),
                }),
            })],
        };

        assert_eq!(
            program.to_string(),
            "let myVar = anotherVar;",
            "program.to_string is wrong. Got: {}",
            program
        )
    }

    #[test]
    fn test_modify() {
        let one = || {
            Expression::IntegerLiteral(IntegerLiteral {
                token: Token {
                    token_type: TokenType::Int,
                    literal: "1".to_string(),
                },
                value: 1,
            })
        };
        let two = || {
            Expression::IntegerLiteral(IntegerLiteral {
                token: Token {
                    token_type: TokenType::Int,
                    literal: "1".to_string(),
                },
                value: 2,
            })
        };

        fn turn_one_into_two(statement: &mut Statement) -> &Statement {
            if let Statement::Expression(expr_stmt) = statement {
                if let Expression::IntegerLiteral(int_lit) = &mut expr_stmt.expression {
                    if int_lit.value == 1 {
                        int_lit.value = 2;
                    }
                }
            }

            statement
        }

        #[derive(PartialEq)]
        struct NodeExpr<'a> {
            input: &'a mut Node,
            expected: &'a mut Node,
        }

        let node_tests = [NodeExpr {
            input: &mut Node::Program(Program {
                statements: vec![Statement::Expression(ExpressionStatement {
                    token: Token {
                        token_type: TokenType::Int,
                        literal: "1".to_string(),
                    },
                    expression: Expression::IntegerLiteral(IntegerLiteral {
                        token: Token {
                            token_type: TokenType::Int,
                            literal: "1".to_string(),
                        },
                        value: 1,
                    }),
                })],
            }),
            expected: &mut Node::Program(Program {
                statements: vec![Statement::Expression(ExpressionStatement {
                    token: Token {
                        token_type: TokenType::Int,
                        literal: "1".to_string(),
                    },
                    expression: Expression::IntegerLiteral(IntegerLiteral {
                        token: Token {
                            token_type: TokenType::Int,
                            literal: "1".to_string(),
                        },
                        value: 2,
                    }),
                })],
            }),
        }];

        for test in node_tests {
            let modified = modify(test.input, turn_one_into_two);

            assert_eq!(modified, test.expected);
        }
    }
}
