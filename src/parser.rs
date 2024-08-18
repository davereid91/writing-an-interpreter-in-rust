use std::collections::HashMap;

use crate::{
    ast::{
        self, BlockStatement, BooleanExpression, CallExpression, ExpressionEnum,
        ExpressionStatement, FnLiteral, Identifier, IfExpression, InfixExpression, IntegerLiteral,
        LetStatement, PrefixExpression, Program, ReturnStatement, StatementEnum,
    },
    lexer::Lexer,
    token::{Token, TokenType},
};

#[derive(Debug, Clone, Eq, PartialEq)]
enum Precedence {
    Lowest,
    Equals,      // ==
    LessGreater, // > or <
    Sum,         // +
    Product,     // *
    Prefix,      // -x or !x
    Call,        // my_function(x)
}

impl Precedence {
    fn enum_index(&self) -> u8 {
        match self {
            Precedence::Lowest => 1,
            Precedence::Equals => 2,
            Precedence::LessGreater => 3,
            Precedence::Sum => 4,
            Precedence::Product => 5,
            Precedence::Prefix => 6,
            Precedence::Call => 7,
        }
    }
}

impl Ord for Precedence {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.enum_index().cmp(&other.enum_index())
    }
}

impl PartialOrd for Precedence {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl From<&TokenType> for Precedence {
    fn from(tt: &TokenType) -> Self {
        match tt {
            TokenType::Eq | TokenType::NotEq => Self::Equals,
            TokenType::Lt | TokenType::Gt => Self::LessGreater,
            TokenType::Plus | TokenType::Minus => Self::Sum,
            TokenType::Slash | TokenType::Asterisk => Self::Product,
            TokenType::LParen => Self::Call,
            _ => Self::Lowest,
        }
    }
}

enum PrefixParseFn {
    ParseIdentifier,
    ParseIntegerLiteral,
    ParsePrefixExpression,
    ParseBoolean,
    ParseGroupedExpression,
    ParseIfExpression,
    ParseFnLiteral,
}

#[derive(Clone)]
enum InfixParseFn {
    ParseInfixExpression,
    ParseCallExpression,
}

struct Parser<'a> {
    l: &'a mut Lexer,
    cur_token: Token,
    peek_token: Token,
    errors: Vec<String>,
    prefix_parse_fns: HashMap<TokenType, PrefixParseFn>,
    infix_parse_fns: HashMap<TokenType, InfixParseFn>,
}

impl<'a> Parser<'a> {
    fn new(l: &'a mut Lexer) -> Self {
        let cur_token = l.next_token();
        let peek_token = l.next_token();

        let mut p = Parser {
            l,
            cur_token,
            peek_token,
            errors: Vec::new(),
            prefix_parse_fns: HashMap::new(),
            infix_parse_fns: HashMap::new(),
        };

        p.register_prefix(TokenType::Ident, PrefixParseFn::ParseIdentifier);
        p.register_prefix(TokenType::Int, PrefixParseFn::ParseIntegerLiteral);
        p.register_prefix(TokenType::Bang, PrefixParseFn::ParsePrefixExpression);
        p.register_prefix(TokenType::Minus, PrefixParseFn::ParsePrefixExpression);
        p.register_prefix(TokenType::True, PrefixParseFn::ParseBoolean);
        p.register_prefix(TokenType::False, PrefixParseFn::ParseBoolean);
        p.register_prefix(TokenType::LParen, PrefixParseFn::ParseGroupedExpression);
        p.register_prefix(TokenType::If, PrefixParseFn::ParseIfExpression);
        p.register_prefix(TokenType::Function, PrefixParseFn::ParseFnLiteral);

        p.register_infix(TokenType::Plus, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Minus, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Slash, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Asterisk, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Eq, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::NotEq, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Lt, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Gt, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::LParen, InfixParseFn::ParseCallExpression);

        p
    }

    fn errors(&self) -> &Vec<String> {
        &self.errors
    }

    fn next_token(&mut self) {
        self.cur_token = std::mem::replace(&mut self.peek_token, self.l.next_token());
    }

    fn parse_identifier(&self) -> ExpressionEnum {
        ExpressionEnum::Identifier(Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        })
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
            TokenType::Return => self.parse_return_statement(),
            _ => self.parse_expression_statement(),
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

