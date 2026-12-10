// https://adventofcode.com/2026/day/2

use std::collections::HashMap;
use std::fs;

pub fn day_2_main() {
    let program =
        fs::read_to_string("./src/december_2026/inputs/day_2.txt").expect("No file found!");
    let program = program.trim().to_string();
    // let program = String::from("roygbvroygbvroygbv");
    let waypoints = String::from("roygbv");
    let paths: Vec<char> = waypoints.chars().collect();

    let mut distance = 1;
    let mut path_ptr = 0;

    let program = sort_program(waypoints, program);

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

    println!("distance: {}, {}", distance, program);
}

fn sort_program(waypoints: String, program: String) -> String {
    // for part 2: we need to organize it by:
    //    - the first letter on the waypoints (r)
    //    - the last letter (v)
    //    - the last letter - 1 (b)
    // until the first letter + 1 (o) is reached.
    //
    // This makes it so the robot moves as far as possible.
    //
    // This is a naive algorithm LMAO
    let mut sorted_program = String::new();

    let waypoints: Vec<char> = waypoints.chars().collect();
    let first_waypoint = waypoints.first().unwrap();
    let first_way_count = program.chars().filter(|c| *c == *first_waypoint).count();
    sorted_program.push_str(&first_waypoint.to_string().repeat(first_way_count));

    for waypoint in waypoints[1..].iter().rev() {
        let count = program.chars().filter(|c| *c == *waypoint).count();
        sorted_program.push_str(&waypoint.to_string().repeat(count));
    }

    sorted_program
}
