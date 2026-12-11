use std::{fs, io::Error};

#[derive(Debug)]
struct Rule {
    pub pos: usize,
    pub character: char,
}

impl Rule {
    fn new(pos: usize, character: char) -> Self {
        Self { pos, character }
    }
}

fn find_min_best_code_length(content: &str) -> usize {
    let mut rules: Vec<Rule> = Vec::new();
    for (c_idx, chr) in content.char_indices() {
        if chr != '?' {
            rules.push(Rule::new(c_idx, chr));
        }
    }

    for size in 1..=content.len() {
        if check_content_with_rules(&rules, size) {
            return size;
        }
    }

    0
}

fn check_content_with_rules(rules: &[Rule], size: usize) -> bool {
    let mut code: Vec<Option<char>> = vec![None; size];
    for rule in rules {
        match code[rule.pos % size] {
            None => code[rule.pos % size] = Some(rule.character),
            Some(c) if c != rule.character => return false,
            _ => {}
        }
    }
    true
}

fn part1() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents: Vec<&str> = contents
        .split("\n")
        .map(|c| c.trim())
        .filter(|l| !l.is_empty())
        .collect();

    let mut result = 0;

    for line in contents {
        result += find_min_best_code_length(line);
    }

    println!("ans = {result}");

    Ok(())
}

fn part2() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let contents = contents.replace("\n", "");
    let contents = contents.replace("\r", "");
    let contents = contents.trim();

    let res = find_min_best_code_length(contents);

    println!("{res}");

    Ok(())
}

fn main() -> Result<(), Error> {
    part1()?;
    part2()?;

    Ok(())
}
