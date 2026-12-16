use std::collections::HashMap;
use std::fs;

fn main() {
    // Waypoints repeat as roygbvroygbv..., so each colour maps to a fixed
    // position in the cycle and distances are just arithmetic on those.
    let positions: HashMap<char, usize> =
        "roygbv".chars().enumerate().map(|(i,c)| (c,i)).collect();
    
    let input = fs::read_to_string("../input.txt").unwrap();

    // The robot starts at a red waypoint, then each instruction is a target
    // it travels to, so prepend 'r' as the starting position.
    let mut waypoints = vec!['r'];
    waypoints.extend(input.chars().filter(|c| c.is_alphabetic()));

    let total: usize = waypoints
        .windows(2)
        .map(|pair| {
            let step = (positions[&pair[1]] + 6 - positions[&pair[0]]) % 6;
            // A repeat colour means travelling a full loop to the *next* one.
            if step == 0 { 6 } else { step }
        })
        .sum();

    println!("Total sum of distances is {total}");
}
