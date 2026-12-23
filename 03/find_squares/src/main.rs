use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn is_square(grid: &[String], x: usize, y: usize, size: usize) -> bool {
    if grid[y].as_bytes()[x] == b'#'
        && grid[y + size].as_bytes()[x] == b'#'
        && grid[y].as_bytes()[x + size] == b'#'
        && grid[y + size].as_bytes()[x + size] == b'#'
    {
        return true;
    }
    false
}

fn is_rotated_square(
    set: &HashSet<(i32, i32)>,
    c1: (i32, i32),
    c2: (i32, i32),
    perp: (i32, i32),
) -> bool {
    if set.contains(&c1)
        && set.contains(&c2)
        && set.contains(&(c1.0 + perp.0, c1.1 + perp.1))
        && set.contains(&(c2.0 + perp.0, c2.1 + perp.1))
    {
        return true;
    }
    false
}

fn main() -> io::Result<()> {
    let file = File::open("../input.txt")?;
    let reader = BufReader::new(file);

    let mut grid = Vec::new();

    for line in reader.lines() {
        let s: String = line?.trim().to_string();
        grid.push(s);
    }

    let height = grid.len();
    let width = grid[0].len();

    // Part 1
    let mut square_count: usize = 0;
    for y in 0..height {
        for x in 0..width {
            let smallest_size = (height - y).min(width - x);
            for size in 1..smallest_size {
                if is_square(&grid, x, y, size){
                    square_count += 1;
                }
            }
        }
    }

    println!("Total squares counted: {}", square_count);

    // Part 2
    let mut rotated_square_count: usize = 0;

    let mut set = HashSet::<(i32, i32)>::new();
    // Read grid into HashSet for O(1) lookup of trees
    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.bytes().enumerate() {
            if cell == b'#' {
                set.insert((x as i32, y as i32));
            }
        }
    }

    let points: Vec<(i32, i32)> = set.iter().copied().collect();

    for &(x1, y1) in &points {
        for &(x2, y2) in &points {
            // (dx, dy) rotates 90 degrees into (-dy, dx)
            if (x1, y1) == (x2, y2) {
                continue;
            }
            let perp = (-(y2 - y1), x2 - x1);
            if is_rotated_square(&set, (x1, y1), (x2, y2), perp) {
                rotated_square_count += 1
            }
        }
    }

    // We count a square per edge so need to divide the final answer by 4
    println!(
        "Total rotated squares counted: {}",
        rotated_square_count / 4
    );

    Ok(())
}
