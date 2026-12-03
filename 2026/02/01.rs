use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("02/input.txt")?;
    let reader = BufReader::new(file);

    let mut instructions = ['o', 'y', 'g', 'b', 'v', 'r'].into_iter().cycle();

    let first_line = reader.lines().next().unwrap().unwrap();
    let program = first_line.chars();

    let mut distance = 0;

    for step in program {
        let steps = instructions.position(|x| x == step).unwrap() + 1;
        println!("{}", steps);
        distance += steps;
    }

    println!("{}", distance);

    Ok(())
}
