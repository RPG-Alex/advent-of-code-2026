use std::{fs::File, io::Read};

fn main() {
    let part1 = part_1();
    println!("part 1: {}\n", part1);
    let part2 = part_2();
    println!("part 2: {}", part2);
}

struct GridTraverse {
    grid: Vec<Vec<bool>>,
    current_location: Location
}

impl GridTraverse {
    fn new(content: &str) -> GridTraverse {
        let grid: Vec<Vec<bool>> = content.lines().map(|line| line.chars().map(|c| match c {
        '#' => true,
        _ => false,
    }).collect()).collect();
    GridTraverse { grid, current_location: Location::default() }
    }
    fn current_value(&self) -> bool {
        self.grid[self.current_row()][self.current_column()]
    }
    fn advance_row(&mut self) {
            self.current_location.row += 1;
}
    fn get_single_value(&self, column: usize, row: usize) -> bool {
        self.grid[row][column]
    }
    fn advance_column(&mut self) {
            self.current_location.column += 1;
    }
    fn rest_column(&mut self) {
        self.current_location.column = 0;
    }
    fn current_row(&self) -> usize {
        self.current_location.row
    }
    fn current_column(&self) -> usize {
        self.current_location.column
    }
    fn grid_width(&self) -> usize {
        self.grid.iter().next().unwrap().len()
    }
    fn grid_height(&self) -> usize {
        self.grid.len()
    }
    fn traverse_and_find_squares(&mut self) -> i64 {
        let mut squares_found: i64 = 0;
        while self.current_row() < self.grid_height() {
            while self.current_column() < self.grid_width() {
                if self.current_value() {
                    for n in self.current_column()..self.grid_width() {
                        if self.get_single_value(n, self.current_row()) {
                            let length = n - self.current_column();
                            if self.grid_height() > (self.current_row() +length) {
                                if self.get_single_value(self.current_column(), self.current_row() + length) && self.get_single_value(n, self.current_row() + length) && length != 0{
                                     squares_found += 1;
                                }
                            } 
                        }
                    }
                }
                self.advance_column();
            }
            self.rest_column();
            self.advance_row();
        }
        squares_found
    }
}

#[derive(Debug,Default)]
struct Location {
    row: usize,
    column: usize,
}

fn part_1() -> i64 {
    let file = File::open("inputs/day3_1");
    let mut content = String::new();
    let _ = file
        .expect("failed to read file")
        .read_to_string(&mut content);
   

    let _ = test_data();

    GridTraverse::new(&content).traverse_and_find_squares()  
}

fn part_2() -> i64 {
    let file = File::open("inputs/day3_2");
    let mut content = String::new();
    let _ = file
        .expect("failed to read file")
        .read_to_string(&mut content);
    let mut total: i64 = 0;

    total
}

fn test_data() -> &'static str {
    // should return 5 squares
    r"#.#.#
.....
#.#.#
.....
#.#.#"
}