use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};



fn main() -> io::Result<()> {
    let file = File::open("../input.txt")?;
    let reader = BufReader::new(file);

    let mut id_count = HashMap::<u32, u32>::new();

    for line in reader.lines() {
        let id: u32 = line?.trim().parse().expect("line was not a valid integer");
        *id_count.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = id_count.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let product: u32 = sorted
        .iter()
        .take(3)
        .map(|(id, _count)| **id)
        .product();

    println!("The most common ids are:");
    for (id, count) in sorted.iter().take(3) {
        println!("{id} appears {count} times");
    }
    println!("Multipled together, the answer is: {}", product);

    // Part 2
    sorted.sort_by_key(|a| a.1);
    let product: u32 = sorted
        .iter()
        .take(3)
        .map(|(id, _count)| **id)
        .product();

    println!("The least common ids are:");
    for (id, count) in sorted.iter().take(3) {
        println!("{id} appears {count} times");
    }
    println!("Multipled together, the answer is: {}", product);

    Ok(())
}


