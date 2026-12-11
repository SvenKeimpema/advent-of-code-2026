use std::{fs, io::Error};

fn password(initial_seed: &str, start_position: usize, pass_length: usize) -> String {
    let mut sequence = String::from(initial_seed);
    let initial_len = sequence.len();
    let mut block_index = 0;

    while sequence.len() < 100_000 {
        let reversed_block: String = sequence[block_index..block_index + block_index + 1]
            .chars()
            .rev()
            .collect();
        sequence += &reversed_block;
        block_index += 1;
    }

    let mut position = start_position - 1;
    let mut hops = 0;

    while position >= sequence.len() {
        let block = position - initial_len;

        // here we try to find what block we are exactly in(we split our sequence into blocks(e.g abcde => |a|cb|edc|baed|))
        // now for this we have our appended_offset right which we call L and we want the largest L that is inside of the sequence(block = L(L-1)/2)
        // this is something that we can solve quadratically by doing the formula you see below.

        // block = L(L-1) / 2 -> 2 * block = L(L-1) -> L^2 - L - 2 * block = 0
        // L = (1 + sqrt((-1)^2 - 4(1)(-2*block))) / 2 -> L = (1+sqrt(1+8*block))
        // cus a = 1, b = -1 and c = 2*block and we use x=(-b + sqrt(b^2 - 4ac)) / 2a
        let block_len = ((1.0 + (1.0 + 8.0 * block as f64).sqrt()) / 2.0) as usize;

        // try to find where the character we are looking for is in that block
        let offset_in_block = block - block_len * (block_len - 1) / 2;

        position = 2 * block_len - 2 - offset_in_block;
        hops += 1;
    }

    if hops % 2 == 0 {
        sequence[position..position + pass_length].chars().collect()
    } else {
        sequence[position + 1 - pass_length..=position]
            .chars()
            .rev()
            .collect()
    }
}

fn main() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents: Vec<&str> = contents
        .split("\n")
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let mut seed: String = contents[0].split(": ").nth(1).unwrap().into();
    let mut start = contents[1]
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

    let res = password(&mut seed, start, length);
    println!("res = {res}");

    //     start += 100000000000000;
    //
    //     let res = password(&mut seed, start, length);
    //     println!("res = {res}");

    Ok(())
}
