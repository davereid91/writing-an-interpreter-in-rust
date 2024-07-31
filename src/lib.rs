mod ast;
mod lexer;
pub mod repl;
mod token;

pub fn main() {
    println!("Hello! This is the Monkey programming language!");
    println!("Feel free to type in commands");

    repl::start()
}
