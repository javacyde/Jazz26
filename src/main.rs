
mod exec;

use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let code = fs::read_to_string("test/test.bb").expect("Failed to read code file");
    let mut executor1 = exec::Executor::<64, 10>::new();
    executor1.execute(&code);
}