        Some(StatementEnum::Let(LetStatement {
            token: let_token,
            name,
            value: None,
        }))
    }

    fn parse_return_statement(&mut self) -> Option<StatementEnum> {
        let return_token = self.cur_token.clone();

        self.next_token();

        while !self.cur_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Some(StatementEnum::Return(ReturnStatement {
            token: return_token,
            return_value: None,
        }))
    }

    fn parse_expression_statement(&mut self) -> Option<StatementEnum> {
        let expr_token = self.cur_token.clone();
        let expr = self.parse_expression(Precedence::Lowest.enum_index());

        if self.peek_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Some(StatementEnum::Expression(ExpressionStatement {
            token: expr_token,
            expression: expr,
        }))
    }

    fn expect_peek(&mut self, tt: TokenType) -> bool {
        if self.peek_token_is(tt) {
            self.next_token();

            return true;
        }

        self.peek_error(tt);

        false
    }

    fn cur_token_is(&self, tt: TokenType) -> bool {
        self.cur_token.token_type == tt
    }

    fn peek_token_is(&self, tt: TokenType) -> bool {
        self.peek_token.token_type == tt
    }

    fn peek_error(&mut self, tt: TokenType) {
        let msg = format!(
            "Expected next token to be {:?}, got {:?} instead",
            tt, self.peek_token.token_type
        );
        self.errors.push(msg);
    }

    fn peek_precedence(&self) -> u8 {
        Precedence::from(&self.peek_token.token_type).enum_index()
    }

    fn cur_precedence(&self) -> u8 {
        Precedence::from(&self.cur_token.token_type).enum_index()
    }

    fn register_prefix(&mut self, tt: TokenType, fnc: PrefixParseFn) {
        self.prefix_parse_fns.insert(tt, fnc);
    }

    fn register_infix(&mut self, tt: TokenType, fnc: InfixParseFn) {
        self.infix_parse_fns.insert(tt, fnc);
    }

    fn parse_expression(&mut self, precedence: u8) -> Option<ExpressionEnum> {
        let prefix = self.prefix_parse_fns.get(&self.cur_token.token_type);

        let mut left_expr = match prefix {
            Some(prefix_parse_fn) => match prefix_parse_fn {
                PrefixParseFn::ParseIdentifier => Some(self.parse_identifier()),
                PrefixParseFn::ParseIntegerLiteral => self.parse_integer_literal(),
                PrefixParseFn::ParsePrefixExpression => Some(self.parse_prefix_expression()),
                PrefixParseFn::ParseBoolean => Some(self.parse_boolean()),
                PrefixParseFn::ParseGroupedExpression => self.parse_grouped_expression(),
                PrefixParseFn::ParseIfExpression => self.parse_if_expression(),
                PrefixParseFn::ParseFnLiteral => self.parse_function_literal(),
            },
            None => {
                self.no_prefix_parse_fn_error(self.cur_token.token_type);
                return None;
            }
        };

        while !self.peek_token_is(TokenType::Semicolon) && precedence < self.peek_precedence() {
            let infix = self
                .infix_parse_fns
                .get(&self.peek_token.token_type)
                .cloned();

            if infix.is_none() {
                return left_expr;
            }

            self.next_token();

            left_expr = match infix {
                Some(infix) => match infix {
                    InfixParseFn::ParseInfixExpression => {
                        Some(self.parse_infix_expression(left_expr))
                    }
                    InfixParseFn::ParseCallExpression => {
                        Some(self.parse_call_expression(left_expr))
                    }
                },
                None => panic!("Should not make it here as we already check if infix is none"),
            }
        }

        left_expr
    }

    fn parse_integer_literal(&mut self) -> Option<ExpressionEnum> {
        let int_literal_token = self.cur_token.clone();
        let value = self.cur_token.literal.parse::<i64>();

        match value {
            Ok(int) => Some(ExpressionEnum::IntegerLiteral(IntegerLiteral {
                token: int_literal_token,
                value: int,
            })),
            Err(_) => {
                let msg = format!("could not parse {} as integer", self.cur_token.literal);
                self.errors.push(msg);
                None
            }
        }
    }

    fn parse_prefix_expression(&mut self) -> ExpressionEnum {
        let prefix_expr_token = self.cur_token.clone();
        let operator = self.cur_token.literal.clone();

        self.next_token();

        ExpressionEnum::Prefix(PrefixExpression {
            token: prefix_expr_token,
            operator,
            right: Box::new(self.parse_expression(Precedence::Prefix.enum_index())),
        })
    }

    fn parse_call_expression(&mut self, function: Option<ExpressionEnum>) -> ExpressionEnum {
        ExpressionEnum::CallExpression(CallExpression {
            token: self.cur_token.clone(),
            function: Box::new(function),
            arguments: self.parse_call_arguments(),
        })
    }

    fn parse_call_arguments(&mut self) -> Option<Vec<ExpressionEnum>> {
        let mut args: Vec<ExpressionEnum> = Vec::new();

        if self.peek_token_is(TokenType::RParen) {
            self.next_token();
            return Some(args);
        }

        self.next_token();
        args.push(self.parse_expression(Precedence::Lowest.enum_index())?);

        while self.peek_token_is(TokenType::Comma) {
            self.next_token();
            self.next_token();
            args.push(self.parse_expression(Precedence::Lowest.enum_index())?);
        }

        if !self.expect_peek(TokenType::RParen) {
            return None;
        }

        Some(args)
    }

    fn parse_boolean(&self) -> ExpressionEnum {
        ExpressionEnum::Boolean(BooleanExpression {
            token: self.cur_token.clone(),
            value: self.cur_token_is(TokenType::True),
        })
    }

    fn parse_infix_expression(&mut self, left: Option<ExpressionEnum>) -> ExpressionEnum {
        let infix_expr_token = self.cur_token.clone();
        let operator = self.cur_token.literal.clone();
        let precedence = self.cur_precedence();

        self.next_token();

        ExpressionEnum::Infix(InfixExpression {
            token: infix_expr_token,
            left: Box::new(left),
            operator,
            right: Box::new(self.parse_expression(precedence)),
        })
    }

    fn parse_grouped_expression(&mut self) -> Option<ExpressionEnum> {
        self.next_token();

        let exp = self.parse_expression(Precedence::Lowest.enum_index());

        if !self.expect_peek(TokenType::RParen) {
            return None;
        }

        exp
    }

    fn parse_if_expression(&mut self) -> Option<ExpressionEnum> {
        let if_token = self.cur_token.clone();

        if !self.expect_peek(TokenType::LParen) {
            return None;
        }

        self.next_token();

        let condition = self.parse_expression(Precedence::Lowest.enum_index());

        if !self.expect_peek(TokenType::RParen) {
            return None;
        }

        if !self.expect_peek(TokenType::LBrace) {
            return None;
        }

        let consequence = self.parse_block_statement();
        let mut alternative = None;

        if self.peek_token_is(TokenType::Else) {
            self.next_token();

            if !self.expect_peek(TokenType::LBrace) {
                return None;
            }

            alternative = Some(self.parse_block_statement())
        }

        Some(ExpressionEnum::If(IfExpression {
            token: if_token,
            condition: Box::new(condition),
            consequence,
            alternative,
        }))
    }

    fn parse_block_statement(&mut self) -> BlockStatement {
        let block_token = self.cur_token.clone();
        let mut statements = Vec::new();

        self.next_token();

        while !self.cur_token_is(TokenType::RBrace) && !self.cur_token_is(TokenType::Eof) {
            if let Some(stmt) = self.parse_statement() {
                statements.push(stmt);
            }

            self.next_token();
        }

        BlockStatement {
            token: block_token,
            statements,
        }
    }

    fn parse_function_literal(&mut self) -> Option<ExpressionEnum> {
        let fn_lit_token = self.cur_token.clone();

        if !self.expect_peek(TokenType::LParen) {
            return None;
        }

        let parameters = self.parse_function_parameters()?;

        if !self.expect_peek(TokenType::LBrace) {
            return None;
        }

        let body = self.parse_block_statement();

        Some(ExpressionEnum::FnLiteral(FnLiteral {
            token: fn_lit_token,
            parameters,
            body,
        }))
    }

    fn parse_function_parameters(&mut self) -> Option<Vec<Identifier>> {
        let mut identifiers = Vec::new();

        if self.peek_token_is(TokenType::RParen) {
            self.next_token();
            return Some(identifiers);
        }

        self.next_token();

        identifiers.push(Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        });

        while self.peek_token_is(TokenType::Comma) {
            self.next_token();
            self.next_token();

            identifiers.push(Identifier {
                token: self.cur_token.clone(),
                value: self.cur_token.literal.clone(),
            });
        }

        if !self.expect_peek(TokenType::RParen) {
            return None;
        }

        Some(identifiers)
    }

    fn no_prefix_parse_fn_error(&mut self, tt: TokenType) {
        let msg = format!("no prefix parse function for {tt:?} found");
        self.errors.push(msg);
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;

    use ast::Node;

    use crate::ast::StatementEnum;

    use super::*;

    // #[test]
    // fn test_let_statements() {
    //     struct Test<'a> {
    //         input: &'a str,
    //         expected_identifier: &'a str,
    //         expected_value: &'a dyn Any,
    //     }
    //
    //     let tests = [
    //         Test {
    //             input: "let x = 5;",
    //             expected_identifier: "x",
    //             expected_value: &5,
    //         },
    //         Test {
    //             input: "let y = 10;",
    //             expected_identifier: "y",
    //             expected_value: &10,
    //         },
    //         Test {
    //             input: "let foobar = 838383;",
    //             expected_identifier: "foobar",
    //             expected_value: &838383,
    //         },
    //     ];
    //
    //     for test in tests {
    //         let mut l = Lexer::new(test.input.to_string());
    //         let mut p = Parser::new(&mut l);
    //
    //         let program = p.parse_program();
    //         check_parser_errors(&p);
    //
    //         if program.statements.len() != 1 {
    //             panic!(
    //                 "program.statements does not contain 1 statements. Got {}",
    //                 program.statements.len()
    //             );
    //         }
    //
    //         let stmt = &program.statements[0];
    //
    //         match &program.statements[0] {
    //             StatementEnum::LetStatement(let_stmt) => {
    //                 if !test_let_statement(stmt, test.expected_identifier) {
    //                     panic!("Failed on test_let_statement");
    //                 }
    //
    //                 if !test_literal_expr(&let_stmt.value, test.expected_value) {
    //                     panic!("Failed on test_literal_expr");
    //                 }
    //             }
    //             _ => panic!("program.statements[0] is not a LetStatement"),
    //         }
    //     }
    // }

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
        check_parser_errors(&p);

        if program.statements.len() != 3 {
            panic!(
                "program.statements does not contain 3 statements. Got {}",
                program.statements.len()
            );
        }

        let tests = ["x", "y", "foobar"];

        for (i, &expected_identifier) in tests.iter().enumerate() {
            let stmt = &program.statements[i];

            if let StatementEnum::Let(stmt) = stmt {
                assert_eq!(
                    stmt.token_literal(),
                    "let",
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

    #[test]
    fn test_return_statements() {
        let input = "
            return 5;
            return 10;
            return 993322;
        "
        .to_string();

        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 3 {
            panic!(
                "program.statements does not contain 3 statements. Got {}",
                program.statements.len()
            );
        }

        for stmt in program.statements {
            if let StatementEnum::Return(stmt) = stmt {
                assert_eq!(
                    stmt.token_literal(),
                    "return",
                    "Expected token literal to be 'return'"
                );
            } else {
                panic!("Statement is not a return statement");
            }
        }
    }

    #[test]
    fn test_identifier_expr() {
        let input = "foobar;".to_string();

        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 1 {
            panic!(
                "program.statements does not contain 1 statement. Got {}",
                program.statements.len()
            );
        }

        let stmt = &program.statements[0];

        match stmt {
            StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                Some(expr) => match expr {
                    ExpressionEnum::Identifier(ident) => {
                        assert_eq!(
                            ident.value, "foobar",
                            "ident.value not 'foobar'. Got {}",
                            ident.value
                        );
                        assert_eq!(
                            ident.token_literal(),
                            "foobar",
                            "ident.token_literal not 'foobar'. Got {}",
                            ident.token_literal()
                        );
                    }
                    other => panic!("exp not an Identifier. Got {}", other),
                },
                None => panic!("expr_stmt.expression is empty"),
            },
            other => panic!(
                "program.statements[0] is not an ExpressionStatement. Got {}",
                other
            ),
        }
    }

    #[test]
    fn test_integer_expr() {
        let input = "5;".to_string();

        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 1 {
            panic!(
                "program.statements does not contain 1 statement. Got {}",
                program.statements.len()
            );
        }

        let stmt = &program.statements[0];

        match stmt {
            StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                Some(expr) => match expr {
                    ExpressionEnum::IntegerLiteral(int_expr) => {
                        assert_eq!(
                            int_expr.value, 5,
                            "int_expr.value not {}. Got {}",
                            5, int_expr.value
                        );
                        assert_eq!(
                            int_expr.token_literal(),
                            "5",
                            "ident.token_literal not '5'. Got {}",
                            int_expr.token_literal()
                        );
                    }
                    other => panic!("exp not an IntegerLiteral. Got {}", other),
                },
                None => panic!("expr_stmt.expression is empty"),
            },
            other => panic!(
                "program.statements[0] is not an ExpressionStatement. Got {}",
                other
            ),
        }
    }

    #[test]
    fn test_boolean_expr() {
        struct Test {
            input: String,
            expected_bool: bool,
        }

        let tests = [
            Test {
                input: "true;".to_string(),
                expected_bool: true,
            },
            Test {
                input: "false;".to_string(),
                expected_bool: false,
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input);
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            if program.statements.len() != 1 {
                panic!(
                    "program.statements does not contain 1 statement. Got {}",
                    program.statements.len()
                );
            }

            let stmt = &program.statements[0];

            match stmt {
                StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                    Some(expr_enum) => match expr_enum {
                        ExpressionEnum::Boolean(bool_expr) => {
                            assert_eq!(
                                bool_expr.value, test.expected_bool,
                                "bool_expr.value is not {}. Got {}",
                                test.expected_bool, bool_expr.value
                            );
                        }
                        _ => panic!("expr_enum is not a boolean expression"),
                    },
                    None => panic!("expr_stmt.expression is None"),
                },
                _ => panic!("program.statements[0] is not an ExpressionStatement"),
            };
        }
    }

    #[test]
    fn parsing_prefix_expr() {
        struct PrefixTests<'a> {
            input: &'a str,
            operator: &'a str,
            value: &'a dyn Any,
        }

        let tests = [
            PrefixTests {
                input: "!5;",
                operator: "!",
                value: &5,
            },
            PrefixTests {
                input: "-15;",
                operator: "-",
                value: &15,
            },
            PrefixTests {
                input: "!true;",
                operator: "!",
                value: &true,
            },
            PrefixTests {
                input: "!false",
                operator: "!",
                value: &false,
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input.to_string());
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            if program.statements.len() != 1 {
                panic!(
                    "program.statements does not contain 1 statement. Got {}",
                    program.statements.len()
                );
            }

            let stmt = &program.statements[0];

            match stmt {
                StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                    Some(expr) => match expr {
                        ExpressionEnum::Prefix(prefix_expr) => {
                            assert_eq!(
                                prefix_expr.operator, test.operator,
                                "prefix_expr.operator not '{}'. Got {}",
                                test.operator, prefix_expr.operator
                            );

                            assert!(
                                test_literal_expr(&prefix_expr.right, test.value),
                                "Not a valid literal_expr"
                            );
                        }
                        other => panic!("exp not an PrefixExpression. Got {}", other),
                    },
                    None => panic!("expr_stmt.expression is empty"),
                },
                other => panic!(
                    "program.statements[0] is not an ExpressionStatement. Got {}",
                    other
                ),
            }
        }
    }

    #[test]
    fn parsing_infix_expr() {
        struct InfixTests<'a> {
            input: &'a str,
            left_value: &'a dyn Any,
            operator: &'a str,
            right_value: &'a dyn Any,
        }

        let tests = [
            InfixTests {
                input: "5 + 5;",
                left_value: &5,
                operator: "+",
                right_value: &5,
            },
            InfixTests {
                input: "5 - 5;",
                left_value: &5,
                operator: "-",
                right_value: &5,
            },
            InfixTests {
                input: "5 * 5;",
                left_value: &5,
                operator: "*",
                right_value: &5,
            },
            InfixTests {
                input: "5 / 5;",
                left_value: &5,
                operator: "/",
                right_value: &5,
            },
            InfixTests {
                input: "5 > 5;",
                left_value: &5,
                operator: ">",
                right_value: &5,
            },
            InfixTests {
                input: "5 < 5;",
                left_value: &5,
                operator: "<",
                right_value: &5,
            },
            InfixTests {
                input: "5 == 5;",
                left_value: &5,
                operator: "==",
                right_value: &5,
            },
            InfixTests {
                input: "5 != 5;",
                left_value: &5,
                operator: "!=",
                right_value: &5,
            },
            InfixTests {
                input: "true == true",
                left_value: &true,
                operator: "==",
                right_value: &true,
            },
            InfixTests {
                input: "true != false",
                left_value: &true,
                operator: "!=",
                right_value: &false,
            },
            InfixTests {
                input: "false == false",
                left_value: &false,
                operator: "==",
                right_value: &false,
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input.to_string());
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            if program.statements.len() != 1 {
                panic!(
                    "program.statements does not contain 1 statement. Got {}",
                    program.statements.len()
                );
            }

            let stmt = &program.statements[0];

            match stmt {
                StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                    Some(expr_enum) => match expr_enum {
                        ExpressionEnum::Infix(infix_expr) => assert!(test_infix_expr(
                            infix_expr,
                            test.left_value,
                            test.operator,
                            test.right_value
                        )),
                        unknown => panic!("expr_stmt is not an Infix expression. Got {}", unknown),
                    },
                    None => panic!("expr_stmt.expression is None"),
                },
                unknown => panic!(
                    "program.statements[0] is not an expression statement. Got {}",
                    unknown
                ),
            }
        }
    }

    #[test]
    fn operator_precedence_parsing() {
        struct Tests<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let tests = [
            Tests {
                input: "-a * b",
                expected: "((-a) * b)",
            },
            Tests {
                input: "!-a",
                expected: "(!(-a))",
            },
            Tests {
                input: "a + b + c",
                expected: "((a + b) + c)",
            },
            Tests {
                input: "a + b - c",
                expected: "((a + b) - c)",
            },
            Tests {
                input: "a * b * c",
                expected: "((a * b) * c)",
            },
            Tests {
                input: "a * b / c",
                expected: "((a * b) / c)",
            },
            Tests {
                input: "a + b / c",
                expected: "(a + (b / c))",
            },
            Tests {
                input: "a + b * c + d / e - f",
                expected: "(((a + (b * c)) + (d / e)) - f)",
            },
            Tests {
                input: "3 + 4; -5 * 5",
                expected: "(3 + 4)((-5) * 5)",
            },
            Tests {
                input: "5 > 4 == 3 < 4",
                expected: "((5 > 4) == (3 < 4))",
            },
            Tests {
                input: "5 < 4 != 3 > 4",
                expected: "((5 < 4) != (3 > 4))",
            },
            Tests {
                input: "3 + 4 * 5 == 3 * 1 + 4 * 5",
                expected: "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
            },
            Tests {
                input: "true",
                expected: "true",
            },
            Tests {
                input: "false",
                expected: "false",
            },
            Tests {
                input: "3 > 5 == false",
                expected: "((3 > 5) == false)",
            },
            Tests {
                input: "3 < 5 == true",
                expected: "((3 < 5) == true)",
            },
            Tests {
                input: "1 + (2 + 3) + 4",
                expected: "((1 + (2 + 3)) + 4)",
            },
            Tests {
                input: "(5 + 5) * 2",
                expected: "((5 + 5) * 2)",
            },
            Tests {
                input: "2 / (5 + 5)",
                expected: "(2 / (5 + 5))",
            },
            Tests {
                input: "-(5 + 5)",
                expected: "(-(5 + 5))",
            },
            Tests {
                input: "!(true == true)",
                expected: "(!(true == true))",
            },
            Tests {
                input: "a + add(b * c) + d",
                expected: "((a + add((b * c))) + d)",
            },
            Tests {
                input: "add(a, b, 1, 2 * 3, 4 + 5, add(6, 7 * 8))",
                expected: "add(a, b, 1, (2 * 3), (4 + 5), add(6, (7 * 8)))",
            },
            Tests {
                input: "add(a + b + c * d / f + g)",
                expected: "add((((a + b) + ((c * d) / f)) + g))",
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input.to_string());
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            let actual = program.to_string();
            assert_eq!(actual, test.expected)
        }
    }

    #[test]
    fn test_if_expr() {
        let input = "if (x < y) { x }".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 1 {
            panic!(
                "program.statements does not contain 1 statement. Got {}",
                program.statements.len()
            );
        }

        let stmt = &program.statements[0];

        match stmt {
            StatementEnum::Expression(expr_stmt) => {
                match &expr_stmt.expression {
                    Some(expr_enum) => match expr_enum {
                        ExpressionEnum::If(if_expr) => {
                            match &*if_expr.condition {
                                Some(expr_enum) => match expr_enum {
                                    ExpressionEnum::Infix(infix_expr) => {
                                        assert!(test_infix_expr(infix_expr, &"x", "<", &"y"))
                                    }
                                    unknown => panic!(
                                        "if_expr.condition is not an Infix expression. Got {}",
                                        unknown
                                    ),
                                },
                                None => panic!("if_expr.condition is None"),
                            }

                            assert_eq!(if_expr.consequence.statements.len(), 1);

                            let consequence = &if_expr.consequence.statements[0];

                            match &consequence {
                                StatementEnum::Expression(consequence) => {
                                    match &consequence.expression {
                                    Some(consequence) => match consequence {
                                        ExpressionEnum::Identifier(ident) => assert!(test_identifier(ident, "x")),
                                        unknown => panic!("consequence.expression is not an Identifier. Got {}", unknown)
                                    }
                                    None => panic!("consequence.expression is None")
                                }
                                }
                                unknown => panic!(
                                    "consequence is not an expression statement. Got {}",
                                    unknown
                                ),
                            }

                            if let Some(alternative) = &if_expr.alternative {
                                panic!(
                                    "if_expr.alternative.statements was not nil. Got {}",
                                    alternative
                                );
                            }
                        }
                        unknown => panic!("expr_enum is not an IfExpression. Got {}", unknown),
                    },
                    None => panic!("expr_stmt.expression is None"),
                }
            }
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_if_else_expr() {
        let input = "if (x < y) { x } else { y }".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 1 {
            panic!(
                "program.statements does not contain 1 statement. Got {}",
                program.statements.len()
            );
        }

        let stmt = &program.statements[0];

        match stmt {
            StatementEnum::Expression(expr_stmt) => {
                match &expr_stmt.expression {
                    Some(expr_enum) => match expr_enum {
                        ExpressionEnum::If(if_expr) => {
                            match &*if_expr.condition {
                                Some(expr_enum) => match expr_enum {
                                    ExpressionEnum::Infix(infix_expr) => {
                                        assert!(test_infix_expr(infix_expr, &"x", "<", &"y"))
                                    }
                                    unknown => panic!(
                                        "if_expr.condition is not an Infix expression. Got {}",
                                        unknown
                                    ),
                                },
                                None => panic!("if_expr.condition is None"),
                            }

                            assert_eq!(if_expr.consequence.statements.len(), 1);

                            let consequence = &if_expr.consequence.statements[0];

                            match &consequence {
                                StatementEnum::Expression(consequence) => {
                                    match &consequence.expression {
                                    Some(consequence) => match consequence {
                                        ExpressionEnum::Identifier(ident) => assert!(test_identifier(ident, "x")),
                                        unknown => panic!("consequence.expression is not an Identifier. Got {}", unknown)
                                    }
                                    None => panic!("consequence.expression is None")
                                }
                                }
                                unknown => panic!(
                                    "consequence is not an expression statement. Got {}",
                                    unknown
                                ),
                            }

                            match &if_expr.alternative {
                                Some(block_stmt) => {
                                    assert_eq!(block_stmt.statements.len(), 1);

                                    let alternative = &block_stmt.statements[0];

                                    match &alternative {
                            StatementEnum::Expression(alternative) => {
                                match &alternative.expression {
                                    Some(alternative) => match alternative {
                                        ExpressionEnum::Identifier(ident) => assert!(test_identifier(ident, "y")),
                                        unknown => panic!("alternative.expression is not an Identifier. Got {}", unknown)
                                    }
                                    None => panic!("alternative.expression is None")
                                }
                            },
                                unknown => panic!("alternative is not an expression statement. Got {}", unknown),
                        }
                                }
                                None => panic!("if_expr.alternative was None"),
                            }
                        }
                        unknown => panic!("expr_enum is not an IfExpression. Got {}", unknown),
                    },
                    None => panic!("expr_stmt.expression is None"),
                }
            }
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_function_literal_parsing() {
        let input = "fn(x, y) { x + y }".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 1 {
            panic!(
                "program.statements does not contain 1 statement. Got {}",
                program.statements.len()
            );
        }

        let stmt = &program.statements[0];

        match stmt {
            StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                Some(expr_enum) => match expr_enum {
                    ExpressionEnum::FnLiteral(fn_lit) => {
                        assert_eq!(fn_lit.parameters.len(), 2);
                        assert!(test_identifier(&fn_lit.parameters[0], "x"));
                        assert!(test_identifier(&fn_lit.parameters[1], "y"));

                        assert_eq!(fn_lit.body.statements.len(), 1);

                        match &fn_lit.body.statements[0] {
                            StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                                Some(expr_enum) => match expr_enum {
                                    ExpressionEnum::Infix(infix_expr) => test_infix_expr(infix_expr, &"x", "+", &"y"),
                                    unknown => panic!("fn_lit.body.statements[0] is not an Infix expression. Got {}", unknown)
                                }
                                None => panic!("fn_lit.body.statements[0] is None")
                            }
                            unknown => panic!(
                                "function body stmt is not an expression statement. Got {}",
                                unknown
                            ),
                        };
                    }
                    unknown => panic!("expr_enum is not an FnLiteral. Got {}", unknown),
                },
                None => panic!("expr_stmt.expression is None"),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_function_parameter_parsing() {
        struct Test<'a> {
            input: String,
            expected_params: Vec<&'a str>,
        }

        let tests = [
            Test {
                input: "fn() {};".to_string(),
                expected_params: vec![],
            },
            Test {
                input: "fn(x) {};".to_string(),
                expected_params: vec!["x"],
            },
            Test {
                input: "fn(x, y, z) {};".to_string(),
                expected_params: vec!["x", "y", "z"],
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input);
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            let stmt = &program.statements[0];

            match stmt {
                StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                    Some(expr_enum) => match expr_enum {
                        ExpressionEnum::FnLiteral(fn_lit) => {
                            assert_eq!(fn_lit.parameters.len(), test.expected_params.len());

                            for (i, ident) in test.expected_params.iter().enumerate() {
                                assert!(test_identifier(&fn_lit.parameters[i], ident));
                            }
                        }
                        unknown => panic!("expr_enum is not an FnLiteral. Got {}", unknown),
                    },
                    None => panic!("expr_stmt.expression is None"),
                },
                unknown => panic!(
                    "program.statements[0] is not an expression statement. Got {}",
                    unknown
                ),
            }
        }
    }

    #[test]
    fn test_call_expression_parsing() {
        let input = "add(1, 2 * 3, 4 + 5)".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        if program.statements.len() != 1 {
            panic!(
                "program.statements does not contain 1 statement. Got {}",
                program.statements.len()
            );
        }

        let stmt = &program.statements[0];

        match stmt {
            StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                Some(expr_enum) => match expr_enum {
                    ExpressionEnum::CallExpression(call_expr) => match &*call_expr.function {
                        Some(call_fn) => match call_fn {
                            ExpressionEnum::Identifier(identifier) => {
                                assert!(test_identifier(identifier, "add"));
                                assert_eq!(call_expr.arguments.as_ref().unwrap().len(), 3);

                                #[rustfmt::skip]
                            match &call_expr.arguments.as_ref().unwrap()[0] {
                                ExpressionEnum::IntegerLiteral(il) => assert!(test_integer_literal(il, 1)),
                                unknown => panic!("call_expr.arguments[0] is not an IntegerLiteral. Got {}", unknown)
                            };

                                #[rustfmt::skip]
                            match &call_expr.arguments.as_ref().unwrap()[1] {
                                ExpressionEnum::Infix(infix_expr) => assert!(test_infix_expr(infix_expr, &2, "*", &3)),
                                unknown => panic!("call_expr.arguments[1] is not an InfixExpression. Got {}", unknown)
                            };

                                #[rustfmt::skip]
                            match &call_expr.arguments.as_ref().unwrap()[2] {
                                ExpressionEnum::Infix(infix_expr) => assert!(test_infix_expr(infix_expr, &4, "+", &5)),
                                unknown => panic!("call_expr.arguments[2] is not an InfixExpression. Got {}", unknown)
                            };
                            }
                            unknown => {
                                panic!("call_expr.function is not an Identifier. Got {}", unknown)
                            }
                        },
                        None => panic!("call_expr.function is None"),
                    },
                    unknown => panic!("expr_enum is not an CallExpression. Got {}", unknown),
                },
                None => panic!("expr_stmt.expression is None"),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_call_expression_parameter_parsing() {
        struct Test<'a> {
            input: String,
            expected_ident: &'a str,
            expected_params: Vec<&'a str>,
        }

        let tests = [
            Test {
                input: "add();".to_string(),
                expected_ident: "add",
                expected_params: vec![],
            },
            Test {
                input: "add(1);".to_string(),
                expected_ident: "add",
                expected_params: vec!["1"],
            },
            Test {
                input: "add(1, 2 * 3, 4 + 5);".to_string(),
                expected_ident: "add",
                expected_params: vec!["1", "(2 * 3)", "(4 + 5)"],
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input);
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            let stmt = &program.statements[0];

            match stmt {
                StatementEnum::Expression(expr_stmt) => match &expr_stmt.expression {
                    Some(expr_enum) => match expr_enum {
                        ExpressionEnum::CallExpression(call_expr) => {
                            #[rustfmt::skip]
                            match &*call_expr.function {
                                Some(call_fn) => match call_fn {
                                    ExpressionEnum::Identifier(ident) => assert!(test_identifier(ident, test.expected_ident)),
                                    unknown => panic!("call_expr.function is not an Identifier. Got {}", unknown)
                                },
                                None => panic!("call_expr.function is None")
                            };

                            assert_eq!(
                                call_expr.arguments.as_ref().unwrap().len(),
                                test.expected_params.len()
                            );

                            for (i, arg) in test.expected_params.iter().enumerate() {
                                assert_eq!(
                                    &call_expr.arguments.as_ref().unwrap()[i].to_string(),
                                    arg
                                );
                            }
                        }
                        unknown => panic!("expr_enum is not an CallExpression. Got {}", unknown),
                    },
                    None => panic!("expr_stmt.expression is None"),
                },
                unknown => panic!(
                    "program.statements[0] is not an expression statement. Got {}",
                    unknown
                ),
            }
        }
    }

    fn test_let_statement(expr_stmt: &StatementEnum, name: &str) -> bool {
        match expr_stmt {
            StatementEnum::Let(let_stmt) => {
                if let_stmt.token_literal() != "let" {
                    eprintln!(
                        "let_stmt.token_literal() not 'let' Got {}",
                        let_stmt.token_literal()
                    );
                    return false;
                }

                if let_stmt.name.value != name {
                    eprintln!(
                        "let_stmt.name.value not {}. Got {}",
                        name, let_stmt.name.value
                    );
                    return false;
                }

                if let_stmt.name.token_literal() != name {
                    eprintln!(
                        "let_stmt.token_literal() not {}. Got {}",
                        name,
                        let_stmt.name.token_literal()
                    );
                    return false;
                }

                true
            }
            unknown => {
                eprintln!("expr_stmt not a LetStatement. Got {}", unknown);
                false
            }
        }
    }

    fn test_integer_literal(il: &IntegerLiteral, value: i64) -> bool {
        if il.value != value {
            eprintln!("il not an IntegerLiteral. Got {}", il);
            return false;
        }

        if il.token_literal() != value.to_string() {
            eprintln!(
                "il.token_literal() not {}. Got {}",
                value,
                il.token_literal()
            );
            return false;
        }

        true
    }

    fn test_boolean_literal(bo: &BooleanExpression, value: bool) -> bool {
        if bo.value != value {
            eprintln!("bo not an Boolean. Got {}", bo);
            return false;
        }

        if bo.token_literal() != value.to_string() {
            eprintln!(
                "bo.token_literal() not {}. Got {}",
                value,
                bo.token_literal()
            );
            return false;
        }

        true
    }

    fn test_infix_expr(
        infix_expr: &InfixExpression,
        left: &dyn Any,
        operator: &str,
        right: &dyn Any,
    ) -> bool {
        if !test_literal_expr(&infix_expr.left, left) {
            return false;
        }

        if infix_expr.operator != operator {
            eprintln!(
                "infix_expr.operator is not {}. Got {}",
                operator, infix_expr.operator
            );
            return false;
        }

        if !test_literal_expr(&infix_expr.right, right) {
            return false;
        }

        true
    }

    fn test_identifier(ident: &Identifier, value: &str) -> bool {
        if ident.value != value {
            eprintln!("ident not {}. Got {}", value, ident.value);
            return false;
        }

        if ident.token_literal() != value {
            eprintln!(
                "ident.token_literal() not {}. Got {}",
                value,
                ident.token_literal()
            );
            return false;
        }

        true
    }

    fn test_literal_expr(expr: &Option<ExpressionEnum>, expected: &dyn Any) -> bool {
        if let Some(int_val) = expected.downcast_ref::<i32>() {
            if let Some(ExpressionEnum::IntegerLiteral(il)) = expr {
                return test_integer_literal(il, *int_val as i64);
            }
        }

        if let Some(int_val) = expected.downcast_ref::<i64>() {
            if let Some(ExpressionEnum::IntegerLiteral(il)) = expr {
                return test_integer_literal(il, *int_val);
            }
        }

        if let Some(str_val) = expected.downcast_ref::<&str>() {
            if let Some(ExpressionEnum::Identifier(ident)) = expr {
                return test_identifier(ident, str_val);
            }
        }

        if let Some(str_val) = expected.downcast_ref::<String>() {
            if let Some(ExpressionEnum::Identifier(ident)) = expr {
                return test_identifier(ident, str_val);
            }
        }

        if let Some(bool_val) = expected.downcast_ref::<bool>() {
            if let Some(ExpressionEnum::Boolean(bool_expr)) = expr {
                return test_boolean_literal(bool_expr, *bool_val);
            }
        }

        eprintln!("type of expr not handled. Got {:?}", expr);

        false
    }

    fn check_parser_errors(p: &Parser) {
        let errors = p.errors();

        if errors.is_empty() {
            return;
        }

        eprintln!("Parser has {} errors", errors.len());

        for msg in errors {
            eprintln!("Parser error: {}", msg);
        }

        panic!("Failed with the errors above");
    }
}
