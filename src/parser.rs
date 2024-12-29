use std::collections::HashMap;

use crate::{
    ast::{
        self, ArrayLiteral, BlockStatement, BooleanExpression, CallExpression, Expression,
        ExpressionStatement, FnLiteral, HashLiteral, Identifier, IfExpression, IndexExpression,
        InfixExpression, IntegerLiteral, LetStatement, PrefixExpression, Program, ReturnStatement,
        Statement, StringExpression,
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
    Index,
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
            Precedence::Index => 8,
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
            TokenType::LBracket => Self::Index,
            _ => Self::Lowest,
        }
    }
}

enum PrefixParseFn {
    Identifier,
    IntegerLiteral,
    PrefixExpression,
    Boolean,
    GroupedExpression,
    IfExpression,
    FnLiteral,
    StringLiteral,
    ArrayLiteral,
    HashLiteral,
}

#[derive(Clone)]
enum InfixParseFn {
    ParseInfixExpression,
    ParseCallExpression,
    ParseIndexExpression,
}

type ParseError = String;
type ParseErrors = Vec<ParseError>;

pub struct Parser<'a> {
    l: &'a mut Lexer,
    cur_token: Token,
    peek_token: Token,
    errors: ParseErrors,
    prefix_parse_fns: HashMap<TokenType, PrefixParseFn>,
    infix_parse_fns: HashMap<TokenType, InfixParseFn>,
}

impl<'a> Parser<'a> {
    pub fn new(l: &'a mut Lexer) -> Self {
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

        p.register_prefix(TokenType::Ident, PrefixParseFn::Identifier);
        p.register_prefix(TokenType::Int, PrefixParseFn::IntegerLiteral);
        p.register_prefix(TokenType::Bang, PrefixParseFn::PrefixExpression);
        p.register_prefix(TokenType::Minus, PrefixParseFn::PrefixExpression);
        p.register_prefix(TokenType::True, PrefixParseFn::Boolean);
        p.register_prefix(TokenType::False, PrefixParseFn::Boolean);
        p.register_prefix(TokenType::LParen, PrefixParseFn::GroupedExpression);
        p.register_prefix(TokenType::If, PrefixParseFn::IfExpression);
        p.register_prefix(TokenType::Function, PrefixParseFn::FnLiteral);
        p.register_prefix(TokenType::String, PrefixParseFn::StringLiteral);
        p.register_prefix(TokenType::LBracket, PrefixParseFn::ArrayLiteral);
        p.register_prefix(TokenType::LBrace, PrefixParseFn::HashLiteral);

        p.register_infix(TokenType::Plus, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Minus, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Slash, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Asterisk, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Eq, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::NotEq, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Lt, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::Gt, InfixParseFn::ParseInfixExpression);
        p.register_infix(TokenType::LParen, InfixParseFn::ParseCallExpression);
        p.register_infix(TokenType::LBracket, InfixParseFn::ParseIndexExpression);

        p
    }

    pub fn errors(&self) -> &Vec<String> {
        &self.errors
    }

    fn next_token(&mut self) {
        self.cur_token = std::mem::replace(&mut self.peek_token, self.l.next_token());
    }

