
mod exec;

use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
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