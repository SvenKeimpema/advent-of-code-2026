use std::{fs, io::Error};

fn count_squares(contents: Vec<&str>) -> i32 {
    let mut curr_pos = (0, 0);
    let mut total_squares = 0;

    while curr_pos.0 < contents.len() {
        if contents[curr_pos.0].chars().nth(curr_pos.1).unwrap() != '#' {
            curr_pos.1 += 1;
            if curr_pos.1 >= contents.get(0).unwrap().len() {
                curr_pos.1 = 0;
                curr_pos.0 += 1;
            }
            continue;
        }

        let mut curr_squares = 0;
        let mut dst = (1, 1);
        while curr_pos.0 + dst.0 < contents.len()
            && curr_pos.1 + dst.1 < contents.get(0).unwrap().len()
        {
            if contents
                .get(curr_pos.0 + dst.0)
                .unwrap()
                .chars()
                .nth(curr_pos.1 + dst.1)
                .unwrap()
                == '#'
                && contents
                    .get(curr_pos.0 + dst.0)
                    .unwrap()
                    .chars()
                    .nth(curr_pos.1)
                    .unwrap()
                    == '#'
                && contents
                    .get(curr_pos.0)
                    .unwrap()
                    .chars()
                    .nth(curr_pos.1 + dst.1)
                    .unwrap()
                    == '#'
            {
                curr_squares += 1;
            }
            dst.0 += 1;
            dst.1 += 1;
        }

        curr_pos.1 += 1;
        if curr_pos.1 >= contents.get(0).unwrap().len() {
            curr_pos.1 = 0;
            curr_pos.0 += 1;
        }

        total_squares += curr_squares;
    }

    total_squares
}

fn count_rotated_squares(contents: Vec<&str>) -> i32 {
    let mut curr_pos = (0, 0);
    let mut total_squares = 0;

    let col_size = contents.get(0).unwrap().len();
    let row_size = contents.len();

    while curr_pos.0 < contents.len() {
        let mut curr_squares = 0;

        let max_dst = (row_size - 1 - curr_pos.0).min(col_size - 1 - curr_pos.1);

        for dst in 2..=max_dst {
            for m in 1..dst {
                let lt = (curr_pos.0, curr_pos.1 + m);
                let rt = (curr_pos.0 + m, curr_pos.1 + dst);
                let lb = (curr_pos.0 + dst - m, curr_pos.1);
                let rb = (curr_pos.0 + dst, curr_pos.1 + dst - m);

                if contents.get(lt.0).unwrap().chars().nth(lt.1).unwrap() == '#'
                    && contents.get(rt.0).unwrap().chars().nth(rt.1).unwrap() == '#'
                    && contents.get(lb.0).unwrap().chars().nth(lb.1).unwrap() == '#'
                    && contents.get(rb.0).unwrap().chars().nth(rb.1).unwrap() == '#'
                {
                    curr_squares += 1;
                }
            }
        }

        curr_pos.1 += 1;
        if curr_pos.1 >= col_size {
            curr_pos.1 = 0;
            curr_pos.0 += 1;
        }

        total_squares += curr_squares;
    }

    total_squares
}

fn main() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents: Vec<&str> = contents
        .split("\n")
        .map(|c| c.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let total_squares = count_squares(contents.clone());

    println!("part1 = {total_squares}");

    let rotated_squares = count_rotated_squares(contents);

    println!("rotated = {rotated_squares}");

    let total_squares = total_squares + rotated_squares;

    println!("part2 = {total_squares}");

    Ok(())
}
