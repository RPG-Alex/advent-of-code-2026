use std::{fs::File, io::Read};

fn main() {
    let part1 = part_1();
    println!("part 1: {}\n", part1);
    let part2 = part_2();
    println!("part 2: {}", part2);
}

#[derive(Debug,Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn parse_color(letter: char) -> Color {
        match letter {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            val => panic!("invalid color! {val}")
        }
    }

    fn next_color(&self) -> Color {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet, 
            Self::Violet => Self::Red,
        }
    }

    fn next_distance(current: Color, next: Color) -> i64 {
        if current == next {
            return  6;
        }
        
        let mut distance = 0;

        let mut current_color = current;
        
        while current_color != next {
            distance +=1;
            current_color = current_color.next_color();
        }

        distance
    }

}


fn part_1() -> i64 {
    let file = File::open("inputs/day2_1");
    let mut content = String::new();
    let _ = file
        .expect("failed to read file")
        .read_to_string(&mut content);
    let mut total: i64 = 0;
    
    let _ = test_input();

    let mut current_color = Color::Red;

    for char in content.trim().chars().into_iter() {
        let next_color = Color::parse_color(char);
        total += Color::next_distance(current_color, next_color);
        current_color = next_color;
    }

    total
}

fn part_2() -> i64 {
    let file = File::open("inputs/day2_1");
    let mut content = String::new();
    let _ = file
        .expect("failed to read file")
        .read_to_string(&mut content);
    let mut total: i64 = 0;
    
    let _ = test_input_two();

    let mut colors: Vec<Color> = Vec::new();

    for char in content.trim().chars() {
        let color = Color::parse_color(char);
        colors.push(color);
    }

    colors.sort_by_key(|color| match color {
        Color::Red => 0,
        Color::Orange => 5,
        Color::Yellow => 4,
        Color::Green => 3,
        Color::Blue => 2,
        Color::Violet => 1,
    });

    let mut current_color = Color::Red;

    for next_color in colors.iter() {
        let distance = Color::next_distance(current_color, *next_color);
        current_color = *next_color;
        total += distance;
    }

    total
}

fn test_input() -> &'static str {
    // should return 16
    r"obbvb"
}

fn test_input_two() -> &'static str {
    // should return 103
    r"roygbvroygbvroygbv"
}
