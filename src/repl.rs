use std::io::{self, stdout, BufRead, Write};

use crate::{ast::Node, evaluator::eval, lexer::Lexer, parser::Parser};

static PROMPT: &str = ">> ";
const MONKEY_FACE: &str = r#"            __,__
   .--.  .-"     "-.  .--.
  / .. \/  .-. .-.  \/ .. \
 | |  '|  /   Y   \  |'  | |
 | \   \  \ 0 | 0 /  /   / |
  \ '- ,\.-"""""""-./, -' /
   ''-' /_   ^ ^   _\ '-''
       |  \._   _./  |
       \   \ '~' /   /
        '._ '-=-' _.'
           '-----'
"#;

pub fn start() {
    let stdin = io::stdin();
    print!("{}", PROMPT);

    let _ = stdout().flush();

    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.is_empty() {
            return;
        }

        let mut l = Lexer::new(line);
        let mut p = Parser::new(&mut l);
        let program = p.parse_program();

        if !p.errors().is_empty() {
            print_parser_errors(p.errors());
            print!("{}", PROMPT);
            let _ = stdout().flush();
            continue;
        }

        let evaluated = eval(Node::Program(program));

        match evaluated {
            Ok(obj) => println!("{}", obj),
            Err(_) => println!("Oh no, something went wrong evaluating"),
        }
        print!("{}", PROMPT);
        let _ = stdout().flush();
    }
}

fn print_parser_errors(errors: &[String]) {
    println!("{MONKEY_FACE}");
    println!("Woops! We ran into some monkey business here!");
    println!("Parser errors:");

    for error in errors {
        eprintln!("\t{}", error)
    }
}
