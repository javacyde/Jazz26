use core::panic;
use std::collections::HashMap;

pub struct GlobalState<const STACKLEN: usize = 10> {
    pub pm: [u32; STACKLEN],
    pub flow: i8,
    pub stackc: usize,
    pub stack: [String; STACKLEN],
}

pub struct Executor<'a, const MATSIZE: usize, const STACKLEN: usize = 10> {
    global: &'a mut GlobalState<STACKLEN>,
    x: usize,
    y: usize,
    matrix: [[u32; MATSIZE]; MATSIZE],
}

impl<'a, const MATSIZE: usize, const STACKLEN: usize> Executor<'a, MATSIZE, STACKLEN> {
    pub fn new(state: &'a mut GlobalState<STACKLEN>) -> Self {
        return Executor {
            global: state,
            x: 0,
            y: 0,
            matrix: [[0; MATSIZE]; MATSIZE],
        };
    }

    pub fn execute(&mut self, code: &Vec<char>) {
        let mut idx: usize = 0;
        let (bracket_pairs, paren_pairs): (HashMap<usize, usize>, HashMap<usize, usize>) = self.compute_pairs(code);
        while idx < code.len() {
            match code[idx] {
                '>' => {self.x += 1; self.global.flow = 0},
                '<' => {self.x -= 1; self.global.flow = 1},
                '^' => {self.y -= 1; self.global.flow = 2},
                'v' => {self.y += 1; self.global.flow = 3},
                '+' => self.matrix[self.x][self.y] += 1,
                '-' => self.matrix[self.x][self.y] -= 1,
                '.' => print!("{}", (self.matrix[self.x][self.y] % 256) as u8 as char),
                '!' => print!("{}", self.matrix[self.x][self.y]),
                ',' => {
                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input).expect("Failed to read input");
                    self.matrix[self.x][self.y] = input.trim().parse::<u32>().expect("Invalid input");
                },
                '{' => {
                    let to_insert = code[idx + 1].to_string() + &code[idx + 2].to_string();
                    idx += 3;
                    assert!(code[idx] == '}', "Expected '}}', read {} @ index {}", code[idx], idx);
                    self.matrix[self.x][self.y] = u32::from_str_radix(&to_insert, 16).expect("Failed to parse hex");
                },
                '[' => {
                    if self.matrix[self.x][self.y] == 0 {
                        idx = bracket_pairs.get(&idx).expect(&format!("Unmatched '[' @ index {}", idx)) + 1;
                    }
                },
                ']' => {
                    if self.matrix[self.x][self.y] != 0 {
                        idx = *bracket_pairs.iter().find(|(_, v)| **v == idx).expect(&format!("Unmatched ']' @ index {}", idx)).0;
                    }
                },
                '(' => {
                    let close = *paren_pairs.get(&idx).expect(&format!("Unmatched '(' @ index {}", idx));
                    let proc = String::from(&code[idx + 1..close].iter().collect::<String>());
                    self.global.stack[self.global.stackc] = proc;
                    idx = close;
                },
                ':' => self.execute(&self.global.stack[self.global.stackc].chars().collect::<Vec<char>>()),
                ';' => {
                    let mut sub_executor = Executor::<64, STACKLEN>::new(self.global);
                    sub_executor.sub_exec();
                },
                '0'..='9' => {
                    let num = code[idx].to_digit(10).expect("Failed to parse digit") as u8;
                    self.global.stackc = num as usize;
                },
                '@' => self.matrix[self.x][self.y] = self.global.pm[self.global.stackc] as u32,
                '~' => self.global.pm[self.global.stackc] = self.matrix[self.x][self.y] as u32,
                '$' => {
                    let tmp = self.matrix[self.x][self.y];
                    self.matrix[self.x][self.y] = self.global.pm[self.global.stackc] as u32;
                    self.global.pm[self.global.stackc] = tmp;
                },
                '"' => {
                    idx += 1;
                    while idx < code.len() && code[idx] != '"' {
                        self.matrix[self.x][self.y] = code[idx] as u32;
                        self.next();
                        idx += 1;
                    }
                },
                'c' => self.matrix[self.x][self.y] = *self.prev_static(),
                'x' => {
                    let tmp = self.matrix[self.x][self.y];
                    self.matrix[self.x][self.y] = *self.prev_static();
                    *self.prev_static() = tmp;
                },
                'a' => *self.next_static() = self.matrix[self.x][self.y] + *self.prev_static(),
                'm' => *self.next_static() = self.matrix[self.x][self.y] * *self.prev_static(),
                's' => {
                    if self.matrix[self.x][self.y] < *self.prev_static() {
                        *self.next_static() = *self.prev_static() - self.matrix[self.x][self.y];
                    } else {
                        *self.next_static() = self.matrix[self.x][self.y] - *self.prev_static();
                    }
                },
                'd' => {
                    if self.matrix[self.x][self.y] == 0 || *self.prev_static() == 0 {
                        *self.next_static() = 0;
                    } else if self.matrix[self.x][self.y] < *self.prev_static() {
                        *self.next_static() = *self.prev_static() / self.matrix[self.x][self.y];
                    } else {
                        *self.next_static() = self.matrix[self.x][self.y] / *self.prev_static();
                    }
                },
                '#' => {
                    idx += 1;
                    while code[idx] != '#' {
                        idx += 1;
                    }
                }
                _ => {}
            }
            idx += 1;
        }
    }

    fn sub_exec(&mut self) {
        self.execute(&self.global.stack[self.global.stackc].chars().collect::<Vec<char>>());
    }

    fn compute_pairs(&mut self, code: &Vec<char>) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
        let mut bracket_stack: Vec<usize> = Vec::new();
        let mut paren_stack: Vec<usize> = Vec::new();
        let mut bracket_pairs: HashMap<usize, usize> = HashMap::new();
        let mut paren_pairs: HashMap<usize, usize> = HashMap::new();

        for (i, &c) in code.iter().enumerate() {
            match c {
                '[' => bracket_stack.push(i),
                ']' => {
                    bracket_pairs.insert(bracket_stack.pop().expect(&format!("Unmatched ']' @ index {}", i)), i);
                }
                '(' => paren_stack.push(i),
                ')' => {
                    paren_pairs.insert(paren_stack.pop().expect(&format!("Unmatched ')' @ index {}", i)), i);
                }
                _ => {}
            }
        }

        return (bracket_pairs, paren_pairs)
    }

    fn next(&mut self) {
        match self.global.flow {
            0 => {
                if self.x == 0 {
                    panic!("Attempted to move right from x={}", self.x);
                }
                self.x -= 1
            },
            1 => {
                if self.x == 0 {
                    panic!("Attempted to move left from x=0");
                }
                self.x -= 1
            },
            2 => {
                if self.y == 0 {
                    panic!("Attempted to move up from y=0");
                }
                self.y -= 1
            },
            3 => {
                if self.y == self.matrix[0].len() - 1 {
                    panic!("Attempted to move down from y={}", self.y);
                }
                self.y += 1
            },
            _ => panic!("Invalid flow direction: {}", self.global.flow),
        }
    }

    fn prev_static(&mut self) -> &mut u32 {
        match self.global.flow {
            0 => Some(&mut self.matrix[self.x - 1][self.y]).expect("Attempted to access invalid matrix position"),
            1 => Some(&mut self.matrix[self.x + 1][self.y]).expect("Attempted to access invalid matrix position"),
            2 => Some(&mut self.matrix[self.x][self.y + 1]).expect("Attempted to access invalid matrix position"),
            3 => Some(&mut self.matrix[self.x][self.y - 1]).expect("Attempted to access invalid matrix position"),
            _ => panic!("Invalid flow direction: {}", self.global.flow),
        }
    }

    fn next_static(&mut self) -> &mut u32 {
        match self.global.flow {
            0 => Some(&mut self.matrix[self.x + 1][self.y]).expect("Attempted to access invalid matrix position"),
            1 => Some(&mut self.matrix[self.x - 1][self.y]).expect("Attempted to access invalid matrix position"),
            2 => Some(&mut self.matrix[self.x][self.y - 1]).expect("Attempted to access invalid matrix position"),
            3 => Some(&mut self.matrix[self.x][self.y + 1]).expect("Attempted to access invalid matrix position"),
            _ => panic!("Invalid flow direction: {}", self.global.flow),
        }
    }
}