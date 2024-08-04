use crate::token::Token;

trait Node {
    fn token_literal(&self) -> String;
}

trait Statement: Node {
    fn statement_node(&self);
}

trait Expression: Node {
    fn expression_node(&self);
}

pub struct Program {
    pub statements: Vec<StatementEnum>,
}

pub enum StatementEnum {
    LetStatement(LetStatement),
    ReturnStatement(ReturnStatement),
}

pub enum ExpressionEnum {
    Identifier(Identifier),
}

pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Option<ExpressionEnum>,
}

pub struct Identifier {
    pub token: Token,
    pub value: String,
}

pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Option<ExpressionEnum>,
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

impl Node for StatementEnum {
    fn token_literal(&self) -> String {
        match self {
            StatementEnum::LetStatement(let_stmt) => let_stmt.token_literal(),
            StatementEnum::ReturnStatement(let_stmt) => let_stmt.token_literal(),
        }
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
