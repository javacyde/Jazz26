
mod exec;

use std::env;
use std::fs;

use crate::exec::GlobalState;

fn main() {
    let args: Vec<String> = env::args().collect();
    let code = fs::read_to_string("test/test.bb").expect("Failed to read code file");
    let mut state: GlobalState<10> = GlobalState {
        pm: [0; 10],
        flow: 0,
    };
    let mut executor = exec::Executor::<256, 10>::new(&mut state);
    executor.execute(&code.chars().collect::<Vec<char>>());
}