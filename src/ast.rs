use std::fmt::Display;

use crate::token::Token;

pub enum Node {
    Program(Program),
    Statement(Statement),
    Expression(Expression)
}

pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug)]
pub enum Statement {
    Let(LetStatement),
    Return(ReturnStatement),
    Expression(ExpressionStatement),
    Block(BlockStatement),
}

#[derive(Debug)]
pub enum Expression {
    Identifier(Identifier),
    IntegerLiteral(IntegerLiteral),
    Prefix(PrefixExpression),
    Infix(InfixExpression),
    Boolean(BooleanExpression),
    If(IfExpression),
    FnLiteral(FnLiteral),
    Call(CallExpression),
}

#[derive(Debug)]
pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Option<Expression>,
}

#[derive(Debug)]
pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Option<Expression>,
}

#[derive(Debug)]
pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Option<Expression>,
}

#[derive(Debug)]
pub struct BlockStatement {
    pub token: Token,
    pub statements: Vec<Statement>,
}

#[derive(Debug)]
pub struct Identifier {
    pub token: Token,
    pub value: String,
}

#[derive(Debug)]
pub struct IntegerLiteral {
    pub token: Token,
    pub value: i64,
}

#[derive(Debug)]
pub struct PrefixExpression {
    pub token: Token,
    pub operator: String,
    pub right: Box<Option<Expression>>,
}

#[derive(Debug)]
pub struct InfixExpression {
    pub token: Token,
    pub left: Box<Option<Expression>>,
    pub operator: String,
    pub right: Box<Option<Expression>>,
}

#[derive(Debug)]
pub struct BooleanExpression {
    pub token: Token,
    pub value: bool,
}

#[derive(Debug)]
pub struct IfExpression {
    pub token: Token,
    pub condition: Box<Option<Expression>>,
    pub consequence: BlockStatement,
    pub alternative: Option<BlockStatement>,
}

#[derive(Debug)]
pub struct FnLiteral {
    pub token: Token,
    pub parameters: Vec<Identifier>,
    pub body: BlockStatement,
}

#[derive(Debug)]
pub struct CallExpression {
    pub token: Token,
    pub function: Box<Option<Expression>>,
    pub arguments: Option<Vec<Expression>>,
}

impl Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::Program(program) => program.fmt(f),
            Node::Statement(statement) => statement.fmt(f),
            Node::Expression(expression) => expression.fmt(f)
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
            }
        )
    }
}

impl Display for LetStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} = ", self.token.literal, self.name)?;

        if let Some(value) = self.value.as_ref() {
            write!(f, "{}", value)?;
        }

        write!(f, ";")
    }
}

impl Display for ReturnStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} = ", self.token.literal)?;

        if let Some(value) = self.return_value.as_ref() {
            write!(f, "{}", value)?;
        }

        write!(f, ";")
    }
}

impl Display for ExpressionStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.expression.as_ref() {
            Some(value) => write!(f, "{}", value),
            None => write!(f, "None"),
        }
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

        match self.right.as_ref() {
            Some(expr_enum) => write!(f, "{}", expr_enum)?,
            None => write!(f, "None")?,
        }

        write!(f, ")")
    }
}

impl Display for InfixExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(")?;
        match self.left.as_ref() {
            Some(expr_enum) => write!(f, "{}", expr_enum)?,
            None => write!(f, "None")?,
        }

        write!(f, " {} ", self.operator)?;

        match self.right.as_ref() {
            Some(expr_enum) => write!(f, "{}", expr_enum)?,
            None => write!(f, "None")?,
        }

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

        match self.condition.as_ref() {
            Some(condition) => write!(f, "{}", condition)?,
            None => write!(f, "None")?,
        };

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
            match &*self.function {
                Some(call_fn) => call_fn.to_string(),
                None => "None".to_string(),
            },
            self.arguments
                .as_ref()
                .unwrap_or(&Vec::new())
                .iter()
                .map(|arg| arg.to_string())
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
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
                value: Some(Expression::Identifier(Identifier {
                    token: Token {
                        token_type: TokenType::Ident,
                        literal: "anotherVar".to_string(),
                    },
                    value: "anotherVar".to_string(),
                })),
            })],
        };

        assert_eq!(
            program.to_string(),
            "let myVar = anotherVar;",
            "program.to_string is wrong. Got: {}",
            program
        )
    }
}
