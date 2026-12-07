// https://adventofcode.com/2026/day/1

use std::collections::HashMap;
use std::fs;

pub fn day_1_main() {
    let s = fs::read_to_string("./src/december_2026/inputs/day_1.txt").expect("No file found!");

    let nums: Vec<i32> = s.split("\r\n").filter_map(|v| v.parse().ok()).collect();
    let mut counter: HashMap<i32, u32> = HashMap::new();

    for num in nums {
        if let Some(counter) = counter.get_mut(&num) {
            *counter += 1;
        } else {
            counter.insert(num, 0);
        }
    }

    let mut sorted = Vec::from_iter(counter.iter());
    sorted.sort_by_key(|(_, a)| *a);
    sorted.reverse();

    let part_1_answer: i32 = sorted[0..3].iter().map(|(a, _)| **a).product();
    let part_2_answer: i32 = sorted[sorted.len() - 3..]
        .iter()
        .map(|(a, _)| **a)
        .product();

    println!("part 1 answer is: {}", part_1_answer);
    println!("part 2 answer is: {}", part_2_answer);
}
