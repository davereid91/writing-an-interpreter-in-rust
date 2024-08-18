use std::fmt::Display;

use crate::token::Token;

pub trait Node {
    fn token_literal(&self) -> String;
}

pub trait Statement: Node {
    fn statement_node(&self);
}

pub trait Expression: Node {
    fn expression_node(&self);
}

pub struct Program {
    pub statements: Vec<StatementEnum>,
}

#[derive(Debug)]
pub enum StatementEnum {
    Let(LetStatement),
    Return(ReturnStatement),
    Expression(ExpressionStatement),
    Block(BlockStatement),
}

#[derive(Debug)]
pub enum ExpressionEnum {
    Identifier(Identifier),
    IntegerLiteral(IntegerLiteral),
    Prefix(PrefixExpression),
    Infix(InfixExpression),
    Boolean(BooleanExpression),
    If(IfExpression),
    FnLiteral(FnLiteral),
    CallExpression(CallExpression),
}

#[derive(Debug)]
pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Option<ExpressionEnum>,
}

#[derive(Debug)]
pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Option<ExpressionEnum>,
}

#[derive(Debug)]
pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Option<ExpressionEnum>,
}

#[derive(Debug)]
pub struct BlockStatement {
    pub token: Token,
    pub statements: Vec<StatementEnum>,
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
    pub right: Box<Option<ExpressionEnum>>,
}

#[derive(Debug)]
pub struct InfixExpression {
    pub token: Token,
    pub left: Box<Option<ExpressionEnum>>,
    pub operator: String,
    pub right: Box<Option<ExpressionEnum>>,
}

#[derive(Debug)]
pub struct BooleanExpression {
    pub token: Token,
    pub value: bool,
}

#[derive(Debug)]
pub struct IfExpression {
    pub token: Token,
    pub condition: Box<Option<ExpressionEnum>>,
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
    pub function: Box<Option<ExpressionEnum>>,
    pub arguments: Option<Vec<ExpressionEnum>>,
}

impl Program {
    pub fn new() -> Self {
        Self { statements: vec![] }
    }
}

impl Node for Program {
    fn token_literal(&self) -> String {
        self.statements
            .first()
            .map_or(String::new(), |node| node.token_literal())
    }
}

impl Statement for StatementEnum {
    fn statement_node(&self) {
        todo!()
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

impl Node for StatementEnum {
    fn token_literal(&self) -> String {
        match self {
            StatementEnum::Let(let_stmt) => let_stmt.token_literal(),
            StatementEnum::Return(return_stmt) => return_stmt.token_literal(),
            StatementEnum::Expression(expr_stmt) => expr_stmt.token_literal(),
            StatementEnum::Block(block_stmt) => block_stmt.token_literal(),
        }
    }
}

impl Display for StatementEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                StatementEnum::Let(let_stmt) => let_stmt.to_string(),
                StatementEnum::Return(return_stmt) => return_stmt.to_string(),
                StatementEnum::Expression(expr_stmt) => expr_stmt.to_string(),
                StatementEnum::Block(block_stmt) => block_stmt.to_string(),
            }
        )
    }
}

impl Display for ExpressionEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                ExpressionEnum::Identifier(idnt_expr) => idnt_expr.to_string(),
                ExpressionEnum::IntegerLiteral(int_expr) => int_expr.to_string(),
                ExpressionEnum::Prefix(prefix_expr) => prefix_expr.to_string(),
                ExpressionEnum::Infix(infix_expr) => infix_expr.to_string(),
                ExpressionEnum::Boolean(boolean_expr) => boolean_expr.to_string(),
                ExpressionEnum::If(if_expr) => if_expr.to_string(),
                ExpressionEnum::FnLiteral(fn_lit) => fn_lit.to_string(),
                ExpressionEnum::CallExpression(call_expr) => call_expr.to_string(),
            }
        )
    }
}

impl Statement for LetStatement {
    fn statement_node(&self) {
        todo!()
    }
}

impl Node for LetStatement {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
    }
}

impl Display for LetStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} = ", self.token_literal(), self.name)?;

        if let Some(value) = self.value.as_ref() {
            write!(f, "{}", value)?;
        }

        write!(f, ";")
    }
}

impl Statement for ReturnStatement {
    fn statement_node(&self) {
        todo!()
    }
}

impl Node for ReturnStatement {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
    }
}

impl Display for ReturnStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} = ", self.token_literal())?;

        if let Some(value) = self.return_value.as_ref() {
            write!(f, "{}", value)?;
        }

        write!(f, ";")
    }
}

impl Statement for ExpressionStatement {
    fn statement_node(&self) {
        todo!()
    }
}

impl Node for ExpressionStatement {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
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

impl Statement for BlockStatement {
    fn statement_node(&self) {
        todo!()
    }
}

impl Node for BlockStatement {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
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

impl Expression for Identifier {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for Identifier {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
    }
}

impl Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Expression for IntegerLiteral {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for IntegerLiteral {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
    }
}

impl Display for IntegerLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token.literal)
    }
}

impl Expression for PrefixExpression {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for PrefixExpression {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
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

impl Expression for InfixExpression {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for InfixExpression {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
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

impl Expression for BooleanExpression {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for BooleanExpression {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
    }
}

impl Display for BooleanExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token.literal)
    }
}

impl Expression for IfExpression {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for IfExpression {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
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

impl Expression for FnLiteral {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for FnLiteral {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
    }
}

impl Display for FnLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<String> = self
            .parameters
            .iter()
            .map(|param| param.to_string())
            .collect();

        write!(f, "{}", self.token_literal())?;
        write!(f, "(")?;
        write!(f, "{}", params.join(", "))?;
        write!(f, ") ")?;
        write!(f, "{}", self.body)?;

        Ok(())
    }
}

impl Expression for CallExpression {
    fn expression_node(&self) {
        todo!()
    }
}

impl Node for CallExpression {
    fn token_literal(&self) -> String {
        self.token.literal.clone()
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
            statements: vec![StatementEnum::Let(LetStatement {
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
                value: Some(ExpressionEnum::Identifier(Identifier {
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
