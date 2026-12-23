use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn check_square(grid: &[String], x: usize, y: usize, size: usize) -> usize{
    if grid[y].as_bytes()[x] == b'#'
    && grid[y+size].as_bytes()[x] == b'#'
    && grid[y].as_bytes()[x+size] == b'#'
    && grid[y+size].as_bytes()[x+size] == b'#' {
        return 1;
    }
    0
}

fn main() -> io::Result<()>  {    
    let file = File::open("../input.txt")?;
    let reader = BufReader::new(file);

    let mut grid = Vec::new();

    for line in reader.lines(){
        let s: String = line?.trim().parse().expect("error reading input");
        grid.push(s);
    }

    let mut result: usize = 0;
    let height = grid.len();
    let length = grid[0].len();
    for (y, row) in  grid.iter().enumerate() {
        for (x, cell) in row.chars().enumerate() {
            let smallest_size = (height - y).min(length - x);
            for size in 1..smallest_size {
                result += check_square(&grid, x, y, size);
            }
        }
    }

    println!("Total squares counted: {}", result);

    Ok(())

}
