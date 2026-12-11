use std::{collections::HashMap, fs, io::Error};

#[derive(Debug)]
struct Location {
    x: i64,
    y: i64,
}

#[derive(Debug)]
struct OffsetLocation {
    offset_x: i64,
    offset_y: i64,
    offset_id: String,
}

#[derive(Debug)]
struct BetweenLocation {
    between1: String,
    between2: String,
}

#[derive(Debug)]
enum Instruction {
    Found(Location),
    FindOffset(OffsetLocation),
    FindBetween(BetweenLocation),
}

/// HashMap contains the id as a String and the instruction on how to get that ID(might already have been found)
fn parse(contents: Vec<&str>) -> HashMap<String, Instruction> {
    let mut result: HashMap<String, Instruction> = HashMap::new();

    for content in contents {
        let c: Vec<&str> = content.split(" ").collect();
        match content {
            l if l.contains("at") => {
                let id = c[0];
                let (n1, n2) = c[c.len() - 1].split_once(",").unwrap();
                result.insert(
                    id.into(),
                    Instruction::Found(Location {
                        x: n1.parse().unwrap(),
                        y: n2.parse().unwrap(),
                    }),
                );
            }
            l if l.contains("from") => {
                let id = c[0];
                let (n1, n2) = c[2].split_once(",").unwrap();
                let offset_id = c[c.len() - 1];
                result.insert(
                    id.into(),
                    Instruction::FindOffset(OffsetLocation {
                        offset_x: n1.parse().unwrap(),
                        offset_y: n2.parse().unwrap(),
                        offset_id: offset_id.into(),
                    }),
                );
            }
            l if l.contains("between") => {
                let id = c[0];
                let n1 = c[c.len() - 3];
                let n2 = c[c.len() - 1];

                result.insert(
                    id.into(),
                    Instruction::FindBetween(BetweenLocation {
                        between1: n1.into(),
                        between2: n2.into(),
                    }),
                );
            }
            &_ => {}
        }
    }

    result
}

fn parse2(contents: Vec<&str>) -> HashMap<String, Vec<Instruction>> {
    let mut result: HashMap<String, Vec<Instruction>> = HashMap::new();

    for content in contents {
        let c: Vec<&str> = content.split(" ").collect();
        match content {
            l if l.contains("at") => {
                let id = c[0];
                let (n1, n2) = c[c.len() - 1].split_once(",").unwrap();
                result
                    .entry(id.into())
                    .or_default()
                    .push(Instruction::Found(Location {
                        x: n1.parse().unwrap(),
                        y: n2.parse().unwrap(),
                    }));
            }
            l if l.contains("from") => {
                let id = c[0];
                let (n1, n2) = c[2].split_once(",").unwrap();
                let offset_id = c[c.len() - 1];

                result
                    .entry(id.into())
                    .or_default()
                    .push(Instruction::FindOffset(OffsetLocation {
                        offset_x: n1.parse().unwrap(),
                        offset_y: n2.parse().unwrap(),
                        offset_id: offset_id.into(),
                    }));
            }
            l if l.contains("between") => {
                let id = c[0];
                let n1 = c[c.len() - 3];
                let n2 = c[c.len() - 1];

                result
                    .entry(id.into())
                    .or_default()
                    .push(Instruction::FindBetween(BetweenLocation {
                        between1: n1.into(),
                        between2: n2.into(),
                    }));
            }
            &_ => {}
        }
    }

    result
}

fn part1(locations: &HashMap<String, Instruction>, instruction: &Instruction) -> (i64, i64) {
    match instruction {
        Instruction::Found(instruction) => return (instruction.x, instruction.y),
        Instruction::FindOffset(instruction) => {
            let offset_instruction = locations.get(&instruction.offset_id).unwrap();
            let offset_location = part1(&locations, offset_instruction);
            return (
                offset_location.0 + instruction.offset_x,
                offset_location.1 + instruction.offset_y,
            );
        }
        Instruction::FindBetween(instruction) => {
            let between1 = part1(&locations, locations.get(&instruction.between1).unwrap());
            let between2 = part1(&locations, locations.get(&instruction.between2).unwrap());

            return ((between1.0 + between2.0) / 2, (between1.1 + between2.1) / 2);
        }
    }
}

