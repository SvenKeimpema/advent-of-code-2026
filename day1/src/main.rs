use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::Error,
};

fn main() -> Result<(), Error> {
    let contents = fs::read_to_string("input.txt")?;
    let mut common: HashMap<i32, i32> = HashMap::new();

    contents
        .split("\n")
        .into_iter()
        .filter(|n| !n.trim().is_empty())
        .map(|n| n.trim_end().parse::<i32>().unwrap())
        .for_each(|n| {
            common.entry(n).and_modify(|x| *x += 1).or_insert_with(|| 1);
        });

    let mut freq = common.into_iter().collect::<Vec<(i32, i32)>>();
    freq.sort_by(|&(_, v_a), &(_, v_b)| v_b.cmp(&v_a));

    let final_value_part_1 = freq
        .clone()
        .into_iter()
        .take(3)
        .map(|(k, _)| k)
        .reduce(|acc, x| acc * x)
        .unwrap();

    println!("part1 = {final_value_part_1}");

    freq.sort_by(|&(_, v_a), &(_, v_b)| v_b.cmp(&v_a).reverse());

    let final_value_part_2 = freq
        .into_iter()
        .take(3)
        .map(|(k, _)| k)
        .reduce(|acc, x| acc * x)
        .unwrap();

    println!("part2 = {final_value_part_2}");

    Ok(())
}
