use std::{
    cell::RefCell,
    io::{self, stdout, BufRead, Write},
    rc::Rc,
};

use crate::{
    ast::Node,
    compiler::Compiler,
    evaluator::eval,
    frame::Frame,
    lexer::Lexer,
    object::{CompiledFn, Environment},
    parser::Parser,
    symbol_table::SymbolTable,
    vm::{VirtualMachine, GLOBALS_SIZE},
};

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
    let env = Rc::new(RefCell::new(Environment::new()));
    let mut constants = Vec::new();
    let mut globals = Vec::with_capacity(GLOBALS_SIZE);
    let mut symbol_table = SymbolTable::new();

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

        // let evaluated = eval(Node::Program(program), Rc::clone(&env));
        //
        // match evaluated {
        //     Ok(obj) => println!("{}", obj),
        //     Err(err) => println!("{err}"),
        // }

        let mut compiler = Compiler::new(&mut symbol_table, &mut constants);

        match compiler.compile(program) {
            Ok(_) => {
                let bytecode = compiler.bytecode();
                let main_fn = CompiledFn {
                    instructions: bytecode.instructions.to_vec(),
                };
<<<<<<< HEAD
                let main_frame = Frame::new(&main_fn);
                let machine = VirtualMachine::new(main_frame, compiler.bytecode(), &mut globals);
=======
                let mut main_frame = Frame::new(&main_fn);
                let machine = VirtualMachine::new(&mut main_frame, compiler.bytecode(), &mut globals);
>>>>>>> remove-frame-interior-mutability
                let mut machine = machine.borrow_mut();
                let run = machine.run();

                match run {
                    Ok(_) => {
                        let last_popped = machine.last_popped_stack_elem();
                        println!("{last_popped}");
                    }
                    Err(err) => {
                        eprintln!("Whoops! Executing bytecode failed:\n {}\n", err);
                        print!("{}", PROMPT);
                        let _ = stdout().flush();
                        continue;
                    }
                }
            }
            Err(err) => {
                eprintln!("Whoops! Compilation failed:\n {}\n", err);
                print!("{}", PROMPT);
                let _ = stdout().flush();
                continue;
            }
        }
        print!("{}", PROMPT);
        let _ = stdout().flush();
    }
}

fn print_parser_errors(errors: &[String]) {
    println!("{MONKEY_FACE}");
    println!("Whoops! We ran into some monkey business here!");
    println!("Parser errors:");

    for error in errors {
        eprintln!("\t{}", error)
    }
}
