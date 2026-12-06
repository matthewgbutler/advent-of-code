use std::io::Result;


static INPUT: &str = include_str!("./input.txt");


const WILDCARD: usize = 63;


fn min_inst(bc: &str) -> usize {
    let min = bc.len();
    for seq in 1..min {
        let valid = (0..seq).all(|off| {
            let mut sbc = bc.bytes().skip(off).step_by(seq).filter(|&c| usize::from(c) != WILDCARD);
            sbc.next().is_none_or(|first| sbc.all(|b| b == first))
        });
        if valid {
            return seq;
        }
    }
    return min;
}


fn main() -> Result<()> {
    let mut p1 = 0;

    for bc in INPUT.trim().lines() {
        p1 += min_inst(bc);
    }

    let longboi = INPUT.replace(&['\r','\n'][..], "");
    let p2 = min_inst(&longboi);

    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);
    Ok(())

}