fn part2(locations: &HashMap<String, Vec<Instruction>>) -> (i64, i64) {
    // Give every location name its own column number in the matrix.
    let mut column_of_location: HashMap<&str, usize> = HashMap::new();
    for (location, instructions) in locations {
        let mut names = vec![location.as_str()];
        for instruction in instructions {
            match instruction {
                Instruction::Found(_) => {}
                Instruction::FindOffset(offset) => names.push(&offset.offset_id),
                Instruction::FindBetween(between) => {
                    names.push(&between.between1);
                    names.push(&between.between2);
                }
            }
        }
        for name in names {
            let next_column = column_of_location.len();
            column_of_location.entry(name).or_insert(next_column);
        }
    }

    let unknown_count = column_of_location.len();
    // The last two columns hold the right-hand side: the x and y value of the equation.
    let x_value = unknown_count;
    let y_value = unknown_count + 1;

    // Turn every instruction into one row: (coefficients for each location) = (x, y).
    let mut equations: Vec<Vec<f64>> = Vec::new();
    for (location, instructions) in locations {
        for instruction in instructions {
            let mut row = vec![0.0; unknown_count + 2];
            let location_column = column_of_location[location.as_str()];

            match instruction {
                // `A is at x,y`  =>  A = (x, y)
                Instruction::Found(found) => {
                    row[location_column] = 1.0;
                    row[x_value] = found.x as f64;
                    row[y_value] = found.y as f64;
                }
                // `A is dx,dy from B`  =>  A - B = (dx, dy)
                Instruction::FindOffset(offset) => {
                    row[location_column] += 1.0;
                    row[column_of_location[offset.offset_id.as_str()]] -= 1.0;
                    row[x_value] = offset.offset_x as f64;
                    row[y_value] = offset.offset_y as f64;
                }
                // `A is between B and C`  =>  A = (B + C) / 2  =>  2A - B - C = (0, 0)
                // (multiplied by 2 so we don't need fractions)
                Instruction::FindBetween(between) => {
                    row[location_column] += 2.0;
                    row[column_of_location[between.between1.as_str()]] -= 1.0;
                    row[column_of_location[between.between2.as_str()]] -= 1.0;
                }
            }
            equations.push(row);
        }
    }

    // Gauss-Jordan elimination: for each unknown, pick one equation as its "pivot" and
    // remove that unknown from every other equation. Afterwards each pivot row reads
    // `unknown + (some other unknowns) = (x, y)`.
    const EPSILON: f64 = 1e-9;
    let mut pivot_row_of_column: HashMap<usize, usize> = HashMap::new();
    let mut next_pivot_row = 0;

    for column in 0..unknown_count {
        // Use the row with the largest value in this column. Dividing by a big number
        // keeps the floating point rounding errors small.
        let best_row = (next_pivot_row..equations.len()).max_by(|&a, &b| {
            equations[a][column]
                .abs()
                .total_cmp(&equations[b][column].abs())
        });
        let Some(best_row) = best_row else { break };
        if equations[best_row][column].abs() < EPSILON {
            // No equation left that mentions this unknown: it stays free.
            continue;
        }

        equations.swap(next_pivot_row, best_row);
        let pivot_row = equations[next_pivot_row].clone();

        // Scale the pivot row so this unknown has coefficient 1.
        let scale = pivot_row[column];
        let pivot_row: Vec<f64> = pivot_row.iter().map(|value| value / scale).collect();

        // Subtract the pivot row from every other row to remove this unknown there.
        for row in equations.iter_mut() {
            let factor = row[column];
            if factor.abs() > EPSILON {
                for (value, pivot_value) in row.iter_mut().zip(&pivot_row) {
                    *value -= factor * pivot_value;
                }
            }
        }
        equations[next_pivot_row] = pivot_row;

        pivot_row_of_column.insert(column, next_pivot_row);
        next_pivot_row += 1;
    }

    // X is only known if its row has no other unknowns left in it.
    let x_column = column_of_location["X"];
    let x_row = &equations[pivot_row_of_column[&x_column]];
    let depends_on_other_unknowns =
        (0..unknown_count).any(|column| column != x_column && x_row[column].abs() > EPSILON);

    assert!(
        !depends_on_other_unknowns,
        "X can't be determined from the instructions"
    );

    // The answers are whole numbers; rounding removes the small floating point error.
    (x_row[x_value].round() as i64, x_row[y_value].round() as i64)
}

fn main() -> Result<(), Error> {
    let content = fs::read_to_string("input.txt")?;
    let content: Vec<&str> = content
        .split("\n")
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .collect();

    let locations = parse(content.clone());

    let find_instruction = locations.get("SHOVEL").unwrap();
    let location = part1(&locations, find_instruction);
    println!("location = {:?}", location);

    let mut locations = parse2(content);
    let location = part2(&mut locations);
    println!("location = {:?}", location);

    Ok(())
}
