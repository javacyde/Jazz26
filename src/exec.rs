use std::collections::HashMap;

pub struct GlobalState<const STACKLEN: usize = 10> {
    pub pm: [u32; STACKLEN],
    pub flow: i8,
}

pub struct Executor<'a, const MATSIZE: usize, const STACKLEN: usize = 10> {
    global: &'a mut GlobalState<STACKLEN>,
    x: usize,
    y: usize,
    stackc: usize,
    matrix: [[u32; MATSIZE]; MATSIZE],
    stack: [String; STACKLEN],
}

impl<'a, const MATSIZE: usize, const STACKLEN: usize> Executor<'a, MATSIZE, STACKLEN> {
    pub fn new(state: &'a mut GlobalState<STACKLEN>) -> Self {
        return Executor {
            global: state,
            x: 0,
            y: 0,
            stackc: 0,
            matrix: [[0; MATSIZE]; MATSIZE],
            stack: std::array::from_fn(|_| String::new()),
        };
    }


    pub fn execute(&mut self, code: &Vec<char>) {
        let mut idx: usize = 0;
        let (bracket_pairs, paren_pairs): (HashMap<usize, usize>, HashMap<usize, usize>) = self.compute_pairs(code);
        while idx < code.len() {
            let c = code[idx];
            match c {
                '>' => {self.x += 1; self.global.flow = 0},
                '<' => {self.x -= 1; self.global.flow = 1},
                '^' => {self.y -= 1; self.global.flow = 2},
                'v' => {self.y += 1; self.global.flow = 3},
                '+' => self.matrix[self.x][self.y] += 1,
                '-' => self.matrix[self.x][self.y] -= 1,
                '.' => print!("{}", (self.matrix[self.x][self.y] % 256) as u8 as char),
                '!' => print!("{}", self.matrix[self.x][self.y]),
                '@' => self.matrix[self.x][self.y] = self.global.pm[self.stackc] as u32,
                '~' => self.global.pm[self.stackc] = self.matrix[self.x][self.y] as u32,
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
                    self.stack[self.stackc] = proc;
                    idx = close + 1;
                },
                ':' => {
                    self.execute(&self.stack[self.stackc].chars().collect::<Vec<char>>());
                },
                ';' => {
                    let mut sub_executor = Executor::<7, STACKLEN>::new(self.global); // TODO: change
                    sub_executor.execute(&self.stack[self.stackc].chars().collect::<Vec<char>>());
                },
                '0'..='9' => {
                    let num = c.to_digit(10).expect("Failed to parse digit") as u8;
                    self.stackc = num as usize;
                },
                '$' => {
                    let tmp = self.matrix[self.x][self.y];
                    self.matrix[self.x][self.y] = self.global.pm[self.stackc] as u32;
                    self.global.pm[self.stackc] = tmp;
                }
                '"' => {
                    idx += 1;
                    while idx < code.len() && code[idx] != '"' {
                        self.matrix[self.x][self.y] = code[idx] as u32;
                        self.next();
                        idx += 1;
                    }
                }
                'c' => self.matrix[self.x][self.y] = *self.prev_static(),
                'x' => {
                    let tmp = self.matrix[self.x][self.y];
                    self.matrix[self.x][self.y] = *self.prev_static();
                    *self.prev_static() = tmp;
                },
                'a' => {*self.next_static() = self.matrix[self.x][self.y] + *self.prev_static();}
                'm' => {*self.next_static() = self.matrix[self.x][self.y] * *self.prev_static();}
                's' => {
                    if self.matrix[self.x][self.y] < *self.prev_static() {
                        *self.next_static() = *self.prev_static() - self.matrix[self.x][self.y];
                    } else {
                        *self.next_static() = self.matrix[self.x][self.y] - *self.prev_static();
                    }
                }
                'd' => {
                    if self.matrix[self.x][self.y] == 0 || *self.prev_static() == 0 {
                        *self.next_static() = 0;
                    } else if self.matrix[self.x][self.y] < *self.prev_static() {
                        *self.next_static() = *self.prev_static() / self.matrix[self.x][self.y];
                    } else {
                        *self.next_static() = self.matrix[self.x][self.y] / *self.prev_static();
                    }
                }
                _ => {},
            }
            idx += 1;
        }
        // println!("{}", self.matrix.iter().map(|row| row.iter().map(|&val| format!("{:02X}", val)).collect::<Vec<String>>().join(" ")).collect::<Vec<String>>().join("\n")); // Debugging: print the matrix in hex format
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
            0 => self.x += 1,
            1 => self.x -= 1,
            2 => self.y -= 1,
            3 => self.y += 1,
            _ => panic!("Invalid flow direction: {}", self.global.flow),
        }
    }

    fn prev_static(&mut self) -> &mut u32 {
        match self.global.flow {
            0 => return &mut self.matrix[self.x - 1][self.y],
            1 => return &mut self.matrix[self.x + 1][self.y],
            2 => return &mut self.matrix[self.x][self.y + 1],
            3 => return &mut self.matrix[self.x][self.y - 1],
            _ => panic!("Invalid flow direction: {}", self.global.flow),
        }
    }

    fn next_static(&mut self) -> &mut u32 {
        match self.global.flow {
            0 => return &mut self.matrix[self.x + 1][self.y],
            1 => return &mut self.matrix[self.x - 1][self.y],
            2 => return &mut self.matrix[self.x][self.y - 1],
            3 => return &mut self.matrix[self.x][self.y + 1],
            _ => panic!("Invalid flow direction: {}", self.global.flow),
        }
    }
}