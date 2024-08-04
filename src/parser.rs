use crate::{
    ast::{self, Identifier, LetStatement, Program, StatementEnum},
    lexer::Lexer,
    token::{Token, TokenType},
};

struct Parser<'a> {
    l: &'a mut Lexer,
    cur_token: Token,
    peek_token: Token,
}

impl<'a> Parser<'a> {
    fn new(l: &'a mut Lexer) -> Self {
        let cur_token = l.next_token();
        let peek_token = l.next_token();

        Parser {
            l,
            cur_token,
            peek_token,
        }
    }

    fn next_token(&mut self) {
        self.cur_token = std::mem::replace(&mut self.peek_token, self.l.next_token());
    }

    fn parse_program(&mut self) -> Program {
        let mut program = ast::Program::new();

        while self.cur_token.token_type != TokenType::Eof {
            if let Some(stmt) = self.parse_statement() {
                program.statements.push(stmt);
            }

            self.next_token();
        }

        program
    }

    fn parse_statement(&mut self) -> Option<StatementEnum> {
        match self.cur_token.token_type {
            TokenType::Let => self.parse_let_statement(),
            _ => None,
        }
    }

    fn parse_let_statement(&mut self) -> Option<StatementEnum> {
        let let_token = self.cur_token.clone();

        if !self.expect_peek(TokenType::Ident) {
            return None;
        }

        let cur_token = self.cur_token.clone();
        let cur_token_literal = self.cur_token.literal.clone();
        let name = Identifier {
            token: cur_token,
            value: cur_token_literal,
        };

        if !self.expect_peek(TokenType::Assign) {
            return None;
        }

        while !self.cur_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Some(StatementEnum::LetStatement(LetStatement {
            token: let_token,
            name,
            value: None,
        }))
    }

    fn expect_peek(&mut self, tt: TokenType) -> bool {
        if self.peek_token_is(tt) {
            self.next_token();

            return true;
        }

        false
    }

    fn cur_token_is(&self, tt: TokenType) -> bool {
        return self.cur_token.token_type == tt;
    }

    fn peek_token_is(&self, tt: TokenType) -> bool {
        return self.peek_token.token_type == tt;
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{LetStatement, StatementEnum};

    use super::*;

    #[test]
    fn test_let_statements() {
        let input = "
            let x = 5;
            let y = 10;
            let foobar = 838383;
        "
        .to_string();

        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();

        if program.statements.len() != 3 {
            panic!(
                "program.statements does not contain 3 statements. Got {}",
                program.statements.len()
            );
        }

        let tests = ["x", "y", "foobar"];

        for (i, &expected_identifier) in tests.iter().enumerate() {
            let stmt = &program.statements[i];

            if let StatementEnum::LetStatement(stmt) = stmt {
                assert_eq!(
                    stmt.token.literal, "let",
                    "Expected token literal to be 'let'"
                );
                assert_eq!(
                    stmt.name.value, expected_identifier,
                    "stmt.name.value not {}. Got {}",
                    expected_identifier, stmt.name.value
                );
                assert_eq!(
                    stmt.name.token.literal, expected_identifier,
                    "stmt.name.token.literal not {}. Got {}",
                    expected_identifier, stmt.name.value
                );
            } else {
                panic!("Statement is not a let statement");
            }
        }
    }
}
