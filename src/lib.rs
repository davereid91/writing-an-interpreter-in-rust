mod ast;
pub mod builtins;
mod evaluator;
mod lexer;
mod object;
mod parser;
pub mod repl;
mod token;

pub fn main() {
    println!("Hello! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    repl::start()
}
