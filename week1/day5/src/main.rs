use day5::buttons::{AddNum, Bksp, Button, ChangeNum, Divide, Multiply, Oct};
use std::{collections::HashSet, fs, io::Error};

fn compile_buttons(contents: Vec<String>) -> Vec<Button> {
    let mut buttons = Vec::new();

    for content in contents {
        match content {
            s if s.starts_with("*") => {
                buttons.push(Button::Multiply(Multiply::new(s.chars().nth(1).unwrap())))
            }
            s if s.starts_with("/") => {
                buttons.push(Button::Divide(Divide::new(s.chars().nth(1).unwrap())))
            }
            s if s.chars().nth(0).unwrap().is_numeric() && s.len() == 1 => {
                buttons.push(Button::AddNum(AddNum::new(s.chars().nth(0).unwrap())));
            }
            s if s.chars().nth(0).unwrap().is_numeric() && s.len() > 1 => {
                buttons.push(Button::ChangeNum(ChangeNum::new(
                    s.chars().nth(0).unwrap(),
                    s.chars().nth(3).unwrap(),
                )));
            }
            s if s == "oct" => buttons.push(Button::Oct(Oct::new())),
            s if s == "bksp" => buttons.push(Button::Bksp(Bksp::new())),
            String { .. } => eprintln!("button not implemented: {}", content),
        }
    }

    buttons
}

fn bfs(buttons: Vec<Button>) -> i64 {
    let mut seen: HashSet<i64> = HashSet::new();
    let mut combinations: HashSet<i64> = HashSet::from([0]);

    for _it in 0..8 {
        let mut new_combinations: HashSet<i64> = HashSet::new();

        for num in &combinations {
            for button in &buttons {
                let mut temp = num.clone();

                button.button(&mut temp);

                if !seen.contains(&temp) {
                    seen.insert(temp.clone());
                    new_combinations.insert(temp);
                }
            }
        }

        combinations = new_combinations;
    }

    seen.iter().sum()
}

fn bfs_part_2(buttons: Vec<Button>) -> i64 {
    let mut seen: HashSet<i64> = HashSet::new();
    let mut combinations: HashSet<i64> = HashSet::from([0]);

    loop {
        let mut new_combinations: HashSet<i64> = HashSet::new();

        for num in &combinations {
            for button in &buttons {
                let mut temp = num.clone();

                button.button(&mut temp);

                if !seen.contains(&temp) && temp <= 9999 {
                    seen.insert(temp.clone());
                    new_combinations.insert(temp);
                }
            }
        }

        if new_combinations.len() == 0 {
            break;
        }

        combinations = new_combinations;
    }

    seen.iter().sum()
}

fn main() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents: Vec<String> = contents
        .split(" ")
        .map(|s| s.replace("[", "").replace("]", "").trim().into())
        .collect();

    // let buttons = compile_buttons(contents);
    // let result = bfs(buttons);
    // println!("part1 = {}", result);

    let buttons = compile_buttons(contents);
    let result = bfs_part_2(buttons);
    println!("part2 = {}", result);

    Ok(())
}
