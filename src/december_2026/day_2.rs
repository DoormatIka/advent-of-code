// https://adventofcode.com/2026/day/2

use std::collections::HashMap;
use std::fs;

pub fn day_2_main() {
    let program =
        fs::read_to_string("./src/december_2026/inputs/day_2.txt").expect("No file found!");
    let program = program.trim();
    let program = String::from("vrvbvg");
    let waypoints = String::from("roygbv");
    let paths: Vec<char> = waypoints.chars().collect();

    let mut distance = 1;
    let mut path_ptr = 0;

    // for part 2: we need to organize it by:
    //    - the first letter on the waypoints (r)
    //    - the last letter (v)
    //    - the last letter - 1 (b)
    // until the first letter + 1 (o) is reached.
    //
    // This makes it so the robot moves as far as possible.

    for (i, p_ch) in program.chars().enumerate() {
        loop {
            path_ptr += 1;
            distance += 1;

            let current_char = paths[(path_ptr + 1) % paths.len()];
            if current_char == p_ch {
                break;
            }
        }
    }

    println!("distance: {}", distance);
}
