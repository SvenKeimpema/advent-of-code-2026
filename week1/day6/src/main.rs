use std::{collections::HashMap, fs, io::Error};

// Returns the amount of connections each ID has
fn find_total_connections(content: Vec<&str>) -> HashMap<i64, usize> {
    let mut map: HashMap<i64, usize> = HashMap::new();

    for connection in content {
        let (left, right) = connection.split_once("-").unwrap();
        let right: Vec<&str> = right.split(",").collect();
        let right_len = right.len();

        map.entry(left.parse().unwrap())
            .and_modify(|c| *c += right_len)
            .or_insert_with(|| right_len);

        for r in right {
            map.entry(r.parse().unwrap())
                .and_modify(|c| *c += 1)
                .or_insert_with(|| 1);
        }
    }

    map
}

fn find_id_connections(content: Vec<&str>) -> HashMap<i64, Vec<i64>> {
    let mut map: HashMap<i64, Vec<i64>> = HashMap::new();

    for connection in content {
        let (left, right) = connection.split_once("-").unwrap();
        let right: Vec<&str> = right.split(",").collect();
        let left = left.parse().unwrap();

        for r in right {
            let r = r.parse().unwrap();
            map.entry(left)
                .and_modify(|v| v.push(r))
                .or_insert_with(|| Vec::from([r]));

            map.entry(r)
                .and_modify(|v| v.push(left))
                .or_insert_with(|| Vec::from([left]));
        }
    }

    map
}

fn find_corners(total_connections: HashMap<i64, usize>) -> Vec<i64> {
    total_connections
        .clone()
        .into_iter()
        .filter(|(_, value)| *value == 2)
        .map(|(key, _)| key)
        .collect()
}

fn build_row(
    total_connections: &HashMap<i64, usize>,
    id_connections: &HashMap<i64, Vec<i64>>,
    corners: &Vec<i64>,
) -> Vec<Vec<i64>> {
    let start = corners[0];
    let mut result: Vec<Vec<i64>> = Vec::new();
    let mut prev: Option<i64> = None;
    let mut curr = start;

    result.push(Vec::from([start]));

    loop {
        let next = id_connections[&curr]
            .iter()
            .copied()
            .find(|&n| Some(n) != prev && total_connections[&n] <= 3);

        let Some(next) = next else { break };
        result.push(Vec::from([next]));
        prev = Some(curr);
        curr = next;

        if total_connections[&curr] == 2 {
            break;
        }
    }

    result
}

fn build_row_from_direction(
    total_connections: &HashMap<i64, usize>,
    id_connections: &HashMap<i64, Vec<i64>>,
    corner: i64,
    direction: i64,
) -> Vec<Vec<i64>> {
    let start = direction;
    let mut result: Vec<Vec<i64>> = Vec::new();
    result.push(Vec::from([corner]));
    let mut prev: i64 = corner.clone();
    let mut curr = start;

    result.push(Vec::from([start]));

    loop {
        let next = id_connections[&curr]
            .iter()
            .copied()
            .find(|&n| n != prev && total_connections[&n] <= 3);

        let Some(next) = next else { break };
        result.push(Vec::from([next]));
        prev = curr;
        curr = next;

        if total_connections[&curr] == 2 {
            break;
        }
    }

    result
}

fn build_graph(graph: &mut Vec<Vec<i64>>, id_connections: &HashMap<i64, Vec<i64>>) {
    let row_len = id_connections.len() / graph.len();
    let key_len = id_connections.keys().len();
    let col_len = key_len.isqrt();

    println!("col_len = {col_len}");

    for row in 0..row_len {
        for col in 0..col_len {
            let sq_id = graph.get(col).unwrap().get(row).unwrap();

            for conn in id_connections.get(sq_id).unwrap() {
                // check up
                if col > 0 && graph.get(col - 1).unwrap().get(row).unwrap() == conn {
                    continue;
                }
                // check down
                else if col < graph.len() - 1
                    && graph.get(col + 1).unwrap().get(row).unwrap() == conn
                {
                    continue;
                }
                // check left
                else if row > 0 && graph.get(col).unwrap().get(row - 1).unwrap() == conn {
                    continue;
                } else {
                    graph.get_mut(col).unwrap().push(*conn);
                }
            }
        }
    }
}

fn get_center(graph: &Vec<Vec<i64>>) -> i64 {
    let center = graph.len() / 2;

    graph.get(center).unwrap().get(center).unwrap().clone()
}

fn find_2026(
    _graph: &Vec<Vec<i64>>,
    total_connections: &HashMap<i64, usize>,
    id_connections: &HashMap<i64, Vec<i64>>,
    corners: &Vec<i64>,
) -> (i64, i64) {
    for corner in corners {
        for connection in id_connections.get(corner).unwrap() {
            let mut graph =
                build_row_from_direction(total_connections, id_connections, *corner, *connection);
            build_graph(&mut graph, id_connections);
            let pos_1 = find_1(&graph);

            let offset = (pos_1.0 - 47, pos_1.1 - 30);
            let sq = find_2026_in_graph_with_offset(&graph, &offset);

            if let Some(sq) = sq {
                return sq;
            }
        }
    }

    (0, 0)
}

fn get_at(graph: &Vec<Vec<i64>>, row: Option<i64>, col: Option<i64>) -> Option<i64> {
    let r = usize::try_from(row?).ok()?;
    let c = usize::try_from(col?).ok()?;
    graph.get(r)?.get(c).copied()
}

fn find_2026_in_graph_with_offset(
    graph: &Vec<Vec<i64>>,
    offset: &(i64, i64),
) -> Option<(i64, i64)> {
    let (dr, dc) = *offset;

    if get_at(graph, Some(29 + dr), Some(59 + dc))? != 2 {
        return None;
    }

    if get_at(graph, Some(56 + dr), Some(35 + dc))? != 3 {
        return None;
    }

    for (r_idx, row) in graph.iter().enumerate() {
        for (c_idx, &val) in row.iter().enumerate() {
            if val == 2026 {
                return Some((r_idx as i64 - dr, c_idx as i64 - dc));
            }
        }
    }

    None
}

fn find_1(graph: &Vec<Vec<i64>>) -> (i64, i64) {
    for (r_idx, row) in graph.iter().enumerate() {
        for (c_idx, col) in row.iter().enumerate() {
            if *col == 1 {
                return (r_idx.clone() as i64, c_idx.clone() as i64);
            }
        }
    }

    (0, 0)
}

fn main() -> Result<(), Error> {
    let content = fs::read_to_string("input.txt")?;
    let content: Vec<&str> = content
        .split("\n")
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .collect();

    let total_connections = find_total_connections(content.clone());
    let id_connections = find_id_connections(content);
    let corners = find_corners(total_connections.clone());
    let mut graph = build_row(&total_connections, &id_connections, &corners);
    build_graph(&mut graph, &id_connections);
    let center = get_center(&graph);

    println!("center = {:#?}", center);
    let sq_2026 = find_2026(&graph, &total_connections, &id_connections, &corners);
    println!("part2 = {:?}", sq_2026);

    Ok(())
}
