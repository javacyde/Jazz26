
mod exec;
mod docs;

use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <code.bb>", args[0]);
        std::process::exit(1);
    } else if &args[1] == "-?" {
        println!("Brainblast (v0.1.0) is a 2D esoteric programming language interpreter.");
        println!("Usage: {} <code.bb>", args[0]);
        println!("Options:");
        println!("  -?    Show this help message");
        println!("  -d    Show documentation");
    } else if &args[1] == "-d" {
        docs::print_docs();
    } else {
        let code = fs::read_to_string(&args[1]).expect("Failed to read code file");
        let mut state: exec::GlobalState<10> = exec::GlobalState {
            pm: [0; 10],
            flow: 0,
            stackc: 0,
            stack: std::array::from_fn(|_| String::new()),
        };
        let mut executor = exec::Executor::<256, 10>::new(&mut state);
        executor.execute(&code.chars().collect::<Vec<char>>());
    }
}