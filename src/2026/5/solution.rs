use std::collections::{HashSet, VecDeque};
use std::io::Result;


static INPUT: &str = include_str!("./input.txt");


enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(s: &str) -> Button {
        if let Some(num) = s.strip_prefix('*') {
            Button::Multiply(num.parse().expect("Invalid multiplier"))
        } else if let Some(num) = s.strip_prefix('/') {
            Button::Divide(num.parse().expect("Invalid divisor"))
        } else if let Some((old, new)) = s.split_once("->") {
            Button::Replace(old.to_string(), new.to_string())
        } else {
            match s {
                "oct" => Button::Octal,
                "bksp" => Button::Backspace,
                _ => Button::Append(s.parse().expect("Invalid number to append")),
            }
        }
    }

    fn press(self: &Button, num: usize) -> usize {
        match self {
            Button::Multiply(value) => num * value,
            Button::Divide(value) => num / value,
            Button::Replace(old, new) => num.to_string().replace(old, new).parse().unwrap_or(0),
            Button::Octal => format!("{:o}", num).parse().unwrap(),
            Button::Backspace => num / 10,
            Button::Append(value) => format!("{}{}", num, value).parse().unwrap_or(0)
        }
    }
}


fn bfs(buttons: &[Button], max_depth: Option<usize>) -> usize {
    let mut frontier = VecDeque::from([(0,0)]);
    let mut visited = HashSet::from([0]);

    while let Some((value, depth)) = frontier.pop_front() {
        if max_depth.is_some_and(|limit| depth == limit) {
            continue;
        }
        buttons
            .iter()
            .map(|button| button.press(value))
            .filter(|&next| next <= 9999)
            .filter(|&next| visited.insert(next))
            .for_each(|next| frontier.push_back((next, depth + 1)));
    }
    visited.iter().sum()
}


fn main() -> Result<()> {
    let brackets = ['[',']'];
    let cleaned = INPUT.replace(|c| brackets.contains(&c), "");
    let buttons: Vec<Button> = cleaned
        .split_whitespace()
        .map(Button::parse)
        .collect();

    println!("Part 1: {}", bfs(&buttons, Some(3)));
    println!("Part 2: {}", bfs(&buttons, None));

    Ok(())
}