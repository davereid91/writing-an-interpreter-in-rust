mod ast;
pub mod builtins;
pub mod code;
pub mod compiler;
mod evaluator;
pub mod frame;
mod lexer;
mod object;
mod parser;
pub mod repl;
pub mod symbol_table;
mod token;
pub mod vm;

pub fn main() {
    println!("Hello! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    repl::start()
}
