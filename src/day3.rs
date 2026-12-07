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
    fn advance_row(&mut self) {
        self.current_location.row += 1;
    }
    fn advance_column(&mut self) {
        self.current_location.column += 1;
    }
    fn grid_width(&self) -> usize {
        self.grid.iter().next().unwrap().len()
    }
    fn grid_height(&self) -> usize {
        self.grid.len()
    }
    fn traverse_and_find_squares(&mut self) -> i64 {
        let mut squares_found: i64 = 0;
        while self.current_location.row < self.grid_height() {
            while self.current_location.column < self.grid_width() {
                if self.grid[self.current_location.column][self.current_location.row] {
                    
                }
                if self.current_location.column == self.grid_width() {
                    self.current_location.row += 1;
                    self.current_location.column = 0;
                } else {
                    self.current_location.column +=1;
                }
            }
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
    let mut total: i64 = 0;

    let content = test_data();

    



    total
}

fn part_2() -> i64 {
    let file = File::open("inputs/day3_1");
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