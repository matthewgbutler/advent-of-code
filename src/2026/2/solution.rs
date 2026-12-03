use std::collections::HashSet;
use std::io::Result;

fn main() -> Result<()> {
    let content = std::fs::read_to_string("./input.txt")?;
    let uniq = content.chars().collect::<HashSet<_>>().len();
    
    let mut waypoints = "roygbv".chars().cycle().peekable();
    let mut distance: u16 = 0;

    for c in content.chars() {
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
    println!("Part 2: {}", content.trim().len() * 6 - uniq);

    Ok(())
}