    fn parse_identifier(&self) -> Expression {
        Expression::Identifier(Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        })
    }

    pub fn parse_program(&mut self) -> Program {
        let mut program = ast::Program::new();

        while self.cur_token.token_type != TokenType::Eof {
            match self.parse_statement() {
                Ok(statement) => program.statements.push(statement),
                Err(err) => self.errors.push(err),
            }

            self.next_token();
        }

        program
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        match self.cur_token.token_type {
            TokenType::Let => self.parse_let_statement(),
            TokenType::Return => self.parse_return_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParseError> {
        let let_token = self.cur_token.clone();

        if !self.expect_peek(TokenType::Ident) {
            return Err("Peek TokenType is not an Ident".to_string());
        }

        let name = Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        };

        if !self.expect_peek(TokenType::Assign) {
            return Err("Peek TokenType is not an Assign".to_string());
        }

        self.next_token();

        let mut value = self.parse_expression(Precedence::Lowest.enum_index())?;

        if let Expression::FnLiteral(ref mut fn_literal) = value {
            fn_literal.name = name.value.clone()
        }

        if self.peek_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Ok(Statement::Let(LetStatement {
            token: let_token,
            name,
            value,
        }))
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        let return_token = self.cur_token.clone();

        self.next_token();

        let return_value = self.parse_expression(Precedence::Lowest.enum_index())?;

        if self.peek_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Ok(Statement::Return(ReturnStatement {
            token: return_token,
            return_value,
        }))
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let expr_token = self.cur_token.clone();
        let expr = self.parse_expression(Precedence::Lowest.enum_index())?;

        if self.peek_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Ok(Statement::Expression(ExpressionStatement {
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

    fn parse_expression(&mut self, precedence: u8) -> Result<Expression, ParseError> {
        let prefix = self.prefix_parse_fns.get(&self.cur_token.token_type);

        let mut left_expr = match prefix {
            Some(prefix_parse_fn) => match prefix_parse_fn {
                PrefixParseFn::Identifier => self.parse_identifier(),
                PrefixParseFn::IntegerLiteral => self.parse_integer_literal()?,
                PrefixParseFn::PrefixExpression => self.parse_prefix_expression()?,
                PrefixParseFn::Boolean => self.parse_boolean(),
                PrefixParseFn::GroupedExpression => self.parse_grouped_expression()?,
                PrefixParseFn::IfExpression => self.parse_if_expression()?,
                PrefixParseFn::FnLiteral => self.parse_function_literal()?,
                PrefixParseFn::StringLiteral => self.parse_string_literal()?,
                PrefixParseFn::ArrayLiteral => self.parse_array_literal()?,
                PrefixParseFn::HashLiteral => self.parse_hash_literal()?,
            },
            None => {
                return Err(format!(
                    "no prefix parse function for {:?} found",
                    self.cur_token.token_type
                ));
            }
        };

        while !self.peek_token_is(TokenType::Semicolon) && precedence < self.peek_precedence() {
            let infix = self
                .infix_parse_fns
                .get(&self.peek_token.token_type)
                .cloned();

            if infix.is_none() {
                return Ok(left_expr);
            }

            self.next_token();

            if let Some(infix) = infix {
                left_expr = match infix {
                    InfixParseFn::ParseInfixExpression => self.parse_infix_expression(left_expr)?,
                    InfixParseFn::ParseCallExpression => self.parse_call_expression(left_expr)?,
                    InfixParseFn::ParseIndexExpression => self.parse_index_expression(left_expr)?,
                }
            }
        }

        Ok(left_expr)
    }

    fn parse_integer_literal(&mut self) -> Result<Expression, ParseError> {
        let int_literal_token = self.cur_token.clone();
        let value = self.cur_token.literal.parse::<i64>();

        match value {
            Ok(int) => Ok(Expression::IntegerLiteral(IntegerLiteral {
                token: int_literal_token,
                value: int,
            })),
            Err(_) => Err(format!(
                "could not parse {} as integer",
                self.cur_token.literal
            )),
        }
    }

    fn parse_prefix_expression(&mut self) -> Result<Expression, ParseError> {
        let prefix_expr_token = self.cur_token.clone();
        let operator = self.cur_token.literal.clone();

        self.next_token();

        Ok(Expression::Prefix(PrefixExpression {
            token: prefix_expr_token,
            operator,
            right: Box::new(self.parse_expression(Precedence::Prefix.enum_index())?),
        }))
    }

    fn parse_call_expression(&mut self, function: Expression) -> Result<Expression, ParseError> {
        Ok(Expression::Call(CallExpression {
            token: self.cur_token.clone(),
            function: Box::new(function),
            arguments: self.parse_expression_list(TokenType::RParen)?,
        }))
    }

    fn parse_boolean(&self) -> Expression {
        Expression::Boolean(BooleanExpression {
            token: self.cur_token.clone(),
            value: self.cur_token_is(TokenType::True),
        })
    }

    fn parse_infix_expression(&mut self, left: Expression) -> Result<Expression, ParseError> {
        let infix_expr_token = self.cur_token.clone();
        let operator = self.cur_token.literal.clone();
        let precedence = self.cur_precedence();

        self.next_token();

        Ok(Expression::Infix(InfixExpression {
            token: infix_expr_token,
            left: Box::new(left),
            operator,
            right: Box::new(self.parse_expression(precedence)?),
        }))
    }

    fn parse_grouped_expression(&mut self) -> Result<Expression, ParseError> {
        self.next_token();

        let exp = self.parse_expression(Precedence::Lowest.enum_index());

        if !self.expect_peek(TokenType::RParen) {
            return Err("Peek token is not RParen".to_string());
        }

        exp
    }

    fn parse_if_expression(&mut self) -> Result<Expression, ParseError> {
        let if_token = self.cur_token.clone();

        if !self.expect_peek(TokenType::LParen) {
            return Err("Peek token is not LParen".to_string());
        }

        self.next_token();

        let condition = self.parse_expression(Precedence::Lowest.enum_index())?;

        if !self.expect_peek(TokenType::RParen) {
            return Err("Peek token is not RParen".to_string());
        }

        if !self.expect_peek(TokenType::LBrace) {
            return Err("Peek token is not LBrace".to_string());
        }

        let consequence = self.parse_block_statement()?;
        let mut alternative = None;

        if self.peek_token_is(TokenType::Else) {
            self.next_token();

            if !self.expect_peek(TokenType::LBrace) {
                return Err("Peek token is not LBrace".to_string());
            }

            alternative = Some(self.parse_block_statement()?)
        }

        Ok(Expression::If(IfExpression {
            token: if_token,
            condition: Box::new(condition),
            consequence,
            alternative,
        }))
    }

    fn parse_block_statement(&mut self) -> Result<BlockStatement, ParseError> {
        let block_token = self.cur_token.clone();
        let mut statements = Vec::new();

        self.next_token();

        while !self.cur_token_is(TokenType::RBrace) && !self.cur_token_is(TokenType::Eof) {
            statements.push(self.parse_statement()?);
            self.next_token();
        }

        Ok(BlockStatement {
            token: block_token,
            statements,
        })
    }

    fn parse_function_literal(&mut self) -> Result<Expression, ParseError> {
        let fn_lit_token = self.cur_token.clone();

        if !self.expect_peek(TokenType::LParen) {
            return Err("Peek token is not LParen".to_string());
        }

        let parameters = self.parse_function_parameters()?;

        if !self.expect_peek(TokenType::LBrace) {
            return Err("Peek token is not LBrace".to_string());
        }

        let body = self.parse_block_statement()?;

        Ok(Expression::FnLiteral(FnLiteral {
            token: fn_lit_token,
            parameters,
            body,
            name: "something".to_string(),
        }))
    }

    fn parse_function_parameters(&mut self) -> Result<Vec<Identifier>, ParseError> {
        let mut identifiers = Vec::new();

        if self.peek_token_is(TokenType::RParen) {
            self.next_token();
            return Ok(identifiers);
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
            return Err("Peek token is not RParen".to_string());
        }

        Ok(identifiers)
    }

    fn parse_string_literal(&mut self) -> Result<Expression, ParseError> {
        Ok(Expression::String(StringExpression {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        }))
    }

    fn parse_array_literal(&mut self) -> Result<Expression, ParseError> {
        Ok(Expression::ArrayLiteral(ArrayLiteral {
            token: self.cur_token.clone(),
            elements: self.parse_expression_list(TokenType::RBracket)?,
        }))
    }

    fn parse_hash_literal(&mut self) -> Result<Expression, ParseError> {
        let token = self.cur_token.clone();
        let mut pairs = Vec::new();

        while !self.peek_token_is(TokenType::RBrace) {
            self.next_token();

            let key = self.parse_expression(Precedence::Lowest.enum_index())?;

            if !self.expect_peek(TokenType::Colon) {
                return Err("Peek token is not Colon".to_string());
            }

            self.next_token();

            let value = self.parse_expression(Precedence::Lowest.enum_index())?;
            pairs.push((key, value));

            if !self.peek_token_is(TokenType::RBrace) && !self.expect_peek(TokenType::Comma) {
                return Err("Expected comma".to_string());
            }
        }

        if !self.expect_peek(TokenType::RBrace) {
            return Err("Expected right brace".to_string());
        }

        Ok(Expression::HashLiteral(HashLiteral { token, pairs }))
    }

    fn parse_expression_list(&mut self, end: TokenType) -> Result<Vec<Expression>, ParseError> {
        let mut list = Vec::new();

        if self.peek_token_is(end) {
            self.next_token();
            return Ok(list);
        }

        self.next_token();

        list.push(self.parse_expression(Precedence::Lowest.enum_index())?);

        while self.peek_token_is(TokenType::Comma) {
            self.next_token();
            self.next_token();

            list.push(self.parse_expression(Precedence::Lowest.enum_index())?);
        }

        if !self.expect_peek(end) {
            return Err("Unexpected end of expression list".to_string());
        }

        Ok(list)
    }

    fn parse_index_expression(&mut self, left_expr: Expression) -> Result<Expression, ParseError> {
        let index_token = self.cur_token.clone();

        self.next_token();

        let index_field = self.parse_expression(Precedence::Lowest.enum_index())?;

        if !self.expect_peek(TokenType::RBracket) {
            return Err("Expected right bracket".to_string());
        }

        Ok(Expression::IndexExpression(IndexExpression {
            token: index_token,
            left: Box::new(left_expr),
            index: Box::new(index_field),
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;

    // use ast::NodeTrait;

    use crate::ast::Statement;

    use super::*;

    #[test]
    fn test_let_statements() {
        struct Test<'a> {
            input: &'a str,
            expected_identifier: &'a str,
            expected_value: &'a dyn Any,
        }

        let tests = [
            Test {
                input: "let x = 5;",
                expected_identifier: "x",
                expected_value: &5,
            },
            Test {
                input: "let y = true;",
                expected_identifier: "y",
                expected_value: &true,
            },
            Test {
                input: "let foobar = y;",
                expected_identifier: "foobar",
                expected_value: &"y",
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input.to_string());
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            assert_eq!(program.statements.len(), 1);

            match &program.statements[0] {
                Statement::Let(let_stmt) => {
                    assert!(test_let_statement(let_stmt, test.expected_identifier));
                    assert!(test_literal_expr(&let_stmt.value, test.expected_value));
                }
                _ => panic!("program.statements[0] is not a LetStatement"),
            }
        }
    }

    #[test]
    fn test_return_statements() {
        struct Test<'a> {
            input: &'a str,
            expected_value: &'a dyn Any,
        }

        let tests = [
            Test {
                input: "return 5;",
                expected_value: &5,
            },
            Test {
                input: "return true;",
                expected_value: &true,
            },
            Test {
                input: "return foobar;",
                expected_value: &"foobar",
            },
        ];

        for test in tests {
            let mut l = Lexer::new(test.input.to_string());
            let mut p = Parser::new(&mut l);

            let program = p.parse_program();
            check_parser_errors(&p);

            assert_eq!(program.statements.len(), 1);

            match &program.statements[0] {
                Statement::Return(return_stmt) => {
                    assert_eq!(return_stmt.token.literal, "return");
                    assert!(test_literal_expr(
                        &return_stmt.return_value,
                        test.expected_value
                    ));
                }
                _ => panic!("program.statements[0] is not a ReturnStatement"),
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
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::Identifier(ident) => {
                    assert_eq!(
                        ident.value, "foobar",
                        "ident.value not 'foobar'. Got {}",
                        ident.value
                    );
                    assert_eq!(
                        ident.token.literal, "foobar",
                        "ident.token_literal not 'foobar'. Got {}",
                        ident.token.literal
                    );
                }
                other => panic!("exp not an Identifier. Got {}", other),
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
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::IntegerLiteral(int_expr) => {
                    assert_eq!(
                        int_expr.value, 5,
                        "int_expr.value not {}. Got {}",
                        5, int_expr.value
                    );
                    assert_eq!(
                        int_expr.token.literal, "5",
                        "ident.token_literal not '5'. Got {}",
                        int_expr.token.literal
                    );
                }
                other => panic!("exp not an IntegerLiteral. Got {}", other),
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
                Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                    Expression::Boolean(bool_expr) => {
                        assert_eq!(
                            bool_expr.value, test.expected_bool,
                            "bool_expr.value is not {}. Got {}",
                            test.expected_bool, bool_expr.value
                        );
                    }
                    _ => panic!("expr_enum is not a boolean expression"),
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
                Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                    Expression::Prefix(prefix_expr) => {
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
                Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                    Expression::Infix(infix_expr) => assert!(test_infix_expr(
                        infix_expr,
                        test.left_value,
                        test.operator,
                        test.right_value
                    )),
                    unknown => panic!("expr_stmt is not an Infix expression. Got {}", unknown),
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
            Tests {
                input: "a * [1, 2, 3, 4][b * c] * d",
                expected: "((a * ([1, 2, 3, 4][(b * c)])) * d)",
            },
            Tests {
                input: "add(a * b[2], b[1], 2 * [1, 2][1])",
                expected: "add((a * (b[2])), (b[1]), (2 * ([1, 2][1])))",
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
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::If(if_expr) => {
                    match &*if_expr.condition {
                        Expression::Infix(infix_expr) => {
                            assert!(test_infix_expr(infix_expr, &"x", "<", &"y"))
                        }
                        unknown => panic!(
                            "if_expr.condition is not an Infix expression. Got {}",
                            unknown
                        ),
                    }

                    assert_eq!(if_expr.consequence.statements.len(), 1);

                    let consequence = &if_expr.consequence.statements[0];

                    match &consequence {
                        Statement::Expression(consequence) => match &consequence.expression {
                            Expression::Identifier(ident) => {
                                assert!(test_identifier(ident, "x"))
                            }
                            unknown => panic!(
                                "consequence.expression is not an Identifier. Got {}",
                                unknown
                            ),
                        },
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
            Statement::Expression(expr_stmt) => {
                match &expr_stmt.expression {
                    Expression::If(if_expr) => {
                        match &*if_expr.condition {
                            Expression::Infix(infix_expr) => {
                                assert!(test_infix_expr(infix_expr, &"x", "<", &"y"))
                            }
                            unknown => panic!(
                                "if_expr.condition is not an Infix expression. Got {}",
                                unknown
                            ),
                        }

                        assert_eq!(if_expr.consequence.statements.len(), 1);

                        let consequence = &if_expr.consequence.statements[0];

                        match &consequence {
                            Statement::Expression(consequence) => match &consequence.expression {
                                Expression::Identifier(ident) => {
                                    assert!(test_identifier(ident, "x"))
                                }
                                unknown => panic!(
                                    "consequence.expression is not an Identifier. Got {}",
                                    unknown
                                ),
                            },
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
                                    Statement::Expression(alternative) => {
                                        match &alternative.expression {
                                        Expression::Identifier(ident) => assert!(test_identifier(ident, "y")),
                                        unknown => panic!("alternative.expression is not an Identifier. Got {}", unknown)
                                }
                                    }
                                    unknown => panic!(
                                        "alternative is not an expression statement. Got {}",
                                        unknown
                                    ),
                                }
                            }
                            None => panic!("if_expr.alternative was None"),
                        }
                    }
                    unknown => panic!("expr_enum is not an IfExpression. Got {}", unknown),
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
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::FnLiteral(fn_lit) => {
                    assert_eq!(fn_lit.parameters.len(), 2);
                    assert!(test_identifier(&fn_lit.parameters[0], "x"));
                    assert!(test_identifier(&fn_lit.parameters[1], "y"));

                    assert_eq!(fn_lit.body.statements.len(), 1);

                    match &fn_lit.body.statements[0] {
                        Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                            Expression::Infix(infix_expr) => {
                                test_infix_expr(infix_expr, &"x", "+", &"y")
                            }
                            unknown => panic!(
                                "fn_lit.body.statements[0] is not an Infix expression. Got {}",
                                unknown
                            ),
                        },
                        unknown => panic!(
                            "function body stmt is not an expression statement. Got {}",
                            unknown
                        ),
                    };
                }
                unknown => panic!("expr_enum is not an FnLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_function_literal_with_name() {
        let input = "let myFunction = fn() { }".to_string();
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

        assert_eq!(program.statements.len(), 1);

        match &program.statements[0] {
            Statement::Let(let_stmt) => match &let_stmt.value {
                Expression::FnLiteral(fn_literal) => assert_eq!(fn_literal.name, "myFunction".to_owned()),
                unknown => panic!("let_stmt.value is not FnLiteral. got={}", unknown)
            }
            _ => panic!("program.statements[0] is not a LetStatement"),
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
                Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                    Expression::FnLiteral(fn_lit) => {
                        assert_eq!(fn_lit.parameters.len(), test.expected_params.len());

                        for (i, ident) in test.expected_params.iter().enumerate() {
                            assert!(test_identifier(&fn_lit.parameters[i], ident));
                        }
                    }
                    unknown => panic!("expr_enum is not an FnLiteral. Got {}", unknown),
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
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::Call(call_expr) => match &*call_expr.function {
                    Expression::Identifier(identifier) => {
                        assert!(test_identifier(identifier, "add"));
                        assert_eq!(call_expr.arguments.len(), 3);

                        match &call_expr.arguments[0] {
                            Expression::IntegerLiteral(il) => assert!(test_integer_literal(il, 1)),
                            unknown => panic!(
                                "call_expr.arguments[0] is not an IntegerLiteral. Got {}",
                                unknown
                            ),
                        };

                        match &call_expr.arguments[1] {
                            Expression::Infix(infix_expr) => {
                                assert!(test_infix_expr(infix_expr, &2, "*", &3))
                            }
                            unknown => panic!(
                                "call_expr.arguments[1] is not an InfixExpression. Got {}",
                                unknown
                            ),
                        };

                        match &call_expr.arguments[2] {
                            Expression::Infix(infix_expr) => {
                                assert!(test_infix_expr(infix_expr, &4, "+", &5))
                            }
                            unknown => panic!(
                                "call_expr.arguments[2] is not an InfixExpression. Got {}",
                                unknown
                            ),
                        };
                    }
                    unknown => panic!("call_expr.function is not an identifier. Got {}", unknown),
                },
                unknown => panic!("expr_enum is not an CallExpression. Got {}", unknown),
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
                Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                    Expression::Call(call_expr) => {
                        match &*call_expr.function {
                            Expression::Identifier(ident) => {
                                assert!(test_identifier(ident, test.expected_ident))
                            }
                            unknown => {
                                panic!("call_expr.function is not an Identifier. Got {}", unknown)
                            }
                        };

                        assert_eq!(call_expr.arguments.len(), test.expected_params.len());

                        for (i, arg) in test.expected_params.iter().enumerate() {
                            assert_eq!(&call_expr.arguments[i].to_string(), arg);
                        }
                    }
                    unknown => panic!("expr_enum is not an CallExpression. Got {}", unknown),
                },
                unknown => panic!(
                    "program.statements[0] is not an expression statement. Got {}",
                    unknown
                ),
            }
        }
    }

    #[test]
    fn test_string_literal_expression() {
        let input = "\"hello world\"".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::String(string_expr) => {
                    assert_eq!(string_expr.value, "hello world")
                }
                unknown => panic!("expression is not a String. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_parsing_array_literals() {
        let input = "[1, 2 * 2, 3 + 3]".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::ArrayLiteral(array_lit) => {
                    assert_eq!(array_lit.elements.len(), 3);

                    if let Expression::IntegerLiteral(il) = &array_lit.elements[0] {
                        assert!(test_integer_literal(&il, 1));
                    } else {
                        panic!("array_lit.elements[0] is not an integer literal")
                    }

                    if let Expression::Infix(infix_expr) = &array_lit.elements[1] {
                        assert!(test_infix_expr(infix_expr, &2, "*", &2))
                    } else {
                        panic!("array_lit.elements[1] is not an infix expr")
                    }

                    if let Expression::Infix(infix_expr) = &array_lit.elements[2] {
                        assert!(test_infix_expr(infix_expr, &3, "+", &3))
                    } else {
                        panic!("array_lit.elements[2] is not an infix expr")
                    }
                }
                unknown => panic!("expression is not an ArrayLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_parsing_hash_literals_string_keys() {
        let input = "{\"one\": 1, \"two\": 2, \"three\": 3}".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::HashLiteral(hash_lit) => {
                    assert_eq!(hash_lit.pairs.len(), 3);
                    let expected = HashMap::from([("one", 1), ("two", 2), ("three", 3)]);

                    for (key, val) in hash_lit.pairs.iter() {
                        match key {
                            Expression::String(str_expr) => {
                                let expected_value = expected[&str_expr.value.as_ref()];

                                match val {
                                    Expression::IntegerLiteral(int_lit) => {
                                        assert!(test_integer_literal(&int_lit, expected_value))
                                    }
                                    unknown => panic!("Val is not an Integer. Got {}", unknown),
                                }
                            }
                            unknown => panic!("Key is not a String. Got {}", unknown),
                        }
                    }
                }
                unknown => panic!("expression is not an HashLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_parsing_hash_literals_integer_keys() {
        let input = "{1: 1, 2: 2, 3: 3}".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::HashLiteral(hash_lit) => {
                    assert_eq!(hash_lit.pairs.len(), 3);
                    let expected = HashMap::from([(1, 1), (2, 2), (3, 3)]);

                    for (key, val) in hash_lit.pairs.iter() {
                        match key {
                            Expression::IntegerLiteral(int_lit) => {
                                let expected_value = expected[&int_lit.value];

                                match val {
                                    Expression::IntegerLiteral(int_lit) => {
                                        assert!(test_integer_literal(&int_lit, expected_value))
                                    }
                                    unknown => panic!("Val is not an Integer. Got {}", unknown),
                                }
                            }
                            unknown => panic!("Key is not an IntegerLiteral. Got {}", unknown),
                        }
                    }
                }
                unknown => panic!("expression is not an HashLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }
    #[test]
    fn test_parsing_hash_literals_boolean_keys() {
        let input = "{true: 1, false: 2}".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::HashLiteral(hash_lit) => {
                    assert_eq!(hash_lit.pairs.len(), 2);
                    let expected = HashMap::from([(true, 1), (false, 2)]);

                    for (key, val) in hash_lit.pairs.iter() {
                        match key {
                            Expression::Boolean(bool_expr) => {
                                let expected_value = expected[&bool_expr.value];

                                match val {
                                    Expression::IntegerLiteral(int_lit) => {
                                        assert!(test_integer_literal(&int_lit, expected_value))
                                    }
                                    unknown => panic!("Val is not an Integer. Got {}", unknown),
                                }
                            }
                            unknown => panic!("Key is not a Boolean. Got {}", unknown),
                        }
                    }
                }
                unknown => panic!("expression is not an HashLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_parsing_hash_literals_with_expressions() {
        let input = "{\"one\": 0 + 1, \"two\": 10 - 8, \"three\": 15 / 5}".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::HashLiteral(hash_lit) => {
                    assert_eq!(hash_lit.pairs.len(), 3);

                    for (key, val) in hash_lit.pairs.iter() {
                        match key {
                            Expression::String(string_expr) => match val {
                                Expression::Infix(infix_expr) => {
                                    if string_expr.value == "one" {
                                        assert!(test_infix_expr(infix_expr, &0, "+", &1));
                                    } else if string_expr.value == "two" {
                                        test_infix_expr(infix_expr, &10, "-", &8);
                                    } else if string_expr.value == "three" {
                                        test_infix_expr(infix_expr, &15, "/", &5);
                                    } else {
                                        panic!(
                                            "The incorrect key is in the HashLiteral. Got {}",
                                            string_expr.value
                                        );
                                    }
                                }
                                unknown => panic!("Val is not an InfixExpression. Got {}", unknown),
                            },
                            unknown => panic!("Key is not a String. Got {}", unknown),
                        }
                    }
                }
                unknown => panic!("expression is not an HashLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_parsing_empty_hash_literals() {
        let input = "{}".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::HashLiteral(hash_lit) => {
                    assert_eq!(hash_lit.pairs.len(), 0);
                }
                unknown => panic!("expression is not an ArrayLiteral. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    #[test]
    fn test_parsing_index_expressions() {
        let input = "myArray[1 + 1]".to_string();
        let mut l = Lexer::new(input);
        let mut p = Parser::new(&mut l);

        let program = p.parse_program();
        check_parser_errors(&p);

        let stmt = &program.statements[0];

        match stmt {
            Statement::Expression(expr_stmt) => match &expr_stmt.expression {
                Expression::IndexExpression(index_expr) => {
                    match &*index_expr.left {
                        Expression::Identifier(ident) => {
                            if !test_identifier(ident, "myArray") {
                                return;
                            }
                        }
                        _ => return,
                    }

                    match &*index_expr.index {
                        Expression::Infix(infix_expr) => {
                            if !test_infix_expr(infix_expr, &1, "+", &1) {
                                return;
                            }
                        }
                        _ => return,
                    }
                }
                unknown => panic!("expression is not a String. Got {}", unknown),
            },
            unknown => panic!(
                "program.statements[0] is not an expression statement. Got {}",
                unknown
            ),
        }
    }

    fn test_let_statement(let_stmt: &LetStatement, name: &str) -> bool {
        if let_stmt.token.literal != "let" {
            eprintln!(
                "let_stmt.token.literal not 'let' Got {}",
                let_stmt.token.literal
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

        if let_stmt.name.token.literal != name {
            eprintln!(
                "let_stmt.token.literal not {}. Got {}",
                name, let_stmt.name.token.literal
            );
            return false;
        }

        true
    }

    fn test_integer_literal(il: &IntegerLiteral, value: i64) -> bool {
        if il.value != value {
            eprintln!("il not an IntegerLiteral. Got {}. Expected {}", il, value);
            return false;
        }

        if il.token.literal != value.to_string() {
            eprintln!("il.token.literal not {}. Got {}", value, il.token.literal);
            return false;
        }

        true
    }

    fn test_boolean_literal(bo: &BooleanExpression, value: bool) -> bool {
        if bo.value != value {
            eprintln!("bo not an Boolean. Got {}", bo);
            return false;
        }

        if bo.token.literal != value.to_string() {
            eprintln!("bo.token.literal not {}. Got {}", value, bo.token.literal);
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

        if ident.token.literal != value {
            eprintln!(
                "ident.token_literal() not {}. Got {}",
                value, ident.token.literal
            );
            return false;
        }

        true
    }

    fn test_literal_expr(expr: &Expression, expected: &dyn Any) -> bool {
        if let Some(int_val) = expected.downcast_ref::<i32>() {
            if let Expression::IntegerLiteral(il) = expr {
                return test_integer_literal(il, *int_val as i64);
            }
        }

        if let Some(int_val) = expected.downcast_ref::<i64>() {
            if let Expression::IntegerLiteral(il) = expr {
                return test_integer_literal(il, *int_val);
            }
        }

        if let Some(str_val) = expected.downcast_ref::<&str>() {
            if let Expression::Identifier(ident) = expr {
                return test_identifier(ident, str_val);
            }
        }

        if let Some(str_val) = expected.downcast_ref::<String>() {
            if let Expression::Identifier(ident) = expr {
                return test_identifier(ident, str_val);
            }
        }

        if let Some(bool_val) = expected.downcast_ref::<bool>() {
            if let Expression::Boolean(bool_expr) = expr {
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
