use std::collections::HashMap;
use std::fs;

fn get_distances(waypoints: &[char], positions: &HashMap<char, usize>) -> usize {
   return waypoints
        .windows(2)
        .map(|pair| {
            let step = (positions[&pair[1]] + 6 - positions[&pair[0]]) % 6;
            // A repeat colour means travelling a full loop to the *next* one.
            if step == 0 { 6 } else { step }
        })
        .sum();
}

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

    let total: usize = get_distances(&waypoints, &positions);

    println!("Total sum of distances is {total}");

    // Part 2

    // The longest distance at each waypoint is the same letter for a 
    // full loop than each closest letter going backwards
    // Drain red first then jump backwards through the
    // cycle so each colour change is the longest possible move.
    let custom_order = ['r','v','b','g','y','o'];
    waypoints.sort_by_key(|c| {
        custom_order.
        iter().
        position(|&order_c| order_c == *c)
        .unwrap_or(usize::MAX)
    });
    let total: usize = get_distances(&waypoints, &positions);

    println!("Total sum of sorted distances is {total}");
}
