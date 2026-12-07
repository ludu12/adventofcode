#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};
use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input);
    println!("Part1: {}", part1.to_string());
    let part2 = process_part2(input, 2026, [(47, 30), (29, 59), (56, 35)]);
    println!("Part2: {}", part2.to_string());
}

fn distances_from(from: i64, nodes: &HashMap<i64, Vec<i64>>) -> HashMap<i64, usize> {
    assert!(nodes.contains_key(&from), "starting node not found");
    let mut distances = HashMap::from([(from, 0)]);
    let mut queue = VecDeque::from([from]);

    // BFS to find distances from a given node
    while let Some(node) = queue.pop_front() {
        let next_distance = distances[&node] + 1;
        for &neighbor in nodes.get(&node).expect("neighbor node not found") {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_at_dist(from: i64, dist: usize, neighbors: &HashMap<i64, Vec<i64>>) -> HashSet<i64> {
    distances_from(from, neighbors)
        .into_iter()
        .filter_map(|(node, distance)| (distance == dist).then_some(node))
        .collect()
}

fn parse_graph(input: &str) -> HashMap<i64, Vec<i64>> {
    let mut nodes: HashMap<i64, Vec<i64>> = HashMap::new();

    for line in input.lines() {
        let (source, connections) = line.split_once('-').expect("invalid graph line");
        let source = source.trim().parse::<i64>().unwrap();

        for connection in connections.split(',') {
            let target = connection.trim().parse::<i64>().unwrap();

            for (value, neighbor) in [(source, target), (target, source)] {
                let connections = nodes.entry(value).or_insert_with(|| Vec::new());

                if !connections.contains(&neighbor) {
                    connections.push(neighbor);
                }
            }
        }
    }
    nodes
}

fn process(input: &str) -> i64 {
    let nodes = parse_graph(input);

    let size = nodes.len().isqrt();

    // Potential centers
    let res = nodes
        .iter()
        .filter_map(|(n, neighbors)| (neighbors.len() == 2).then_some(*n)) // find corners
        .map(|n| find_at_dist(n, size - 1, &nodes)) // find potential centers (i.e. ones the correct dist away)
        .reduce(|a, b| a.intersection(&b).copied().collect()) // node that is all sets is center
        .unwrap();

    // Should only be one (?)
    assert_eq!(res.len(), 1);
    *res.iter().next().unwrap()
}

/*
For a 3×3 matrix:

| a  b  c |
| d  e  f |
| g  h  i |

the determinant is:

det = a(ei − fh) − b(di − fg) + c(dh − eg)
 */
fn determinant(m: [[i64; 3]; 3]) -> i64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

//  T(r) = Ar + s
// r  = | x |     A = | a  b |     s = | h |
//      | y |         | c  d |         | v |
//
// T(r) = | a  b | × | x | + | h |
//        | c  d |   | y |   | v |
//
//      = | a×x + b×y + h |
//        | c×x + d×y + v |

// Each light gives us two equations: one for real X and one for real Y.
// Three lights give us six equations to find the six unknowns (a, b, c, d, and h, v).
//
// Notice they have the same equations, but with different variables.
// We could solve this with a 6x6 matrix, but the two halves don't depend on each other so it's easier to solve them separately.
// | x₁ y₁ 1  0  0  0 |   | a |   | X₁ |
// | x₂ y₂ 1  0  0  0 |   | b |   | X₂ |
// | x₃ y₃ 1  0  0  0 |   | h |   | X₃ |
// | 0  0  0  x₁ y₁ 1 | × | c | = | Y₁ |
// | 0  0  0  x₂ y₂ 1 |   | d |   | Y₂ |
// | 0  0  0  x₃ y₃ 1 |   | v |   | Y₃ |

fn compute_trans(locs: [(i64, i64); 3], outs: [i64; 3]) -> ([i64; 3], i64) {
    let [(x1, y1), (x2, y2), (x3, y3)] = locs;
    let [o1, o2, o3] = outs;
    let det = determinant([[x1, y1, 1], [x2, y2, 1], [x3, y3, 1]]);
    assert_ne!(det, 0, "reference lights must not be collinear");

    // Cramer's rule gives each coefficient as a numerator over the shared determinant.
    let coefficients = [
        determinant([[o1, y1, 1], [o2, y2, 1], [o3, y3, 1]]),
        determinant([[x1, o1, 1], [x2, o2, 1], [x3, o3, 1]]),
        determinant([[x1, y1, o1], [x2, y2, o2], [x3, y3, o3]]),
    ];
    (coefficients, det)
}

fn process_part2(input: &str, target: i64, known_positions: [(i64, i64); 3]) -> String {
    let nodes = parse_graph(input);
    let size = nodes.len().isqrt();
    let edge = (size - 1) as i64;

    let corners = nodes
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
        .collect::<Vec<_>>();

    let a = corners[0];
    let from_a = distances_from(a, &nodes);

    // Find adjacent corners
    let b = corners
        .iter()
        .copied()
        .find(|corner| from_a.get(corner) == Some(&(edge as usize)))
        .unwrap();
    let from_b = distances_from(b, &nodes);

    // Each light gives us two equations: one for real X and one for real Y.
    // Three lights give us six equations to find the six unknowns:
    let light_ids = [1, 2, 3, target];

    let coords: HashMap<i64, (i64, i64)> = light_ids
        .iter()
        .map(|&id| {
            let d1 = (*from_a.get(&id).unwrap()) as i64;
            let d2 = (*from_b.get(&id).unwrap()) as i64;

            // To get dist from any light use:
            // d₁ = x + y
            // d₂ = (N − 1 − x) + y
            // <--->
            // x = (d₁ − d₂ + N − 1) / 2
            // y = (d₁ + d₂ − (N − 1)) / 2
            (id, ((d1 - d2 + edge) / 2, (d1 + d2 - edge) / 2))
        })
        .collect();

    let point = |id| coords[&id];

    let locs = [point(1), point(2), point(3)];
    let xs = known_positions.map(|(x, _)| x);
    let ys = known_positions.map(|(_, y)| y);
    let ([a_num, b_num, h_num], x_det) = compute_trans(locs, xs);
    let ([c_num, d_num, v_num], y_det) = compute_trans(locs, ys);

    let (bx, by) = point(target);

    //       = | a×x + b×y + h |
    //         | c×x + d×y + v |
    // real X = a × map X + b × map Y + h
    // real Y = c × map X + d × map Y + v
    let x_numerator = bx * a_num + by * b_num + h_num;
    let y_numerator = bx * c_num + by * d_num + v_num;

    format!("{},{}", x_numerator / x_det, y_numerator / y_det)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(6, process(input));
    }

    #[test]
    fn part2() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(
            "12,22",
            process_part2(input, 7, [(11, 20), (10, 22), (12, 20)])
        );
    }
}
