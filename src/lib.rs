use std::env;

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

    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        repl::start_interpreter()
    } else {
        repl::start_compiler()
    }
}
