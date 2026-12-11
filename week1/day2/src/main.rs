use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Error,
};

fn parse_program() -> Result<Vec<String>, Error> {
    let contents = fs::read_to_string("input.txt")?;

    Ok(contents
        .split("")
        .into_iter()
        .filter(|n| !n.trim().is_empty())
        .map(|v| v.into())
        .collect())
}

fn part1() -> Result<(), Error> {
    let program = parse_program()?;

    let map: HashMap<String, usize> = HashMap::from([
        (String::from("r"), 1),
        (String::from("o"), 2),
        (String::from("y"), 3),
        (String::from("g"), 4),
        (String::from("b"), 5),
        (String::from("v"), 6),
    ]);

    let mut res = 0;

    // starting pos is 'r' so we choose 1 here
    let mut curr_val = 1;

    for dst in program {
        let val = *map.get(&dst).unwrap();

        if val < curr_val {
            res += 6 - curr_val + val;
        } else if val > curr_val {
            res += val - curr_val;
        } else {
            res += 6;
        }

        curr_val = val;
    }

    println!("res = {res}");

    Ok(())
}

fn part2() -> Result<(), Error> {
    let program = parse_program()?;
    let colors = ["r", "o", "y", "g", "b", "v"];

    let mut counts = [0usize; 6];
    for c in &program {
        let i = colors.iter().position(|x| *x == c.as_str()).unwrap();
        counts[i] += 1;
    }

    let mut pos = 0;
    let mut result = 0;

    for step in 0..6 {
        let idx = (6 - step) % 6;
        let n = counts[idx];
        if n == 0 {
            continue;
        }
        let mut first = (idx + 6 - pos) % 6;
        if first == 0 {
            first = 6;
        }
        result += first + (n - 1) * 6;
        pos = idx;
    }

    println!("result = {result}");
    Ok(())
}

fn main() -> Result<(), Error> {
    // part1()?;
    part2()?;

    Ok(())
}
