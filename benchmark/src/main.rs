use std::{cell::RefCell, env, rc::Rc, time::Instant};

extern crate waiir;

use waiir::{
    ast::Node,
    compiler::Compiler,
    evaluator::eval,
    frame::Frame,
    lexer::Lexer,
    object::{builtins::BUILTINS, Closure, CompiledFn, Environment},
    parser::Parser,
    symbol_table::SymbolTable,
    vm::{VirtualMachine, GLOBALS_SIZE},
};

fn start_compiler(input: &str) {
    let mut constants = Vec::new();
    let mut globals = Vec::with_capacity(GLOBALS_SIZE);
    let symbol_table = Rc::new(RefCell::new(SymbolTable::new()));

    for (i, v) in BUILTINS.iter().enumerate() {
        symbol_table.borrow_mut().define_builtin(i, v.0.to_string());
    }

    let mut l = Lexer::new(input.to_string());
    let mut p = Parser::new(&mut l);
    let program = p.parse_program();

    let mut compiler = Compiler::new(symbol_table.clone(), &mut constants);

    match compiler.compile(program) {
        Ok(_) => {
            let bytecode = compiler.bytecode();
            let main_fn = Rc::new(CompiledFn {
                instructions: bytecode.instructions.to_vec(),
                num_locals: 0,
                num_parameters: 0,
            });
            let main_closure = Closure {
                func: main_fn,
                free: vec![],
            };
            let main_frame = Frame::new(Rc::new(main_closure), 0);
            let machine = VirtualMachine::new(main_frame, compiler.bytecode(), &mut globals);
            let mut machine = machine.borrow_mut();
            let run = machine.run();

            match run {
                Ok(_) => {
                    let last_popped = machine.last_popped_stack_elem();
                    println!("{last_popped}");
                }
                Err(err) => {
                    eprintln!("Whoops! Executing bytecode failed:\n {}\n", err);
                }
            }
        }
        Err(err) => {
            eprintln!("Whoops! Compilation failed:\n {}\n", err);
        }
    }
}

fn start_interpreter(input: &str) {
    let env = Rc::new(RefCell::new(Environment::new()));

    let mut l = Lexer::new(input.to_string());
    let mut p = Parser::new(&mut l);
    let program = p.parse_program();

    let evaluated = eval(Node::Program(program), Rc::clone(&env));

    match evaluated {
        Ok(obj) => println!("{}", obj),
        Err(err) => println!("{err}"),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let input = "
        let fibonacci = fn(x) {
            if (x == 0) {
                0
            } else {
                if (x == 1) {
                    return 1;
                } else {
                    fibonacci(x - 1) + fibonacci(x - 2);
                }
            };
        };
        fibonacci(35);
    ";

    if args.len() > 1 {
        let start = Instant::now();
        start_interpreter(input);
        let duration = start.elapsed();
        println!("Time elapsed for interpreter: {:?}", duration);
    } else {
        let start = Instant::now();
        start_compiler(input);
        let duration = start.elapsed();
        println!("Time elapsed for compiler: {:?}", duration);
    }
}
