use std::io;
use std::sync::LazyLock;


const TREE: u8 = 35;


static GRID: LazyLock<Vec<Vec<u8>>> = LazyLock::new(|| {
    include_str!("./input.txt")
        .lines()
        .map(|line| line.trim().as_bytes().to_vec())
        .collect()
});


fn is_tree(col: usize, row: usize) -> bool {
    GRID[col][row] == TREE
}


fn main() -> io::Result<()> {
    let rows: usize = GRID.len();
    let cols: usize = GRID[0].len();
    let mut p1_squares = 0;
    let mut p2_squares = 0;

    for r in 0..rows {
        for c in  0..cols {
            if !is_tree(c, r) {
                continue;
            }
            // P1
            for radius in 1..std::cmp::min(cols-c, rows-r) {
                if is_tree(c+radius, r) && is_tree(c, r+radius) && is_tree(c+radius, r+radius) {
                    p1_squares += 1;
                }
            }
            // P2
            for rb in 0..=c.min(rows-r-1) {
                for cb in 1..std::cmp::min(cols-c, rows-r-rb) {
                    if is_tree(c+cb, r+rb) && is_tree(c-rb+cb, r+rb+cb) && is_tree(c-rb, r+cb) {
                        p2_squares += 1;
                    }
                }
            }
        }
    }

    println!("Part 1: {}", p1_squares);
    println!("Part 2: {}", p2_squares);

    
    Ok(())
}