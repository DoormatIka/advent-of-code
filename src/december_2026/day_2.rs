// https://adventofcode.com/2026/day/2

use std::collections::HashMap;
use std::fs;

pub fn day_2_main() {
    let program =
        fs::read_to_string("./src/december_2026/inputs/day_2.txt").expect("No file found!");
    let program = program.trim();
    let program = String::from("vvvvvv"); // doesn't work for vvvvvv, but works for roygbv, vbgyor
    let waypoints = String::from("roygbv");
    let paths: Vec<char> = waypoints.chars().collect();

    let mut distance = 1;
    let mut path_ptr = 0;

    for (i, p_ch) in program.chars().enumerate() {
        loop {
            let current_char = paths[(path_ptr + 1) % paths.len()];
            if current_char == p_ch {
                break;
            }
            path_ptr += 1;
            distance += 1;
        }
    }

    println!("distance: {}", distance);
}
