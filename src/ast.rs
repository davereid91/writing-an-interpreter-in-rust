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

pub enum StatementEnum {
    LetStatement(LetStatement),
    ReturnStatement(ReturnStatement),
    ExpressionStatement(ExpressionStatement),
}

pub enum ExpressionEnum {
    Identifier(Identifier),
    IntegerLiteral(IntegerLiteral),
}

pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Option<ExpressionEnum>,
}

pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Option<ExpressionEnum>,
}

pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Option<ExpressionEnum>,
}

pub struct Identifier {
    pub token: Token,
    pub value: String,
}

pub struct IntegerLiteral {
    pub token: Token,
    pub value: i64,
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
            StatementEnum::LetStatement(let_stmt) => let_stmt.token_literal(),
            StatementEnum::ReturnStatement(return_stmt) => return_stmt.token_literal(),
            StatementEnum::ExpressionStatement(expr_stmt) => expr_stmt.token_literal(),
        }
    }
}

impl Display for StatementEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                StatementEnum::LetStatement(let_stmt) => let_stmt.to_string(),
                StatementEnum::ReturnStatement(return_stmt) => return_stmt.to_string(),
                StatementEnum::ExpressionStatement(expr_stmt) => expr_stmt.to_string(),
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
        if let Some(value) = self.expression.as_ref() {
            write!(f, "{}", value)?;
        }

        write!(f, "")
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

#[cfg(test)]
mod tests {
    use crate::token::TokenType;

    use super::*;

    #[test]
    fn test_string() {
        let program = Program {
            statements: vec![StatementEnum::LetStatement(LetStatement {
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
        // let input = "
        //     let x = 5;
        //     let y = 10;
        //     let foobar = 838383;
        // "
        // .to_string();
        //
        // let mut l = Lexer::new(input);
        // let mut p = Parser::new(&mut l);
        //
        // let program = p.parse_program();
        // check_parser_errors(&p);
        //
        // if program.statements.len() != 3 {
        //     panic!(
        //         "program.statements does not contain 3 statements. Got {}",
        //         program.statements.len()
        //     );
        // }
        //
        // let tests = ["x", "y", "foobar"];
        //
        // for (i, &expected_identifier) in tests.iter().enumerate() {
        //     let stmt = &program.statements[i];
        //
        //     if let StatementEnum::LetStatement(stmt) = stmt {
        //         assert_eq!(
        //             stmt.token_literal(), "let",
        //             "Expected token literal to be 'let'"
        //         );
        //         assert_eq!(
        //             stmt.name.value, expected_identifier,
        //             "stmt.name.value not {}. Got {}",
        //             expected_identifier, stmt.name.value
        //         );
        //         assert_eq!(
        //             stmt.name.token.literal, expected_identifier,
        //             "stmt.name.token.literal not {}. Got {}",
        //             expected_identifier, stmt.name.value
        //         );
        //     } else {
        //         panic!("Statement is not a let statement");
        //     }
        // }
    }
}
