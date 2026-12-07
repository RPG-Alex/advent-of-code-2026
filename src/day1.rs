use std::{cmp::Reverse, collections::HashMap, fs::File, io::Read};

fn main() {
    let part1 = part_1();
    println!("part 1: {}\n", part1);
    let part2 = part_2();
    println!("part 2: {}", part2);
}

fn part_1() -> i64 {
    let file = File::open("inputs/day1_1");

    let mut content = String::new();
    let _ = file
        .expect("failed to read file")
        .read_to_string(&mut content);

    let _ = test_input();
    let mut vals: HashMap<i64, i64> = HashMap::new(); // key id, val num times seen
    for row in content.lines() {
        let key = row.parse::<i64>().unwrap();
        *vals.entry(key).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = vals.iter().collect();
    entries.sort_unstable_by_key(|(_, value)| Reverse(**value));

    let total = entries
        .into_iter()
        .take(3)
        .map(|(key, _)| *key)
        .product::<i64>();

    total
}

fn part_2() -> i64 {
    let file = File::open("inputs/day1_2");
    let mut content = String::new();
    let _ = file
        .expect("failed to read file")
        .read_to_string(&mut content);
    let _ = test_input();
    let mut vals: HashMap<i64, i64> = HashMap::new(); // key id, val num times seen
    for row in content.lines() {
        let key = row.parse::<i64>().unwrap();
        *vals.entry(key).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = vals.iter().collect();
    entries.sort_unstable_by_key(|(_, value)| **value);

    let total = entries
        .into_iter()
        .take(3)
        .map(|(key, _)| *key)
        .product::<i64>();

    total
}

fn test_input() -> &'static str {
    r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
}
