use std::{collections::HashMap, fs, io::Error};
const COLORS: [&str; 6] = ["r", "o", "y", "g", "b", "v"];

fn find_best_possible_code(content: &str) -> usize {
    // k = depth, v = all possible combinations at depth
    let mut combinations: HashMap<usize, Vec<String>> = HashMap::from([(
        0,
        COLORS.into_iter().map(|color| color.to_string()).collect(),
    )]);

    for curr_depth in 0..content.len() {
        if check_combinations_at_depth(content, combinations.get(&curr_depth).unwrap()) {
            return curr_depth + 1;
        }

        // We didn't find the correct combination at the current depth so we build all next possible combinations for the next depth
        let next_combinations: Vec<String> = combinations[&curr_depth]
            .iter()
            .flat_map(|combination| {
                COLORS
                    .iter()
                    .map(move |color| format!("{combination}{color}"))
            })
            .collect();

        combinations.insert(curr_depth + 1, next_combinations);
    }

    0
}

fn check_combinations_at_depth(content: &str, combinations: &[String]) -> bool {
    let combination_len = combinations.get(0).unwrap().len();

    for combination in combinations {
        let mut found = true;

        for (idx, chr) in content.char_indices() {
            if chr != '?' && chr != combination.chars().nth(idx % combination_len).unwrap() {
                found = false;
                break;
            }
        }

        if found {
            return true;
        }
    }

    false
}

fn main() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents: Vec<&str> = contents
        .split("\n")
        .map(|c| c.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let mut result = 0;

    for line in contents {
        result += find_best_possible_code(line);
    }

    println!("ans = {result}");

    Ok(())
}
