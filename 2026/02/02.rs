use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("02/input.txt")?;
    let reader = BufReader::new(file);

    let mut instructions = ['o', 'y', 'g', 'b', 'v', 'r'].into_iter().cycle();

    let first_line = reader.lines().next().unwrap().unwrap();
    let program = first_line.chars();

    let counts: HashMap<char, usize> = program.fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });
    let order = ['r', 'v', 'b', 'g', 'y', 'o'].into_iter();
    let mut new_program = Vec::new();
    for letter in order {
        let mut test: Vec<char> =
            std::iter::repeat_n(letter, *counts.get(&letter).unwrap_or(&0)).collect();
        new_program.append(&mut test);
    }

    let mut distance = 0;

    for step in new_program {
        let steps = instructions.position(|x| x == step).unwrap() + 1;
        distance += steps;
    }

    println!("{}", distance);

    Ok(())
}
