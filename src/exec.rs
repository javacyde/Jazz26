pub struct Executor<const MATSIZE: usize, const STACKLEN: usize = 10> {
    pm: &'static [i8; STACKLEN],
    flow: &'static i8,
    idx: usize,
    x: usize,
    y: usize,
    stackc: i8,
    matrix: [[u8; MATSIZE]; MATSIZE],
    stack: Vec<String>,
    matsize: usize,
    stacklen: usize,
}

impl<const MATSIZE: usize, const STACKLEN: usize> Executor<MATSIZE, STACKLEN> {
    pub fn new() -> Self {
        return Executor {
            pm: &[0; STACKLEN],
            flow: &0,
            idx: 0,
            x: 0,
            y: 0,
            stackc: 0,
            matrix: [[0; MATSIZE]; MATSIZE],
            matsize: MATSIZE,
            stacklen: STACKLEN,
            stack: vec![String::new(); STACKLEN],
        };
    }


    pub fn execute(&mut self, code: &str) {
        let code = code.chars().collect::<Vec<char>>();
        while self.idx < code.len() {
            let c = code[self.idx];
            match c {
                '>' => {self.x += 1; self.flow = &0},
                '<' => {self.x -= 1; self.flow = &1},
                '^' => {self.y -= 1; self.flow = &2},
                'v' => {self.y += 1; self.flow = &3},
                '+' => self.matrix[self.x][self.y] += 1,
                '-' => self.matrix[self.x][self.y] -= 1,
                '.' => print!("{}", self.matrix[self.x][self.y] as char),
                '!' => print!("{}", self.matrix[self.x][self.y]),
                ',' => {
                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input).expect("Failed to read input");
                    self.matrix[self.x][self.y] = input.trim().parse::<u8>().expect("Invalid input");
                },
                '{' => {
                    let to_insert = code[self.idx + 1].to_string() + &code[self.idx + 2].to_string();
                    self.idx += 3;
                    assert!(code[self.idx] == '}', "Expected '}}', read {:?} @ index {}", code[self.idx], self.idx);
                    self.matrix[self.x][self.y] = u8::from_str_radix(&to_insert, 16).expect("Failed to parse hex");
                    //print!("{} ", self.matrix[self.x][self.y]);
                }
                _ => {},
            }
            self.idx += 1;
        }
    }
}