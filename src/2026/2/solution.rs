use std::fs::File;
use std::io::{BufReader, Read, Result};


fn main() -> Result<()> {
    let file = File::open("./input.txt")?;
    let reader = BufReader::new(file);

    let mut waypoints = "roygbv".chars().cycle().peekable();
    let mut distance: u16 = 0;

    for b in reader.bytes() {
        let c: char = b? as char;
        let waypoint = loop {
            match waypoints.next() {
                Some(w) if w == c => {
                    distance += 1;
                    break w;
                },
                Some(_) => {
                    distance += 1
                },
                None => println!("Uh oh."),
            }
        };
        println!("Reached {}", waypoint);
    }

    println!("Part 1: {}", distance);

    Ok(())
}