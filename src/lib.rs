mod ast;
pub mod builtins;
pub mod code;
pub mod compiler;
mod evaluator;
mod lexer;
mod object;
mod parser;
pub mod repl;
mod token;
pub mod vm;

pub fn main() {
    println!("Hello! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    repl::start()
}
