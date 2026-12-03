use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("01/input.txt")?;
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;
    let mut counts = HashMap::new();

    for line in lines {
        let _ = *counts.entry(line).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let mult: i32 = sorted
        .iter()
        .rev()
        .take(3)
        .map(|(key, _)| key.parse::<i32>().unwrap())
        .product();

    println!("{:?}", mult);

    Ok(())
}
