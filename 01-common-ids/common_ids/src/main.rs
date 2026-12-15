use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};



fn main() -> io::Result<()> {
    let file = File::open("../input.txt")?;
    let reader = BufReader::new(file);

    let mut id_count = HashMap::<String, u32>::new();

    for line in reader.lines() {
        let line = line?;
        let count = id_count.entry(line).or_insert(0);
        *count += 1;
    }

    let mut sorted: Vec<_> = id_count.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let id_1_name: u32 = sorted[0].0.parse().unwrap();
    let id_1_count = sorted[0].1;

    let id_2_name: u32 = sorted[1].0.parse().unwrap();
    let id_2_count = sorted[1].1;

    let id_3_name: u32 = sorted[2].0.parse().unwrap();
    let id_3_count = sorted[2].1;

    println!("3 most common ids are: {} appearing {} times, {} appearing {} times and {} appearing {} times",
        id_1_name, id_1_count, id_2_name, id_2_count, id_3_name, id_3_count
    );
    println!("Multipled together, the answer is: {}", id_1_name * id_2_name * id_3_name);

    // Part 2

    sorted.sort_by_key(|a| a.1);
    let id_1_name: u32 = sorted[0].0.parse().unwrap();
    let id_1_count = sorted[0].1;

    let id_2_name: u32 = sorted[1].0.parse().unwrap();
    let id_2_count = sorted[1].1;

    let id_3_name: u32 = sorted[2].0.parse().unwrap();
    let id_3_count = sorted[2].1;

    println!("3 least common ids are: {} appearing {} times, {} appearing {} times and {} appearing {} times",
        id_1_name, id_1_count, id_2_name, id_2_count, id_3_name, id_3_count
    );
    println!("Multipled together, the answer is: {}", id_1_name * id_2_name * id_3_name);

    Ok(())
}


