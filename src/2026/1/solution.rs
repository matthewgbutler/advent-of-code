use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};


fn main() -> Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut freq: HashMap<u32,u32> = HashMap::new();

    for line in reader.lines() {
        let num: u32 = line?.parse().unwrap();
        *freq.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = freq.iter().collect();
    
    // Part 1
    entries.sort_by(|a,b| b.1.cmp(a.1));
    let max_product: u32 = entries
        .iter()
        .take(3)
        .map(|(&k,_)| k)
        .product();

    println!("Part 1: {}", max_product);

    // Part 2
    entries.sort_by(|a,b| a.1.cmp(b.1));
    let min_product: u32 = entries
        .iter()
        .take(3)
        .map(|(&k,_)| k)
        .product();

    println!("Part 2: {}", min_product);

    Ok(())
}