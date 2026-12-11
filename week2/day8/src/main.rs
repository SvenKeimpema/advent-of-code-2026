use std::{fs, io::Error};

fn part1(seed: &mut str, start: usize, pass_length: usize) -> String {
    let mut seed = String::from(seed);
    let mut runs = 0;

    while seed.len() < start + pass_length {
        let add: String = seed[runs..runs + runs + 1].chars().rev().collect();
        seed += &add;
        runs += 1;
    }

    String::from(&seed[start - 1..start + pass_length - 1])
}

fn main() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents: Vec<&str> = contents
        .split("\n")
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let mut seed: String = contents[0].split(": ").nth(1).unwrap().into();
    let start = contents[1]
        .split(": ")
        .nth(1)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let length = contents[2]
        .split(": ")
        .nth(1)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let res = part1(&mut seed, start, length);
    println!("res = {res}");

    Ok(())
}
