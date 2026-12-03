use std::fs::File;
use std::io::{BufReader, Read, Result};


fn main() -> Result<()> {
    let file = File::open("./input.txt")?;
    let reader = BufReader::new(file);

    let mut waypoints = "roygbv".chars().cycle().peekable();
    let mut distance: u16 = 0;

    for b in reader.bytes() {
        let c: char = b? as char;

        if *waypoints.peek().unwrap() == c {
            distance += 6;
            continue;
        }

        loop {
            waypoints.next();
            distance += 1;
            if *waypoints.peek().unwrap() == c {
                break;
            }
        };
    }

    println!("Part 1: {}", distance);

    Ok(())
}