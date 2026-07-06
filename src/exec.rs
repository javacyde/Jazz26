pub struct Executor<const MATSIZE: usize, const STACKLEN: usize = 10> {
    pm: &'static [i8; 10],
    flow: &'static i8,
    idx: i8,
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
            pm: &[0; 10],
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
        for c in code.chars() {
            match c {
                '>' => {self.idx += 1; self.flow = &0},
                '<' => {self.idx -= 1; self.flow = &1},
                '^' => {self.y -= 1; self.flow = &2},
                'v' => {self.y += 1; self.flow = &3},
                '+' => self.matrix[self.x][self.y] += 1,
                '-' => self.matrix[self.x][self.y] -= 1,
                '.' => print!("{}", self.matrix[self.x][self.y] as char),
                '!' => println!("{}", self.matrix[self.x][self.y]),
                ',' => {
                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input).expect("Failed to read input");
                    self.matrix[self.x][self.y] = input.trim().parse::<u8>().expect("Invalid input");
                },
                _ => {},
            }
            self.idx += 1;
        }
    }
}