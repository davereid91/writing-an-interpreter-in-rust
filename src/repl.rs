use std::io::{self, stdout, BufRead, Write};

use crate::{lexer::Lexer, token::TokenType};

static PROMPT: &str = ">> ";

pub fn start() {
    let stdin = io::stdin();
    print!("{}", PROMPT);

    let _ = stdout().flush();

    for line in stdin.lock().lines() {
        print!("{}", PROMPT);

        if let Ok(line) = line {
            if line.is_empty() {
                return;
            }

            let mut l = Lexer::new(line);

            let mut token = l.next_token();

            while token.token_type != TokenType::Eof {
                println!("{:?}", token);
                token = l.next_token();
            }
        }
    }
}
